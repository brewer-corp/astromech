<script module lang="ts">
  // DESIGN.md's icon set (Shapes → Icons): line marks drawn for astromech on a 16 px grid, 1.35 px
  // stroke, currentColor, round ends, no fill but a dot. The domains and pages, station services,
  // faction and system states, factions, stars, bodies, stations and actions.
  export type GlyphName =
    | "copy"
    | "copied"
    | "check"
    | "add-stop"
    | "destination"
    | "external"
    | "import"
    | "chevron"
    | "clear"
    | "more"
    | "help"
    | "here"
    // Navigation & domain icons
    | "nav-now"
    | "nav-fleet"
    | "nav-engineering"
    | "nav-trade"
    | "nav-exploration"
    | "nav-galaxy"
    | "nav-controls"
    | "nav-settings"
    | "route"
    | "stored"
    | "suit"
    | "materials"
    | "engineer"
    | "mining"
    | "colonisation"
    | "powerplay"
    | "logbook"
    | "session"
    | "biology"
    | "search"
    | "trader"
    | "raw-site"
    | "faction-state"
    | "outfitting"
    | "shipyard"
    | "services"
    | "keybind"
    | "preset"
    | "voice"
    | "diagnostics"
    | "sharing"
    // System states
    | "state-war"
    | "state-boom"
    | "state-outbreak"
    | "state-lockdown"
    | "state-famine"
    | "state-election"
    | "state-pirate"
    | "state-expansion"
    | "state-none"
    // Station services
    | "svc-commodities"
    | "svc-refuel"
    | "svc-repair"
    | "svc-rearm"
    | "svc-outfitting"
    | "svc-shipyard"
    | "svc-exploration"
    | "svc-vistagenomics"
    | "svc-materialtrader"
    | "svc-techbroker"
    | "svc-facilitator"
    | "svc-blackmarket"
    | "svc-searchrescue"
    | "svc-voucherredemption"
    | "svc-pioneersupplies"
    | "svc-frontlinesolutions"
    | "svc-bartender"
    | "svc-crewlounge"
    | "svc-apexinterstellar"
    | "svc-missions"
    // Stations, ships, factions
    | "settlement"
    | "planetary"
    | "outpost"
    | "starport"
    | "coriolis"
    | "orbis"
    | "ocellus"
    | "asteroid-base"
    | "carrier"
    | "megaship"
    | "station"
    | "ship"
    | "federation"
    | "empire"
    | "alliance"
    | "independent"
    | "anarchy"
    | StarGlyph
    | BodyGlyph;

  export type StarGlyph =
    | "star-scoopable"
    | "star-neutron"
    | "star-white-dwarf"
    | "star-brown-dwarf"
    | "star-black-hole"
    | "star-other"
    | "star-unknown";

  export type BodyGlyph =
    | "body-rocky"
    | "body-high-metal"
    | "body-metal-rich"
    | "body-icy"
    | "body-rocky-ice"
    | "body-water-world"
    | "body-earth-like"
    | "body-ammonia"
    | "body-gas-giant"
    | "body-water-giant"
    | "body-ringed";

  // The accessible name of each type icon (DESIGN.md: "its accessible name is the type"), for
  // an icon used alone. Beside its name, a caller passes the real type, which may be rarer.
  export const typeNames = {
    "star-scoopable": "Scoopable star",
    "star-neutron": "Neutron star",
    "star-white-dwarf": "White dwarf",
    "star-brown-dwarf": "Brown dwarf",
    "star-black-hole": "Black hole",
    "star-other": "Non-scoopable star",
    "star-unknown": "Unknown star",
    "body-rocky": "Rocky body",
    "body-high-metal": "High metal content world",
    "body-metal-rich": "Metal-rich body",
    "body-icy": "Icy body",
    "body-rocky-ice": "Rocky ice world",
    "body-water-world": "Water world",
    "body-earth-like": "Earth-like world",
    "body-ammonia": "Ammonia world",
    "body-gas-giant": "Gas giant",
    "body-water-giant": "Water giant",
    "body-ringed": "Ringed body",
    coriolis: "Coriolis starport",
    orbis: "Orbis starport",
    ocellus: "Ocellus starport",
    "asteroid-base": "Asteroid base",
    outpost: "Outpost",
    planetary: "Planetary port",
    settlement: "Settlement",
    carrier: "Fleet carrier",
    megaship: "Megaship",
  } as const satisfies Partial<Record<GlyphName, string>>;

  /** A station service's icon, by the id the core gives it; a service without one of its own has the plain mark. */
  const SERVICES: Record<string, GlyphName> = {
    commodities: "svc-commodities",
    refuel: "svc-refuel",
    repair: "svc-repair",
    rearm: "svc-rearm",
    outfitting: "svc-outfitting",
    shipyard: "svc-shipyard",
    exploration: "svc-exploration",
    vistagenomics: "svc-vistagenomics",
    materialtrader: "svc-materialtrader",
    techbroker: "svc-techbroker",
    facilitator: "svc-facilitator",
    blackmarket: "svc-blackmarket",
    searchrescue: "svc-searchrescue",
    voucherredemption: "svc-voucherredemption",
    pioneersupplies: "svc-pioneersupplies",
    frontlinesolutions: "svc-frontlinesolutions",
    bartender: "svc-bartender",
    crewlounge: "svc-crewlounge",
    apexinterstellar: "svc-apexinterstellar",
    missions: "svc-missions",
    engineer: "engineer",
    tuning: "outfitting",
    colonisation: "colonisation",
  };
  export const serviceGlyph = (id: string): GlyphName => SERVICES[id.toLowerCase()] ?? "services";

  /** A faction's or system's state, by its name in the journal or Spansh ("Civil War", "CivilWar"). */
  const STATES: [RegExp, GlyphName][] = [
    [/war|unrest|terror/, "state-war"],
    [/boom|investment/, "state-boom"],
    [/outbreak|blight/, "state-outbreak"],
    [/lockdown/, "state-lockdown"],
    [/famine|drought/, "state-famine"],
    [/election/, "state-election"],
    [/pirate/, "state-pirate"],
    [/expansion/, "state-expansion"],
  ];
  export const stateGlyph = (state: string | null | undefined): GlyphName =>
    STATES.find(([re]) => re.test((state ?? "").toLowerCase()))?.[1] ?? "state-none";

  /** A faction's superpower; an anarchy has its own mark whatever its allegiance. */
  const POWERS: GlyphName[] = ["federation", "empire", "alliance"];
  export function factionGlyph(allegiance: string | null | undefined, government?: string | null): GlyphName {
    if (/anarchy/i.test(government ?? "")) return "anarchy";
    return POWERS.find((p) => p === (allegiance ?? "").toLowerCase()) ?? "independent";
  }
</script>

<script lang="ts">
  // size is the drawn size in px at 100 percent Text size: 16 in a row, 24 beside a title
  // (DESIGN.md). It is drawn in rem, so it grows with the text. The grid stays 16.
  let { name, label, size = 16 }: { name: GlyphName; label?: string; size?: number } = $props();
</script>

<svg class="glyph" viewBox="0 0 16 16" style:width="{size / 16}rem" style:height="{size / 16}rem" role={label ? "img" : undefined} aria-hidden={label ? undefined : true} aria-label={label}>
  {#if name === "copy"}
    <rect x="5.5" y="2.5" width="7" height="9" />
    <path d="M3.5 5.5h6v8h-6z" />
  {:else if name === "copied"}
    <rect x="5.5" y="2.5" width="7" height="9" />
    <path d="M3.5 5.5h6v8h-6z" />
    <path d="M5 10.2l1.4 1.4 2.6-3" />
  {:else if name === "check"}
    <path d="M3 8.5l3.25 3.25L13 5" />
  {:else if name === "add-stop"}
    <circle cx="4.5" cy="3.5" r="1.5" />
    <circle cx="4.5" cy="12.5" r="1.5" />
    <path d="M4.5 5v6M10.5 8h4.5M12.75 5.75v4.5" />
  {:else if name === "destination"}
    <path d="M3.5 14.5V2" />
    <path d="M3.5 2.5h9l-2.5 3 2.5 3h-9" />
  {:else if name === "external"}
    <path d="M7 3.5H2.5v10h10V9" />
    <path d="M9.5 2.5h4v4M13.5 2.5L7.5 8.5" />
  {:else if name === "import"}
    <path d="M8 2v7.5M4.75 6.5L8 9.75l3.25-3.25" />
    <path d="M2.5 11v2.5h11V11" />
  {:else if name === "chevron"}
    <path d="M4 6l4 4 4-4" />
  {:else if name === "clear"}
    <path d="M4.5 4.5l7 7M11.5 4.5l-7 7" />
  {:else if name === "more"}
    <circle cx="3.5" cy="8" r="0.8" fill="currentColor" />
    <circle cx="8" cy="8" r="0.8" fill="currentColor" />
    <circle cx="12.5" cy="8" r="0.8" fill="currentColor" />
  {:else if name === "help"}
    <circle cx="8" cy="8" r="6" />
    <path d="M6.2 6.2a1.8 1.8 0 1 1 2.6 1.6c-.5.3-.8.6-.8 1.2" />
    <circle cx="8" cy="11.5" r="0.5" fill="currentColor" />
  {:else if name === "here"}
    <path d="M8 14.5S3.5 9.8 3.5 6.5a4.5 4.5 0 0 1 9 0c0 3.3-4.5 8-4.5 8z" />
    <circle cx="8" cy="6.5" r="1.5" />

  <!-- Navigation & domain icons -->
  {:else if name === "nav-now"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 4.5V8l2.5 1.8" />
    <path d="M8 1.5v1M14.5 8h-1M8 14.5v-1M1.5 8h1" />
  {:else if name === "nav-fleet" || name === "ship"}
    <path d="M8 2l5 11.5-5-2.4-5 2.4z" />
  {:else if name === "nav-engineering" || name === "engineer"}
    <path d="M8 1.75L13.5 4.9v6.2L8 14.25 2.5 11.1V4.9z" />
    <circle cx="8" cy="8" r="2.25" />
  {:else if name === "nav-trade" || name === "svc-commodities"}
    <path d="M3 5.5h10M10.5 3l2.5 2.5-2.5 2.5" />
    <path d="M13 10.5H3M5.5 8L3 10.5 5.5 13" />
  {:else if name === "nav-exploration"}
    <circle cx="8" cy="8" r="3.5" />
    <ellipse cx="8" cy="8" rx="6.8" ry="2.4" transform="rotate(-24 8 8)" />
  {:else if name === "nav-galaxy" || name === "svc-exploration"}
    <circle cx="8" cy="8" r="5.8" />
    <ellipse cx="8" cy="8" rx="2.6" ry="5.8" />
    <path d="M2.5 8h11" />
  {:else if name === "nav-controls"}
    <rect x="2.5" y="10.5" width="11" height="3" rx="0.5" />
    <path d="M8 10.5V4.5" />
    <circle cx="8" cy="3.5" r="1.5" />
  {:else if name === "nav-settings"}
    <path d="M2.5 4.5h1.6M6.9 4.5h6.6M2.5 8h6.6M11.9 8h1.6M2.5 11.5h2.6M7.9 11.5h5.6" />
    <circle cx="5.5" cy="4.5" r="1.4" />
    <circle cx="10.5" cy="8" r="1.4" />
    <circle cx="6.5" cy="11.5" r="1.4" />
  {:else if name === "route"}
    <circle cx="3.5" cy="12.5" r="1.5" />
    <circle cx="12.5" cy="3.5" r="1.5" />
    <path d="M4.8 11.2L8 8l3.2-3.2" stroke-dasharray="2 1.5" />
  {:else if name === "stored"}
    <path d="M2.5 5l5.5-2.8L13.5 5v6L8 13.8 2.5 11z" />
    <path d="M2.5 5L8 7.8 13.5 5M8 7.8v6" />
  {:else if name === "suit" || name === "svc-pioneersupplies"}
    <path d="M4 6a4 4 0 0 1 8 0v2.5c0 2-1.8 3.5-4 3.5S4 10.5 4 8.5z" />
    <path d="M5.5 7h5v2h-5z" />
    <path d="M4.5 13.5h7" />
  {:else if name === "materials"}
    <path d="M8 2.2l5.5 2.8L8 7.8 2.5 5z" />
    <path d="M2.5 8.2L8 11l5.5-2.8" />
    <path d="M2.5 11.2L8 14l5.5-2.8" />
  {:else if name === "mining"}
    <path d="M3 13l7.5-7.5" />
    <path d="M6.5 2.5c2.5 0 5 1.5 7 4l-2 2c-1.5-2-3.5-3.2-5.5-3.5z" />
  {:else if name === "colonisation"}
    <path d="M2.5 13.5h11M4.5 13.5v-8l3.5-3 3.5 3v8" />
    <path d="M7 13.5v-3h2v3" />
  {:else if name === "powerplay" || name === "svc-frontlinesolutions"}
    <path d="M8 2l5 2v4c0 3.2-2.2 5.2-5 6-2.8-.8-5-2.8-5-6V4z" />
    <path d="M8 5.2v5.5M5.5 8h5" />
  {:else if name === "logbook"}
    <path d="M3.5 2.5h8.5a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H3.5z" />
    <path d="M5.5 2.5v11M7.5 6h3.5M7.5 8.5h3.5" />
  {:else if name === "session"}
    <path d="M2.5 13h11M4 10.5l2.5-3 2.5 2 3.5-5" />
  {:else if name === "biology" || name === "svc-vistagenomics"}
    <path d="M4.5 2.5c0 3.5 7 3.5 7 7s-7 3.5-7 4" />
    <path d="M11.5 2.5c0 3.5-7 3.5-7 7s7 3.5 7 4" />
    <path d="M5.5 5h5M5.5 11h5" />
  {:else if name === "search"}
    <circle cx="7" cy="7" r="4.5" />
    <path d="M10.5 10.5L14 14" />
  {:else if name === "trader" || name === "svc-materialtrader"}
    <path d="M3 5.5h8.5M9 3l2.5 2.5L9 8" />
    <path d="M13 10.5H4.5M7 8l-2.5 2.5L7 13" />
  {:else if name === "raw-site"}
    <path d="M2 13l3.5-7 2.5 4 2.5-5.5L14 13z" />
  {:else if name === "faction-state"}
    <path d="M8 2.5l1.6 3.5 3.9.5-2.8 2.7.7 3.8L8 11.2 4.6 13l.7-3.8-2.8-2.7 3.9-.5z" />
  {:else if name === "outfitting" || name === "svc-outfitting"}
    <rect x="2.5" y="2.5" width="4.5" height="4.5" />
    <rect x="9" y="2.5" width="4.5" height="4.5" />
    <rect x="2.5" y="9" width="4.5" height="4.5" />
    <path d="M11.25 9v4.5M9 11.25h4.5" />
  {:else if name === "shipyard" || name === "svc-shipyard"}
    <path d="M8 2.5l4.5 8.5-4.5-1.8-4.5 1.8z" />
    <path d="M3 13.5h10" />
  {:else if name === "services"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 5v6M5 8h6" />
  {:else if name === "keybind"}
    <rect x="2" y="4" width="12" height="8" rx="1" />
    <path d="M4.5 7h1M7.5 7h1M10.5 7h1M5 9.5h6" />
  {:else if name === "preset"}
    <path d="M3.5 3.5h9v9h-9z" />
    <path d="M5.5 6.5h5M5.5 9.5h3.5" />
  {:else if name === "voice"}
    <rect x="6" y="2.5" width="4" height="6.5" rx="2" />
    <path d="M4 7.5a4 4 0 0 0 8 0M8 11.5v2.5M6 14h4" />
  {:else if name === "diagnostics"}
    <path d="M2 8.5h2.5l1.5-4 2.5 7 1.8-3.5H14" />
  {:else if name === "sharing"}
    <circle cx="4" cy="8" r="1.5" />
    <circle cx="12" cy="4" r="1.5" />
    <circle cx="12" cy="12" r="1.5" />
    <path d="M5.4 7.3l5.2-2.6M5.4 8.7l5.2 2.6" />

  <!-- System States -->
  {:else if name === "state-war"}
    <path d="M3 13L12.5 3.5M10 3.5h2.5V6" />
    <path d="M13 13L3.5 3.5M6 3.5H3.5V6" />
  {:else if name === "state-boom"}
    <path d="M2.5 12l3.8-4 2.7 2.2L13.5 4" />
    <path d="M10 4h3.5v3.5" />
  {:else if name === "state-outbreak"}
    <circle cx="8" cy="8" r="1.5" />
    <circle cx="8" cy="4" r="2" />
    <circle cx="4.5" cy="10.2" r="2" />
    <circle cx="11.5" cy="10.2" r="2" />
  {:else if name === "state-lockdown"}
    <rect x="3.5" y="7" width="9" height="6.5" rx="0.8" />
    <path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2" />
  {:else if name === "state-famine"}
    <path d="M8 2.5l5.5 10.5H2.5z" />
    <path d="M8 6.5v3" />
    <circle cx="8" cy="11.2" r="0.5" fill="currentColor" />
  {:else if name === "state-election"}
    <path d="M8 2.5v11M4 13.5h8M3 6h10" />
    <path d="M3 6l1.5 3.5h-3zM13 6l1.5 3.5h-3z" />
  {:else if name === "state-pirate"}
    <circle cx="8" cy="6.8" r="3.8" />
    <path d="M6.5 10.5v2.5h3v-2.5M6.7 6.5h.5M8.8 6.5h.5" />
  {:else if name === "state-expansion"}
    <path d="M3 3l3.5 3.5M3 6V3h3M13 3L9.5 6.5M10 3h3v3M3 13l3.5-3.5M3 10v3h3M13 13l-3.5-3.5M10 13h3v-3" />
  {:else if name === "state-none"}
    <circle cx="8" cy="8" r="3" />

  <!-- Station Services -->
  {:else if name === "svc-refuel"}
    <path d="M8 2.2C6 5.2 4 7.5 4 9.8a4 4 0 0 0 8 0c0-2.3-2-4.6-4-7.6z" />
  {:else if name === "svc-repair"}
    <path d="M10.5 2.8a3.2 3.2 0 0 0-3.4 4.4L3 11.3 4.7 13l4.1-4.1a3.2 3.2 0 0 0 4.4-3.4l-1.9 1.9-1.8-1.8z" />
  {:else if name === "svc-rearm"}
    <circle cx="8" cy="8" r="4.8" />
    <path d="M8 1.5v3M8 11.5v3M1.5 8h3M11.5 8h3" />
  {:else if name === "svc-techbroker"}
    <rect x="4.5" y="4.5" width="7" height="7" />
    <path d="M6.5 2v2.5M9.5 2v2.5M6.5 11.5V14M9.5 11.5V14M2 6.5h2.5M2 9.5h2.5M11.5 6.5H14M11.5 9.5H14" />
  {:else if name === "svc-facilitator"}
    <path d="M8 2.5v11M4.5 13.5h7M3 5.5h10" />
    <path d="M3 5.5L4.5 9h-3zM13 5.5L14.5 9h-3z" />
  {:else if name === "svc-blackmarket"}
    <path d="M2 8s2.5-3.5 6-3.5S14 8 14 8s-2.5 3.5-6 3.5S2 8 2 8z" />
    <circle cx="8" cy="8" r="1.5" />
    <path d="M3 13L13 3" />
  {:else if name === "svc-searchrescue"}
    <circle cx="8" cy="8" r="5.5" />
    <circle cx="8" cy="8" r="2.2" />
    <path d="M8 2.5v3.3M8 10.2v3.3M2.5 8h3.3M10.2 8h3.3" />
  {:else if name === "svc-voucherredemption"}
    <path d="M2.5 5h11v6h-11z" />
    <circle cx="8" cy="8" r="1.4" />
  {:else if name === "svc-bartender"}
    <path d="M6 2.5h4M7 2.5v3.5L3.5 12.5a1 1 0 0 0 .9 1.5h7.2a1 1 0 0 0 .9-1.5L9 6V2.5" />
  {:else if name === "svc-crewlounge"}
    <circle cx="6.2" cy="5.5" r="2" />
    <path d="M2.5 13c0-2 1.6-3.2 3.7-3.2s3.7 1.2 3.7 3.2" />
    <circle cx="11.2" cy="6.2" r="1.5" />
    <path d="M10.5 9.8c1.5.2 2.8 1.2 2.8 3.2" />
  {:else if name === "svc-apexinterstellar"}
    <path d="M2.5 9.5L13.5 4 9.5 13.5 8 9.5z" />
  {:else if name === "svc-missions"}
    <rect x="3.5" y="2.5" width="9" height="11" rx="0.6" />
    <path d="M6 6h4.5M6 8.5h4.5M6 11h3" />

  <!-- Stations & Factions -->
  {:else if name === "settlement"}
    <rect x="1.5" y="8.5" width="4" height="5" />
    <rect x="6.5" y="4.5" width="3" height="9" />
    <rect x="10.5" y="6.5" width="4" height="7" />
  {:else if name === "planetary"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M3 8.5h10" />
  {:else if name === "outpost"}
    <rect x="4.5" y="5.5" width="7" height="7" />
    <path d="M8 5.5V2.5M6.5 2.5h3" />
  {:else if name === "starport"}
    <path d="M8 1.5l5.5 3.2v6.6L8 14.5 2.5 11.3V4.7z" />
  {:else if name === "coriolis"}
    <path d="M5.5 1.5h5l4 4v5l-4 4h-5l-4-4v-5z" />
    <rect x="5.5" y="7" width="5" height="2" />
  {:else if name === "orbis"}
    <ellipse cx="8" cy="8" rx="6.5" ry="2.5" />
    <path d="M8 1.5v13" />
  {:else if name === "ocellus"}
    <circle cx="8" cy="8" r="5.8" />
    <path d="M4.5 8q3.5-3 7 0q-3.5 3-7 0z" />
  {:else if name === "asteroid-base"}
    <path d="M4.5 2.5l5.5-.5 4 3.5-.5 5.5-4 3.5-5.5-.5-2.5-5z" />
    <rect x="6.5" y="7" width="3" height="2" />
  {:else if name === "carrier"}
    <path d="M2 10.5h12l-2 3H4z" />
    <path d="M3.5 10.5V7.5h6.5l2 3" />
  {:else if name === "megaship"}
    <path d="M1.5 9.5h11l2-2.5H4.5z" />
    <path d="M3 9.5v3h8" />
  {:else if name === "federation"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 4.8l.9 2.4 2.5.1-2 1.6.7 2.4L8 9.9l-2.1 1.4.7-2.4-2-1.6 2.5-.1z" />
  {:else if name === "empire"}
    <path d="M8 2.5l5 4.5-5-1.5-5 1.5z" />
    <path d="M8 5.5v8M4.5 13.5h7" />
  {:else if name === "alliance"}
    <path d="M8 2.5l5 9H3z" />
    <path d="M5.5 7.5h5" />
  {:else if name === "independent"}
    <path d="M8 2.5l1.3 4.2 4.2 1.3-4.2 1.3L8 13.5l-1.3-4.2-4.2-1.3 4.2-1.3z" />
  {:else if name === "anarchy"}
    <circle cx="8" cy="8" r="5.8" />
    <path d="M4.5 12.2L8 3.5l3.5 8.7M4.2 9.2h7.6" />

  <!-- Stars -->
  {:else if name === "star-scoopable"}
    <circle cx="8" cy="8" r="5.2" />
  {:else if name === "star-other"}
    <circle cx="8" cy="8" r="3.3" />
    <path d="M8 .8v2.2M8 13v2.2M.8 8H3M13 8h2.2M2.9 2.9l1.6 1.6M11.5 11.5l1.6 1.6M13.1 2.9l-1.6 1.6M2.9 13.1l1.6-1.6" />
  {:else if name === "star-white-dwarf"}
    <circle cx="8" cy="8" r="2" />
    <path d="M8 2.5V5M8 11v2.5M2.5 8H5M11 8h2.5" />
  {:else if name === "star-neutron"}
    <circle cx="8" cy="8" r="1.5" />
    <path d="M9.5 6.5L14.2 1.8M6.5 9.5L1.8 14.2" />
    <ellipse cx="8" cy="8" rx="5.5" ry="2.5" stroke-opacity="0.55" />
  {:else if name === "star-brown-dwarf"}
    <circle cx="8" cy="8" r="4.5" />
    <path d="M3.8 6.5h8.4M3.8 9.5h8.4" />
  {:else if name === "star-black-hole"}
    <circle cx="8" cy="8" r="3.5" />
    <ellipse cx="8" cy="8" rx="7.2" ry="1.6" />
  {:else if name === "star-unknown"}
    <circle cx="8" cy="8" r="5.2" stroke-dasharray="2 2.2" />

  <!-- Bodies -->
  {:else if name === "body-rocky"}
    <circle cx="8" cy="8" r="5.5" />
    <circle cx="6" cy="6.5" r="1.4" />
    <circle cx="10.4" cy="10" r="1" />
  {:else if name === "body-high-metal"}
    <circle cx="8" cy="8" r="5.5" />
    <circle cx="8" cy="8" r="2.4" />
  {:else if name === "body-metal-rich"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 5l3 3-3 3-3-3z" />
  {:else if name === "body-icy"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 4.5v7M5 6.25l6 3.5M5 9.75l6-3.5" />
  {:else if name === "body-rocky-ice"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M4 4.5h8" />
    <circle cx="8" cy="9.5" r="1.5" />
  {:else if name === "body-water-world"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M2.8 7q1.7-1.1 3.5 0t3.4 0t3.5 0M3.5 10q1.5-1.1 3 0t3 0t3 0" />
  {:else if name === "body-earth-like"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M5 5l3-.5 1.5 1.5-1.5 1.5-2.5-.5z" />
    <path d="M3.5 10q1.5-1.1 3 0t3 0t3 0" />
  {:else if name === "body-ammonia"}
    <circle cx="8" cy="8" r="5.5" />
    <path d="M8 8a1.25 1.25 0 1 1 1.25 1.25A2.75 2.75 0 1 1 11 5.5" />
  {:else if name === "body-gas-giant"}
    <circle cx="8" cy="8" r="6.2" />
    <path d="M2 6h12M2.2 10.3h11.6" />
    <ellipse cx="10" cy="8.2" rx="1.4" ry="0.9" />
  {:else if name === "body-water-giant"}
    <circle cx="8" cy="8" r="6.2" />
    <path d="M2.2 6q1.4-1.1 2.9 0t2.9 0t2.9 0t2.9 0M2.2 10.3q1.4-1.1 2.9 0t2.9 0t2.9 0t2.9 0" />
  {:else if name === "body-ringed"}
    <circle cx="8" cy="8" r="4.3" />
    <ellipse cx="8" cy="8" rx="7.2" ry="2" transform="rotate(-25 8 8)" />
  {:else}
    <rect x="3.5" y="3.5" width="9" height="9" />
    <path d="M3.5 7h9" />
  {/if}
</svg>

<style>
  .glyph { display: block; fill: none; stroke: currentColor; stroke-width: 1.35; stroke-linecap: round; stroke-linejoin: round; flex: none; }
</style>
