import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "diagnostics",
  title: "Diagnostics",
  summary: "What astromech sees, logs, Save diagnostics",
  help: "settings.md#diagnostics",
  api: ["core"],
  load: () => import("./View.svelte"),
};

export default manifest;
