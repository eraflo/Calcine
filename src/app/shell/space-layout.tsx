import { Space } from "@/components/calcine/layout/space";
import { useT } from "@/i18n";
import { messages } from "../messages";
import type { Space as SpaceItem } from "../navigation";

/** A space of the navigation: its title and tabs, named in the UI's language. */
export function SpaceLayout({ space }: { space: SpaceItem }) {
  const t = useT(messages);
  return (
    <Space
      title={t(space.label)}
      tabs={(space.tabs ?? []).map((tab) => ({ to: tab.to, label: t(tab.label) }))}
    />
  );
}
