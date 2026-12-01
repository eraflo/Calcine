//! Images and audio sent to llama.cpp (GGUF) models. Their encoders hang or
//! bring GenieX down on the NPU (speech since GenieX 0.10; images measured
//! with GenieX 0.12 and Gemma 4: `geniex serve` exits), so they run on the
//! GPU on Windows, the CPU elsewhere, unless the request says where.

use calcine_core::models::Runtime;
use serde_json::{Map, Value, json};

use crate::state::AppState;

/// Where a request to `model` runs, as GenieX fields: what was `asked`
/// (`npu` keeps the media encoder on the CPU), or the safe default for
/// llama.cpp models. Nothing for other runtimes, which choose for themselves.
pub(crate) async fn unit(app: &AppState, model: &str, asked: Option<&str>) -> Value {
    let name = model.split_once(':').map_or(model, |(name, _)| name);
    let runtime = app
        .services
        .models
        .list()
        .await
        .ok()
        .and_then(|models| models.into_iter().find(|local| local.name == name))
        .map(|local| local.runtime);
    if runtime != Some(Runtime::LlamaCpp) {
        return json!({});
    }
    match asked {
        Some("npu") => json!({ "compute": "npu", "vit_compute": "CPU" }),
        Some("cpu") => json!({ "compute": "cpu" }),
        Some("gpu") => json!({ "compute": "gpu" }),
        _ if cfg!(windows) => json!({ "compute": "gpu" }),
        _ => json!({ "compute": "cpu" }),
    }
}

/// Whether a chat request carries an image or audio.
pub(crate) fn has_media(request: &Value) -> bool {
    request
        .get("messages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|message| message.get("content").and_then(Value::as_array))
        .flatten()
        .any(|part| {
            matches!(
                part.get("type").and_then(Value::as_str),
                Some("image_url" | "input_audio")
            )
        })
}

/// A chat request with media and no `compute`: set where it runs. Whether
/// it changed.
pub(crate) async fn set_default_unit(app: &AppState, request: &mut Map<String, Value>) -> bool {
    if request.contains_key("compute") || !has_media(&Value::Object(request.clone())) {
        return false;
    }
    let model = request
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let Value::Object(unit) = unit(app, &model, None).await else {
        return false;
    };
    let changed = !unit.is_empty();
    request.extend(unit);
    changed
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finds_images_and_audio() {
        let image = json!({ "messages": [{ "role": "user", "content": [
            { "type": "image_url", "image_url": { "url": "data:image/png;base64,AA" } },
            { "type": "text", "text": "What is it?" } ] }] });
        assert!(has_media(&image));
        let audio = json!({ "messages": [{ "role": "user", "content": [
            { "type": "input_audio", "input_audio": { "data": "AA", "format": "wav" } } ] }] });
        assert!(has_media(&audio));
        let text = json!({ "messages": [{ "role": "user", "content": "Hi" },
            { "role": "user", "content": [{ "type": "text", "text": "Hi" }] }] });
        assert!(!has_media(&text));
        assert!(!has_media(&json!({})));
    }
}
