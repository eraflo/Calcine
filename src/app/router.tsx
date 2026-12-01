import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
  redirect,
} from "@tanstack/react-router";
import type { ReactNode } from "react";
import { ActivityPage } from "@/features/activity/activity-page";
import { BenchmarkPage } from "@/features/benchmark/benchmark-page";
import { EnergyPage } from "@/features/benchmark/energy-page";
import { ChatPage } from "@/features/chat/chat-page";
import { DiscoverPage } from "@/features/discover/discover-page";
import { DocsPage } from "@/features/docs/docs-page";
import { HardwarePage } from "@/features/hardware/hardware-page";
import { LibraryPage } from "@/features/library/library-page";
import { ConfigPage } from "@/features/server/config-page";
import { ConnectPage } from "@/features/server/connect-page";
import { AboutPage } from "@/features/settings/about-page";
import { AssistantPage } from "@/features/settings/assistant-page";
import { GeneralPage } from "@/features/settings/general-page";
import { StoragePage } from "@/features/settings/storage-page";
import { WelcomePage } from "@/features/welcome/welcome-page";
import { isOnboarded } from "@/stores/onboarding";
import { MOVED, mainNavigation, type Space, settingsNavigation } from "./navigation";
import { AppShell } from "./shell/app-shell";
import { SpaceLayout } from "./shell/space-layout";

const rootRoute = createRootRoute({ component: AppShell });

/** A top-level page. Generic so each path stays a literal type for typed links. */
const page = <TPath extends string>(path: TPath, component: () => ReactNode) =>
  createRoute({ getParentRoute: () => rootRoute, path, component });

/** A space with tabs: its layout (title and tabs), opening on its first tab. */
const space = <TPath extends string>(path: TPath, item: Space) => {
  const layout = createRoute({
    getParentRoute: () => rootRoute,
    path,
    component: () => <SpaceLayout space={item} />,
  });
  const first = item.tabs?.[0]?.to ?? "/";
  const index = createRoute({
    getParentRoute: () => layout,
    path: "/",
    beforeLoad: () => {
      throw redirect({ to: first });
    },
  });
  /** One of its tabs. */
  const tab = <TTab extends string>(tabPath: TTab, component: () => ReactNode) =>
    createRoute({ getParentRoute: () => layout, path: tabPath, component });
  return { layout, index, tab };
};

const [, modelsItem, apiItem, performanceItem] = mainNavigation;
const models = space("/models", modelsItem);
const api = space("/api", apiItem);
const performance = space("/performance", performanceItem);
const settings = space("/settings", settingsNavigation);

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/",
  beforeLoad: () => {
    throw redirect({ to: isOnboarded() ? "/models/installed" : "/welcome" });
  },
});

/** The pages' addresses before spaces had tabs, sent to where they are now. */
const moved = Object.entries(MOVED).map(([from, to]) =>
  createRoute({
    getParentRoute: () => rootRoute,
    path: from,
    beforeLoad: () => {
      throw redirect({ to });
    },
  }),
);

const routeTree = rootRoute.addChildren([
  indexRoute,
  page("/chat", ChatPage),
  models.layout.addChildren([
    models.index,
    models.tab("installed", LibraryPage),
    models.tab("discover", DiscoverPage),
  ]),
  api.layout.addChildren([
    api.index,
    api.tab("connect", ConnectPage),
    api.tab("activity", ActivityPage),
    api.tab("config", ConfigPage),
    api.tab("docs", DocsPage),
  ]),
  performance.layout.addChildren([
    performance.index,
    performance.tab("hardware", HardwarePage),
    performance.tab("benchmark", BenchmarkPage),
    performance.tab("energy", EnergyPage),
  ]),
  settings.layout.addChildren([
    settings.index,
    settings.tab("general", GeneralPage),
    settings.tab("assistant", AssistantPage),
    settings.tab("storage", StoragePage),
    settings.tab("about", AboutPage),
  ]),
  page("/welcome", WelcomePage),
  ...moved,
]);

export const router = createRouter({
  routeTree,
  // A desktop app has no server to rewrite deep links: hash routing always resolves.
  history: createHashHistory(),
  defaultPreload: "intent",
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
