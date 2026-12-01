//! `calcine-cli keys`: list, create and revoke API keys.

use calcine_gateway::{KeyScope, NewApiKey};

use super::data_dirs;

pub(super) fn keys(words: &[&str]) -> Result<(), String> {
    let store = calcine_gateway::KeyStore::load(data_dirs()?.data.join("api-keys.json"))
        .map_err(|err| err.to_string())?;
    match words {
        ["list"] | [] => {
            let keys = store.list();
            if keys.is_empty() {
                println!("No API keys. Create one with: calcine-cli keys create <name>");
            }
            for key in keys {
                let mut rights: Vec<&str> = key
                    .scopes
                    .iter()
                    .map(|scope| match scope {
                        KeyScope::Inference => "run models",
                        KeyScope::Manage => "manage models",
                    })
                    .collect();
                if key.network {
                    rights.push("other devices");
                }
                if key.allow_local_files {
                    rights.push("local files");
                }
                println!(
                    "{}  {}  {}  {}",
                    key.id,
                    key.preview,
                    key.name,
                    rights.join(", ")
                );
            }
            Ok(())
        }
        ["create", name, flags @ ..] => {
            let mut scopes = vec![KeyScope::Inference];
            let mut network = false;
            let mut allow_local_files = false;
            for flag in flags {
                match *flag {
                    "--manage" => scopes.push(KeyScope::Manage),
                    "--network" => network = true,
                    "--local-files" => allow_local_files = true,
                    other => return Err(format!("unknown option {other}")),
                }
            }
            let created = store
                .create(NewApiKey {
                    name: (*name).to_owned(),
                    scopes,
                    allow_local_files,
                    network,
                })
                .map_err(|err| err.to_string())?;
            println!("{}", created.token);
            eprintln!(
                "Key \"{}\" created ({}). It's shown only now: keep it somewhere safe.",
                created.key.name, created.key.id
            );
            Ok(())
        }
        ["revoke", id] => {
            if store.revoke(id).map_err(|err| err.to_string())? {
                println!("Revoked {id}.");
                Ok(())
            } else {
                Err(format!(
                    "there's no key {id}. List them with: calcine-cli keys list"
                ))
            }
        }
        _ => Err("usage: calcine-cli keys list | create <name> [...] | revoke <id>".into()),
    }
}
