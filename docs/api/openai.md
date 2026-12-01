# OpenAI-compatible API

Base URL: `http://127.0.0.1:18181/v1`. Every endpoint below needs a key with
the `inference` scope, except `GET /v1`.

## `GET /v1`

Health check, without a key: answers `Calcine is running`.

## `GET /v1/models`

The installed models, one entry per precision, plus model aliases:

```json
{ "object": "list", "data": [
  { "id": "qualcomm/Qwen3-4B:W4A16", "object": "model", "created": 0, "owned_by": "qualcomm" },
  { "id": "gpt-4o-mini", "object": "model", "created": 0, "owned_by": "calcine" }
] }
```

`GET /v1/models/{id}` returns one entry; `{id}` may leave out the precision.
Neither starts GenieX.

## `POST /v1/chat/completions`

OpenAI's chat completions, streamed (`"stream": true`, server-sent events) or
not.

```json
{
  "model": "qualcomm/Qwen3-4B",
  "messages": [
    { "role": "system", "content": "Answer in one sentence." },
    { "role": "user", "content": "What is an NPU?" }
  ],
  "stream": true,
  "stream_options": { "include_usage": true },
  "max_tokens": 512
}
```

### OpenAI parameters

| Parameter | Notes |
|---|---|
| `model`, `messages` | Required. Text, or content parts with images (`image_url`, for vision models) and audio (`input_audio`, base64) |
| `stream`, `stream_options.include_usage` | The last chunk carries `usage` and GenieX's `timings` (`predicted_per_second`, ...) |
| `max_tokens` (or `max_completion_tokens`) | Reply length |
| `temperature`, `top_p`, `presence_penalty`, `frequency_penalty`, `seed`, `stop` | `seed` only applies to llama.cpp (GGUF) models |
| `response_format` | `{"type": "json_object"}` or `{"type": "json_schema", "json_schema": {...}}`. GenieX ignores it, so **Calcine enforces it**: the model is told the format, the reply checked, and asked again (2 retries). Still invalid: 422 |
| `tools`, `tool_choice` | Tool calls work natively, on the NPU too. Calcine enforces `tool_choice` (`none`, `required`, a named function), which GenieX ignores |

Image URLs must be `data:` URIs; local paths and `http(s)` URLs are refused
unless the key may read local files (**Read local files** when creating it).

### Extra parameters

GenieX and Calcine accept these besides OpenAI's:

| Parameter | Values | Effect |
|---|---|---|
| `enable_think` | `true` / `false` | Let reasoning models (Qwen3...) think first. Off: shorter, faster replies |
| `reasoning_format` | `"deepseek"` | Put the reasoning in `reasoning_content` instead of the answer |
| `truncation` | `"auto"` | Forget the oldest messages that don't fit the model's window instead of failing. The response header `x-calcine-forgotten-messages` says how many were left out |
| `top_k`, `min_p`, `repetition_penalty` | numbers | Samplers |
| `compute` | `"npu"`, `"gpu"`, `"cpu"` | Where a llama.cpp (GGUF) model runs. Models from Qualcomm AI Hub always run on the NPU. Requests with an image or audio and no `compute` run on the GPU on Windows, the CPU on Linux: their encoders fail on the NPU |
| `ngl` | number, `-1` for all | Layers offloaded (llama.cpp) |
| `vit_compute` | `"CPU"`, `"HTP0"` | Where a llama.cpp vision model encodes images |
| `spec_type` | `"ngram-cache"`, `"ngram-simple"`, `"ngram-map-k"`, `"ngram-map-k4v"`, `"ngram-mod"`, `"draft-simple"`, `"draft-eagle3"`, `"draft-mtp"` | Speculative decoding (llama.cpp) |
| `spec_draft_model`, `spec_n_max`, `spec_n_min`, `spec_p_min` | | Draft model (by name) and limits, for `draft-*` |
| `power_mode` | `"burst"`, `"sustained_high_performance"`, `"high_performance"`, `"balanced"`, `"low_balanced"`, `"high_power_saver"`, `"power_saver"`, `"low_power_saver"` | Accepted. Measured with GenieX 0.12 on a Snapdragon X Elite, every mode ran at the same speed and draw |

When Calcine's **battery saver** is on and the laptop runs on battery, chat
requests get `enable_think: false` and a shorter `max_tokens`, as set in
Settings › Battery saver.

## `POST /v1/completions`

Plain text completion (`prompt` instead of `messages`), forwarded to GenieX.

## `POST /v1/audio/transcriptions`

Speech to text, like OpenAI's, with a model that understands speech (tested:
`ggml-org/gemma-4-E4B-it-GGUF`). Multipart form:

| Field | Notes |
|---|---|
| `file` | Required. WAV (16-bit PCM or float, any rate) |
| `model` | Required |
| `language` | e.g. `fr`, `en`: helps with short recordings |
| `prompt` | Words to expect |
| `compute` | `gpu` (default), `cpu`, or `npu` (the model on the NPU, the speech encoder on the CPU) |
| `response_format` | `json` (default, `{"text": ...}`) or `text` |

```bash
curl http://127.0.0.1:18181/v1/audio/transcriptions \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -F file=@note.wav -F model=ggml-org/gemma-4-E4B-it-GGUF -F language=fr
```

Silence is skipped (models invent words on it) and long recordings are cut in
their pauses. The audio is never stored.

## `POST /v1/logits`, `POST /v1/systemone`

GenieX's own endpoints, forwarded as they are.
