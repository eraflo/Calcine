<div align="center">

<img src="site/calcine.svg" alt="Calcine logo" width="96" height="96" />

# Calcine

**Your Snapdragon NPU, as a local AI server.**

A desktop app for [Qualcomm GenieX](https://github.com/qualcomm/GenieX): download language models,
chat with them on the Hexagon NPU, and give every app on your PC a secure, OpenAI-compatible API.

[![Release](https://img.shields.io/github/v/release/eraflo/Calcine?include_prereleases&sort=semver&label=release&color=ff6b3d)](https://github.com/eraflo/Calcine/releases)
[![CI](https://github.com/eraflo/Calcine/actions/workflows/ci.yml/badge.svg)](https://github.com/eraflo/Calcine/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2dd4bf)](LICENSE)
![Windows 11 ARM64](https://img.shields.io/badge/Windows%2011-ARM64-a78bfa)
![Linux ARM64 preview](https://img.shields.io/badge/Linux-ARM64%20preview-a78bfa)

[**Website**](https://eraflo.github.io/Calcine/) ·
[**Download**](https://github.com/eraflo/Calcine/releases) ·
[Security model](docs/security-model.md) ·
[Architecture](docs/architecture.md)

<br />

<picture>
  <source media="(prefers-color-scheme: light)" srcset="site/screenshots/chat-light.png" />
  <img src="site/screenshots/chat-dark.png" alt="Calcine's chat page: a conversation with Qwen3-4B on the NPU, with the inference settings open" width="900" />
</picture>

</div>

## Why Calcine

GenieX runs language models on the Snapdragon NPU, GPU and CPU from the command line,
and `geniex serve` exposes them over HTTP with no authentication and any web origin
allowed. Calcine puts every GenieX command in a friendly window and puts a gateway in
front of the server, so you can hand your models to other apps without handing them to
every web page you visit.

- **Chat with every option.** Thinking, temperature, max tokens, compute unit and power
  mode, adapted to each model's runtime, with tokens per second. Images and voice for
  vision models. Regenerate a reply and go back to earlier versions, or edit a message.
  Formulas and Mermaid diagrams are drawn in replies.
- **Ask from anywhere.** <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Space</kbd> opens a small window over any
  app, even with Calcine in the tray: ask a question, or summarize, translate, fix or explain
  what you copied, then continue in the chat if you like.
- **Chat with your documents.** Attach or drop PDF, Word, PowerPoint, text, code and data
  files. Short ones are read whole; for long ones, Calcine picks the passages that match each
  message, so they fit even the NPU's 4096-token window, and shows the pages it used under
  the reply. Everything is read on this PC.
- **Dictate.** The microphone button writes down what you say, in French, English and more,
  with a model that understands speech (Gemma 4 E4B), on this PC. Silence is skipped, so
  nothing is made up. The same transcription answers `/v1/audio/transcriptions`.
- **Find models that fit.** Qualcomm AI Hub models compiled for your chipset, and GGUF
  models from Hugging Face, with precisions, sizes, memory and disk checks. Paste any
  Hugging Face, ModelScope or Docker Hub link, or import a folder.
- **See the NPU work.** Live NPU, GPU, CPU and memory load, drivers, and a self-test that
  compares speed on each compute unit.
- **Benchmark properly.** Qualcomm's `geniex-bench`, downloaded and verified for you:
  time to first token, prompt and generation speed per unit, with warmup, repetitions,
  history and CSV export.
- **See your activity.** Requests, tokens, speed and energy over 24 hours, 7 or 30 days,
  per app and per model, with the same counters at `/metrics` for Prometheus and Grafana.
  Only counts are kept, never what's asked or answered.
- **Measure energy.** On Snapdragon X, the chip's own energy metering shows live power, and
  energy per token on each compute unit and power mode, so you can pick the most efficient.
- **Last longer on battery.** Unplugged, models write less, for the chat and for apps:
  thinking off and replies up to 512 tokens by default. Each token costs about the same
  energy, so fewer tokens use less battery. Back to normal once plugged in.
- **Structured output and tools on the NPU.** `response_format` (JSON or a JSON Schema) and
  `tool_choice` work on every model: Calcine asks for JSON or for the call, checks the reply
  against the schema and has the model fix it if needed. Agents can rely on them.
- **Long conversations on the NPU.** AI Hub models have a fixed context window (4096 tokens
  for most). Calcine counts it with the model's own tokenizer, shows how full it is, and lets
  the model forget the oldest messages instead of failing, keeping a summary it writes itself.
  It cuts in steps that keep GenieX's cache useful: the next reply starts in under 0.1 s
  instead of re-reading the whole conversation.
- **Works with Ollama apps.** Ollama's API is translated too, and can answer on Ollama's
  port, 11434, for apps that only speak Ollama.
- **OpenAI-compatible API.** On `127.0.0.1:18181`, GenieX's default port, with per-app keys,
  a request queue and a request log that never records prompts. Aliases let apps that only
  know `gpt-4o-mini` or `llama3.2` reach your local models.
- **Share with your other devices.** Optional, over HTTPS with a certificate made on this PC,
  for keys you allow on the network and private networks only.
- **Without the window.** `calcine-cli` serves the same API from a terminal or a server,
  with the app's keys, settings and models, on Windows and on Linux.
- **Always up to date.** Calcine installs GenieX on first launch, and can update or roll it
  back. Calcine updates itself with signed packages.
- **English and French**, light and dark themes, a command palette (<kbd>Ctrl</kbd> <kbd>K</kbd>)
  and a tray icon to keep the API running in the background.

<table>
  <tr>
    <td width="50%"><img src="site/screenshots/discover.png" alt="Choosing a precision for a Hugging Face model, with sizes and memory checks" /></td>
    <td width="50%"><img src="site/screenshots/hardware.png" alt="Live NPU, GPU and CPU load on the Hardware page" /></td>
  </tr>
  <tr>
    <td align="center"><b>Discover</b>: the right precision for your memory</td>
    <td align="center"><b>Hardware</b>: live load on every compute unit</td>
  </tr>
  <tr>
    <td width="50%"><img src="site/screenshots/library.png" alt="Installed models with their runtime, precisions and size" /></td>
    <td width="50%"><img src="site/screenshots/server.png" alt="The Server page with the API address, client code and API keys" /></td>
  </tr>
  <tr>
    <td align="center"><b>Library</b>: your models, ready to run</td>
    <td align="center"><b>Server</b>: the API, keys and request log</td>
  </tr>
</table>

## Get started

1. Download the installer from [Releases](https://github.com/eraflo/Calcine/releases):
   the `-setup.exe` for Windows 11 on Snapdragon, or the `.deb` for Linux on ARM64
   (`sudo apt install ./Calcine_<version>_arm64.deb`).
2. Open Calcine: on first launch it downloads GenieX, Qualcomm's runtime, from Qualcomm
   and checks it before installing.
3. Download a model: the welcome screen suggests a few that fit your PC.
4. Chat with it, or create an API key in **Server › API keys** and connect an app.

> [!NOTE]
> Calcine's installers aren't code-signed yet, so Windows SmartScreen asks for
> confirmation before installing (**More info › Run anyway**). Releases list SHA-256
> checksums, and stable releases also carry an SBOM and a build provenance attestation
> (`gh attestation verify <file> -R eraflo/Calcine`).

## Use the API

The full reference, for people and AI agents, is in the app (**Documentation**), on the
[website](https://eraflo.github.io/Calcine/docs/), in [docs/api](docs/api/index.md), and
served by Calcine itself without a key: point an agent at `http://127.0.0.1:18181/llms.txt`,
or run `calcine-cli docs`.

Any OpenAI client works. Point it at Calcine and pass a key created in the app:

```python
from openai import OpenAI

client = OpenAI(base_url="http://127.0.0.1:18181/v1", api_key="calcine_…")
stream = client.chat.completions.create(
    model="qualcomm/Qwen3-4B",
    messages=[{"role": "user", "content": "Hello from my NPU!"}],
    stream=True,
)
for chunk in stream:
    print(chunk.choices[0].delta.content or "", end="")
```

```bash
curl http://127.0.0.1:18181/v1/chat/completions \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"model": "qualcomm/Qwen3-4B", "messages": [{"role": "user", "content": "Hello!"}]}'
```

Speech to text works like OpenAI's, with a model that understands speech:

```bash
curl http://127.0.0.1:18181/v1/audio/transcriptions \
  -H "Authorization: Bearer $CALCINE_API_KEY" \
  -F file=@note.wav -F model=ggml-org/gemma-4-E4B-it-GGUF -F language=fr
```

Clients already written for `geniex serve` keep working on the same port. For those that
can't send a key, **Require an API key** can be turned off: keyless callers can then only
run models.

### Without the window

`calcine-cli` serves the same API from a terminal, with the app's settings, keys and
models. The installer puts it on your `PATH` (`calcine-cli path remove` takes it off;
the Linux package installs it in `/usr/bin`). Quit Calcine first (also from the tray),
since only one of them can answer on a port, or give `calcine-cli` another one with
`--port`. On a machine without a screen, `calcine-cli geniex install` installs GenieX
the way the welcome screen does.

```powershell
calcine-cli keys create "My script"      # prints the key, once
calcine-cli serve                        # until Ctrl+C
calcine-cli serve --network              # also other devices, over HTTPS
calcine-cli geniex install               # GenieX, checked like on first launch
calcine-cli geniex chipset               # which chipset models are downloaded for
calcine-cli models search qwen3          # what can be downloaded, and from where
calcine-cli models pull qualcomm/Qwen3-4B
```

## How it works

```mermaid
flowchart LR
    apps["Your apps<br/>OpenAI SDKs, curl, local web UIs"] -->|"HTTP + API key"| gateway
    ui["Calcine window<br/>chat, library, hardware"] --> gateway
    subgraph calcine ["Calcine"]
        gateway["Gateway · 127.0.0.1:18181<br/>Host, Origin, key and body checks"]
    end
    gateway -->|"loopback, random port"| serve["geniex serve"]
    serve --> npu["Hexagon NPU<br/>QAIRT"]
    serve --> gpu["Adreno GPU · Oryon CPU<br/>llama.cpp"]
```

The gateway listens on loopback only, rejects DNS rebinding and browser origins you
haven't allowed, checks per-app keys (stored as SHA-256 fingerprints, scoped to inference
or management), and refuses local file paths and internal URLs in request bodies. GenieX
itself is never exposed, and it stops with Calcine, even after a crash (a Job Object on
Windows, a parent-death signal on Linux). Details in [docs/security-model.md](docs/security-model.md).

## Requirements

- A Snapdragon PC running Windows 11 on Arm, or Linux on ARM64 (Ubuntu 24.04 or later)
- Free memory and disk space for the models you use: Calcine shows what fits before you download

Calcine installs GenieX on first launch; nothing else is needed.

On Linux, GenieX runs llama.cpp (GGUF) models on the CPU, and on the Hexagon NPU when the
kernel exposes the compute DSP (FastRPC). Qualcomm AI Hub builds its Linux NPU models for
Dragonwing boards (IQ-9075, QCS6490): pick your chipset in **Hardware › Chipset** if
GenieX can't detect it. The live NPU load and power readings are Windows-only for now.

## Development

Tauri v2 · Rust · React + TypeScript + Vite · Tailwind CSS · bun.

```bash
bun install
bun run app:mock   # runs anywhere, with sample data and no GenieX
bun run app        # on a Snapdragon device with GenieX installed
```

See [CONTRIBUTING.md](CONTRIBUTING.md), [docs/architecture.md](docs/architecture.md) and
[docs/RELEASING.md](docs/RELEASING.md). The website lives in [`site/`](site) and is
published to GitHub Pages from `main`.

## Privacy

No account, no telemetry: prompts and conversations stay on your PC. Calcine connects to
the internet to check for updates (which you can turn off), and to download GenieX, models
and tools when you ask. Every connection is listed in [PRIVACY.md](PRIVACY.md).

## License

[MIT](LICENSE). Calcine doesn't redistribute GenieX: it downloads Qualcomm's official
installer (an archive on Linux) on your PC. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Calcine is an
independent project, not affiliated with Qualcomm.

<sub>Screenshots show Calcine's demo mode (`bun run app:mock`), with sample data shaped like a
Snapdragon X Elite laptop.</sub>
