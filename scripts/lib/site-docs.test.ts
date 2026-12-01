import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  llmsFull,
  llmsTxt,
  PAGES,
  type Page,
  pageHtml,
  SITE,
  skillFiles,
  withoutFrontMatter,
} from "./site-docs";

const pages: Page[] = PAGES.map((page) => {
  const source = readFileSync(`docs/api/${page.name}.md`, "utf8");
  return { ...page, source, markdown: withoutFrontMatter(source) };
});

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
    expect(index).toContain(`(${SITE}/skill/using-calcine/SKILL.md)`);
    expect(index).toContain(`- [Using Calcine](${SITE}/docs/agents.md): `);
    expect(llmsFull(pages)).toContain("# Command line: `calcine-cli`");
    expect(llmsFull(pages)).not.toContain("name: using-calcine");
  });

  it("publishes the skill as calcine-cli installs it", () => {
    const files = Object.fromEntries(skillFiles(pages));
    expect(Object.keys(files)).toEqual([
      "SKILL.md",
      "reference/index.md",
      "reference/openai.md",
      "reference/ollama.md",
      "reference/management.md",
      "reference/cli.md",
    ]);
    expect(files["SKILL.md"]).toMatch(/^---\r?\nname: using-calcine\r?\n/);
    expect(files["SKILL.md"]).toContain("[openai.md](reference/openai.md)");
    expect(files["SKILL.md"]).toContain("(#download-a-model)");
    expect(files["reference/index.md"]).toContain("](../SKILL.md)");
  });
});
