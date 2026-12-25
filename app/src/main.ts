import { mount } from "svelte";
import App from "./App.svelte";
import "./design/tokens.css";
import { bridged, inTauri, shelled } from "./lib/transport";
import { hydrateWindowState } from "./lib/windowState.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("#app missing");

// A preview build (scripts/preview-publish) opens on its page: an artifact link can't carry one.
const start = import.meta.env.VITE_PREVIEW_PAGE;
if (start && !location.hash) history.replaceState(null, "", `#/${start}`);

// Design mockups (docs/V1-DESIGN.md §3) live at #/mockup/<id>; everything else is the app.
// Outside Tauri in `pnpm dev` and a preview build, the browser preview's fake answers the window's
// calls (lib/transport.ts): loaded before anything calls. A plain `pnpm build` drops it, and the
// real core answers instead through the dev bridge (`ASTROMECH_WORLD=<dir> pnpm dev`) or, for a
// page its shell gave the core's token, the core's own HTTP server.
// The build's own switch comes first: with it off the bundler drops the import whatever the rest
// says (scripts/check-dist.py).
const preview = (import.meta.env.DEV || import.meta.env.VITE_PREVIEW) && !inTauri() && !bridged() && !shelled() ? import("./preview/transport") : Promise.resolve();

// Hydrate window state from the core before mounting when talking to a real core, so the first
// frame draws with saved plans, picks, preset, activity filter and collapsed sidebar. Browser
// preview doesn't block mount here so `?slow=never` still draws its loading states.
const ready = preview.then(() => (inTauri() || bridged() || shelled() ? hydrateWindowState() : undefined));

const app = ready.then(() =>
  location.hash.startsWith("#/mockup/") ? import("./mockups/Mockups.svelte").then((m) => mount(m.default, { target })) : mount(App, { target }),
);

export default app;
