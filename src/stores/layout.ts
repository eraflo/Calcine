import { create } from "zustand";
import { persist } from "zustand/middleware";

type LayoutState = {
  /** The navigation shows icons only. */
  sidebarCollapsed: boolean;
  /** The chat's conversation list is hidden. */
  conversationsHidden: boolean;
  /** The chat's advanced settings are unfolded. */
  chatAdvancedOpen: boolean;
  toggleSidebar: () => void;
  toggleConversations: () => void;
  setChatAdvancedOpen: (open: boolean) => void;
};

/** Which side panels are folded away, persisted per user. */
export const useLayout = create<LayoutState>()(
  persist(
    (set) => ({
      sidebarCollapsed: false,
      conversationsHidden: false,
      chatAdvancedOpen: false,
      toggleSidebar: () => set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),
      toggleConversations: () =>
        set((state) => ({ conversationsHidden: !state.conversationsHidden })),
      setChatAdvancedOpen: (chatAdvancedOpen) => set({ chatAdvancedOpen }),
    }),
    { name: "calcine.layout" },
  ),
);
