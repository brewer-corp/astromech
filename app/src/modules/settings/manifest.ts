import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "settings",
  title: "General",
  summary: "Start with Windows, push-to-talk, speech models, updates",
  help: "settings.md#general",
  api: [],
  load: () => import("./View.svelte"),
};

export default manifest;
