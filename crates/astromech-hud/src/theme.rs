//! `DESIGN.md` color and typography tokens for GPUI native surfaces.
//!
//! Every hex value matches `DESIGN.md` and `app/src/design/tokens.css` verbatim.

pub const SAIRA_FAMILY: &str = "Saira Semi Condensed";

// Surfaces (`DESIGN.md` Colors)
pub const VOID: u32 = 0x0c0d_0fff;
/// Void at 92% opacity: the corner callout card over the game (`design.md §2`).
pub const VOID_92: u32 = 0x0c0d_0feb;
pub const HULL: u32 = 0x1a13_10ff;
pub const HULL_RAISED: u32 = 0x2418_11ff;
pub const ROW_HOVER: u32 = 0x2117_0fff;
pub const SEAM: u32 = 0x3a27_16ff;

// Orange ramp (`DESIGN.md` Colors)
pub const ORANGE: u32 = 0xff71_00ff;
pub const ORANGE_LIT: u32 = 0xffa0_4aff;
pub const ORANGE_MID: u32 = 0xd97a_34ff;
pub const ORANGE_DIM: u32 = 0x8a58_34ff;
pub const ON_ORANGE: u32 = 0x0c0d_0fff;

// Neutral greys (`DESIGN.md` Colors)
pub const WHITE: u32 = 0xffff_ffff;
pub const OPTIONS_GREY: u32 = 0xe0e0_e0ff;
pub const PROSE_GREY: u32 = 0xc4c4_c4ff;
pub const LABEL_GREY: u32 = 0x8c8c_8cff;
pub const GREY_DIM: u32 = 0x6a6a_6aff;

// Red (`DESIGN.md` Narrow Red Rule: hard errors only)
pub const ALARM_RED: u32 = 0xf041_2eff;
