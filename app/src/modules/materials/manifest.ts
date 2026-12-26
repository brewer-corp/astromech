import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "materials",
  title: "Materials",
  summary: "Engineering materials as the traders show them and where each comes from, with links to the Raw sites and Faction states finders, and your on-foot inventory",
  help: "materials.md",
  api: ["materials", "odyssey"],
  load: () => import("./View.svelte"),
  palette: async () => (await import("./palette")).default(),
};

export default manifest;
