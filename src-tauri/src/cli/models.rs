//! `calcine-cli models`: the installed models, the ones that can be
//! downloaded (Qualcomm AI Hub for this chipset, Hugging Face GGUF), whether
//! one can, and downloading it. `--json` prints what the management API
//! answers, for scripts and AI agents.

use std::fmt::Write as _;

use calcine_core::Services;
use calcine_core::models::{
    ModelHub, ModelLookup, ModelReference, ModelType, PullRequest, Runtime,
};
use serde::Serialize;

use super::{data_dirs, jobs};
use crate::setup;

/// Run `calcine-cli models <words>`.
pub(super) fn run(words: &[&str]) -> Result<(), String> {
    let json = words.contains(&"--json");
    let words: Vec<&str> = words
        .iter()
        .copied()
        .filter(|word| *word != "--json")
        .collect();
    let dirs = data_dirs()?;
    tauri::async_runtime::block_on(async move {
        let services = setup::build(&dirs, None).await.services;
        match words.as_slice() {
            [] | ["list"] => list(&services, json).await,
            ["available"] => available(&services, false, json).await,
            ["available", "--all"] => available(&services, true, json).await,
            ["search", query @ ..] if !query.is_empty() => {
                search(&services, &query.join(" "), json).await
            }
            ["info", model] => info(&services, model, json).await,
            ["pull", model] => pull(&services, model).await,
            _ => Err("usage: calcine-cli models list|available [--all]|search <words>|info <model>|pull <model> [--json]".into()),
        }
    })
}

/// The models in the cache.
async fn list(services: &Services, json: bool) -> Result<(), String> {
    let models = services
        .models
        .list()
        .await
        .map_err(|err| err.to_string())?;
    if json {
        return print_json(&models);
    }
    if models.is_empty() {
        println!("No models yet. See what can be downloaded: calcine-cli models available");
    }
    for model in models {
        println!(
            "{}  {}  {}  {}  {}",
            model.name,
            model.precisions.join(", "),
            runtime(model.runtime),
            kind(model.model_type),
            size(model.size_bytes)
        );
    }
    Ok(())
}

/// Qualcomm AI Hub models built for this chipset, or for every one.
async fn available(services: &Services, all: bool, json: bool) -> Result<(), String> {
    let catalog = services
        .catalog
        .aihub(all)
        .await
        .map_err(|err| err.to_string())?;
    if json {
        return print_json(&catalog);
    }
    match &catalog.chipset {
        Some(chipset) => println!("On Qualcomm AI Hub, for {chipset} (they run on the NPU):"),
        None => println!("On Qualcomm AI Hub, for every chipset (they run on the NPU):"),
    }
    for model in &catalog.models {
        let chipsets = if model.chipsets.is_empty() {
            String::new()
        } else {
            format!("  {}", model.chipsets.join(", "))
        };
        println!("  {}  {}{chipsets}", model.name, kind(model.model_type));
    }
    println!(
        "\nAny GGUF model on Hugging Face can be downloaded too (NPU, GPU or CPU): \
         calcine-cli models search <words>"
    );
    Ok(())
}

/// Downloadable models matching `query`, on both hubs.
async fn search(services: &Services, query: &str, json: bool) -> Result<(), String> {
    let found = services
        .search_models(query, 20)
        .await
        .map_err(|err| err.to_string())?;
    if json {
        return print_json(&found);
    }
    let chipset = found.chipset.as_deref().unwrap_or("this chipset");
    if found.ai_hub.is_empty() {
        println!("Nothing on Qualcomm AI Hub for {chipset}.");
    } else {
        println!("On Qualcomm AI Hub, for {chipset} (NPU):");
        for model in &found.ai_hub {
            println!("  {}  {}", model.name, kind(model.model_type));
        }
    }
    if found.hugging_face.is_empty() {
        println!("Nothing on Hugging Face.");
    } else {
        println!("On Hugging Face (GGUF: NPU, GPU or CPU):");
        for model in &found.hugging_face {
            let gated = if model.gated {
                "  (accept its license on Hugging Face first)"
            } else {
                ""
            };
            println!("  {}  {} downloads{gated}", model.name, model.downloads);
        }
    }
    println!("\nPrecisions and sizes: calcine-cli models info <name>");
    Ok(())
}

/// Whether `model` can be downloaded here, and what it offers.
async fn info(services: &Services, model: &str, json: bool) -> Result<(), String> {
    let found = services
        .lookup_model(model)
        .await
        .map_err(|err| err.to_string())?;
    if json {
        return print_json(&found);
    }
    print!("{}", describe(&found));
    Ok(())
}

/// Download `model`, after checking it can be.
async fn pull(services: &Services, model: &str) -> Result<(), String> {
    let found = services
        .lookup_model(model)
        .await
        .map_err(|err| err.to_string())?;
    if found.installed {
        println!("{} is already installed.", found.name);
        return Ok(());
    }
    if !found.downloadable {
        return Err(format!(
            "{} can't be downloaded here: {}",
            found.name,
            found.note.unwrap_or_else(|| "unknown reason".into())
        ));
    }
    let reference = ModelReference::parse(model).map_err(|err| err.to_string())?;
    println!("Downloading {}…", found.name);
    // Subscribed first, so no update is missed.
    let updates = services.jobs.subscribe();
    let id = services.start_pull(PullRequest::download(reference));
    jobs::follow(services, updates, id)
        .await
        .map_err(|err| format!("{} wasn't downloaded: {err}", found.name))?;
    println!(
        "{} is ready. Use it with the API: calcine-cli serve",
        found.name
    );
    Ok(())
}

/// What `calcine-cli models info` prints.
fn describe(found: &ModelLookup) -> String {
    let hub = match found.hub {
        ModelHub::AiHub => "Qualcomm AI Hub, NPU",
        ModelHub::HuggingFace => "Hugging Face, GGUF",
        ModelHub::ModelScope => "ModelScope",
        ModelHub::DockerHub => "Docker Hub",
        ModelHub::Auto | ModelHub::LocalFs => "unknown hub",
    };
    let mut out = format!("{} ({hub}, {})\n", found.name, kind(found.model_type));
    let answer = if found.downloadable { "yes" } else { "no" };
    let _ = writeln!(out, "Downloadable here: {answer}");
    if found.installed {
        out.push_str("Installed: yes\n");
    }
    if !found.precisions.is_empty() {
        let precisions: Vec<String> = found
            .precisions
            .iter()
            .map(|precision| {
                let recommended = if precision.recommended {
                    ", recommended"
                } else {
                    ""
                };
                format!(
                    "{} ({}{recommended})",
                    precision.name,
                    size(precision.size_bytes)
                )
            })
            .collect();
        let _ = writeln!(out, "Precisions: {}", precisions.join(", "));
    }
    if let Some(note) = &found.note {
        let _ = writeln!(out, "Note: {note}");
    }
    if found.downloadable && !found.installed {
        let _ = writeln!(
            out,
            "Download it with: calcine-cli models pull {}",
            found.name
        );
    }
    out
}

fn print_json(value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|err| err.to_string())?;
    println!("{text}");
    Ok(())
}

fn runtime(runtime: Runtime) -> &'static str {
    match runtime {
        Runtime::Qairt => "NPU (AI Hub)",
        Runtime::LlamaCpp => "GGUF",
        Runtime::Unknown => "unknown runtime",
    }
}

fn kind(model_type: ModelType) -> &'static str {
    match model_type {
        ModelType::Llm => "text",
        ModelType::Vlm => "vision",
        ModelType::Unknown => "unknown type",
    }
}

/// `2.3 GB`, `725 MB`.
fn size(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let bytes = bytes as f64;
    if bytes >= 1e9 {
        format!("{:.1} GB", bytes / 1e9)
    } else {
        format!("{:.0} MB", bytes / 1e6)
    }
}

#[cfg(test)]
mod tests {
    use calcine_core::models::RemotePrecision;

    use super::*;

    #[test]
    fn describes_a_lookup() {
        let found = ModelLookup {
            name: "unsloth/Qwen3-4B-GGUF".into(),
            hub: ModelHub::HuggingFace,
            downloadable: true,
            installed: false,
            note: None,
            model_type: ModelType::Llm,
            precisions: vec![RemotePrecision {
                name: "Q4_0".into(),
                size_bytes: 2_300_000_000,
                recommended: true,
            }],
            chipsets: Vec::new(),
            gated: false,
        };
        assert_eq!(
            describe(&found),
            "unsloth/Qwen3-4B-GGUF (Hugging Face, GGUF, text)\nDownloadable here: yes\n\
             Precisions: Q4_0 (2.3 GB, recommended)\n\
             Download it with: calcine-cli models pull unsloth/Qwen3-4B-GGUF\n"
        );
        assert_eq!(size(725_000_000), "725 MB");
    }
}
