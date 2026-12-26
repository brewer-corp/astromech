import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "datasharing",
  title: "Data sharing",
  summary: "Share what you see in game with EDDN, and your journal with EDSM",
  help: "data-sharing.md",
  api: ["core"],
  load: () => import("./View.svelte"),
};

export default manifest;
