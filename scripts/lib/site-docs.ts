/**
 * The website's copy of the API reference (`docs/api/*.md`): an HTML page
 * per page for people, the Markdown and `llms.txt` / `llms-full.txt` for AI
 * agents. Pure helpers for scripts/site-docs.ts (tested without Bun).
 */
import { marked } from "marked";

export const SITE = "https://eraflo.github.io/Calcine";

/** In reading order, with what they cover (as in `calcine-gateway/src/docs.rs`). */
export const PAGES = [
  { name: "index", summary: "What Calcine serves, authentication, model names, errors" },
  {
    name: "openai",
    summary: "Chat, completions, models and transcription, with GenieX's extra parameters",
  },
  { name: "ollama", summary: "The Ollama-compatible endpoints" },
  {
    name: "management",
    summary: "Downloading and removing models, following downloads, Prometheus metrics",
  },
  { name: "cli", summary: "calcine-cli: serving the API, API keys, installing GenieX" },
  { name: "agents", summary: "The using-calcine skill: the steps, checks and fixes for AI agents" },
] as const;

/** `markdown` is the page to read; `source` the file, with the skill's front matter. */
export type Page = { name: string; summary: string; markdown: string; source: string };

/** The skill's folder name, as in its `name`. */
export const SKILL_NAME = "using-calcine";
const SKILL_PAGE = "agents";

/** A page without its front matter (the skill's `name` and `description`). */
export const withoutFrontMatter = (markdown: string) =>
  markdown.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n\s*/, "");

/** Links to pages (`](openai.md)`, `](cli.md#keys)`) pointed at `target(name)`. */
function relink(markdown: string, names: Set<string>, target: (name: string) => string): string {
  return markdown.replace(/\]\(([a-z]+)\.md(#[^)]*)?\)/g, (link, name: string, anchor = "") =>
    names.has(name) ? `](${target(name)}${anchor})` : link,
  );
}

/** The skill's files, like `calcine-cli skill` writes them: `SKILL.md`, then
 * each other page in `reference/`, with the links between them adjusted. */
export function skillFiles(pages: Page[]): [path: string, text: string][] {
  const names = new Set(pages.map((page) => page.name));
  const skill = pages.find((page) => page.name === SKILL_PAGE);
  const references = pages
    .filter((page) => page.name !== SKILL_PAGE)
    .map((page): [string, string] => [
      `reference/${page.name}.md`,
      relink(page.source, names, (name) => (name === SKILL_PAGE ? "../SKILL.md" : `${name}.md`)),
    ]);
  return skill
    ? [["SKILL.md", relink(skill.source, names, (name) => `reference/${name}.md`)], ...references]
    : references;
}

/** The first heading, as plain text. */
export const titleOf = (markdown: string) =>
  (/^# (.+)$/m.exec(markdown)?.[1] ?? "Calcine").replaceAll("`", "");

/** The index for AI agents (https://llmstxt.org), like the gateway's. */
export function llmsTxt(pages: Page[]): string {
  const links = pages.map(
    (page) => `- [${titleOf(page.markdown)}](${SITE}/docs/${page.name}.md): ${page.summary}`,
  );
  return [
    "# Calcine",
    "",
    "> Calcine runs language models on PCs with a Qualcomm NPU (Windows and Linux) and serves them on this machine through an OpenAI-compatible API, an Ollama-compatible API and a management API. Requests need an API key (`Authorization: Bearer calcine_…`). A running Calcine serves this documentation too, at http://127.0.0.1:18181/llms.txt.",
    "",
    `AI agents: start with the [using-calcine skill](${SITE}/skill/${SKILL_NAME}/SKILL.md): the workflow, a check for each step and what to do on each error. Install it with \`calcine-cli skill <skills folder>\`.`,
    "",
    "## Reference",
    "",
    ...links,
    "",
    "## Optional",
    "",
    `- [Everything in one file](${SITE}/llms-full.txt)`,
    "",
  ].join("\n");
}

export function llmsFull(pages: Page[]): string {
  return `${pages.map((page) => page.markdown.trimEnd()).join("\n\n---\n\n")}\n`;
}

const escapeHtml = (text: string) =>
  text.replace(
    /[&<>"]/g,
    (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[char] ?? char,
  );

/** A page as HTML, with links to other pages pointing at their HTML. */
export function pageHtml(page: Page, pages: Page[]): string {
  const title = titleOf(page.markdown);
  const names = new Set(pages.map((candidate) => candidate.name));
  const body = (marked.parse(page.markdown, { async: false }) as string).replace(
    /href="(?:\.\/)?([a-z]+)\.md(#[^"]*)?"/g,
    (link, name: string, anchor = "") => (names.has(name) ? `href="${name}.html${anchor}"` : link),
  );
  const nav = pages
    .map((candidate) => {
      const current = candidate.name === page.name ? ' aria-current="page"' : "";
      return `<a href="${candidate.name}.html"${current}>${escapeHtml(titleOf(candidate.markdown))}</a>`;
    })
    .join("\n          ");
  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>${escapeHtml(title)} · Calcine documentation</title>
    <meta name="description" content="${escapeHtml(page.summary)}." />
    <meta name="color-scheme" content="dark light" />
    <link rel="icon" href="../calcine.svg" type="image/svg+xml" />
    <link rel="canonical" href="${SITE}/docs/${page.name}.html" />
    <link rel="alternate" type="text/markdown" href="${page.name}.md" />
    <link rel="stylesheet" href="../style.css" />
    <link rel="stylesheet" href="docs.css" />
  </head>
  <body>
    <header class="nav">
      <div class="container nav-inner">
        <a class="brand" href="../" aria-label="Calcine home">
          <img src="../calcine.svg" alt="" width="28" height="28" />
          <span>Calcine</span>
        </a>
        <nav class="nav-links" aria-label="Sections">
          <a href="../#features">Features</a>
          <a href="index.html" aria-current="page">Docs</a>
          <a href="https://github.com/eraflo/Calcine">GitHub</a>
        </nav>
        <div class="nav-actions">
          <a class="btn btn-primary btn-sm" href="../#download">Download</a>
        </div>
      </div>
    </header>
    <main class="container docs">
      <aside class="docs-side">
        <p class="docs-kicker">Reference</p>
        <nav class="docs-nav" aria-label="Pages">
          ${nav}
        </nav>
        <p class="docs-agents">
          For AI agents: <a href="../llms.txt">llms.txt</a>,
          <a href="../llms-full.txt">llms-full.txt</a>, or
          <a href="${page.name}.md">this page in Markdown</a>.
        </p>
      </aside>
      <article class="docs-content">
${body}
      </article>
    </main>
  </body>
</html>
`;
}
