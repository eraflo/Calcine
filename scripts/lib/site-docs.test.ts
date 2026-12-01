import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { llmsFull, llmsTxt, PAGES, type Page, pageHtml, SITE } from "./site-docs";

const pages: Page[] = PAGES.map((page) => ({
  ...page,
  markdown: readFileSync(`docs/api/${page.name}.md`, "utf8"),
}));

describe("the website's documentation", () => {
  it("covers every page, in the gateway's order", () => {
    const files = readdirSync("docs/api").map((file) => file.replace(/\.md$/, ""));
    expect([...files].sort()).toEqual(PAGES.map((page) => page.name).sort());
    const gateway = readFileSync("crates/calcine-gateway/src/docs.rs", "utf8");
    const order = [...gateway.matchAll(/name: "([a-z]+)"/g)].map((match) => match[1]);
    expect(order).toEqual(PAGES.map((page) => page.name));
    const app = readFileSync("src/features/docs/lib/pages.ts", "utf8");
    const names = /PAGE_NAMES = \[([^\]]+)\]/.exec(app)?.[1] ?? "";
    expect([...names.matchAll(/"([a-z]+)"/g)].map((match) => match[1])).toEqual(order);
  });

  it("links pages to each other as HTML", () => {
    const html = pageHtml(pages[0] as Page, pages);
    expect(html).toContain("<title>Calcine API · Calcine documentation</title>");
    expect(html).toContain('href="openai.html"');
    // The Markdown is offered on purpose, for agents; links between pages are HTML.
    expect(html).not.toContain('href="openai.md"');
    expect(html).toContain('<a href="index.md">this page in Markdown</a>');
    expect(html).toContain('<a href="index.html" aria-current="page">Calcine API</a>');
  });

  it("gives agents an index and everything in one file", () => {
    const index = llmsTxt(pages);
    expect(index.startsWith("# Calcine\n\n> ")).toBe(true);
    expect(index).toContain(
      `- [For AI agents](${SITE}/docs/agents.md): Step by step, for AI agents`,
    );
    expect(llmsFull(pages)).toContain("# Command line: `calcine-cli`");
  });
});
