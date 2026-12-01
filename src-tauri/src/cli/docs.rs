//! `calcine-cli docs` and `calcine-cli skill`: the API reference and the
//! using-calcine skill, for people and AI agents.

use super::api_base;

/// The documentation, written for the port the API is set to.
pub(super) fn docs(page: Option<&str>) -> Result<(), String> {
    use calcine_gateway::docs;
    let base = api_base();
    let text = match page {
        None => docs::llms_full(&base),
        Some(name) => docs::at(
            docs::page(name)
                .ok_or_else(|| {
                    let names: Vec<&str> = docs::PAGES.iter().map(|page| page.name).collect();
                    format!("no page {name}: choose one of {}", names.join(", "))
                })?
                .body(),
            &base,
        ),
    };
    print!("{text}");
    Ok(())
}

/// Write the `using-calcine` skill into `folder/using-calcine/`.
pub(super) fn skill(folder: &str) -> Result<(), String> {
    use calcine_gateway::docs;
    let target = std::path::Path::new(folder).join(docs::SKILL_NAME);
    for (path, text) in docs::skill_files(&api_base()) {
        let file = target.join(path);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|err| format!("couldn't create {}: {err}", dir.display()))?;
        }
        std::fs::write(&file, text)
            .map_err(|err| format!("couldn't write {}: {err}", file.display()))?;
    }
    println!(
        "Installed the {} skill in {}.",
        docs::SKILL_NAME,
        target.display()
    );
    Ok(())
}
