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
