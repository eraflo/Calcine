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
| `calcine-cli geniex install` | Install the GenieX version Calcine was tested with (downloaded from Qualcomm, checked) |
| `calcine-cli geniex chipset` | Show the chipset models are downloaded for, and the known ones |
| `calcine-cli geniex chipset <id>` / `auto` | Set it, or let GenieX detect it again |
| `calcine-cli docs [<page>]` | Print this documentation (`index`, `openai`, `ollama`, `management`, `cli`, `agents`; all of it without a page) |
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
# from another terminal: download a model through the management API
curl -X POST http://127.0.0.1:18181/calcine/v1/models/pull \
  -H "Authorization: Bearer calcine_…" -H "Content-Type: application/json" \
  -d '{"model": "qualcomm/Qwen3-4B"}'
```

Exit code: 0 on success, 1 with a message on standard error otherwise.
