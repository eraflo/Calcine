# Command line: `calcine-cli`

`calcine-cli` serves the same API as the Calcine window, without it: for
servers, scripts and terminals. It uses the app's settings, keys, models and
data folder. The Windows installer puts it on the `PATH`; the Linux package
installs it in `/usr/bin`.

| Command | What it does |
|---|---|
| `calcine-cli serve` | Serve the API until Ctrl+C, printing a line per request |
| `calcine-cli serve --port <port>` | On another port, for this run only |
| `calcine-cli serve --network [--network-port <port>]` | Also answer other devices over HTTPS (18443 by default), for this run only |
| `calcine-cli keys list` | List the API keys: id, start of the key, name, rights |
| `calcine-cli keys create <name> [--manage] [--network] [--local-files]` | Create a key and print it, once. Always runs models; `--manage` also manages them, `--network` allows it from other devices, `--local-files` lets it pass local paths and URLs |
| `calcine-cli keys revoke <id>` | Revoke a key, right away |
| `calcine-cli models list` | The installed models: precisions, runtime, type, size |
| `calcine-cli models available [--all]` | Qualcomm AI Hub models built for this chipset (they run on the NPU); `--all` for every chipset |
| `calcine-cli models search <words>` | Models that can be downloaded: AI Hub models for this chipset whose name has every word, and Hugging Face GGUF models (NPU, GPU or CPU) |
| `calcine-cli models info <model>` | Whether a model (a name or a link) can be downloaded here, its precisions and sizes, and whether it's installed |
| `calcine-cli models pull <model>` | Download it, after checking it can be, with its progress |
| `calcine-cli geniex install` | Install the GenieX version Calcine was tested with (downloaded from Qualcomm, checked) |
| `calcine-cli geniex chipset` | Show the chipset models are downloaded for, and the known ones |
| `calcine-cli geniex chipset <id>` / `auto` | Set it, or let GenieX detect it again |
| `calcine-cli docs [<page>]` | Print this documentation (`index`, `openai`, `ollama`, `management`, `cli`, `skill`; all of it without a page) |
| `calcine-cli path add` / `remove` / `status` | Put `calcine-cli` on the account's `PATH`, take it off, or check (Windows; the Linux package installs it in `/usr/bin`) |
| `calcine-cli --version` | The version |

Only one program answers on a port: quit the Calcine window first (from the
tray too), or give `serve` another `--port`. If the window is open, it
already serves the API.

On a machine without a screen:

```bash
calcine-cli geniex install
calcine-cli keys create "Home server" --manage
calcine-cli serve
```

and to download a model first:

```bash
calcine-cli models search qwen3 4b       # what can be downloaded
calcine-cli models info qualcomm/Qwen3-4B
calcine-cli models pull qualcomm/Qwen3-4B
```

`models` commands take `--json` (except `pull`): they print the management
API's JSON, for scripts and AI agents.

Exit code: 0 on success, 1 with a message on standard error otherwise.
