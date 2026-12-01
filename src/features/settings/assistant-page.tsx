import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { BatteryCard } from "./components/battery";
import { DictationCard } from "./components/dictation-card";
import { QuickAskCard } from "./components/quick-ask-card";
import { messages } from "./messages";

/** Settings › Assistant: quick questions, dictation and the battery saver. */
export function AssistantPage() {
  const t = useT(messages);
  return (
    <Page title={t("assistant")}>
      <QuickAskCard />
      <DictationCard />
      <BatteryCard />
    </Page>
  );
}
