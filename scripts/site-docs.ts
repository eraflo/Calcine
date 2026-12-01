/**
 * Write the website's documentation from `docs/api/*.md`:
 *
 *   bun scripts/site-docs.ts
 *
 * - `site/docs/<page>.html` for people (`index.html` first),
 * - `site/docs/<page>.md`, `site/llms.txt` and `site/llms-full.txt` for AI agents.
 *
 * The Pages workflow runs it before publishing; the files aren't committed.
 */
import { mkdir } from "node:fs/promises";
import { llmsFull, llmsTxt, PAGES, type Page, pageHtml } from "./lib/site-docs";

const pages: Page[] = await Promise.all(
  PAGES.map(async (page) => ({
    ...page,
    markdown: await Bun.file(`docs/api/${page.name}.md`).text(),
  })),
);

await mkdir("site/docs", { recursive: true });
await Bun.write("site/docs/docs.css", Bun.file("scripts/site-docs.css"));
for (const page of pages) {
  await Bun.write(`site/docs/${page.name}.html`, pageHtml(page, pages));
  await Bun.write(`site/docs/${page.name}.md`, page.markdown);
}
await Bun.write("site/llms.txt", llmsTxt(pages));
await Bun.write("site/llms-full.txt", llmsFull(pages));
console.log(`Wrote ${pages.length} pages to site/docs, site/llms.txt and site/llms-full.txt.`);
