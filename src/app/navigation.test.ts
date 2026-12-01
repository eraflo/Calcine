import { describe, expect, it } from "vitest";
import { allNavigation, MOVED } from "./navigation";
import { router } from "./router";

const routes = Object.keys(router.routesByPath);

describe("navigation", () => {
  it("has a page for every space and tab", () => {
    for (const space of allNavigation) {
      expect(routes, space.to).toContain(space.to);
      for (const tab of space.tabs ?? []) expect(routes, tab.to).toContain(tab.to);
    }
  });

  it("sends the old addresses to pages that exist", () => {
    for (const [from, to] of Object.entries(MOVED)) {
      expect(routes, from).toContain(from);
      expect(routes, `${from} → ${to}`).toContain(to);
    }
  });
});
