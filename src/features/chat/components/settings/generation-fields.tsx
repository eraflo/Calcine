import { Field } from "@/components/ui/field";
import { SegmentedControl } from "@/components/ui/segmented-control";
import { Switch } from "@/components/ui/switch";
import { useT } from "@/i18n";
import { activePreset, PRESETS, type Preset } from "../../lib/request";
import { useChat } from "../../store";
import { settingsMessages as messages } from "./messages";

/** Thinking and style: what's changed most often. */
export function GenerationFields() {
  const t = useT(messages);
  const settings = useChat((state) => state.settings);
  const setSettings = useChat((state) => state.setSettings);
  const preset = activePreset(settings);
  return (
    <>
      <div className="flex items-center justify-between gap-3">
        <label htmlFor="thinking" className="flex flex-col">
          <span className="text-xs font-medium text-muted-foreground">{t("thinkingLabel")}</span>
          <span className="text-[11px] text-muted-foreground">{t("thinkingHint")}</span>
        </label>
        <Switch
          id="thinking"
          checked={settings.think}
          onCheckedChange={(think) => setSettings({ think })}
        />
      </div>

      <Field label={t("style")} hint={t("styleHint")}>
        <SegmentedControl<Preset>
          name="preset"
          label={t("style")}
          value={preset}
          onChange={(name) => setSettings(PRESETS[name])}
          options={(Object.keys(PRESETS) as Preset[]).map((name) => ({
            value: name,
            label: t(`preset_${name}`),
          }))}
          className="w-full"
        />
      </Field>
    </>
  );
}
