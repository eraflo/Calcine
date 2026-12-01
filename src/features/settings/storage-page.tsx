import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { StorageCard } from "./components/storage-card";
import { messages } from "./messages";

/** Settings › Storage: where models are, and making room. */
export function StoragePage() {
  const t = useT(messages);
  return (
    <Page title={t("storage")}>
      <StorageCard />
    </Page>
  );
}
