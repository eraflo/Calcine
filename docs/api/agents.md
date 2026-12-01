# For AI agents

How an agent that can run commands or send HTTP requests uses Calcine.
Calcine serves the models installed on the machine through an
OpenAI-compatible API on `http://127.0.0.1:18181/v1`.

## 1. Check that Calcine runs

```bash
curl -s http://127.0.0.1:18181/v1
```

`Calcine is running` means it's up. Otherwise:

- if `calcine-cli` is installed, `calcine-cli serve` starts the API (it keeps
  running: start it in the background);
- the port may differ: it can be changed in Settings › Local API;
- otherwise, the Calcine app needs to be opened.

## 2. Get an API key

Every other request needs `Authorization: Bearer calcine_…`.

- Use the key you were given (commonly in `CALCINE_API_KEY`).
- `calcine-cli keys create "<agent name>"` creates one and prints it once;
  `--manage` also lets it download and remove models. Creating keys changes
  the machine's settings: only do it when you're allowed to.

A 401 means a missing or wrong key; a 403 means the key lacks the right.

## 3. Pick a model

```bash
curl -s http://127.0.0.1:18181/v1/models -H "Authorization: Bearer $CALCINE_API_KEY"
```

Use an `id` from the list as it is. `qualcomm/…` models run on the NPU and
have a 4096-token window; GGUF models (`…-GGUF`) run on the NPU, GPU or CPU,
with a larger window. Vision models (images, and speech for Gemma 4) are
listed the same way.

No model installed? Download one with a `manage` key:
`POST /calcine/v1/models/pull` (see [Management API](management.md)), then
poll `GET /calcine/v1/jobs` until it's `succeeded`. Downloads take minutes
and gigabytes.

## 4. Ask

```bash
curl -s http://127.0.0.1:18181/v1/chat/completions \
  -H "Authorization: Bearer $CALCINE_API_KEY" -H "Content-Type: application/json" \
  -d '{"model": "qualcomm/Qwen3-4B", "messages": [{"role": "user", "content": "…"}],
       "enable_think": false, "max_tokens": 512, "truncation": "auto"}'
```

The answer is in `choices[0].message.content`.

## Good to know

- **One generation at a time.** Requests queue; don't send many in parallel.
  The first request for a model loads it (several seconds).
- **Keep prompts short on the NPU.** Prompt and reply must fit in 4096 tokens
  for `qualcomm/…` models; `"truncation": "auto"` drops the oldest messages
  instead of failing with `context_length_exceeded`.
- **Reasoning models think first** (Qwen3): `"enable_think": false` gives a
  faster, shorter reply; with thinking on, add `"reasoning_format": "deepseek"`
  to get the reasoning apart, in `reasoning_content`.
- **JSON out**: `"response_format": {"type": "json_schema", "json_schema": {...}}`
  is enforced by Calcine on every model, NPU included (422 if the model can't
  manage it).
- **Tools** work natively; `tool_choice` is enforced by Calcine.
- **Speech to text**: `POST /v1/audio/transcriptions` with a WAV file and a
  model that listens (`ggml-org/gemma-4-E4B-it-GGUF`).
- Calcine never logs prompts or replies, and nothing leaves the machine.

The full reference: [index](index.md), [OpenAI-compatible API](openai.md),
[Ollama-compatible API](ollama.md), [Management API](management.md),
[Command line](cli.md). In one file: `http://127.0.0.1:18181/llms-full.txt`,
or `calcine-cli docs`.
