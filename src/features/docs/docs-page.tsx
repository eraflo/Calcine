import { useQuery } from "@tanstack/react-query";
import { ExternalLink } from "lucide-react";
import { useRef, useState } from "react";
import { Page } from "@/components/calcine/layout/page";
import { Button } from "@/components/ui/button";
import { gatewayQuery } from "@/features/server/api";
import { useT } from "@/i18n";
import { commands } from "@/lib/api";
import { cn } from "@/lib/utils";
import { AgentsCard } from "./components/agents-card";
import { DocMarkdown } from "./components/doc-markdown";
import { apiBase, at, DOC_PAGES, type PageName } from "./lib/pages";
import { messages } from "./messages";

const WEBSITE = "https://eraflo.github.io/Calcine/docs/";

/** The API and CLI reference, as served by Calcine and the website. */
export function DocsPage() {
  const t = useT(messages);
  const { data: gateway } = useQuery(gatewayQuery);
  const base = apiBase(gateway?.baseUrl);
  const [current, setCurrent] = useState<PageName>("index");
  const top = useRef<HTMLDivElement>(null);
  const page = DOC_PAGES.find((candidate) => candidate.name === current) ?? DOC_PAGES[0];
  const open = (name: PageName) => {
    setCurrent(name);
    top.current?.scrollIntoView({ block: "start" });
  };

  return (
    <Page
      title={t("title")}
      description={t("description")}
      actions={
        <Button
          variant="secondary"
          size="sm"
          onClick={() => void commands.openUrl(`${WEBSITE}${current}.html`)}
        >
          <ExternalLink />
          {t("website")}
        </Button>
      }
    >
      <AgentsCard base={base} />
      <div ref={top} className="grid scroll-mt-4 gap-6 md:grid-cols-[11rem_minmax(0,1fr)]">
        <nav
          aria-label={t("pages")}
          className="flex flex-col gap-0.5 md:sticky md:top-4 md:self-start"
        >
          {DOC_PAGES.map((candidate) => (
            <button
              key={candidate.name}
              type="button"
              onClick={() => open(candidate.name)}
              aria-current={candidate.name === current ? "page" : undefined}
              className={cn(
                "rounded-md px-2.5 py-1.5 text-left text-[13px] transition-colors",
                candidate.name === current
                  ? "bg-accent font-medium text-foreground"
                  : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
              )}
            >
              {candidate.title}
            </button>
          ))}
        </nav>
        {page && (
          <article className="min-w-0 rounded-lg border bg-card px-6 py-5">
            <DocMarkdown markdown={at(page.markdown, base)} onOpenPage={open} />
          </article>
        )}
      </div>
    </Page>
  );
}
