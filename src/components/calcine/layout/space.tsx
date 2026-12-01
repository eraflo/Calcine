import { Link, Outlet } from "@tanstack/react-router";
import { createContext } from "react";

/** Inside a space, a page shows under the space's title and tabs. */
export const InSpace = createContext(false);

export type SpaceTab = { to: string; label: string };

/**
 * A part of the app with tabs: its title, a tab per page (each with its own
 * address, so links, the palette and Back work), and the open page below.
 */
export function Space({ title, tabs }: { title: string; tabs: readonly SpaceTab[] }) {
  return (
    <div className="flex flex-col">
      <header className="mx-auto w-full max-w-5xl px-8 pt-6">
        <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
        <nav
          aria-label={title}
          className="mt-4 flex gap-5 overflow-x-auto overflow-y-hidden border-b"
        >
          {tabs.map((tab) => (
            <Link
              key={tab.to}
              to={tab.to}
              className="-mb-px shrink-0 border-b-2 border-transparent px-0.5 pb-2 text-sm font-medium whitespace-nowrap text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:text-foreground [&.active]:border-primary [&.active]:text-foreground"
            >
              {tab.label}
            </Link>
          ))}
        </nav>
      </header>
      <InSpace.Provider value={true}>
        <Outlet />
      </InSpace.Provider>
    </div>
  );
}
