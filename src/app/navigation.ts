import type { LucideIcon } from "lucide-react";
import { Gauge, Library, MessagesSquare, Server, Settings } from "lucide-react";
import type { messages } from "./messages";

type Label = keyof (typeof messages)["en"];

export type Tab = { to: string; label: Label };

/** A part of the app: a page, or tabs (the first opens by default). */
export type Space = { to: string; label: Label; icon: LucideIcon; tabs?: readonly Tab[] };

/**
 * The app's parts, in the sidebar and the command palette. A space with
 * tabs gets a layout route and a route per tab in `router.tsx`; name
 * everything in `messages.ts`.
 */
export const mainNavigation = [
  { to: "/chat", label: "nav_chat", icon: MessagesSquare },
  {
    to: "/models",
    label: "nav_models",
    icon: Library,
    tabs: [
      { to: "/models/installed", label: "tab_installed" },
      { to: "/models/discover", label: "tab_discover" },
    ],
  },
  {
    to: "/api",
    label: "nav_api",
    icon: Server,
    tabs: [
      { to: "/api/connect", label: "tab_connect" },
      { to: "/api/activity", label: "tab_activity" },
      { to: "/api/config", label: "tab_config" },
      { to: "/api/docs", label: "tab_docs" },
    ],
  },
  {
    to: "/performance",
    label: "nav_performance",
    icon: Gauge,
    tabs: [
      { to: "/performance/hardware", label: "tab_hardware" },
      { to: "/performance/benchmark", label: "tab_benchmark" },
      { to: "/performance/energy", label: "tab_energy" },
    ],
  },
] as const satisfies readonly Space[];

export const settingsNavigation = {
  to: "/settings",
  label: "nav_settings",
  icon: Settings,
  tabs: [
    { to: "/settings/general", label: "tab_general" },
    { to: "/settings/assistant", label: "tab_assistant" },
    { to: "/settings/storage", label: "tab_storage" },
    { to: "/settings/about", label: "tab_about" },
  ],
} as const satisfies Space;

export const allNavigation: readonly Space[] = [...mainNavigation, settingsNavigation];

/** Where the pages were before spaces had tabs: old links keep working. */
export const MOVED: Readonly<Record<string, string>> = {
  "/library": "/models/installed",
  "/discover": "/models/discover",
  "/server": "/api/connect",
  "/activity": "/api/activity",
  "/docs": "/api/docs",
  "/hardware": "/performance/hardware",
  "/benchmark": "/performance/benchmark",
};
