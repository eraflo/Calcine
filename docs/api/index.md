# Calcine API

Calcine runs language models on PCs with a Qualcomm NPU (Snapdragon X on
Windows, Snapdragon and Dragonwing devices on Linux), through Qualcomm's
GenieX, on the NPU, the GPU or the CPU. It serves them to other programs on
the same machine over HTTP:

| What | Where |
|---|---|
| OpenAI-compatible API | `http://127.0.0.1:18181/v1` |
| Ollama-compatible API | `http://127.0.0.1:18181/api` (and `127.0.0.1:11434` when turned on) |
| Calcine's management API | `http://127.0.0.1:18181/calcine/v1` |
| Usage counters (Prometheus) | `http://127.0.0.1:18181/metrics` |
| This documentation | `http://127.0.0.1:18181/llms.txt` |

18181 is the default port; it can be changed in Settings › Local API. The API
answers while the Calcine app runs (window or tray icon), or while
`calcine-cli serve` runs: see [Command line](cli.md). Other devices on the
local network can be allowed too, over HTTPS.

## Quick start

```bash
# 1. A key (or create one in the app: Server › API keys)
calcine-cli keys create "My script"          # prints calcine_…, once

# 2. The installed models
curl http://127.0.0.1:18181/v1/models -H "Authorization: Bearer $CALCINE_API_KEY"

# 3. A reply
curl http://127.0.0.1:18181/v1/chat/completions \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"model": "qualcomm/Qwen3-4B", "messages": [{"role": "user", "content": "Hello!"}]}'
```

Any OpenAI SDK works with `base_url="http://127.0.0.1:18181/v1"` and the key as
`api_key`.

## Authentication

Send `Authorization: Bearer calcine_…` with every request.

- Keys are created in the app (**Server › API keys**) or with
  `calcine-cli keys create <name>`. A key is shown once; Calcine keeps only a
  fingerprint.
- Each key has scopes: `inference` (the `/v1` and `/api` endpoints) and
  `manage` (`/calcine/v1`). Keys from `calcine-cli keys create` always have
  `inference`; `--manage` adds `manage`. Any valid key reads `/metrics`.
- **Require an API key** (Settings › Local API) can be turned off: callers
  without a key can then only run models.
- Without a key: `GET /`, `GET /v1`, `GET /api/version`, and this
  documentation (`/llms.txt`, `/llms-full.txt`, `/docs/…`).
- Web pages can call the API only from the origins allowed in Settings ›
  Local API.
- Other devices connect over HTTPS on port 18443, when it's turned on
  (Settings › Local network), with keys allowed **From other devices**.

## Model names

`GET /v1/models` lists the installed models with their ids, `owner/name:precision`,
e.g. `qualcomm/Qwen3-4B:W4A16` or `ggml-org/gemma-4-E4B-it-GGUF:Q4_0`. The name
alone (`qualcomm/Qwen3-4B`) uses the recommended precision. **Model aliases**
(Settings › Model aliases) answer other names, such as `gpt-4o-mini`, with an
installed model; they're listed too. Models are downloaded in the app or with
the management API (`POST /calcine/v1/models/pull`).

## How requests run

- GenieX runs **one generation at a time**: other requests wait in line, in
  order. Expect latency when several programs share Calcine.
- The first request for a model loads it (a few seconds); switching models
  loads the other one.
- Models compiled for the NPU (`qualcomm/…`) have a fixed context window,
  usually 4096 tokens: prompt and reply must fit in it. Send
  `"truncation": "auto"` to have Calcine forget the oldest messages instead of
  failing.
- Calcine never logs or stores prompts and replies, and sends nothing outside
  the machine.

## Errors

Errors use OpenAI's shape:

```json
{ "error": { "message": "this API key can't manage models", "type": "permission_error" } }
```

| Status | When |
|---|---|
| 400 | Invalid JSON or parameters, a prompt longer than the model's window (`context_length_exceeded`) |
| 401 | Missing or unknown API key |
| 403 | The key lacks the scope, a refused `Origin` or local file, or a network address that isn't allowed |
| 404 | Unknown endpoint or model |
| 413 | Body over 64 MiB |
| 422 | Structured output or a forced tool call still invalid after retries |
| 429 | Too many invalid keys from a network address (blocked 5 minutes) |
| 502 | GenieX couldn't be reached |
| 503 | GenieX couldn't start, or Calcine is shutting down |

## Reference

- [OpenAI-compatible API](openai.md): chat, completions, models, transcription, and GenieX's extra parameters
- [Ollama-compatible API](ollama.md): for apps made for Ollama
- [Management API and metrics](management.md): download and remove models, follow downloads, Prometheus counters
- [Command line](cli.md): `calcine-cli`
- [Using Calcine, for AI agents](skill.md): the using-calcine skill, step by step
