//! Can a model be downloaded here? From a name or a link, what Calcine's
//! Discover page knows: which hub has it, for this chipset or not, which
//! precisions at what size, and whether it's already installed.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::{
    HubModel, ModelCatalog, ModelDirectory, ModelHub, ModelReference, ModelStore, ModelType,
    RemoteModel, RemotePrecision,
};
use crate::{Error, Result};

/// Whether `name` can be downloaded on this PC, and what it offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelLookup {
    /// The name to download it with, e.g. `qualcomm/Qwen3-4B` or
    /// `unsloth/Qwen3-4B-GGUF:Q4_0`.
    pub name: String,
    pub hub: ModelHub,
    /// It can be downloaded here (it may be installed already).
    pub downloadable: bool,
    /// Already in the model cache.
    pub installed: bool,
    /// Why it can't be downloaded, or what to know before.
    pub note: Option<String>,
    pub model_type: ModelType,
    /// Hugging Face models: what can be downloaded, recommended first.
    /// AI Hub bundles have one, picked by GenieX.
    pub precisions: Vec<RemotePrecision>,
    /// AI Hub models compiled for other chipsets only: which.
    pub chipsets: Vec<String>,
    /// Hugging Face: its license must be accepted on the website first.
    pub gated: bool,
}

/// Look `input` (a name or a link) up in the hubs and the model cache.
pub async fn lookup(
    input: &str,
    store: &dyn ModelStore,
    catalog: &dyn ModelCatalog,
    directory: &dyn ModelDirectory,
) -> Result<ModelLookup> {
    let reference = ModelReference::parse(input)?;
    let installed = store.list().await?.iter().any(|model| {
        model.name.eq_ignore_ascii_case(&reference.name)
            && reference
                .precision
                .as_ref()
                .is_none_or(|precision| model.precisions.iter().any(|have| have == precision))
    });
    let name = match &reference.precision {
        Some(precision) => format!("{}:{precision}", reference.name),
        None => reference.name.clone(),
    };
    let found = ModelLookup {
        name,
        hub: reference.hub,
        downloadable: false,
        installed,
        note: None,
        model_type: ModelType::Unknown,
        precisions: Vec::new(),
        chipsets: Vec::new(),
        gated: false,
    };

    let ai_hub = reference.hub == ModelHub::AiHub
        || (reference.hub == ModelHub::Auto && reference.name.starts_with("qualcomm/"));
    if ai_hub {
        in_ai_hub(&reference, catalog, found).await
    } else {
        on_hugging_face(&reference, directory, found).await
    }
}

/// An AI Hub bundle: in this chipset's catalog, or built for other ones only.
async fn in_ai_hub(
    reference: &ModelReference,
    catalog: &dyn ModelCatalog,
    mut found: ModelLookup,
) -> Result<ModelLookup> {
    found.hub = ModelHub::AiHub;
    let here = catalog.aihub(false).await?;
    if let Some(model) = here
        .models
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(&reference.name))
    {
        found.downloadable = true;
        found.model_type = model.model_type;
        return Ok(found);
    }
    let all = catalog.aihub(true).await?;
    match all
        .models
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(&reference.name))
    {
        Some(model) => {
            found.model_type = model.model_type;
            found.chipsets.clone_from(&model.chipsets);
            found.note = Some(format!(
                "Qualcomm AI Hub builds it for other chipsets only ({}){}",
                model.chipsets.join(", "),
                here.chipset
                    .map(|chipset| format!(", not {chipset}"))
                    .unwrap_or_default()
            ));
        }
        None => found.note = Some("Qualcomm AI Hub has no model by this name".into()),
    }
    Ok(found)
}

/// A Hugging Face repository: its GGUF precisions, or why there are none.
async fn on_hugging_face(
    reference: &ModelReference,
    directory: &dyn ModelDirectory,
    mut found: ModelLookup,
) -> Result<ModelLookup> {
    if found.hub == ModelHub::Auto {
        found.hub = ModelHub::HuggingFace;
    }
    match directory.details(reference).await {
        Ok(details) => {
            found.hub = details.hub;
            found.model_type = details.model_type;
            found.gated = details.gated;
            found.precisions = details.precisions;
            if found.precisions.is_empty() {
                found.note =
                    Some("it has no GGUF file: GenieX runs GGUF models from Hugging Face".into());
            } else if let Some(asked) = &reference.precision
                && !found
                    .precisions
                    .iter()
                    .any(|precision| &precision.name == asked)
            {
                let names: Vec<&str> = found
                    .precisions
                    .iter()
                    .map(|precision| precision.name.as_str())
                    .collect();
                found.note = Some(format!(
                    "it has no {asked} precision; it has {}",
                    names.join(", ")
                ));
            } else {
                found.downloadable = true;
                if found.gated {
                    found.note = Some(
                        "its license must be accepted on Hugging Face before downloading".into(),
                    );
                }
            }
            Ok(found)
        }
        // The hub said no: an answer, not a failure.
        Err(Error::Network(message))
            if message.contains("doesn't have this model") || message.contains("license") =>
        {
            found.note = Some(message);
            Ok(found)
        }
        // ModelScope, Docker Hub: GenieX downloads them, but they can't be
        // checked first.
        Err(Error::NotImplemented(_)) => {
            found.downloadable = true;
            found.note = Some("this hub can't be checked before downloading".into());
            Ok(found)
        }
        Err(err) => Err(err),
    }
}

/// Models that can be downloaded and match a search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelSearch {
    /// The chipset AI Hub models were listed for.
    pub chipset: Option<String>,
    /// Qualcomm AI Hub models for this chipset (NPU) whose name has every word.
    pub ai_hub: Vec<HubModel>,
    /// Hugging Face GGUF models (NPU, GPU or CPU), most downloaded first.
    pub hugging_face: Vec<RemoteModel>,
}

/// Search both hubs for `query`: every word must be in an AI Hub model's
/// name; Hugging Face searches its own way. An empty query lists AI Hub's
/// models for this chipset.
pub async fn search(
    query: &str,
    limit: u32,
    catalog: &dyn ModelCatalog,
    directory: &dyn ModelDirectory,
) -> Result<ModelSearch> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let here = catalog.aihub(false).await?;
    let ai_hub = here
        .models
        .into_iter()
        .filter(|model| {
            let name = model.name.to_lowercase();
            words.iter().all(|word| name.contains(word))
        })
        .collect();
    let hugging_face = if words.is_empty() {
        Vec::new()
    } else {
        directory.search(query.trim(), limit).await?
    };
    Ok(ModelSearch {
        chipset: here.chipset,
        ai_hub,
        hugging_face,
    })
}
