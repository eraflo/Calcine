import { Page } from "@/components/calcine/layout/page";
import { useT } from "@/i18n";
import { AboutCard } from "./components/about-card";
import { messages } from "./messages";

/** Settings › About. */
export function AboutPage() {
  const t = useT(messages);
  return (
    <Page title={t("about")}>
      <AboutCard />
    </Page>
  );
}
