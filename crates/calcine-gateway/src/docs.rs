//! The API's documentation (`docs/api/`), built in: served by the gateway
//! (`/llms.txt`, `/llms-full.txt`, `/docs/<page>.md`, without a key) and
//! printed by `calcine-cli docs`, for people and AI agents alike.

use std::fmt::Write as _;

/// The address the pages are written with; replaced by the one in use.
const WRITTEN_BASE: &str = "http://127.0.0.1:18181";

/// One page of the reference.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    /// File name without `.md`: `index`, `openai`, ...
    pub name: &'static str,
    /// What it covers, for the `llms.txt` index.
    pub summary: &'static str,
    pub markdown: &'static str,
}

impl Page {
    /// The first heading.
    pub fn title(&self) -> &'static str {
        self.markdown
            .lines()
            .find_map(|line| line.strip_prefix("# "))
            .unwrap_or(self.name)
    }
}

/// In reading order.
pub const PAGES: &[Page] = &[
    Page {
        name: "index",
        summary: "What Calcine serves, authentication, model names, errors",
        markdown: include_str!("../../../docs/api/index.md"),
    },
    Page {
        name: "openai",
        summary: "Chat, completions, models and transcription, with GenieX's extra parameters",
        markdown: include_str!("../../../docs/api/openai.md"),
    },
    Page {
        name: "ollama",
        summary: "The Ollama-compatible endpoints",
        markdown: include_str!("../../../docs/api/ollama.md"),
    },
    Page {
        name: "management",
        summary: "Downloading and removing models, following downloads, Prometheus metrics",
        markdown: include_str!("../../../docs/api/management.md"),
    },
    Page {
        name: "cli",
        summary: "calcine-cli: serving the API, API keys, installing GenieX",
        markdown: include_str!("../../../docs/api/cli.md"),
    },
    Page {
        name: "agents",
        summary: "Step by step, for AI agents",
        markdown: include_str!("../../../docs/api/agents.md"),
    },
];

/// The page called `name` (with or without `.md`).
pub fn page(name: &str) -> Option<&'static Page> {
    let name = name.strip_suffix(".md").unwrap_or(name);
    PAGES.iter().find(|page| page.name == name)
}

/// `markdown` with the API at `base` (e.g. `http://127.0.0.1:18190`).
pub fn at(markdown: &str, base: &str) -> String {
    markdown.replace(WRITTEN_BASE, base.trim_end_matches('/'))
}

/// The index for AI agents (<https://llmstxt.org>): what Calcine is, and
/// a link to each page.
pub fn llms_txt(base: &str) -> String {
    let base = base.trim_end_matches('/');
    let mut out = String::from(
        "# Calcine\n\n> Calcine runs language models on PCs with a Qualcomm NPU (Windows and \
         Linux) and serves them on this machine through an OpenAI-compatible API, an \
         Ollama-compatible API and a management API. Requests need an API key \
         (`Authorization: Bearer calcine_…`).\n\n## Reference\n\n",
    );
    for page in PAGES {
        let _ = writeln!(
            out,
            "- [{}]({base}/docs/{}.md): {}",
            page.title(),
            page.name,
            page.summary
        );
    }
    let _ = write!(
        out,
        "\n## Optional\n\n- [Everything in one file]({base}/llms-full.txt)\n"
    );
    out
}

/// Every page, one after the other.
pub fn llms_full(base: &str) -> String {
    PAGES
        .iter()
        .map(|page| at(page.markdown, base).trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
        + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_a_title_and_links_resolve() {
        for page in PAGES {
            assert_ne!(page.title(), page.name, "{} has no heading", page.name);
            // Links between pages point to pages that exist.
            for (index, _) in page.markdown.match_indices("](") {
                let target = &page.markdown[index + 2..];
                let target = &target[..target.find(')').unwrap()];
                if let Some(name) = target.strip_suffix(".md") {
                    assert!(
                        super::page(name).is_some(),
                        "{}: no page {target}",
                        page.name
                    );
                }
            }
        }
    }

    #[test]
    fn written_for_the_address_in_use() {
        let index = llms_txt("http://127.0.0.1:18190/");
        assert!(index.starts_with("# Calcine\n\n> "));
        assert!(
            index.contains("- [OpenAI-compatible API](http://127.0.0.1:18190/docs/openai.md): ")
        );
        let full = llms_full("http://127.0.0.1:18190");
        assert!(full.contains("http://127.0.0.1:18190/v1"));
        assert!(!full.contains("127.0.0.1:18181"));
        assert_eq!(page("cli.md").map(|page| page.name), Some("cli"));
    }
}
