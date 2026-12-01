import type * as React from "react";
import { useContext } from "react";
import { cn } from "@/lib/utils";
import { InSpace } from "./space";

/**
 * Standard page frame: title row plus content. In a space (a page among
 * tabs), the space shows the title: the page keeps its description and
 * actions, and names itself for screen readers.
 */
export function Page({
  title,
  description,
  actions,
  children,
}: {
  title: string;
  description?: React.ReactNode;
  actions?: React.ReactNode;
  children: React.ReactNode;
}) {
  const inSpace = useContext(InSpace);
  return (
    <div
      className={cn(
        "mx-auto flex w-full max-w-5xl flex-col gap-6 px-8",
        inSpace ? "pt-5 pb-6" : "py-6",
      )}
    >
      {inSpace ? (
        <>
          <h2 className="sr-only">{title}</h2>
          {(description || actions) && (
            <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
              {description && <p className="text-sm text-muted-foreground">{description}</p>}
              {actions && <div className="ml-auto flex items-center gap-2">{actions}</div>}
            </div>
          )}
        </>
      ) : (
        <header className="flex items-end justify-between gap-4">
          <div className="flex flex-col gap-1">
            <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
            {description && <p className="text-sm text-muted-foreground">{description}</p>}
          </div>
          {actions && <div className="flex items-center gap-2">{actions}</div>}
        </header>
      )}
      {children}
    </div>
  );
}
