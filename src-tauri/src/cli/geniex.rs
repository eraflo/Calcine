//! `calcine-cli geniex`: installing GenieX, and the chipset models are
//! downloaded for.

use calcine_core::runtime::InstallSource;

use super::{data_dirs, jobs};
use crate::setup;

/// Install the GenieX version Calcine was tested with, as the welcome screen
/// does: downloaded from Qualcomm, checked against the SHA-256 built into
/// Calcine. For machines without a screen.
pub(super) fn install_geniex() -> Result<(), String> {
    let dirs = data_dirs()?;
    tauri::async_runtime::block_on(async move {
        let services = setup::build(&dirs, None).await.services;
        let release = setup::pinned_release();
        println!("Installing GenieX {} from Qualcomm…", release.version);
        // Subscribed first, so no update is missed.
        let updates = services.jobs.subscribe();
        let id = services.start_runtime_install(InstallSource::Release { release });
        jobs::follow(&services, updates, id)
            .await
            .map_err(|err| format!("GenieX wasn't installed: {err}"))?;
        let version = services.runtime.info().await.map_or_else(
            |_| "GenieX".to_owned(),
            |info| format!("GenieX {}", info.cli_version),
        );
        println!("{version} is installed. Start the API with: calcine-cli serve");
        Ok(())
    })
}

/// Show the chipset GenieX downloads models for, with the ones AI Hub knows,
/// or set it (`auto`: let GenieX detect it). Linux machines GenieX can't
/// identify need it before downloading.
pub(super) fn chipset(id: Option<&str>) -> Result<(), String> {
    let dirs = data_dirs()?;
    tauri::async_runtime::block_on(async move {
        let services = setup::build(&dirs, None).await.services;
        let known = services.directory.chipsets().await.unwrap_or_default();
        match id {
            Some("auto") => {
                services
                    .runtime
                    .set_chipset(None)
                    .await
                    .map_err(|err| err.to_string())?;
                println!("GenieX detects the chipset again.");
            }
            Some(id) => {
                let found = known.iter().find(|chipset| {
                    chipset.id.eq_ignore_ascii_case(id)
                        || chipset
                            .aliases
                            .iter()
                            .any(|alias| alias.eq_ignore_ascii_case(id))
                });
                // AI Hub lists Linux models for Dragonwing boards only: a
                // Snapdragon X laptop on Linux still names its chipset (for
                // GenieX), and gets llama.cpp (GGUF) models.
                if found.is_none() {
                    println!(
                        "AI Hub has no NPU models for {id} on this system: \
                         only llama.cpp (GGUF) models will download."
                    );
                }
                let id = found.map_or(id, |chipset| chipset.id.as_str());
                services
                    .runtime
                    .set_chipset(Some(id))
                    .await
                    .map_err(|err| err.to_string())?;
                println!("Models will be downloaded for {id}.");
            }
            None => {
                let current = services
                    .runtime
                    .chipset()
                    .await
                    .map_err(|err| err.to_string())?;
                println!(
                    "Chipset: {}",
                    current
                        .as_deref()
                        .unwrap_or("unknown (GenieX couldn't detect it)")
                );
                if !known.is_empty() {
                    println!("\nSet it with: calcine-cli geniex chipset <id>");
                }
                for chipset in &known {
                    let name = chipset.marketing_name.as_deref().unwrap_or(&chipset.device);
                    println!("  {:<40} {name}", chipset.id);
                }
            }
        }
        Ok(())
    })
}
