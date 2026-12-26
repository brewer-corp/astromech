import type { ModuleManifest } from "../../lib/modules";

// The id stays "engineering" so the old #/engineering route opens this page.
const manifest: ModuleManifest = {
  id: "engineering",
  title: "Ships",
  summary: "Your fleet, ship stats, and named loadouts to engineer, swap and strip any ship",
  help: "ships.md",
  api: ["engineering"],
  load: () => import("./View.svelte"),
  palette: async () => (await import("./palette")).default(),
};

export default manifest;
