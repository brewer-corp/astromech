/**
 * Module manifest pattern (docs/ARCHITECTURE.md §18): each feature module (keybinds, ship,
 * engineering, ...) exports one manifest. The window lazy-loads a module's view only when it is
 * opened; where each page sits in the navigation is lib/nav.ts's.
 */
import type { Component } from "svelte";
import { navOrder } from "./nav";
import type { PaletteItem } from "./palette";

export interface ModuleManifest {
  /** Stable id, also the route: #/<id> */
  id: string;
  title: string;
  /** Short line for the sidebar's Tip. */
  summary: string;
  /** The page's guide page in docs/guide/, with an optional #heading: "controls.md#my-controller". */
  help: string;
  /** API namespaces the module uses (for the core's capability check), e.g. "binds". */
  api: string[];
  /** Lazy view loader so modules do not bloat the first paint. */
  load: () => Promise<{ default: Component }>;
  /** Find or plot entries from data the window has, beyond the page itself (lazy-load the data). */
  palette?: () => Promise<PaletteItem[]>;
}

const found = import.meta.glob<ModuleManifest>("../modules/*/manifest.ts", { eager: true, import: "default" });

export const modules: ModuleManifest[] = Object.values(found).sort((a, b) => navOrder(a.id) - navOrder(b.id));

export function findModule(id: string): ModuleManifest | undefined {
  return modules.find((m) => m.id === id);
}
