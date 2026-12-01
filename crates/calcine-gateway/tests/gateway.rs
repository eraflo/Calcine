//! End-to-end: the real gateway on a free port, backed by the mock services.

use std::sync::Arc;
use std::time::Duration;

use std::sync::atomic::{AtomicU32, Ordering};

use calcine_core::hardware::{HardwareInfo, HardwareProbe, HardwareUsage, PowerSource};
use calcine_core::runtime::{InferenceServer, ServerOptions, ServerState};
use calcine_gateway::aliases::ModelAlias;
use calcine_gateway::battery::BatterySaver;
use calcine_gateway::usage::UsagePeriod;
use calcine_gateway::{
    CALCINE_ORIGINS, Gateway, GatewayOptions, GatewaySettings, KeyScope, KeyStore, NewApiKey,
};
use calcine_mock::MockBackend;
use reqwest::{Client, StatusCode, header};
use serde_json::{Value, json};

struct Harness {
    gateway: Gateway,
    base: String,
    http: Client,
    _dir: TempDir,
}

struct TempDir(std::path::PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn start(settings: GatewaySettings) -> Harness {
    start_with(settings, MockBackend::services()).await
}

async fn start_with(settings: GatewaySettings, services: calcine_core::Services) -> Harness {
    let dir = std::env::temp_dir()
        .join(format!("calcine-gateway-{}", std::process::id()))
        .join(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    let settings_path = dir.join("gateway.json");
    settings.save(&settings_path).unwrap();

    let gateway = Gateway::new(
        services,
        GatewayOptions {
            keys: Arc::new(KeyStore::in_memory()),
            settings_path: Some(settings_path),
            builtin_origins: CALCINE_ORIGINS.iter().map(|o| (*o).to_owned()).collect(),
            network_dir: Some(dir.join("network")),
            usage_path: None,
        },
    );
    gateway.start().await.unwrap();
    let base = gateway.status().base_url.trim_end_matches("/v1").to_owned();
    Harness {
        gateway,
        base,
        http: Client::new(),
        _dir: TempDir(dir),
    }
}

fn any_port() -> GatewaySettings {
    GatewaySettings {
        port: 0,
        ..GatewaySettings::default()
    }
}

impl Harness {
    fn key(&self, scopes: &[KeyScope], allow_local_files: bool) -> String {
        self.gateway
            .keys()
            .create(NewApiKey {
                name: "Test app".into(),
                scopes: scopes.to_vec(),
                allow_local_files,
                network: false,
            })
            .unwrap()
            .token
    }

    fn chat(&self, token: Option<&str>, body: &Value) -> reqwest::RequestBuilder {
        let request = self
            .http
            .post(format!("{}/v1/chat/completions", self.base))
            .json(body);
        match token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }
}

fn hello(stream: bool) -> Value {
    json!({ "model": "qualcomm/Qwen3-0.6B", "stream": stream, "messages": [{ "role": "user", "content": "hello" }] })
}

#[tokio::test(flavor = "multi_thread")]
async fn health_is_public_but_models_need_a_key() {
    let h = start(any_port()).await;
    let health = h.http.get(format!("{}/v1/", h.base)).send().await.unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let anonymous = h
        .http
        .get(format!("{}/v1/models", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    let error: Value = anonymous.json().await.unwrap();
    assert_eq!(error["error"]["type"], "authentication_error");

    let token = h.key(&[KeyScope::Inference], false);
    let models: Value = h
        .http
        .get(format!("{}/v1/models", h.base))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(models["object"], "list");
    assert!(
        models["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == "qualcomm/Qwen3-4B:W4A16")
    );

    let wrong = h
        .http
        .get(format!("{}/v1/models", h.base))
        .bearer_auth("calcine_wrong")
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn foreign_hosts_and_origins_are_refused() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);

    // DNS rebinding: a page on evil.example resolved to 127.0.0.1.
    let rebinding = h
        .http
        .get(format!("{}/v1/models", h.base))
        .header(header::HOST, "evil.example")
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(rebinding.status(), StatusCode::BAD_REQUEST);

    // A web page calling the API directly, even with a stolen key.
    let cross_site = h
        .http
        .get(format!("{}/v1/models", h.base))
        .header(header::ORIGIN, "https://evil.example")
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(cross_site.status(), StatusCode::FORBIDDEN);

    // Calcine's own webview passes the preflight.
    let preflight = h
        .http
        .request(
            reqwest::Method::OPTIONS,
            format!("{}/v1/chat/completions", h.base),
        )
        .header(header::ORIGIN, "http://tauri.localhost")
        .header("Access-Control-Request-Method", "POST")
        .send()
        .await
        .unwrap();
    assert_eq!(preflight.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        preflight.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://tauri.localhost"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn streams_chat_and_logs_usage() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let response = h.chat(Some(&token), &hello(true)).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );
    let body = response.text().await.unwrap();
    assert!(body.contains("reasoning_content") && body.contains("hello"));
    assert!(body.trim_end().ends_with("data:[DONE]"));

    // The log entry is completed once the stream ends.
    let mut entry = None;
    for _ in 0..50 {
        entry = h
            .gateway
            .requests()
            .into_iter()
            .find(|e| e.status.is_some());
        if entry.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let entry = entry.expect("request should be logged");
    assert_eq!(entry.client, "Test app");
    assert_eq!(entry.model.as_deref(), Some("qualcomm/Qwen3-0.6B"));
    assert_eq!(entry.status, Some(200));
    assert!(entry.completion_tokens.is_some_and(|tokens| tokens > 0));
    assert!(entry.first_token_ms.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn local_files_need_a_trusted_key() {
    let h = start(any_port()).await;
    let body = json!({
        "model": "m",
        "messages": [{ "role": "user", "content": [
            { "type": "image_url", "image_url": { "url": "C:/Users/me/Documents/secret.png" } }
        ] }],
    });

    let restricted = h.key(&[KeyScope::Inference], false);
    let refused = h.chat(Some(&restricted), &body).send().await.unwrap();
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);

    let trusted = h.key(&[KeyScope::Inference], true);
    let accepted = h.chat(Some(&trusted), &body).send().await.unwrap();
    assert_eq!(accepted.status(), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn without_required_keys_callers_can_only_infer() {
    let h = start(GatewaySettings {
        require_api_key: false,
        ..any_port()
    })
    .await;
    let chat = h.chat(None, &hello(false)).send().await.unwrap();
    assert_eq!(chat.status(), StatusCode::OK);

    let manage = h
        .http
        .get(format!("{}/calcine/v1/models", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(manage.status(), StatusCode::FORBIDDEN);

    h.gateway.set_require_api_key(true).await.unwrap();
    let locked = h.chat(None, &hello(false)).send().await.unwrap();
    assert_eq!(locked.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn management_needs_the_manage_scope() {
    let h = start(any_port()).await;
    let inference_only = h.key(&[KeyScope::Inference], false);
    let refused = h
        .http
        .get(format!("{}/calcine/v1/jobs", h.base))
        .bearer_auth(&inference_only)
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);

    let manager = h.key(&[KeyScope::Manage], false);
    let pulled = h
        .http
        .post(format!("{}/calcine/v1/models/pull", h.base))
        .bearer_auth(&manager)
        .json(&json!({ "model": "qualcomm/Llama-v3.2-1B-Instruct" }))
        .send()
        .await
        .unwrap();
    assert_eq!(pulled.status(), StatusCode::ACCEPTED);
    let jobs: Value = h
        .http
        .get(format!("{}/calcine/v1/jobs", h.base))
        .bearer_auth(&manager)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(jobs[0]["kind"]["model"], "qualcomm/Llama-v3.2-1B-Instruct");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_taken_port_is_reported() {
    let blocker = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = blocker.local_addr().unwrap().port();
    let dir = std::env::temp_dir().join(format!("calcine-gateway-port-{port}"));
    let path = dir.join("gateway.json");
    GatewaySettings {
        port,
        ..GatewaySettings::default()
    }
    .save(&path)
    .unwrap();
    let gateway = Gateway::new(
        MockBackend::services(),
        GatewayOptions {
            keys: Arc::new(KeyStore::in_memory()),
            settings_path: Some(path),
            builtin_origins: vec![],
            network_dir: None,
            usage_path: None,
        },
    );
    assert!(gateway.start().await.is_err());
    let status = gateway.status();
    assert!(!status.listening);
    assert!(status.error.unwrap().contains(&port.to_string()));
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn moves_to_another_port_and_keeps_the_old_one_when_taken() {
    let harness = start(any_port()).await;
    let free = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    harness.gateway.set_port(free).await.unwrap();
    let status = harness.gateway.status();
    assert!(status.listening);
    assert_eq!(status.base_url, format!("http://127.0.0.1:{free}/v1"));
    let reply = harness
        .http
        .get(format!("http://127.0.0.1:{free}/v1/"))
        .send()
        .await
        .unwrap();
    assert_eq!(reply.status(), StatusCode::OK);

    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let taken_port = taken.local_addr().unwrap().port();
    let err = harness.gateway.set_port(taken_port).await.unwrap_err();
    assert!(err.contains("already used"), "{err}");
    let status = harness.gateway.status();
    assert!(status.listening);
    assert_eq!(status.base_url, format!("http://127.0.0.1:{free}/v1"));
    assert_eq!(harness.gateway.settings().port, free);

    assert!(harness.gateway.set_port(80).await.is_err());
}

#[tokio::test]
async fn allowed_origins_are_validated_and_take_effect() {
    let harness = start(any_port()).await;
    assert!(
        harness
            .gateway
            .set_allowed_origins(vec!["localhost:3000".into()])
            .is_err()
    );
    harness
        .gateway
        .set_allowed_origins(vec![" HTTP://localhost:3000/ ".into()])
        .unwrap();
    assert_eq!(
        harness.gateway.settings().allowed_origins,
        ["http://localhost:3000"]
    );
    let reply = harness
        .http
        .get(format!("{}/v1/models", harness.base))
        .header(header::ORIGIN, "http://localhost:3000")
        .send()
        .await
        .unwrap();
    // Allowed origin: past the Origin check, stopped by the missing key.
    assert_eq!(reply.status(), StatusCode::UNAUTHORIZED);
}

fn ollama_chat(stream: bool) -> Value {
    json!({
        "model": "qualcomm/Qwen3-0.6B:latest",
        "stream": stream,
        "messages": [{ "role": "user", "content": "hello" }],
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn speaks_ollama_on_the_main_port_with_a_key() {
    let h = start(any_port()).await;
    let version: Value = h
        .http
        .get(format!("{}/api/version", h.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(version["version"].is_string());

    let anonymous = h
        .http
        .get(format!("{}/api/tags", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let token = h.key(&[KeyScope::Inference], false);
    let tags: Value = h
        .http
        .get(format!("{}/api/tags", h.base))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        tags["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["name"] == "qualcomm/Qwen3-4B:W4A16")
    );

    // Streamed by default, as JSON lines ending with statistics.
    let response = h
        .http
        .post(format!("{}/api/chat", h.base))
        .bearer_auth(&token)
        .json(&ollama_chat(true))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/x-ndjson"
    );
    let lines: Vec<Value> = response
        .text()
        .await
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let (last, pieces) = lines.split_last().unwrap();
    assert_eq!(last["done"], true);
    assert!(last["eval_count"].as_u64().is_some_and(|count| count > 0));
    let text: String = pieces
        .iter()
        .filter_map(|piece| piece["message"]["content"].as_str())
        .collect();
    assert!(text.contains("hello"));

    let whole: Value = h
        .http
        .post(format!("{}/api/chat", h.base))
        .bearer_auth(&token)
        .json(&ollama_chat(false))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(whole["done"], true);
    assert!(
        whole["message"]["content"]
            .as_str()
            .unwrap()
            .contains("hello")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn ollama_generate_and_unsupported_routes() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let generate: Value = h
        .http
        .post(format!("{}/api/generate", h.base))
        .bearer_auth(&token)
        .json(&json!({ "model": "qualcomm/Qwen3-0.6B", "prompt": "hello", "stream": false }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(generate["response"].as_str().unwrap().contains("hello"));

    let pull = h
        .http
        .post(format!("{}/api/pull", h.base))
        .bearer_auth(&token)
        .json(&json!({ "model": "x" }))
        .send()
        .await
        .unwrap();
    assert_eq!(pull.status(), StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_ollama_port_needs_no_key_but_only_runs_models() {
    let h = start(GatewaySettings {
        ollama_port_enabled: true,
        ollama_port: 0,
        ..any_port()
    })
    .await;
    let ollama = h
        .gateway
        .status()
        .ollama_url
        .expect("Ollama port listening");

    let root = h.http.get(&ollama).send().await.unwrap();
    assert_eq!(root.text().await.unwrap(), "Ollama is running");

    let tags = h
        .http
        .get(format!("{ollama}/api/tags"))
        .send()
        .await
        .unwrap();
    assert_eq!(tags.status(), StatusCode::OK);

    let chat: Value = h
        .http
        .post(format!("{ollama}/api/chat"))
        .json(&ollama_chat(false))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(chat["done"], true);
    let entry = h.gateway.requests().into_iter().next().unwrap();
    assert_eq!(entry.client, "Ollama app");
    assert_eq!(entry.path, "/api/chat");

    let manage = h
        .http
        .get(format!("{ollama}/calcine/v1/models"))
        .send()
        .await
        .unwrap();
    assert_eq!(manage.status(), StatusCode::FORBIDDEN);

    // The main port still wants a key.
    let main = h
        .http
        .get(format!("{}/api/tags", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(main.status(), StatusCode::UNAUTHORIZED);

    // Browser pages are refused here too.
    let page = h
        .http
        .get(format!("{ollama}/api/tags"))
        .header(header::ORIGIN, "https://evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::FORBIDDEN);

    h.gateway.set_ollama_port(false).await.unwrap();
    assert!(h.gateway.status().ollama_url.is_none());
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        h.http
            .get(format!("{ollama}/api/tags"))
            .timeout(Duration::from_secs(2))
            .send()
            .await
            .is_err()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn enforces_structured_output() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let schema = |required: &str| {
        json!({
            "model": "qualcomm/Qwen3-0.6B",
            "messages": [{ "role": "user", "content": "hello" }],
            "response_format": { "type": "json_schema", "json_schema": { "name": "r", "schema": {
                "type": "object",
                "properties": { "reply": { "type": "string" } },
                "required": [required],
            } } },
        })
    };

    let ok: Value = h
        .chat(Some(&token), &schema("reply"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let content: Value =
        serde_json::from_str(ok["choices"][0]["message"]["content"].as_str().unwrap()).unwrap();
    assert_eq!(content["reply"], "Mock answer");

    let never = h
        .chat(Some(&token), &schema("missing"))
        .send()
        .await
        .unwrap();
    assert_eq!(never.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let error: Value = never.json().await.unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("$.missing is missing")
    );

    // Streamed clients get the checked JSON as server-sent events.
    let mut streamed = schema("reply");
    streamed["stream"] = json!(true);
    let response = h.chat(Some(&token), &streamed).send().await.unwrap();
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );
    let body = response.text().await.unwrap();
    assert!(body.contains("Mock answer") && body.trim_end().ends_with("data: [DONE]"));
}

#[tokio::test(flavor = "multi_thread")]
async fn ollama_format_is_enforced_too() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let reply: Value = h
        .http
        .post(format!("{}/api/chat", h.base))
        .bearer_auth(&token)
        .json(&json!({
            "model": "qualcomm/Qwen3-0.6B",
            "stream": false,
            "messages": [{ "role": "user", "content": "hello" }],
            "format": { "type": "object", "required": ["reply"] },
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(reply["done"], true);
    let content: Value =
        serde_json::from_str(reply["message"]["content"].as_str().unwrap()).unwrap();
    assert_eq!(content["reply"], "Mock answer");
}

#[tokio::test(flavor = "multi_thread")]
async fn enforces_tool_choice() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let tool = |name: &str, unit: Value| {
        json!({ "type": "function", "function": { "name": name, "parameters": {
            "type": "object",
            "properties": { "city": { "type": "string" }, "unit": unit },
            "required": ["city"],
        } } })
    };
    let weather = tool("get_weather", json!({ "type": "string" }));
    let time = tool("get_time", json!({ "type": "string" }));
    let ask = |tool_choice: Value, tools: Value| {
        json!({
            "model": "qualcomm/Qwen3-0.6B",
            "messages": [{ "role": "user", "content": "Weather in Paris?" }],
            "tools": tools,
            "tool_choice": tool_choice,
        })
    };

    // A named function is the only one offered, and its call is checked.
    let named = ask(
        json!({ "type": "function", "function": { "name": "get_time" } }),
        json!([weather, time]),
    );
    let reply: Value = h
        .chat(Some(&token), &named)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(reply["choices"][0]["finish_reason"], "tool_calls");
    assert_eq!(
        reply["choices"][0]["message"]["tool_calls"][0]["function"]["name"],
        "get_time"
    );

    // "none" takes the tools away: the model answers in text.
    let reply: Value = h
        .chat(Some(&token), &ask(json!("none"), json!([weather])))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(reply["choices"][0]["message"].get("tool_calls").is_none());
    assert!(
        reply["choices"][0]["message"]["content"]
            .as_str()
            .unwrap()
            .contains("mock backend")
    );

    // Arguments that never match the parameters: 422, saying why.
    let strict = tool("get_weather", json!({ "type": "string", "minLength": 10 }));
    let never = h
        .chat(Some(&token), &ask(json!("required"), json!([strict])))
        .send()
        .await
        .unwrap();
    assert_eq!(never.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let error: Value = never.json().await.unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("get_weather: $.unit")
    );

    // A function that isn't in the tools is the client's mistake.
    let unknown = ask(
        json!({ "type": "function", "function": { "name": "search" } }),
        json!([weather]),
    );
    let response = h.chat(Some(&token), &unknown).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // Streamed clients get the call as server-sent events.
    let mut streamed = ask(json!("required"), json!([weather]));
    streamed["stream"] = json!(true);
    let body = h
        .chat(Some(&token), &streamed)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(body.contains("\"tool_calls\"") && body.contains("\"finish_reason\":\"tool_calls\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn forgets_the_oldest_messages_when_asked() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let long = "word ".repeat(1300);
    let conversation = json!([
        { "role": "system", "content": "Be brief." },
        { "role": "user", "content": long },
        { "role": "assistant", "content": "OK" },
        { "role": "user", "content": long },
        { "role": "assistant", "content": "OK" },
        { "role": "user", "content": "hello" },
    ]);
    let ask = |truncation: Option<&str>| {
        let mut body = json!({ "model": "qualcomm/Qwen3-4B", "messages": conversation });
        if let Some(truncation) = truncation {
            body["truncation"] = json!(truncation);
        }
        body
    };

    // Too long for the window: refused, saying how to fix it.
    let refused = h.chat(Some(&token), &ask(None)).send().await.unwrap();
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let error: Value = refused.json().await.unwrap();
    assert_eq!(error["error"]["code"], "context_length_exceeded");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("truncation")
    );

    // With truncation, the first exchange goes and the reply comes.
    let fitted = h
        .chat(Some(&token), &ask(Some("auto")))
        .send()
        .await
        .unwrap();
    assert_eq!(fitted.status(), StatusCode::OK);
    assert_eq!(fitted.headers()["x-calcine-forgotten-messages"], "2");
    let reply: Value = fitted.json().await.unwrap();
    assert!(reply["choices"][0]["message"]["content"].is_string());

    // A last message that can't fit alone.
    let huge = json!({
        "model": "qualcomm/Qwen3-4B",
        "truncation": "auto",
        "messages": [{ "role": "user", "content": "word ".repeat(3000) }],
    });
    let response = h.chat(Some(&token), &huge).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let error: Value = response.json().await.unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("doesn't fit")
    );

    // Ollama clients get it without asking, as with Ollama.
    let ollama = h
        .http
        .post(format!("{}/api/chat", h.base))
        .bearer_auth(&token)
        .json(&json!({ "model": "qualcomm/Qwen3-4B", "stream": false, "messages": conversation }))
        .send()
        .await
        .unwrap();
    assert_eq!(ollama.status(), StatusCode::OK);
}

/// The port in `https://host:port/v1`.
fn port_of(url: &str) -> u16 {
    url.rsplit(':')
        .next()
        .and_then(|rest| rest.split('/').next())
        .and_then(|port| port.parse().ok())
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn serves_other_devices_over_https_with_network_keys_only() {
    let h = start(GatewaySettings {
        network_enabled: true,
        network_port: 0,
        ..any_port()
    })
    .await;
    let network = h
        .gateway
        .status()
        .network
        .expect("the network port listens");
    assert_eq!(network.fingerprint.len(), 95);
    let port = port_of(&network.base_url);
    // Trust only Calcine's certificate, like a client that imported it.
    // Changing the network settings cuts open connections on purpose: a
    // fresh one per request keeps the client from reusing a closed one.
    let pem = std::fs::read(&network.certificate_path).unwrap();
    let client = Client::builder()
        .add_root_certificate(reqwest::Certificate::from_pem(&pem).unwrap())
        .pool_max_idle_per_host(0)
        .build()
        .unwrap();
    let models = format!("https://localhost:{port}/v1/models");
    let create = |network: bool, allow_local_files: bool| {
        h.gateway
            .keys()
            .create(NewApiKey {
                name: "Phone".into(),
                scopes: vec![KeyScope::Inference],
                allow_local_files,
                network,
            })
            .unwrap()
            .token
    };

    // Plain HTTP isn't spoken there.
    assert!(
        h.http
            .get(format!("http://localhost:{port}/v1/models"))
            .send()
            .await
            .is_err()
    );

    let status = |token: Option<String>| {
        let request = client.get(&models);
        let request = match token {
            Some(token) => request.bearer_auth(token),
            None => request,
        };
        async move { request.send().await.unwrap().status() }
    };
    assert_eq!(status(None).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        status(Some(create(false, false))).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(status(Some(create(true, false))).await, StatusCode::OK);
    // Calcine's own token only works from its window on this PC.
    let internal = h.gateway.keys().internal_token().to_owned();
    assert_eq!(status(Some(internal)).await, StatusCode::UNAUTHORIZED);

    // A path from another device would name a file on this PC.
    let reaching = client
        .post(format!("https://localhost:{port}/v1/chat/completions"))
        .bearer_auth(create(true, true))
        .json(&json!({
            "model": "qualcomm/Qwen3-4B",
            "messages": [{ "role": "user", "content": [
                { "type": "image_url", "image_url": { "url": "C:/Windows/win.ini" } },
            ] }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(reaching.status(), StatusCode::FORBIDDEN);

    // Addresses outside the allowed ranges are turned away.
    h.gateway
        .set_network(true, port, vec!["10.0.0.0/8".into()])
        .await
        .unwrap();
    assert_eq!(
        status(Some(create(true, false))).await,
        StatusCode::FORBIDDEN
    );
    assert!(
        h.gateway
            .set_network(true, port, vec!["not an address".into()])
            .await
            .is_err()
    );

    // Too many invalid keys: the address waits.
    h.gateway.set_network(true, port, vec![]).await.unwrap();
    for _ in 0..10 {
        assert_eq!(
            status(Some("calcine_wrong".into())).await,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        status(Some(create(true, false))).await,
        StatusCode::TOO_MANY_REQUESTS
    );

    // Off: nothing listens there anymore.
    h.gateway.set_network(false, port, vec![]).await.unwrap();
    assert!(h.gateway.status().network.is_none());
    assert!(client.get(&models).send().await.is_err());
}

/// 16 kHz mono 16-bit WAV: `tone` seconds of a 220 Hz tone (speech stand-in)
/// after `silence_before` and before `silence_after` seconds of silence.
fn wav(parts: &[(f32, bool)]) -> Vec<u8> {
    let mut samples: Vec<i16> = Vec::new();
    for (seconds, loud) in parts {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = (seconds * 16_000.0) as usize;
        for i in 0..count {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let value = if *loud {
                (9_000.0 * (i as f32 * 220.0 * std::f32::consts::TAU / 16_000.0).sin()) as i16
            } else {
                0
            };
            samples.push(value);
        }
    }
    let data = u32::try_from(samples.len() * 2).unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    for value in [1_u16, 1] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in [16_000_u32, 32_000] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in [2_u16, 16] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

#[tokio::test(flavor = "multi_thread")]
async fn transcribes_speech_like_openai() {
    let h = start(any_port()).await;
    let key = h.key(&[KeyScope::Inference], false);
    let url = format!("{}/v1/audio/transcriptions", h.base);
    let model = "google/gemma-4-E2B-it-qat-q4_0-gguf";
    let send = |audio: Vec<u8>, fields: &[(&str, &str)], token: &str| {
        let mut form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(audio).file_name("speech.wav"),
        );
        for (name, value) in fields {
            form = form.text((*name).to_owned(), (*value).to_owned());
        }
        h.http.post(&url).bearer_auth(token).multipart(form).send()
    };

    // A short sentence: one piece, trimmed to the speech.
    let short: Value = send(
        wav(&[(1.0, false), (3.0, true), (1.0, false)]),
        &[("model", model)],
        &key,
    )
    .await
    .unwrap()
    .json()
    .await
    .unwrap();
    let text = short["text"].as_str().unwrap();
    assert!(text.starts_with("Mock transcription of 3.6 s"), "{text}");

    // 40 s with a pause: two pieces, cut in the pause, one log entry.
    let long = wav(&[(25.0, true), (1.0, false), (14.0, true)]);
    let long: Value = send(long, &[("model", model), ("language", "fr")], &key)
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let text = long["text"].as_str().unwrap();
    assert_eq!(text.matches("Mock transcription").count(), 2, "{text}");

    // Silence: nothing to transcribe, and no model is asked to invent it.
    let before = h.gateway.requests().len();
    let silent: Value = send(wav(&[(5.0, false)]), &[("model", model)], &key)
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(silent["text"], "");
    assert_eq!(h.gateway.requests().len(), before);

    // Plain text when asked.
    let plain = send(
        wav(&[(2.0, true)]),
        &[("model", model), ("response_format", "text")],
        &key,
    )
    .await
    .unwrap();
    assert!(
        plain.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/plain")
    );
    assert!(
        plain
            .text()
            .await
            .unwrap()
            .starts_with("Mock transcription")
    );

    let logged: Vec<_> = h
        .gateway
        .requests()
        .into_iter()
        .filter(|entry| entry.path == "/v1/audio/transcriptions")
        .collect();
    assert_eq!(logged.len(), 3);
    assert!(logged.iter().all(|entry| entry.status == Some(200)));

    // Mistakes are explained.
    for (audio, fields, expected) in [
        (b"ID3 not wav".to_vec(), vec![("model", model)], "WAV"),
        (wav(&[(1.0, true)]), vec![], "model"),
        (
            wav(&[(1.0, true)]),
            vec![("model", model), ("response_format", "srt")],
            "json or text",
        ),
    ] {
        let refused = send(audio, &fields, &key).await.unwrap();
        assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
        let body: Value = refused.json().await.unwrap();
        let message = body["error"]["message"].as_str().unwrap();
        assert!(message.contains(expected), "{message}");
    }

    // Transcribing runs a model: management keys can't.
    let manager = h.key(&[KeyScope::Manage], false);
    let refused = send(wav(&[(5.0, false)]), &[("model", model)], &manager)
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread")]
async fn usage_counts_finished_requests_for_metrics() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    for stream in [false, true] {
        let reply = h.chat(Some(&token), &hello(stream)).send().await.unwrap();
        assert_eq!(reply.status(), StatusCode::OK);
        let _ = reply.bytes().await.unwrap();
    }

    // The recorder follows the log in the background.
    let mut summary = h.gateway.usage().summary(UsagePeriod::Day, 0);
    for _ in 0..50 {
        if summary.totals.requests == 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        summary = h.gateway.usage().summary(UsagePeriod::Day, 0);
    }
    assert_eq!(summary.totals.requests, 2);
    assert!(summary.totals.completion_tokens > 0);
    assert_eq!(summary.by_client[0].name, "Test app");
    assert!(
        summary.totals.energy_joules.is_some(),
        "the mock meters energy"
    );

    let anonymous = h
        .http
        .get(format!("{}/metrics", h.base))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    let metrics = h
        .http
        .get(format!("{}/metrics", h.base))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        metrics.contains(
            "calcine_requests_total{client=\"Test app\",model=\"qualcomm/Qwen3-0.6B\"} 2"
        ),
        "{metrics}"
    );
}

/// The mock's hardware, on battery.
struct OnBattery(Arc<dyn HardwareProbe>);

#[async_trait::async_trait]
impl HardwareProbe for OnBattery {
    async fn snapshot(
        &self,
        models_dir: Option<&std::path::Path>,
    ) -> calcine_core::Result<HardwareInfo> {
        self.0.snapshot(models_dir).await
    }

    async fn usage(&self) -> calcine_core::Result<HardwareUsage> {
        self.0.usage().await
    }

    async fn power_source(&self) -> calcine_core::Result<Option<PowerSource>> {
        Ok(Some(PowerSource {
            on_battery: true,
            battery_percent: Some(30),
        }))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn on_battery_requests_make_fewer_tokens() {
    let mut services = MockBackend::services();
    services.hardware = Arc::new(OnBattery(services.hardware.clone()));
    let h = start_with(any_port(), services).await;
    let token = h.key(&[KeyScope::Inference], false);
    let ask = async |body: &Value| -> Value {
        h.chat(Some(&token), body)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    };

    // Off: the model thinks, at full speed.
    let before = ask(&hello(false)).await;
    assert_ne!(before["choices"][0]["message"]["reasoning_content"], "");
    let burst = before["timings"]["predicted_per_second"].as_f64().unwrap();

    h.gateway
        .set_battery_saver(BatterySaver {
            enabled: true,
            ..BatterySaver::default()
        })
        .unwrap();
    let saving = ask(&hello(false)).await;
    assert_eq!(saving["choices"][0]["message"]["reasoning_content"], "");
    // The mock reports a speed that follows the power mode it ran in.
    let speed = saving["timings"]["predicted_per_second"].as_f64().unwrap();
    assert!(speed < burst, "{speed} should be slower than {burst}");

    // A request that chooses its mode keeps it.
    let mut chosen = hello(false);
    chosen["power_mode"] = json!("burst");
    let kept = ask(&chosen).await["timings"]["predicted_per_second"].as_f64();
    assert!((kept.unwrap() - burst).abs() < f64::EPSILON);

    for wrong in [
        BatterySaver {
            power_mode: "warp".into(),
            ..BatterySaver::default()
        },
        BatterySaver {
            max_reply_tokens: Some(8),
            ..BatterySaver::default()
        },
    ] {
        assert!(h.gateway.set_battery_saver(wrong).is_err());
    }
    assert!(h.gateway.settings().battery_saver.enabled);
}

#[tokio::test(flavor = "multi_thread")]
async fn aliases_answer_with_their_model() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    h.gateway
        .set_model_aliases(vec![ModelAlias {
            alias: "gpt-4o-mini".into(),
            model: "qualcomm/Qwen3-4B".into(),
        }])
        .unwrap();

    let get = async |path: &str| -> Value {
        h.http
            .get(format!("{}{path}", h.base))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    };
    let models = get("/v1/models").await;
    assert!(
        models["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|model| model["id"] == "gpt-4o-mini")
    );
    assert_eq!(get("/v1/models/gpt-4o-mini").await["id"], "gpt-4o-mini");
    let tags = get("/api/tags").await;
    assert!(
        tags["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|model| model["name"] == "gpt-4o-mini")
    );

    let mut asked = hello(false);
    asked["model"] = json!("GPT-4o-mini");
    let response = h.chat(Some(&token), &asked).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    // The log shows the model that answered.
    let entry = h.gateway.requests().into_iter().next().unwrap();
    assert_eq!(entry.model.as_deref(), Some("qualcomm/Qwen3-4B"));

    assert!(
        h.gateway
            .set_model_aliases(vec![ModelAlias {
                alias: "x".into(),
                model: String::new(),
            }])
            .is_err()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_docs_need_no_key() {
    let h = start(any_port()).await;
    let get = async |path: &str| {
        h.http
            .get(format!("{}{path}", h.base))
            .send()
            .await
            .unwrap()
    };

    let index = get("/llms.txt").await;
    assert_eq!(index.status(), StatusCode::OK);
    let index = index.text().await.unwrap();
    // Written for the port it's served on.
    assert!(index.contains(&format!("({}/docs/openai.md)", h.base)));

    let page = get("/docs/skill.md").await;
    assert_eq!(page.status(), StatusCode::OK);
    assert!(
        page.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/markdown")
    );
    assert!(
        get("/llms-full.txt")
            .await
            .text()
            .await
            .unwrap()
            .contains("# Using Calcine")
    );
    // The skill, as agents install it.
    let skill = get("/skill/SKILL.md").await.text().await.unwrap();
    assert!(skill.starts_with(
        "---
name: using-calcine
"
    ));
    assert!(skill.contains("(reference/openai.md)"));
    assert_eq!(
        get("/skill/reference/openai.md").await.status(),
        StatusCode::OK
    );
    assert_eq!(
        get("/skill/reference/skill.md").await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get("/docs/nothing.md").await.status(),
        StatusCode::NOT_FOUND
    );
    // The rest still needs one.
    assert_eq!(get("/v1/models").await.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn images_to_gguf_models_stay_off_the_npu() {
    let h = start(any_port()).await;
    let token = h.key(&[KeyScope::Inference], false);
    let image = |model: &str| {
        json!({ "model": model, "messages": [{ "role": "user", "content": [
            { "type": "image_url", "image_url": { "url": "data:image/png;base64,iVBORw0KGgo=" } },
            { "type": "text", "text": "What is it?" } ] }] })
    };
    let compute = async |body: &Value| -> Value {
        let reply: Value = h
            .chat(Some(&token), body)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        reply["mock"]["compute"].clone()
    };

    // A llama.cpp model: its image encoder would bring GenieX down on the NPU.
    let unit = if cfg!(windows) { "gpu" } else { "cpu" };
    assert_eq!(
        compute(&image("google/gemma-4-E2B-it-qat-q4_0-gguf:Q4_0")).await,
        unit
    );
    // The caller's choice stands.
    let mut chosen = image("google/gemma-4-E2B-it-qat-q4_0-gguf");
    chosen["compute"] = json!("cpu");
    assert_eq!(compute(&chosen).await, "cpu");
    // AI Hub models choose for themselves, and text needs nothing.
    assert_eq!(compute(&image("qualcomm/Qwen3-4B")).await, Value::Null);
    assert_eq!(compute(&hello(false)).await, Value::Null);
}

/// The mock's server, but its address is a dead one the first time: GenieX
/// went down and Calcine hasn't seen it exit yet.
struct DiedOnce {
    inner: Arc<dyn InferenceServer>,
    asked: AtomicU32,
}

#[async_trait::async_trait]
impl InferenceServer for DiedOnce {
    async fn ensure_running(&self) -> calcine_core::Result<String> {
        if self.asked.fetch_add(1, Ordering::SeqCst) == 0 {
            // Nothing listens on port 1.
            return Ok("http://127.0.0.1:1".into());
        }
        self.inner.ensure_running().await
    }

    async fn stop(&self) -> calcine_core::Result<()> {
        self.inner.stop().await
    }

    fn state(&self) -> tokio::sync::watch::Receiver<ServerState> {
        self.inner.state()
    }

    fn logs(&self) -> Vec<String> {
        self.inner.logs()
    }

    fn options(&self) -> ServerOptions {
        self.inner.options()
    }

    async fn set_options(&self, options: ServerOptions) -> calcine_core::Result<()> {
        self.inner.set_options(options).await
    }

    async fn complete(&self, request: &Value) -> calcine_core::Result<Value> {
        self.inner.complete(request).await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_after_genie_x_went_down_is_sent_again() {
    let mut services = MockBackend::services();
    services.server = Arc::new(DiedOnce {
        inner: services.server.clone(),
        asked: AtomicU32::new(0),
    });
    let h = start_with(any_port(), services).await;
    let token = h.key(&[KeyScope::Inference], false);
    let response = h.chat(Some(&token), &hello(false)).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_which_models_can_be_downloaded() {
    let h = start(any_port()).await;
    let manage = h.key(&[KeyScope::Inference, KeyScope::Manage], false);
    let chat = h.key(&[KeyScope::Inference], false);
    let get = async |path: &str, token: &str| {
        h.http
            .get(format!("{}{path}", h.base))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
    };
    let json = async |path: &str| -> Value { get(path, &manage).await.json().await.unwrap() };

    let catalog = json("/calcine/v1/catalog").await;
    assert_eq!(catalog["models"].as_array().unwrap().len(), 4);
    let all = json("/calcine/v1/catalog?all=true").await;
    assert_eq!(all["models"].as_array().unwrap().len(), 5);

    let found = json("/calcine/v1/search?q=qwen3%204b").await;
    assert_eq!(found["aiHub"][0]["name"], "qualcomm/Qwen3-4B");

    let lookup = json("/calcine/v1/lookup?model=unsloth/Qwen3-4B-GGUF").await;
    assert_eq!(lookup["downloadable"], true);
    assert_eq!(lookup["precisions"][0]["recommended"], true);
    let other = json("/calcine/v1/lookup?model=qualcomm/Phi-3.5-Mini-Instruct").await;
    assert_eq!(other["downloadable"], false);
    assert_eq!(other["chipsets"][0], "8gen3");

    let invalid = get("/calcine/v1/lookup?model=", &manage).await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    // Browsing hubs to download goes with downloading: the manage right.
    assert_eq!(
        get("/calcine/v1/catalog", &chat).await.status(),
        StatusCode::FORBIDDEN
    );
}
