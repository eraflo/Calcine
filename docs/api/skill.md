---
name: using-calcine
description: Runs language models on the local machine through Calcine, an OpenAI-compatible server for PCs with a Qualcomm NPU (http://127.0.0.1:18181/v1). Use when asked to use Calcine, a local or on-device model, the NPU or GenieX, or when a task needs an LLM, JSON extraction, image understanding or speech to text without sending data off the machine.
---

# Using Calcine

Calcine serves the models installed on this machine through an
OpenAI-compatible API at `http://127.0.0.1:18181/v1`. It runs **one
generation at a time**: requests wait in line.

Follow the steps in order, and only go on when the check passes:

1. Calcine answers
2. The key works, and a model is chosen
3. The request succeeds

## 1. Calcine answers

```bash
curl -s -m 10 http://127.0.0.1:18181/v1; echo
```

Check: the output is exactly `Calcine is running`.

If the connection is refused:

1. Run `calcine-cli --version`. If it prints a version, start the API in the
   background with `calcine-cli serve`, then repeat the check every 2 seconds,
   for 30 seconds at most.
2. If `calcine-cli` isn't found, or the check still fails: stop and tell the
   user to open the Calcine app. Don't look for other ports or servers.

## 2. The key works, and a model is chosen

The key goes in `CALCINE_API_KEY`: the one already set, or the one the user
gave you. Set it in every shell call (`export CALCINE_API_KEY=calcine_…`):
agent shells often forget variables between calls. With no key at all, send
the requests with it empty: on machines where Calcine doesn't require keys,
that works.

```bash
curl -s -m 10 -w "\nHTTP %{http_code}\n" http://127.0.0.1:18181/v1/models \
  -H "Authorization: Bearer $CALCINE_API_KEY"
```

Check: `HTTP 200` and a list of models:

```json
{ "object": "list", "data": [
  { "id": "ggml-org/gemma-4-E4B-it-GGUF:Q4_0", "owned_by": "ggml-org" },
  { "id": "qualcomm/Qwen3-0.6B:W4A16", "owned_by": "qualcomm" },
  { "id": "qualcomm/Qwen3-4B:W4A16", "owned_by": "qualcomm" }
] }
```

- `401`: the key is missing or wrong. Ask the user for one (created in
  Calcine: **Server › API keys**, or with `calcine-cli keys create "<name>"`).
  Create one yourself only if the user says so.
- `403`: the key can't run models. Ask for a key with the "Run models" right.
- An empty list: no model is installed; see
  [Download a model](#download-a-model).

Choose the model by task, and use its `id` exactly as listed:

- **The user named a model**: that one, if it's in the list.
- **Text** (summaries, extraction, writing, code): among the ids starting with
  `qualcomm/`, the one with the most parameters, the number before `B` in its
  name (`Qwen3-4B` over `Qwen3-0.6B`). They run on the NPU, the fastest and
  most efficient unit, with a 4096-token window. No `qualcomm/` model: the
  largest other one.
- **Images or audio**: an id containing `gemma-4`; otherwise another vision
  model (`SmolVLM`, smaller and less accurate). `qualcomm/` models take text
  only.

## 3. The request succeeds

Write the request to a temporary file, so long prompts need no shell
quoting:

```bash
REQUEST=$(mktemp)
cat > "$REQUEST" <<'EOF'
{
  "model": "qualcomm/Qwen3-4B:W4A16",
  "messages": [{"role": "user", "content": "Summarize in one sentence: ..."}],
  "enable_think": false,
  "max_tokens": 512,
  "truncation": "auto"
}
EOF
curl -s -m 300 -w "\nHTTP %{http_code} in %{time_total} s\n" \
  http://127.0.0.1:18181/v1/chat/completions \
  -H "Authorization: Bearer $CALCINE_API_KEY" -H "Content-Type: application/json" \
  -d @"$REQUEST"
```

The reply (OpenAI's format; its other fields are empty):

```json
{ "choices": [{ "message": { "role": "assistant", "content": "..." }, "finish_reason": "stop" }],
  "usage": { "prompt_tokens": 42, "completion_tokens": 31 },
  "timings": { "prompt_ms": 95.2, "predicted_per_second": 21.6 } }
```

Check: `choices[0].message.content` isn't empty and `finish_reason` is `stop`.
`length` means the reply was cut: raise `max_tokens` and send again.
`timings` covers the generation only, not loading the model: the request's
own time (`time_total`) can be much longer the first time.

Keep these three fields in every request:

- `"enable_think": false`: reasoning models otherwise think for hundreds of
  tokens first. Set it to `true` only for problems that need reasoning, with
  `"reasoning_format": "deepseek"` to get the reasoning apart.
- `"max_tokens"`: what the answer needs. Shorter replies come faster: ask for
  the length you want in the prompt too ("in two sentences").
- `"truncation": "auto"`: the oldest messages are dropped if the conversation
  is longer than the model's window, instead of an error.

From code, use any OpenAI SDK; extra fields go in `extra_body`:

```python
import os

from openai import OpenAI

client = OpenAI(base_url="http://127.0.0.1:18181/v1",
                api_key=os.environ.get("CALCINE_API_KEY") or "none", timeout=300)
reply = client.chat.completions.create(
    model="qualcomm/Qwen3-4B:W4A16",
    messages=[{"role": "user", "content": "..."}],
    max_tokens=512,
    extra_body={"enable_think": False, "truncation": "auto"},
)
print(reply.choices[0].message.content)
```

## How long to wait

| Request | Usual time |
|---|---|
| A short text reply on the NPU (`qualcomm/…`) | 2 to 15 seconds: about 20 tokens a second |
| The first request for a model (it loads) | 10 to 30 seconds more |
| An image, or a GGUF model (GPU or CPU) | 20 seconds to 2 minutes |

Set the client timeout to 300 seconds (`curl -m 300`, `timeout=300`). If your
shell stops commands sooner, raise its time limit for this command, or run it
in the background and read its output when it ends. Requests from other
programs wait in line too.

## If nothing comes back

Past 300 seconds with no answer (`curl` exits with code 28, no HTTP status),
the request won't answer: the engine is stuck (a sleeping or locked PC can
cause it), and the requests after it wait behind it.

1. Send one tiny request: `"messages": [{"role": "user", "content": "OK"}]`,
   `"max_tokens": 1`, with `curl -m 60`.
2. If it answers, the first request was just too long: shorten it and send it
   again, once.
3. If it doesn't, stop. Tell the user that Calcine's engine is stuck and that
   restarting it fixes it (in Calcine: **Server**, stop then start GenieX; or
   quit and reopen Calcine). Don't send more requests: they would only wait
   behind the stuck one.

## When a request fails

The body says why: `{"error": {"message": "...", "type": "..."}}`. Read it
before deciding.

| Response | Do this |
|---|---|
| Connection refused | Go back to step 1 |
| No answer, `curl` exit code 28 | See [If nothing comes back](#if-nothing-comes-back) |
| `401` | Go back to step 2 |
| `403` `permission_error` | The key lacks a right (management, local files). Ask the user; don't turn off Calcine's key requirement |
| `404`, or an error saying the model isn't found | List the models again (step 2) and use an `id` exactly |
| `400` `context_length_exceeded` | Add `"truncation": "auto"`. If one message alone is too long, shorten it or split the work; or use a GGUF model (larger window) |
| `422` | The model couldn't produce the JSON or tool call asked for. Simplify the schema, or ask for plain text and parse it yourself |
| `502` / `503` | GenieX, the engine, isn't running. Wait 10 seconds and retry once; if it still fails, tell the user (GenieX may need installing: `calcine-cli geniex install`) |

## Recipes

### JSON output

Add a JSON Schema in `response_format`; Calcine makes the model follow it, on
every model, so the prompt needs no format instructions. Wrap lists in an
object: small models follow an object more reliably. A complete request:

```json
{
  "model": "qualcomm/Qwen3-4B:W4A16",
  "messages": [{"role": "user", "content": "List the people and their birth years: ..."}],
  "enable_think": false,
  "max_tokens": 512,
  "truncation": "auto",
  "response_format": { "type": "json_schema", "json_schema": { "name": "people", "schema": {
    "type": "object",
    "properties": { "people": { "type": "array", "items": {
      "type": "object",
      "properties": { "name": { "type": "string" }, "born": { "type": "integer" } },
      "required": ["name", "born"] } } },
    "required": ["people"] } } }
}
```

Check: `choices[0].message.content` parses as JSON and matches the schema.
Give the user what they asked for: here the `people` list. Keys may come in
any order.

### Images

Send the image as a base64 `data:` URL whose type matches the file
(`image/png`, `image/jpeg`); Calcine runs the image encoder where it works.
File paths and `http(s)` URLs are refused. Images over about 1,000 pixels on
their longer side are slower: shrink them first if Pillow is installed,
otherwise send them as they are.

```python
import base64, io, json, os, urllib.error, urllib.request

data = open("picture.png", "rb").read()
try:
    from PIL import Image  # optional: smaller images are faster
    image = Image.open(io.BytesIO(data))
    image.thumbnail((1000, 1000))
    buffer = io.BytesIO()
    image.save(buffer, format="PNG")
    data = buffer.getvalue()
except ImportError:
    pass

body = {
    "model": "ggml-org/gemma-4-E4B-it-GGUF:Q4_0",
    "messages": [{"role": "user", "content": [
        {"type": "image_url",
         "image_url": {"url": "data:image/png;base64," + base64.b64encode(data).decode()}},
        {"type": "text", "text": "What is in this picture? Answer in two sentences."},
    ]}],
    "enable_think": False, "max_tokens": 300, "truncation": "auto",
}
request = urllib.request.Request(
    "http://127.0.0.1:18181/v1/chat/completions", data=json.dumps(body).encode(),
    headers={"Content-Type": "application/json",
             "Authorization": "Bearer " + os.environ.get("CALCINE_API_KEY", "")})
try:
    reply = json.load(urllib.request.urlopen(request, timeout=300))
except urllib.error.HTTPError as error:
    raise SystemExit(f"HTTP {error.code}: {error.read().decode()}")
choice = reply["choices"][0]
print(choice["message"]["content"], f"({choice['finish_reason']})")
```

### Speech to text

A WAV file, to a model that listens (`gemma-4`); Calcine picks the right unit
itself:

```bash
curl -s -m 300 http://127.0.0.1:18181/v1/audio/transcriptions \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -F file=@recording.wav -F model=ggml-org/gemma-4-E4B-it-GGUF:Q4_0 -F language=en
```

Answers `{"text": "..."}`.

### Download a model

Only with the user's agreement: models weigh hundreds of megabytes to several
gigabytes. It needs a key with the "Manage models" right.

1. Find one: `GET /calcine/v1/search?q=qwen3 4b` lists those that can be
   downloaded, on Qualcomm AI Hub for this chipset (`aiHub`: NPU, prefer
   these) and on Hugging Face (`huggingFace`: GGUF).
2. Check it: `GET /calcine/v1/lookup?model=<name>`. Only go on when
   `downloadable` is `true`; otherwise `note` says why. Hugging Face models
   list their `precisions` with their size: the recommended one comes first.
3. `POST /calcine/v1/models/pull` with `{"model": "<name>"}`: answers
   `202 {"jobId": 7}`.
4. Every 10 seconds, `GET /calcine/v1/jobs` and find that `id`.
5. Check: `state.state` is `succeeded`, then the model is in `/v1/models`:
   go back to [step 2](#2-the-key-works-and-a-model-is-chosen). `failed` comes
   with a `message`: report it.

With a shell, `calcine-cli models search <words>`, `calcine-cli models info
<name>` and `calcine-cli models pull <name>` do the same (`--json` for the
API's JSON), without a key.

## Don't

- Don't send requests in parallel: they wait in line anyway, and time out.
- Don't resend a request that timed out: see
  [If nothing comes back](#if-nothing-comes-back).
- Don't call GenieX's own port or start `geniex serve`: always go through
  Calcine.
- Don't use OpenAI model names (`gpt-4o-mini`) unless `/v1/models` lists them.
- Don't create API keys, download models or change Calcine's settings without
  the user's agreement.

## Reference

Read only what the task needs:

- [index.md](index.md): addresses, keys and rights, every error status
- [openai.md](openai.md): every chat parameter (sampling, tools, GenieX's own)
- [ollama.md](ollama.md): the Ollama-compatible endpoints
- [management.md](management.md): models, downloads and metrics
- [cli.md](cli.md): `calcine-cli` commands
