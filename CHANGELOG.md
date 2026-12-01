# Changelog

## 1.3.1 (2026-12-01)

### Models

- **Find out which models can be downloaded.** `calcine-cli models search <words>` lists the
  models that can be downloaded: Qualcomm AI Hub models built for this chipset (NPU) and
  Hugging Face GGUF models. `calcine-cli models info <model>` says whether a name or a link
  can be downloaded here, and why not: built for other chipsets only, no GGUF file, a missing
  precision, a license to accept. `models list`, `models available` and `models pull` (with
  its progress) complete the group, with `--json` for scripts and agents. The local API has
  the same: `GET /calcine/v1/search`, `/calcine/v1/lookup` and `/calcine/v1/catalog`, and the
  agent skill checks a model before downloading it. (3647b03)

## 1.3.0 (2026-12-01)

### New

- **The app in four spaces with tabs.** The sidebar goes from nine entries to four: Chat,
  Models (Installed, Discover), API (Connect, Activity, Configuration, Documentation) and
  Performance (Hardware, Benchmark, Energy), with Settings in sections (General, Assistant,
  Storage, About). Everything is still there, grouped by what you're doing: the API's settings
  moved from Settings to API › Configuration, the request log is with the activity, and energy
  profiles have their own tab. Each tab has its own address, listed in Ctrl+K; old links still
  open the right page. (9164968)
- **The using-calcine skill for AI agents.** AI agents that use skills (Claude, Codex...) can
  install Calcine's with `calcine-cli skill <skills folder>`, or read it at /skill/SKILL.md:
  the steps to follow with a check for each, which model to choose for each task, how long to
  wait, and what to do on each error, including a request that never comes back. Calcine's
  llms.txt now points agents to it first. (c5f08f8)
- **Documentation for the API and calcine-cli, for people and AI agents.** A reference of
  Calcine's HTTP API (OpenAI, Ollama, management, metrics) and of calcine-cli, in a new
  Documentation page in the app, on the website (eraflo.github.io/Calcine/docs) and served by
  Calcine itself without a key: an AI agent can read http://127.0.0.1:18181/llms.txt (or
  llms-full.txt for everything at once), or run calcine-cli docs. (701d062)

### Chat

- **The settings that matter first, the rest under Advanced.** The chat's settings panel shows
  the system prompt, thinking and the style; temperature, reply length, context, output
  format, compute unit, sampling, model loading, speculative decoding and the request preview
  are all under Advanced, which stays open or closed as you leave it. A dot says when
  something there differs from the defaults. (6ba9354)
- **Search every conversation from Ctrl+K.** Type a few words in the command palette (Ctrl+K)
  to find the conversations that contain them, in a title or a message, without minding case
  or accents. The result opens the conversation at that message. (73b415a)

### Fixes

- **Images and audio no longer bring GenieX down, and the next request recovers.** A chat
  request with an image or audio for a GGUF model (Gemma 4) made `geniex serve` exit on
  Windows, its encoder running on the NPU: such requests now run on the GPU on Windows and the
  CPU on Linux unless they say where, as dictation already did. And when GenieX had just gone
  down, the request waiting behind failed too ("couldn't reach GenieX"): Calcine now starts
  GenieX again and sends it once more. (c6b9c4b)
- **Say which device the power mode measurement comes from.** The battery saver and the chat's
  power mode no longer present one measurement as a general fact: "measured with GenieX 0.12
  on a Snapdragon X Elite, every mode ran at the same speed and draw". (aeb18cf)
- **Say in French when the quick question shortcut is taken.** The shell's English message
  ("Ctrl+Shift+Space is already used by another app") showed as is in the French interface.
  (9c0465d)
- **The battery saver now saves energy.** On battery, models now write less: thinking is
  turned off and replies stop at 512 tokens by default (both can be changed in Settings ›
  Assistant › Battery saver). The power mode it set in 1.2.0 changes nothing with GenieX 0.12:
  measured on battery on a Snapdragon X Elite, every mode ran at the same speed and draw. Your
  1.2.0 setting is kept. (f7dd282)

## 1.2.0 (2026-11-27)

### Chat with your documents

- Attach or drop PDF, Word, PowerPoint, OpenDocument, HTML, text, code and data files in the
  chat. Short documents are read whole; for long ones, Calcine picks the passages that match
  each message, so they fit even the NPU's 4096-token window, and shows the pages it used
  under the reply. Only their text is kept, on this PC, and it's deleted with the
  conversation (61de9fb)

### Quick questions

- **Ctrl+Shift+Space** opens a small window over any app, even with Calcine in the tray (or
  Quick question in the tray menu): ask a model, or summarize, translate, fix or explain the
  text you copied, then continue in the chat if you like. The shortcut can be changed or
  turned off in Settings › Quick question (4571e86)

### Chat

- Regenerate a reply and go back to the earlier ones (‹ 1 / 2 ›), or edit a message you sent:
  the replies after it are written again (01d4a91)
- Formulas are drawn (KaTeX), whatever delimiters the model uses, and Mermaid code blocks
  become diagrams, with their code a click away. Prices like "$5 and $10" stay text (cc2d286)

### Activity

- A new Activity page shows requests, tokens, speed and energy over 24 hours, 7 or 30 days,
  per app and per model. The same counters are served at `/metrics` for Prometheus and
  Grafana, to callers with an API key. Only counts are kept, never prompts or replies, for
  90 days (a194f18, 1f64bdc, 7aa0f4e)

### Battery saver

- On battery, chat requests that don't choose a power mode run in the one you pick (Power
  saver by default), from the chat and from apps, and at full speed again once plugged in.
  Turn it on in Settings › Battery saver; a badge in the top bar shows when it's active
  (7797e42)

### Local API

- Model aliases: apps that only offer OpenAI or Ollama model names (`gpt-4o-mini`,
  `llama3.2`...) can ask for one of them, and the local model you chose answers. Aliases
  are listed in `/v1/models` and `/api/tags` (d50cd5a)

### Changes

- First launch installs GenieX 0.12.0 (QAIRT 2.51) instead of 0.11.0 (bc41cae)

## 1.1.3 (2026-11-27)

### Fixes

- Updating GenieX to 0.12 no longer fails with "the GenieX installer is signed by someone
  else". GenieX 0.12 is the first installer Qualcomm signs, as "QUALCOMM Inc.", which Calcine
  didn't recognize. Calcine now checks the certificate's organization, and still checks the
  installer's SHA-256 first (b407924)
- Dependencies updated, with fixes for security advisories in `cookie`, `url` and `seroval`
  (5db3949)

## 1.1.2 (2026-11-18)

### Changes

- First launch installs GenieX 0.11.0 instead of 0.10.0. Calcine was checked with it on the
  NPU, the GPU and the CPU: chat, reasoning, tools, structured output, long context and
  dictation, which is faster with it (45a88ec)
- Dependencies updated, among them TypeScript 7 for the interface's checks and sysinfo 0.40
  for the hardware page. If the processor, the memory or the disks can't be read, the hardware
  page shows nothing for them instead of failing (0444c92)

## 1.1.1 (2026-11-04)

### Changes

- Apps running in Docker (Docker Desktop), such as Open WebUI, can use Calcine's API at
  `http://host.docker.internal:18181/v1` with a key. They were refused before ("unexpected Host
  header"). Server › Connect an app › Open WebUI gives that address (42819e2)

## 1.1.0 (2026-11-03)

### Dictation

- The microphone button in the chat writes down what you say, where the caret is, with any
  chat model. A model that understands speech transcribes it on this PC: Gemma 4 E4B
  (`ggml-org/gemma-4-E4B-it-GGUF`) was tested in French and English. Choose the model, the
  compute unit and the language in Settings › Dictation (31cdc1f)
- `/v1/audio/transcriptions`, compatible with OpenAI's API, answers apps the same way. Silence
  is never sent to the model, which would invent words, and long recordings are cut in their
  pauses. The audio is never stored or logged (21aea1d)

### Interface

- The menu on the left folds to icons (Ctrl+B), and the chat's conversation list can be hidden
  from the chat header. Both choices are remembered (ce3bc34)
- One microphone button instead of two, and a message box placeholder that fits on one line
  (a4fdfe5)

## 1.0.3 (2026-11-03)

### Fixes

- Switching the update channel in Settings no longer leaves a black, frozen window (5754d93)
- Available updates show their release date again, instead of "Invalid Date" (563b186)

## 1.0.2 (2026-11-03)

### Fixes

- Installing a Calcine update from Settings closed Calcine without updating it on Windows: the
  installer was stopped along with Calcine. From 1.0.0 or 1.0.1, install this version by hand
  once (download the `-setup.exe` below); later updates install from Settings again (c548062)

## 1.0.1 (2026-11-03)

### Changes

- Calcine now installs GenieX v0.10.0 on first launch (QAIRT 2.50). Tool calls are now handled
  by GenieX itself, and `stop` sequences are applied by GenieX (d0d77a1)
- When a model fails to load, the chat suggests restarting the PC if it happens right after a
  GenieX update: the NPU can keep the previous version's state until then (d0d77a1)

### Fixes

- Forced tool calls (`tool_choice` naming a function) work again with thinking models on
  GenieX 0.10, which sometimes write only the arguments or leave the reply in the reasoning
  (bcc8a85)
- Security updates of dependencies: rustls, rustls-webpki, tokio, and zip through the updater
  plugin (RUSTSEC-2026-0346 to 0349, 0367 to 0369, 0382, 0386, 0429)

## 1.0.0 (2026-10-09)

The first stable release: a desktop app and a secure, OpenAI-compatible local API for
Qualcomm GenieX on Snapdragon, with the NPU first.

### Models and chat

- Manage GenieX models from the app: Qualcomm AI Hub catalog for your chipset, Hugging Face
  search with precisions, sizes and memory checks, links from ModelScope and Docker Hub, local
  import, remove and clean (9155f29, 9f13225, 57e37c3)
- Streaming chat with reasoning, sampling presets, advanced options, images, voice, model
  preloading and Markdown export (0a1f0d8, 8dd9155, b007ce3, 666e228, 732574c)
- Structured output (`response_format`) and tool calls (`tools`, `tool_choice`) on every
  model, the NPU included: Calcine checks each reply and has the model fix it (60f1198, 4060676)
- Long conversations on the NPU: context counted with each model's tokenizer, the oldest
  messages forgotten in steps that keep GenieX's cache useful, and summarized (c72d6d9, 527801d)
- Speculative decoding in the Chat and the Benchmark (cd33afa)

### API

- Secured gateway on `127.0.0.1:18181`: per-app keys, Host and Origin checks, body checks, a
  request queue and a log without prompts (0a1f0d8)
- Ollama-compatible API, optionally on port 11434 (c07b3a3)
- Other devices on the local network, over HTTPS with network keys and private addresses only,
  off by default (a2ce233)
- `calcine-cli`: the same API without the window, on the `PATH` (b43a42d, 8be7a41)
- Setup snippets for LangChain, Continue and Open WebUI (914e8ea)

### Hardware

- Live NPU, GPU, CPU and memory load, and a self-test per compute unit (9f13225)
- Benchmark page with Qualcomm's `geniex-bench` (44b0746)
- Live power and energy per token on Snapdragon X (878b22a)

### Install and updates

- GenieX downloaded from Qualcomm on first launch and checked against a pinned SHA-256; update,
  roll back and repair it from the app (fe27313, acb05b2)
- Signed Calcine updates on Stable and Beta channels, start with the session, configurable API
  port and allowed web origins (6223b34)
- Linux on ARM64, as a preview: a `.deb` package, GenieX's Linux archive, `calcine-cli geniex`
  for machines without a screen (c9f88cc)
- English and French, light and dark themes, command palette and tray (44a3a1f, 9f13225)

### Fixes

- The network port is free again before it listens anew after a settings change (eb8f0af)
- The chat header stays inside a narrow chat column (71fcc06)
