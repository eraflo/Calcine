/**
 * The API and CLI reference, `docs/api/*.md` at the repository's root: the
 * same pages the gateway serves (`/llms.txt`) and `calcine-cli docs` prints.
 */

const files = import.meta.glob<string>("/docs/api/*.md", {
  query: "?raw",
  import: "default",
  eager: true,
});

/** In reading order, as in `calcine-gateway/src/docs.rs`. */
export const PAGE_NAMES = ["index", "openai", "ollama", "management", "cli", "agents"] as const;
export type PageName = (typeof PAGE_NAMES)[number];

export type DocPage = { name: PageName; title: string; markdown: string };

/** The address the pages are written with. */
export const WRITTEN_BASE = "http://127.0.0.1:18181";

/** A page without its front matter (the skill's `name` and `description`). */
export function withoutFrontMatter(markdown: string): string {
  return markdown.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n\s*/, "");
}

export const DOC_PAGES: DocPage[] = PAGE_NAMES.map((name) => {
  const markdown = withoutFrontMatter(files[`/docs/api/${name}.md`] ?? "");
  const title = (/^# (.+)$/m.exec(markdown)?.[1] ?? name).replaceAll("`", "");
  return { name, title, markdown };
});

/** `markdown` for the API at `base` (the port can be changed). */
export function at(markdown: string, base: string): string {
  return markdown.replaceAll(WRITTEN_BASE, base.replace(/\/+$/, ""));
}

/** Every page, one after the other, like `/llms-full.txt`. */
export function fullText(base: string): string {
  return `${DOC_PAGES.map((page) => at(page.markdown, base).trimEnd()).join("\n\n---\n\n")}\n`;
}

/** The page a link points to (`openai.md`, `./cli.md#keys`), if it's one. */
export function pageOfLink(href: string | undefined): PageName | null {
  const name = /^(?:\.\/)?([a-z]+)\.md(?:#.*)?$/.exec(href ?? "")?.[1];
  return PAGE_NAMES.find((page) => page === name) ?? null;
}

/** The API's address from the gateway's base URL (`…/v1`). */
export function apiBase(baseUrl: string | undefined): string {
  return baseUrl ? baseUrl.replace(/\/v1\/?$/, "") : WRITTEN_BASE;
}
