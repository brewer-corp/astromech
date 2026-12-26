import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "powerplay",
  title: "Powerplay",
  summary: "Your Powerplay standing and merits from the journal",
  help: "powerplay.md",
  api: ["powerplay"],
  load: () => import("./View.svelte"),
};

export default manifest;
