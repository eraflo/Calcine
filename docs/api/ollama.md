# Ollama-compatible API

For apps made for Ollama. On the main port, `http://127.0.0.1:18181/api`, with
a key like the rest of the API. Settings › Local API › **Ollama apps** also
answers on Ollama's own port, `http://127.0.0.1:11434`, without a key
(callers there can only run models). If Ollama itself runs, that port is
taken.

| Endpoint | Notes |
|---|---|
| `GET /api/version` | Without a key |
| `GET /api/tags` | Installed models (one per precision) and aliases |
| `GET /api/ps` | Always empty: GenieX doesn't say which model is loaded |
| `POST /api/show` | A model's details and capabilities (`completion`, `vision`) |
| `POST /api/chat` | Chat. Streamed as JSON lines by default (`"stream": false` for one object) |
| `POST /api/generate` | Completion. Without a prompt, loads the model (`keep_alive: 0` asks to unload it) |

Supported in requests: `messages` with `images` (base64), `options`
(`temperature`, `top_p`, `top_k`, `min_p`, `num_predict`, `stop`, `seed`,
`repeat_penalty`, ...), `think`, `format` (`"json"` or a JSON Schema, enforced
by Calcine), `tools`. Model names may end in `:latest`. As with Ollama, the
oldest messages that don't fit the model's window are forgotten.

Model management (`pull`, `push`, `delete`, `create`, `copy`) answers 501: use
the app or the [management API](management.md).

```bash
curl http://127.0.0.1:18181/api/chat \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -d '{"model": "qualcomm/Qwen3-4B", "messages": [{"role": "user", "content": "Hi"}], "stream": false}'
```
