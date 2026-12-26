import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "unlocks",
  title: "Engineers",
  summary: "How to unlock every ship and suit engineer, as a tech tree with your progress and what to do next",
  help: "engineering.md#engineers",
  api: ["engineering", "odyssey"],
  load: () => import("./View.svelte"),
};

export default manifest;
