# Management API and metrics

## Management: `/calcine/v1`

Needs a key with the `manage` scope (`calcine-cli keys create <name> --manage`,
or **Manage models** when creating it in the app).

### `GET /calcine/v1/status`

```json
{ "version": "1.2.0", "backend": "geniex",
  "server": { "state": "ready", "url": "http://127.0.0.1:52011", "startedAtMs": 1795770000000 } }
```

`server.state` is GenieX's: `stopped`, `starting`, `ready` or `failed` (with
`message`). GenieX starts by itself with the first inference request. Its own
`url` is internal: always go through Calcine's.

### `GET /calcine/v1/models`

The installed models, with more than `/v1/models`:

```json
[ { "name": "qualcomm/Qwen3-4B", "sizeBytes": 3006477107, "runtime": "qairt",
    "modelType": "llm", "precisions": ["W4A16"] } ]
```

`runtime` is `qairt` (Qualcomm AI Hub, NPU) or `llama_cpp` (GGUF: NPU, GPU or
CPU); `modelType` is `llm` or `vlm` (vision).

### `GET /calcine/v1/catalog`

Qualcomm AI Hub models built for this chipset: they run on the NPU.
`?all=true` lists every chipset's, with the chipsets each is built for.

```json
{ "chipset": "Snapdragon X Elite", "models": [
  { "name": "qualcomm/Qwen3-4B", "modelType": "llm", "chipsets": [] } ] }
```

### `GET /calcine/v1/search?q=<words>`

Models that can be downloaded: AI Hub models for this chipset whose name has
every word, and Hugging Face GGUF models (NPU, GPU or CPU), most downloaded
first (`&limit=`, 20 by default). An empty `q` lists AI Hub's.

```json
{ "chipset": "Snapdragon X Elite",
  "aiHub": [ { "name": "qualcomm/Qwen3-4B", "modelType": "llm", "chipsets": [] } ],
  "huggingFace": [ { "name": "unsloth/Qwen3-4B-GGUF", "hub": "hugging_face", "modelType": "llm",
                     "downloads": 602557, "likes": 120, "updatedAt": "2026-05-02T10:00:00Z",
                     "gated": false } ] }
```

### `GET /calcine/v1/lookup?model=<name or link>`

Whether a model can be downloaded here, before downloading it:

```json
{ "name": "unsloth/Qwen3-4B-GGUF", "hub": "hugging_face", "downloadable": true,
  "installed": false, "note": null, "modelType": "llm",
  "precisions": [ { "name": "Q4_0", "sizeBytes": 2400000000, "recommended": true } ],
  "chipsets": [], "gated": false }
```

`downloadable` is `false` with a `note` saying why: an AI Hub model built for
other chipsets only (listed in `chipsets`), a Hugging Face repository that
doesn't exist or has no GGUF file, a precision it doesn't have. `gated` models
need their license accepted on Hugging Face first. ModelScope and Docker Hub
models can't be checked: `downloadable` is `true`, with a note.

### `POST /calcine/v1/models/pull`

Download a model, as Calcine's Discover page does. `model` takes a name
(`qualcomm/Qwen3-4B`, `owner/repo:Q4_0` for a GGUF precision) or a Hugging
Face, ModelScope or Docker Hub link.

```bash
curl -X POST http://127.0.0.1:18181/calcine/v1/models/pull \
  -H "Authorization: Bearer $CALCINE_MANAGE_KEY" -H "Content-Type: application/json" \
  -d '{"model": "qualcomm/Qwen3-0.6B"}'
```

Answers `202 {"jobId": 7}` right away; follow the download with
`GET /calcine/v1/jobs`.

### `GET /calcine/v1/jobs`

Downloads and other long tasks, newest first:

```json
[ { "id": 7, "kind": { "type": "pull", "model": "qualcomm/Qwen3-0.6B" },
    "state": { "state": "running" },
    "progress": { "doneBytes": 104857600, "totalBytes": 760217600, "bytesPerSecond": 20971520 },
    "startedAtMs": 1795770000000, "finishedAtMs": null } ]
```

`state.state` is `running`, `succeeded`, `cancelled` or `failed` (with
`message`).

### `DELETE /calcine/v1/models/{name}`

Remove a model, or one precision (`qualcomm/Qwen3-4B:W4A16`). Answers 204.
GenieX is stopped first (Windows can't delete a loaded model); the next
inference request starts it again.

## Metrics: `GET /metrics`

Usage counters in Prometheus' text format, for Grafana and the like, per app
(`client`) and model, over the last 90 days. Any valid key.
Counts only: never prompts or replies.

```text
calcine_requests_total{client="My script",model="qualcomm/Qwen3-4B"} 42
```

| Metric | Meaning |
|---|---|
| `calcine_requests_total` | Inference requests answered |
| `calcine_request_errors_total` | Requests that failed |
| `calcine_prompt_tokens_total` | Tokens read from prompts |
| `calcine_completion_tokens_total` | Tokens generated |
| `calcine_request_duration_seconds_total` | Time spent answering |
| `calcine_energy_joules_total` | System energy while requests ran (Snapdragon X on Windows) |
