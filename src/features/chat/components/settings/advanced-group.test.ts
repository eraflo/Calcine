import { describe, expect, it } from "vitest";
import { DEFAULT_SETTINGS, PRESETS } from "../../lib/request";
import { advancedChanged } from "./advanced-group";

describe("advancedChanged", () => {
  it("ignores what's set outside Advanced", () => {
    expect(advancedChanged(DEFAULT_SETTINGS)).toBe(false);
    expect(
      advancedChanged({
        ...DEFAULT_SETTINGS,
        ...PRESETS.creative,
        think: !DEFAULT_SETTINGS.think,
        systemPrompt: "Be brief.",
      }),
    ).toBe(false);
  });

  it("notices a change under Advanced", () => {
    expect(advancedChanged({ ...DEFAULT_SETTINGS, maxTokens: 64 })).toBe(true);
    expect(advancedChanged({ ...DEFAULT_SETTINGS, stop: ["END"] })).toBe(true);
  });
});
