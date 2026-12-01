//! The API's documentation (`docs/api/`), built in: served by the gateway
//! (`/llms.txt`, `/llms-full.txt`, `/docs/<page>.md`, `/skill/…`, without a
//! key) and written by `calcine-cli docs` and `calcine-cli skill`, for
//! people and AI agents alike.
//!
//! `agents.md` is also an Agent Skill (`SKILL.md`, with its `name` and
//! `description`): with the other pages as its `reference/` files, it's the
//! `using-calcine` skill agents can install.

use std::fmt::Write as _;

/// The address the pages are written with; replaced by the one in use.
const WRITTEN_BASE: &str = "http://127.0.0.1:18181";
/// The skill's folder name, as in its `name`.
pub const SKILL_NAME: &str = "using-calcine";
/// The page that is the skill.
const SKILL_PAGE: &str = "agents";

/// One page of the reference.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    /// File name without `.md`: `index`, `openai`, ...
    pub name: &'static str,
    /// What it covers, for the `llms.txt` index.
    pub summary: &'static str,
    /// The file, with the skill's front matter for `agents`.
    pub markdown: &'static str,
}

impl Page {
    /// The page without its front matter (`---` … `---`), for reading.
    pub fn body(&self) -> &'static str {
        without_front_matter(self.markdown)
    }

    /// The first heading.
    pub fn title(&self) -> &'static str {
        self.body()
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
        summary: "The using-calcine skill: the steps, checks and fixes for AI agents",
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

/// The index for AI agents (<https://llmstxt.org>): what Calcine is, the
/// skill to start with, and a link to each page.
pub fn llms_txt(base: &str) -> String {
    let base = base.trim_end_matches('/');
    let mut out = String::from(
        "# Calcine\n\n> Calcine runs language models on PCs with a Qualcomm NPU (Windows and \
         Linux) and serves them on this machine through an OpenAI-compatible API, an \
         Ollama-compatible API and a management API. Requests need an API key \
         (`Authorization: Bearer calcine_…`).\n\n",
    );
    let _ = write!(
        out,
        "AI agents: start with the [using-calcine skill]({base}/skill/SKILL.md): the \
         workflow, a check for each step and what to do on each error. Install it with \
         `calcine-cli skill <skills folder>`.\n\n## Reference\n\n"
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

/// Every page, one after the other, without front matter.
pub fn llms_full(base: &str) -> String {
    PAGES
        .iter()
        .map(|page| at(page.body(), base).trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
        + "\n"
}

/// The skill's files, as `(path in the skill's folder, content)`:
/// `SKILL.md`, then each other page in `reference/`, with the links
/// between them adjusted.
pub fn skill_files(base: &str) -> Vec<(String, String)> {
    let mut files = Vec::with_capacity(PAGES.len());
    for page in PAGES {
        if page.name == SKILL_PAGE {
            let text = relink(page.markdown, |name| format!("reference/{name}.md"));
            files.insert(0, ("SKILL.md".to_owned(), at(&text, base)));
        } else {
            let text = relink(page.markdown, |name| {
                if name == SKILL_PAGE {
                    "../SKILL.md".to_owned()
                } else {
                    format!("{name}.md")
                }
            });
            files.push((format!("reference/{}.md", page.name), at(&text, base)));
        }
    }
    files
}

/// Links to pages (`](openai.md)`, `](cli.md#keys)`) pointed at `target`.
fn relink(markdown: &str, target: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut rest = markdown;
    while let Some(index) = rest.find("](") {
        let (before, after) = rest.split_at(index + 2);
        out.push_str(before);
        let end = after.find(')').unwrap_or(after.len());
        let link = &after[..end];
        let (file, anchor) = link.split_at(link.find('#').unwrap_or(link.len()));
        match file.strip_suffix(".md").filter(|name| page(name).is_some()) {
            Some(name) => {
                out.push_str(&target(name));
                out.push_str(anchor);
            }
            None => out.push_str(link),
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// `(front matter, body)`, line endings whatever they are.
fn split_front_matter(markdown: &str) -> Option<(&str, &str)> {
    let rest = markdown
        .strip_prefix("---\r\n")
        .or_else(|| markdown.strip_prefix("---\n"))?;
    let end = rest.find("\n---")?;
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']);
    Some((&rest[..end], body))
}

fn without_front_matter(markdown: &str) -> &str {
    split_front_matter(markdown).map_or(markdown, |(_, body)| body.trim_start())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_a_title_and_links_resolve() {
        for page in PAGES {
            assert_ne!(page.title(), page.name, "{} has no heading", page.name);
            for (index, _) in page.markdown.match_indices("](") {
                let target = &page.markdown[index + 2..];
                let target = &target[..target.find(')').unwrap()];
                let file = target.split('#').next().unwrap();
                if let Some(name) = file.strip_suffix(".md") {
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
    fn the_skill_is_valid() {
        let skill = page(SKILL_PAGE).unwrap().markdown;
        let front = split_front_matter(skill)
            .expect("the skill starts with front matter")
            .0;
        let field = |key: &str| {
            front
                .lines()
                .find_map(|line| line.trim_end().strip_prefix(&format!("{key}: ")))
                .unwrap_or_default()
        };
        // Agent Skills: a lowercase name of 64 characters at most, a
        // description of 1024 at most, a body under 500 lines.
        assert_eq!(field("name"), SKILL_NAME);
        let description = field("description");
        assert!(!description.is_empty() && description.len() <= 1024);
        assert!(!description.contains('<'));
        assert!(page(SKILL_PAGE).unwrap().body().lines().count() < 500);
        assert_eq!(page(SKILL_PAGE).unwrap().title(), "Using Calcine");
    }

    #[test]
    fn the_skill_folder_links_its_references() {
        let files = skill_files("http://127.0.0.1:18190");
        let (path, skill) = &files[0];
        assert_eq!(path, "SKILL.md");
        assert!(skill.starts_with("---\nname: using-calcine\n"));
        assert!(skill.contains("[openai.md](reference/openai.md)"));
        assert!(skill.contains("[Download a model](#download-a-model)"));
        assert!(skill.contains("http://127.0.0.1:18190/v1"));
        let index = &files
            .iter()
            .find(|(path, _)| path == "reference/index.md")
            .unwrap()
            .1;
        assert!(index.contains("](../SKILL.md)"));
        assert!(index.contains("](openai.md)"));
        assert_eq!(files.len(), PAGES.len());
    }

    #[test]
    fn written_for_the_address_in_use() {
        let index = llms_txt("http://127.0.0.1:18190/");
        assert!(index.starts_with("# Calcine\n\n> "));
        assert!(index.contains("(http://127.0.0.1:18190/skill/SKILL.md)"));
        assert!(
            index.contains("- [OpenAI-compatible API](http://127.0.0.1:18190/docs/openai.md): ")
        );
        let full = llms_full("http://127.0.0.1:18190");
        assert!(full.contains("http://127.0.0.1:18190/v1"));
        assert!(!full.contains("127.0.0.1:18181"));
        assert!(!full.contains("name: using-calcine"));
        assert_eq!(page("cli.md").map(|page| page.name), Some("cli"));
    }
}
