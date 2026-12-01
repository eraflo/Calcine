import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { AliasesCard } from "./components/config/aliases";
import { LocalApiCard } from "./components/config/local-api-card";
import { NetworkCard } from "./components/config/network-card";
import { LoadingCard } from "./components/loading-card";
import { messages } from "./messages";

/** API › Configuration: where apps reach the API, and how models load. */
export function ConfigPage() {
  const t = useT(messages);
  return (
    <Page title={t("configTitle")} description={t("configDescription")}>
      <LocalApiCard />
      <LoadingCard />
      <AliasesCard />
      <NetworkCard />
    </Page>
  );
}
