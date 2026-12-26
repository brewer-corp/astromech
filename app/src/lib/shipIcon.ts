/** Qohen Leth cartoon ship vectors (EDAssets, CC BY-NC-SA 4.0) keyed by journal ship type. */
const FILES: Record<string, string> = {
  adder: "adder",
  anaconda: "anaconda",
  asp: "asp-explorer",
  asp_scout: "asp-scout",
  belugaliner: "beluga-liner",
  cobramkiii: "cobra-mk-iii",
  cobramkiv: "cobra-mk-iv",
  cutter: "imperial-cutter",
  diamondback: "diamondback-scout",
  diamondbackxl: "diamondback-explorer",
  dolphin: "dolphin",
  eagle: "eagle-mk-ii",
  empire_courier: "imperial-courier",
  empire_eagle: "imperial-eagle",
  empire_trader: "imperial-clipper",
  federation_corvette: "federal-corvette",
  federation_dropship: "federal-dropship",
  federation_dropship_mkii: "federal-assault-ship",
  federation_gunship: "federal-gunship",
  ferdelance: "fer-de-lance",
  hauler: "hauler",
  independant_trader: "keelback",
  krait_light: "krait-phantom",
  krait_mkii: "krait-mk-ii",
  mamba: "mamba",
  orca: "orca",
  python: "python",
  sidewinder: "sidewinder",
  type6: "type-6-transporter",
  type7: "type-7",
  type9: "type-9-heavy",
  type9_military: "type-10-defender",
  typex: "alliance-chieftain",
  typex_2: "alliance-crusader",
  typex_3: "alliance-challenger",
  viper: "viper-mk-iii",
  viper_mkiv: "viper-mk-iv",
  vulture: "vulture",
};

/** A hull from above as line work on a 64 x 64 grid. */
export type Silhouette = { hull: string; detail: string };

/** astromech's own drawings of the hulls EDAssets has no art for (those since 2024). */
const SILHOUETTES: Record<string, Silhouette> = {
  // Python Mk II
  python_nx: {
    hull: "M32 6 L40 20 L56 44 L52 54 L42 50 L38 56 L26 56 L22 50 L12 54 L8 44 L24 20 Z",
    detail: "M32 14 L36 32 L32 48 L28 32 Z M22 44 L42 44",
  },
  // Mandalay
  mandalay: {
    hull: "M32 7 L37 22 L58 39 L55 46 L41 42 L39 54 L32 50 L25 54 L23 42 L9 46 L6 39 L27 22 Z",
    detail: "M32 14 L35 28 L32 42 L29 28 Z M18 39 L46 39",
  },
  // Type-8 Transporter
  type8: {
    hull: "M20 8 L26 8 L26 24 L38 24 L38 8 L44 8 L50 24 L54 48 L46 56 L18 56 L10 48 L14 24 Z",
    detail: "M24 28 H40 V48 H24 Z M16 36 H24 M40 36 H48",
  },
  // Cobra Mk V
  cobramkv: {
    hull: "M32 11 L58 43 L50 51 L38 49 L32 53 L26 49 L14 51 L6 43 Z",
    detail: "M32 19 L44 42 H20 Z M26 45 H38",
  },
  // Corsair
  corsair: {
    hull: "M32 6 L38 19 L54 34 L56 48 L48 54 L44 43 L37 52 L27 52 L20 43 L16 54 L8 48 L10 34 L26 19 Z",
    detail: "M32 15 L36 36 L32 46 L28 36 Z",
  },
  // Panther Clipper Mk II
  panthermkii: {
    hull: "M22 9 L42 9 L50 19 L56 26 L56 48 L48 56 L16 56 L8 48 L8 26 L14 19 Z",
    detail: "M20 18 H44 V48 H20 Z M10 30 H20 M44 30 H54 M10 42 H20 M44 42 H54",
  },
  // Type-11 Prospector
  lakonminer: {
    hull: "M24 9 L40 9 L48 22 L52 44 L44 55 L20 55 L12 44 L16 22 Z",
    detail: "M26 16 H38 V32 H26 Z M20 36 H44 V48 H20 Z",
  },
  // Caspian Explorer
  explorer_nx: {
    hull: "M32 6 L39 18 L52 38 L46 47 L40 44 L38 56 L26 56 L24 44 L18 47 L12 38 L25 18 Z",
    detail: "M32 13 L36 40 H28 Z M18 38 H46",
  },
  // Lynx Highliner
  mediumtransport01: {
    hull: "M32 6 L39 16 L43 32 L54 44 L51 49 L41 46 L38 56 L26 56 L23 46 L13 49 L10 44 L21 32 L25 16 Z",
    detail: "M32 14 V50 M26 24 H38 M25 36 H39",
  },
  // Kestrel Mk II
  smallcombat01_nx: {
    hull: "M32 8 L42 26 L54 46 L44 50 L36 46 L32 54 L28 46 L20 50 L10 46 L22 26 Z",
    detail: "M32 17 L36 38 H28 Z",
  },
};

/** The ship's art, by journal ship type in any case ("Python_NX", "python_nx"); null when EDAssets has none. */
export function shipIcon(shipType: string): string | null {
  const file = FILES[shipType.toLowerCase()];
  return file ? `${import.meta.env.BASE_URL}ships/${file}.png` : null;
}

/** The drawing for a hull without art; null for a ship newer than this list. */
export function shipSilhouette(shipType: string): Silhouette | null {
  return SILHOUETTES[shipType.toLowerCase()] ?? null;
}
