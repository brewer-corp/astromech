import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "exobiology",
  title: "Biology",
  summary: "The system's biology ranked by value: genera, likely species and their worth, what others reported, and how far you are from your last sample",
  help: "exploration.md#biology",
  api: ["exobiology"],
  load: () => import("./View.svelte"),
};

export default manifest;
