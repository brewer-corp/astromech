#!/usr/bin/env python3
"""Generate the static Saira Semi Condensed TTF instances bundled in `crates/astromech-hud`.

    python3 scripts/gen-saira-fonts.py --src /path/to/Saira[wdth,wght].ttf \
        --out crates/astromech-hud/assets/fonts

Why static instances instead of loading the variable font directly:
- `gpui::Font` 0.3.0 has no `stretch`/`wdth` variation axis, and `gpui_platform_windows`
  hardcodes `DWRITE_FONT_STRETCH_NORMAL` in `IDWriteFontSet::GetMatchingFonts`.
- DirectWrite's WWS parser strips `"Semi Condensed"` into `DWRITE_FONT_STRETCH_SEMI_CONDENSED`
  unless `OS/2.usWidthClass = 5`, `OS/2.fsSelection` WWS bit (`0x0100`), and `nameID 21/22` are
  explicitly stamped.
- The 2020 OFL-1.1 Saira v2 variable TTF (`Saira[wdth,wght].ttf`, same upstream source as
  `@fontsource-variable/saira`) carries the OpenType `GSUB tnum` table needed for tabular
  figures, whereas the older 2016 static `ofl/sairasemicondensed` TTFs lacked `tnum`.

Requires: `pip install fonttools`
"""
from __future__ import annotations

import argparse
from pathlib import Path

INSTANCES = [
    ("Regular", 400, 0x01C0),   # REGULAR (0x0040) | USE_TYPO_METRICS (0x0080) | WWS (0x0100)
    ("Medium", 500, 0x0180),    # USE_TYPO_METRICS (0x0080) | WWS (0x0100)
    ("SemiBold", 600, 0x0180),  # USE_TYPO_METRICS (0x0080) | WWS (0x0100)
]

FAMILY = "Saira Semi Condensed"
WIDTH_AXIS = 87.5


def set_name(name_table, name_id: int, value: str) -> None:
    """Write `value` for Windows Unicode BMP (platformID=3, enc=1, lang=0x0409)."""
    name_table.setName(value, name_id, 3, 1, 0x0409)


def build_instance(src: Path, out_dir: Path, style: str, weight: int, fs_selection: int) -> Path:
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont

    font = TTFont(src)
    static = instantiateVariableFont(font, {"wdth": WIDTH_AXIS, "wght": float(weight)}, inplace=False)

    os2 = static["OS/2"]
    os2.usWeightClass = weight
    # Normal width class + WWS flag so GPUI 0.3's DWRITE_FONT_STRETCH_NORMAL query matches it.
    os2.usWidthClass = 5
    os2.fsSelection = fs_selection

    name = static["name"]
    win_family = FAMILY if style == "Regular" else f"{FAMILY} {style}"
    full_name = f"{FAMILY} {style}"
    ps_name = f"SairaSemiCondensed-{style}"
    set_name(name, 1, win_family)
    set_name(name, 2, "Regular")
    set_name(name, 4, full_name)
    set_name(name, 6, ps_name)
    set_name(name, 16, FAMILY)
    set_name(name, 17, style)
    set_name(name, 21, FAMILY)
    set_name(name, 22, style)

    out_path = out_dir / f"SairaSemiCondensed-{style}.ttf"
    static.save(out_path)
    return out_path


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--src", type=Path, required=True, help="Path to Saira[wdth,wght].ttf (OFL-1.1 v2)")
    ap.add_argument("--out", type=Path, default=Path("crates/astromech-hud/assets/fonts"))
    args = ap.parse_args()

    if not args.src.is_file():
        raise SystemExit(f"missing source font: {args.src}")
    args.out.mkdir(parents=True, exist_ok=True)
    for style, weight, fs_sel in INSTANCES:
        p = build_instance(args.src, args.out, style, weight, fs_sel)
        print(f"wrote {p} ({p.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
