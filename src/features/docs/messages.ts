import { defineMessages } from "@/i18n";

export const messages = defineMessages({
  en: {
    title: "Documentation",
    description:
      "The reference for Calcine's API and calcine-cli, for people and AI agents. The same pages are served by Calcine and published on the website.",
    pages: "Pages",
    agents: "For AI agents",
    agentsHint:
      "Give an agent this address: it lists every page, without an API key. Or paste everything at once.",
    copyAll: "Copy everything",
    cliHint: "In a terminal:",
    website: "Open on the website",
  },
  fr: {
    title: "Documentation",
    description:
      "La référence de l'API de Calcine et de calcine-cli, pour les humains comme pour les agents IA. Les mêmes pages sont servies par Calcine et publiées sur le site. Elles sont en anglais.",
    pages: "Pages",
    agents: "Pour les agents IA",
    agentsHint:
      "Donnez cette adresse à un agent : elle liste toutes les pages, sans clé d'API. Ou collez tout d'un coup.",
    copyAll: "Tout copier",
    cliHint: "Dans un terminal :",
    website: "Ouvrir sur le site",
  },
});
