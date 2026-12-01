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
    skillHint:
      "Agents that use skills (Claude, Codex…) follow Calcine best with the using-calcine skill: the steps, a check for each, and what to do on each error. Install it in the agent's skills folder:",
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
    skillHint:
      "Les agents qui utilisent des skills (Claude, Codex…) suivent Calcine au mieux avec la skill using-calcine : les étapes, une vérification pour chacune et quoi faire à chaque erreur. Installez-la dans le dossier de skills de l'agent :",
    website: "Ouvrir sur le site",
  },
});
