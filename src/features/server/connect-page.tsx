import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { ConnectCard } from "./components/connect-card";
import { KeysCard } from "./components/keys-card";
import { StatusCard } from "./components/status-card";
import { messages } from "./messages";

/** API › Connect: is it running, how apps connect, and their keys. */
export function ConnectPage() {
  const t = useT(messages);
  return (
    <Page title={t("connectPageTitle")} description={t("description")}>
      <StatusCard />
      <ConnectCard />
      <KeysCard />
    </Page>
  );
}
