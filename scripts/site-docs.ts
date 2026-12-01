/**
 * Write the website's documentation from `docs/api/*.md`:
 *
 *   bun scripts/site-docs.ts
 *
 * - `site/docs/<page>.html` for people (`index.html` first),
 * - `site/docs/<page>.md`, `site/llms.txt`, `site/llms-full.txt` and the
 *   `using-calcine` skill in `site/skill/` for AI agents.
 *
 * The Pages workflow runs it before publishing; the files aren't committed.
 */
import { mkdir } from "node:fs/promises";
import {
  llmsFull,
  llmsTxt,
  PAGES,
  type Page,
  pageHtml,
  SKILL_NAME,
  skillFiles,
  withoutFrontMatter,
} from "./lib/site-docs";

const pages: Page[] = await Promise.all(
  PAGES.map(async (page) => {
    const source = await Bun.file(`docs/api/${page.name}.md`).text();
    return { ...page, source, markdown: withoutFrontMatter(source) };
  }),
);

await mkdir("site/docs", { recursive: true });
await Bun.write("site/docs/docs.css", Bun.file("scripts/site-docs.css"));
for (const page of pages) {
  await Bun.write(`site/docs/${page.name}.html`, pageHtml(page, pages));
  await Bun.write(`site/docs/${page.name}.md`, page.markdown);
}
for (const [path, text] of skillFiles(pages)) {
  await Bun.write(`site/skill/${SKILL_NAME}/${path}`, text);
}
await Bun.write("site/llms.txt", llmsTxt(pages));
await Bun.write("site/llms-full.txt", llmsFull(pages));
console.log(`Wrote ${pages.length} pages to site/docs, site/llms.txt and site/llms-full.txt.`);
