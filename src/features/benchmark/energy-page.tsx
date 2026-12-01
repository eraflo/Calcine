import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { EnergyCard } from "./components/energy-card";
import { messages } from "./messages";

/** Performance › Energy: a model's speed and draw in each power mode. */
export function EnergyPage() {
  const t = useT(messages);
  return (
    <Page title={t("energyTitle")}>
      <EnergyCard />
    </Page>
  );
}
