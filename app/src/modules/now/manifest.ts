import type { ModuleManifest } from "../../lib/modules";

const manifest: ModuleManifest = {
  id: "now",
  title: "Now",
  summary: "What you are doing: the station and its services, or the system; the route and the loadouts you are working on; what the hold would fetch, this session, Powerplay and a mining run",
  help: "now.md",
  api: ["history", "trade", "core"],
  load: () => import("./View.svelte"),
};

export default manifest;
