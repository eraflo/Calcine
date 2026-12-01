import { Languages, Monitor, Moon, Sun } from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { SegmentedControl } from "@/components/ui/segmented-control";
import { Switch } from "@/components/ui/switch";
import { type LanguagePreference, useLanguage, useT } from "@/i18n";
import { isWindows } from "@/lib/platform";
import { useTheme } from "@/stores/theme";
import { messages } from "../messages";
import { Row } from "./row";

/** Theme, Mica and language. */
export function AppearanceCard() {
  const t = useT(messages);
  const { theme, setTheme, mica, setMica } = useTheme();
  const { preference, setPreference } = useLanguage();
  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("appearance")}</CardTitle>
        <CardDescription>{t("appearanceHint")}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <Row label={t("theme")}>
          <SegmentedControl
            name="theme"
            label={t("theme")}
            value={theme}
            onChange={setTheme}
            options={[
              { value: "dark", label: t("dark"), icon: Moon },
              { value: "light", label: t("light"), icon: Sun },
              { value: "system", label: t("system"), icon: Monitor },
            ]}
          />
        </Row>
        {isWindows && (
          <Row label={t("mica")} hint={t("micaHint")}>
            <Switch checked={mica} onCheckedChange={setMica} aria-label={t("mica")} />
          </Row>
        )}
        <Row label={t("language")} hint={t("languageHint")}>
          <SegmentedControl<LanguagePreference>
            name="language"
            label={t("language")}
            value={preference}
            onChange={setPreference}
            options={[
              { value: "en", label: "English" },
              { value: "fr", label: "Français" },
              { value: "system", label: t("system"), icon: Languages },
            ]}
          />
        </Row>
      </CardContent>
    </Card>
  );
}
