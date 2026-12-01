import { describe, expect, it } from "vitest";
import { apiBase, at, DOC_PAGES, fullText, pageOfLink } from "./pages";

describe("the reference", () => {
  it("has every page, with a title, and links between them resolve", () => {
    expect(DOC_PAGES.map((page) => page.name)).toEqual([
      "index",
      "openai",
      "ollama",
      "management",
      "cli",
      "agents",
    ]);
    for (const page of DOC_PAGES) {
      expect(page.markdown.length, page.name).toBeGreaterThan(200);
      expect(page.title, page.name).not.toBe(page.name);
      for (const [, target] of page.markdown.matchAll(/\]\(([^)]+\.md[^)]*)\)/g)) {
        expect(pageOfLink(target), `${page.name} → ${target}`).not.toBeNull();
      }
    }
  });

  it("is written for the port in use", () => {
    expect(apiBase("http://127.0.0.1:18190/v1")).toBe("http://127.0.0.1:18190");
    expect(at("see http://127.0.0.1:18181/v1", "http://127.0.0.1:18190/")).toBe(
      "see http://127.0.0.1:18190/v1",
    );
    const full = fullText("http://127.0.0.1:18190");
    expect(full).toContain("# Using Calcine");
    expect(full).not.toContain("name: using-calcine");
    expect(full).not.toContain("18181/");
  });

  it("knows links to its pages", () => {
    expect(pageOfLink("cli.md")).toBe("cli");
    expect(pageOfLink("./openai.md#extra-parameters")).toBe("openai");
    expect(pageOfLink("https://example.com/cli.md")).toBeNull();
    expect(pageOfLink("nothing.md")).toBeNull();
  });
});
