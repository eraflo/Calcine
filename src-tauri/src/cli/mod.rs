//! `calcine-cli`: the API without the window, for servers, scripts and
//! terminals. Same services, keys, settings and data folder as the app.
//!
//! ```text
//! calcine-cli serve [--port N] [--network] [--network-port N]
//! calcine-cli keys list
//! calcine-cli keys create <name> [--manage] [--network] [--local-files]
//! calcine-cli keys revoke <id>
//! calcine-cli geniex install
//! calcine-cli geniex chipset [<id>|auto]
//! calcine-cli path add|remove|status
//! calcine-cli docs [<page>]
//! calcine-cli skill <skills folder>
//! calcine-cli models list|available|search|info|pull [--json]
//! ```

mod docs;
mod geniex;
mod jobs;
mod keys;
mod models;
mod path;
mod serve;

use crate::setup::DataDirs;

const USAGE: &str = "\
Calcine: your local models through an OpenAI-compatible API, without the window.

Usage:
  calcine-cli serve [options]      Serve the API until Ctrl+C
      --port <port>                Port on this PC (default: the app's, 18181)
      --network                    Also answer other devices over HTTPS
      --network-port <port>        Port for other devices (default 18443)
  calcine-cli keys list            List the API keys
  calcine-cli keys create <name> [--manage] [--network] [--local-files]
                                   Create a key and print it, once
  calcine-cli keys revoke <id>     Revoke a key
  calcine-cli models list          The installed models
  calcine-cli models available [--all]
                                   Qualcomm AI Hub models for this chipset (NPU)
  calcine-cli models search <words>
                                   Downloadable models: AI Hub and Hugging Face GGUF
  calcine-cli models info <model>  Can it be downloaded here? Its precisions and sizes
  calcine-cli models pull <model>  Download a model (a name or a link)
                                   (--json: the API's JSON, for scripts and agents)
  calcine-cli geniex install       Install the GenieX version Calcine was tested with
  calcine-cli geniex chipset [<id>|auto]
                                   Show or set the chipset models are downloaded for
  calcine-cli path add|remove|status
                                   Put calcine-cli on your PATH (the installer does)
  calcine-cli docs [<page>]        Print the API and CLI documentation, for people
                                   and AI agents (pages: index, openai, ollama,
                                   management, cli, skill; all without one)
  calcine-cli skill <folder>       Install the using-calcine skill for AI agents in
                                   a skills folder (e.g. ~/.claude/skills)
  calcine-cli --version

Settings, keys and models are the app's own. --port and --network only
apply to this run.";

/// Run a command; the process exit code.
pub fn main(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        [] | ["help" | "-h" | "--help", ..] => {
            println!("{USAGE}");
            Ok(())
        }
        ["-V" | "--version" | "version"] => {
            println!("calcine-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["serve", options @ ..] => {
            serve::ServeOptions::parse(options).and_then(|options| serve::serve(&options))
        }
        ["keys", rest @ ..] => keys::keys(rest),
        ["models", rest @ ..] => models::run(rest),
        ["geniex", "install"] => geniex::install_geniex(),
        ["geniex", "chipset"] => geniex::chipset(None),
        ["geniex", "chipset", id] => geniex::chipset(Some(id)),
        ["path", action] => path::path(action),
        ["docs"] => docs::docs(None),
        ["docs", page] => docs::docs(Some(page)),
        ["skill", folder] => docs::skill(folder),
        [other, ..] => Err(format!("unknown command {other}. Run calcine-cli --help.")),
    };
    match result {
        Ok(()) => 0,
        Err(message) => {
            eprintln!("calcine-cli: {message}");
            1
        }
    }
}

/// The API's address on this machine, on the port it's set to.
pub(super) fn api_base() -> String {
    let port = data_dirs().map_or(calcine_gateway::settings::DEFAULT_PORT, |dirs| {
        calcine_gateway::GatewaySettings::load(&dirs.data.join("gateway.json")).port
    });
    format!("http://127.0.0.1:{port}")
}

pub(super) fn data_dirs() -> Result<DataDirs, String> {
    DataDirs::from_env().ok_or_else(|| "can't find the user's data folder".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_commands_fail() {
        assert_eq!(main(&["frobnicate".into()]), 1);
        assert_eq!(main(&["--version".into()]), 0);
    }
}
