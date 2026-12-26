/**
 * Where every page sits in the window (DESIGN.md Frame): the top bar's domains, in clusters, and
 * the sidebar's groups inside each. This is the one list of them: the top bar and the sidebar draw
 * it, a domain opens at its first page, and `locate` says which domain and entry a route belongs
 * to. A page or finder missing here could only be reached by its link; nav.test.ts fails it.
 */
import type { GlyphName } from "./ui/Glyph.svelte";

export interface NavItem {
  label: string;
  icon: GlyphName;
  /** The page it opens, without "#/"; what follows it ("places/sell/painite") is the same page. */
  route: string;
}

export interface NavGroup {
  heading: string;
  items: NavItem[];
}

export type DomainId = "now" | "fleet" | "engineering" | "trade" | "exploration" | "galaxy" | "controls" | "settings";

export interface Domain {
  id: DomainId;
  title: string;
  icon: GlyphName;
  /** Where it opens. */
  route: string;
  groups: NavGroup[];
}

const domain = (id: DomainId, title: string, icon: GlyphName, groups: NavGroup[], route = groups[0]!.items[0]!.route): Domain => ({ id, title, icon, route, groups });

const now = domain("now", "Now", "nav-now", [
  {
    heading: "Live",
    items: [
      { label: "Overview", icon: "nav-now", route: "now" },
      { label: "Docked Station", icon: "coriolis", route: "station" },
      { label: "Session", icon: "session", route: "session" },
      { label: "Mining Run", icon: "mining", route: "mining" },
    ],
  },
]);

/** Fleet opens at the ship selector, which the sidebar draws above these (its rows are the
 * commander's ships, "engineering/<id>"). */
const fleet = domain(
  "fleet",
  "Fleet",
  "nav-fleet",
  [
    {
      heading: "Storage & Gear",
      items: [
        { label: "Stored Modules", icon: "stored", route: "stored" },
        { label: "Suits & Weapons", icon: "suit", route: "suits" },
      ],
    },
  ],
  "engineering",
);

const engineering = domain("engineering", "Engineering", "nav-engineering", [
  {
    heading: "Progress",
    items: [
      { label: "Materials", icon: "materials", route: "materials" },
      { label: "Engineers", icon: "engineer", route: "unlocks" },
    ],
  },
  {
    heading: "Source Finders",
    items: [
      { label: "Material Traders", icon: "trader", route: "places/material-traders" },
      { label: "Raw Sites", icon: "raw-site", route: "places/raw-sites" },
      { label: "Faction States", icon: "faction-state", route: "places/faction-states" },
    ],
  },
]);

const trade = domain("trade", "Trade", "nav-trade", [
  {
    heading: "Market",
    items: [
      { label: "Sell Commodity", icon: "svc-commodities", route: "places/sell" },
      { label: "Buy Commodity", icon: "svc-commodities", route: "places/buy" },
      { label: "Sell My Cargo", icon: "stored", route: "places/sell-cargo" },
      { label: "Trade Routes", icon: "route", route: "trade" },
    ],
  },
  {
    heading: "Operations",
    items: [
      { label: "Mining Hotspots", icon: "mining", route: "places/mining-hotspots" },
      { label: "Colonisation", icon: "colonisation", route: "colonisation" },
    ],
  },
]);

const exploration = domain("exploration", "Exploration", "nav-exploration", [
  {
    heading: "Survey",
    items: [
      { label: "Current System", icon: "nav-exploration", route: "exploration" },
      { label: "Biology", icon: "biology", route: "exobiology" },
    ],
  },
]);

const galaxy = domain("galaxy", "Galaxy", "nav-galaxy", [
  {
    heading: "Station Finders",
    items: [
      { label: "All Finders", icon: "search", route: "places" },
      { label: "Services", icon: "services", route: "places/services" },
      { label: "Outfitting", icon: "outfitting", route: "places/outfitting" },
      { label: "Shipyard", icon: "shipyard", route: "places/shipyard" },
    ],
  },
  {
    heading: "Commander",
    items: [
      { label: "Powerplay", icon: "powerplay", route: "powerplay" },
      { label: "Logbook", icon: "logbook", route: "logbook" },
    ],
  },
]);

const controls = domain("controls", "Controls", "nav-controls", [
  {
    heading: "Bindings",
    items: [
      { label: "My Controller", icon: "nav-controls", route: "controller" },
      { label: "All Keybinds", icon: "keybind", route: "keybinds" },
      { label: "Presets", icon: "preset", route: "presets" },
      { label: "Key Tester", icon: "diagnostics", route: "keytester" },
    ],
  },
]);

const settings = domain("settings", "Settings", "nav-settings", [
  {
    heading: "Configuration",
    items: [
      { label: "General", icon: "nav-settings", route: "settings" },
      { label: "Data Sharing", icon: "sharing", route: "datasharing" },
      { label: "Diagnostics", icon: "diagnostics", route: "diagnostics" },
      { label: "Voice Tester", icon: "voice", route: "voicetester" },
    ],
  },
]);

/** The top bar's clusters, left to right: live, ships and gear, galaxy and operations. */
export const CLUSTERS: readonly (readonly Domain[])[] = [[now], [fleet, engineering], [trade, exploration, galaxy]];
/** The two at the top bar's right end. */
export const UTILITIES: readonly Domain[] = [controls, settings];

const DOMAINS: readonly Domain[] = [...CLUSTERS.flat(), ...UTILITIES];
/** Every entry, in the order the window lists them. */
const ENTRIES = DOMAINS.flatMap((d) => [
  ...(d === fleet ? [{ domain: d, item: null, route: d.route }] : []),
  ...d.groups.flatMap((g) => g.items.map((item) => ({ domain: d, item, route: item.route }))),
]);

/** The domain a route is in and its sidebar entry (null: a ship, which the ship selector shows):
 * the entry with the longest route it starts with, so "places/sell/painite" is Sell Commodity,
 * not All Finders. Null for a route no entry holds. */
export function locate(route: string): { domain: Domain; item: NavItem | null } | null {
  const path = route.split("?")[0] ?? "";
  const held = ENTRIES.filter((e) => path === e.route || path.startsWith(`${e.route}/`));
  return held.sort((a, b) => b.route.length - a.route.length)[0] ?? null;
}

/** Where a page stands in the window's order, for lists of pages (Find or plot). */
export const navOrder = (route: string): number => ENTRIES.findIndex((e) => e.route === route);
