import * as Collapsible from "@radix-ui/react-collapsible";
import { ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import { useT } from "@/i18n";
import { cn } from "@/lib/utils";
import { useLayout } from "@/stores/layout";
import { type ChatSettings, DEFAULT_SETTINGS, PRESETS } from "../../lib/request";
import { useChat } from "../../store";
import { settingsMessages as messages } from "./messages";

/** Set outside Advanced: the system prompt, thinking, and the style's values. */
const VISIBLE = new Set<string>([
  "systemPrompt",
  "think",
  ...Object.values(PRESETS).flatMap((preset) => Object.keys(preset)),
]);

/** Whether a setting under Advanced differs from its default. */
export function advancedChanged(settings: ChatSettings): boolean {
  return (Object.keys(DEFAULT_SETTINGS) as (keyof ChatSettings)[]).some(
    (key) =>
      !VISIBLE.has(key) && JSON.stringify(settings[key]) !== JSON.stringify(DEFAULT_SETTINGS[key]),
  );
}

/** Everything but the essentials, folded away; a dot says something there was changed. */
export function AdvancedGroup({ children }: { children: ReactNode }) {
  const t = useT(messages);
  const open = useLayout((state) => state.chatAdvancedOpen);
  const setOpen = useLayout((state) => state.setChatAdvancedOpen);
  const changed = useChat((state) => advancedChanged(state.settings));
  return (
    <Collapsible.Root open={open} onOpenChange={setOpen} className="flex flex-col gap-5">
      <Collapsible.Trigger className="flex items-center gap-1.5 border-t pt-4 text-xs font-semibold tracking-wide text-muted-foreground uppercase hover:text-foreground">
        <ChevronRight className={cn("size-3.5 transition-transform", open && "rotate-90")} />
        {t("advanced")}
        {changed && (
          <span className="ml-1 size-1.5 rounded-full bg-primary" title={t("customized")} />
        )}
      </Collapsible.Trigger>
      <Collapsible.Content className="flex flex-col gap-5">{children}</Collapsible.Content>
    </Collapsible.Root>
  );
}
