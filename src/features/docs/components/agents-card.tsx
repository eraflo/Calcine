import { Bot } from "lucide-react";
import { CopyButton } from "@/components/calcine/actions/copy-button";
import { useT } from "@/i18n";
import { fullText } from "../lib/pages";
import { messages } from "../messages";

/** Installs the skill where Claude Code looks; other agents have their own folder. */
const SKILL_COMMAND = "calcine-cli skill ~/.claude/skills";

/** Where an AI agent finds the documentation, the skill, and all of it to paste. */
export function AgentsCard({ base }: { base: string }) {
  const t = useT(messages);
  const index = `${base}/llms.txt`;
  return (
    <section className="flex flex-col gap-3 rounded-lg border bg-card p-4">
      <div className="flex items-center gap-2">
        <Bot className="size-4 text-primary" />
        <h2 className="text-sm font-medium">{t("agents")}</h2>
      </div>
      <p className="text-xs text-muted-foreground">{t("agentsHint")}</p>
      <div className="flex flex-wrap items-center gap-2">
        <code className="flex h-8 min-w-0 items-center rounded-md border bg-background px-2.5 font-mono text-xs">
          <span className="truncate">{index}</span>
        </code>
        <CopyButton value={index} className="size-8" />
        <CopyButton value={fullText(base)} label={t("copyAll")} className="ml-auto" />
      </div>
      <div className="flex flex-col gap-1.5 border-t pt-3">
        <p className="text-xs text-muted-foreground">{t("skillHint")}</p>
        <div className="flex flex-wrap items-center gap-2">
          <code className="flex h-8 min-w-0 items-center rounded-md border bg-background px-2.5 font-mono text-xs">
            <span className="truncate">{SKILL_COMMAND}</span>
          </code>
          <CopyButton value={SKILL_COMMAND} className="size-8" />
        </div>
      </div>
    </section>
  );
}
