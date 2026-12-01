import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { AppearanceCard } from "./components/appearance-card";
import { StartupCard } from "./components/startup-card";
import { UpdatesCard } from "./components/updates-card";
import { messages } from "./messages";

/** Settings › General: how Calcine looks, starts and updates. */
export function GeneralPage() {
  const t = useT(messages);
  return (
    <Page title={t("general")}>
      <AppearanceCard />
      <StartupCard />
      <UpdatesCard />
    </Page>
  );
}
