import { Field, Input } from "@/components/ui/field";
import { useT } from "@/i18n";
import { formatNumber } from "@/lib/format";
import { clamp } from "../../lib/inputs";
import { useChat } from "../../store";
import { settingsMessages as messages } from "./messages";
import { Value } from "./value";

/** Temperature (the style sets it too) and the longest reply. */
export function TuningFields() {
  const t = useT(messages);
  const settings = useChat((state) => state.settings);
  const setSettings = useChat((state) => state.setSettings);
  return (
    <>
      <Field
        label={t("temperature")}
        htmlFor="temperature"
        aside={<Value>{formatNumber(settings.temperature, 1)}</Value>}
      >
        <input
          id="temperature"
          type="range"
          min={0}
          max={2}
          step={0.1}
          value={settings.temperature}
          onChange={(event) => setSettings({ temperature: Number(event.target.value) })}
          className="accent-[var(--primary)]"
        />
      </Field>

      <Field label={t("maxTokens")} htmlFor="max-tokens" hint={t("maxTokensHint")}>
        <Input
          id="max-tokens"
          type="number"
          min={16}
          max={8192}
          step={16}
          value={settings.maxTokens}
          onChange={(event) =>
            setSettings({ maxTokens: clamp(Number(event.target.value), 16, 8192) })
          }
        />
      </Field>
    </>
  );
}
