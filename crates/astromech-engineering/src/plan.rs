//! Build plan → materials: what each target costs, the total against the inventory, trader swaps
//! from surplus, and where to farm the rest.
//!
//! Since 3.0 a grade must be completed before the next one opens, each roll costs one full grade
//! recipe, and the number of rolls per grade depends on engineer rank and luck. [`Rolls`] is an
//! estimate the user can change. A different blueprint starts again from grade 1.
//!
//! A plan may also swap modules or empty slots. [`refit`] works out which of those swaps are still
//! to do, against the ship as the journal last showed it, and gives the ship with them done;
//! costs, stats and the engineer trip are all worked out on that ship.

use crate::data;
use crate::fleet::{bay, fitted_module, slot_name, sort_modules, Applied, Bay, KnownSlot, Ship, Stored};
use astromech_journal::{ModEngineering, ModuleSnap};
use astromech_materials::catalog::{self, Kind, Spec};
use astromech_materials::{Ledger, SourceNote};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Estimated rolls to complete grades 1–5.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Rolls(pub [u32; 5]);

impl Default for Rolls {
    fn default() -> Self {
        Rolls([1, 2, 3, 4, 5])
    }
}

impl Rolls {
    pub fn of(&self, grade: u8) -> u32 {
        self.0.get(grade.saturating_sub(1) as usize).copied().unwrap_or(1).max(1)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Plan {
    pub ship_id: i64,
    pub targets: Vec<Target>,
    #[serde(default)]
    pub rolls: Rolls,
    /// Modules to change before engineering. One per slot: a later one replaces an earlier one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub swaps: Vec<ModuleSwap>,
}

/// A change to what is fitted in one slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct ModuleSwap {
    pub slot: String,
    /// The new module's journal symbol, or `None` to leave the slot empty.
    pub item: Option<String>,
    /// The copy in storage to fit, from [`crate::Fleet::stored_modules`]; without it the module is
    /// bought new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stored: Option<StoredRef>,
}

/// Which stored module a swap means: a [`Stored`]'s own fields. The core looks the copy up, so
/// what these say of its engineering only helps to find it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct StoredRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub storage_slot: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    pub item: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub system: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blueprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub grade: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename = "PlanTarget")]
pub struct Target {
    pub slot: String,
    pub blueprint: String,
    pub grade: u8,
    #[serde(default)]
    pub experimental: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct PlanResult {
    pub ship_id: i64,
    pub rolls: Rolls,
    pub targets: Vec<TargetCost>,
    /// Every material the plan uses, rarest first.
    pub materials: Vec<MatLine>,
    pub trades: Vec<Trade>,
    /// What to collect for whatever is still short after the trades, rarest first.
    pub farm: Vec<FarmStep>,
    /// Where each of the plan's module swaps stands.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub swaps: Vec<SwapStatus>,
    pub snapshot_ts: Option<String>,
}

/// Where a module swap stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum SwapState {
    /// Still to do, with a new module.
    Buy,
    /// Still to do, with a copy in storage.
    Stored,
    /// The slot is still to be emptied.
    Strip,
    /// The ship already has it.
    Done,
    /// It can't be done, so nothing counts it.
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct SwapStatus {
    pub slot: String,
    pub slot_name: String,
    /// The module to fit; `None` empties the slot.
    pub item: Option<String>,
    pub name: Option<String>,
    pub state: SwapState,
    /// [`Stored::key`] of the copy to fit, when `state` is `stored`.
    pub stored: Option<String>,
    /// Why it is ignored, or bought although it named a stored copy.
    pub note: Option<String>,
}

/// Several ships' plans against one inventory: `materials`, `trades` and `farm` are for all of
/// them together, so nothing held is counted for two ships.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct CombinedPlanResult {
    /// In the plans' order.
    pub ships: Vec<ShipNeeds>,
    /// Ships with a plan that are no longer in the fleet.
    pub not_in_fleet: Vec<i64>,
    pub materials: Vec<MatLine>,
    pub trades: Vec<Trade>,
    pub farm: Vec<FarmStep>,
    pub snapshot_ts: Option<String>,
}

/// One ship's part of a [`CombinedPlanResult`].
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct ShipNeeds {
    pub ship_id: i64,
    pub rolls: Rolls,
    pub targets: Vec<TargetCost>,
    pub swaps: Vec<SwapStatus>,
    /// Each material this ship's plan uses and how many.
    pub materials: Vec<(String, i64)>,
    /// The part of the combined `farm` this ship is waiting for, each material with the count to
    /// hold when done (what `shopping_set` takes). A material two ships need is in both lists with
    /// the count that covers both.
    pub shopping: Vec<CollectUntil>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct CollectUntil {
    pub id: String,
    pub until: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct TargetCost {
    pub slot: String,
    pub slot_name: String,
    pub module: String,
    /// The module's group, for the engineers who work on it.
    #[serde(skip)]
    pub group: Option<String>,
    pub blueprint: String,
    pub blueprint_name: String,
    pub grade: u8,
    pub experimental: Option<String>,
    pub experimental_name: Option<String>,
    /// Current state of the module, if engineered.
    pub from: Option<Applied>,
    /// (grade, rolls) still to do.
    pub steps: Vec<(u8, u32)>,
    pub experimental_needed: bool,
    pub materials: Vec<(String, i64)>,
    /// Engineers who can apply the top grade.
    pub engineers: Vec<String>,
    /// Why nothing is needed, or what is wrong with the target.
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct MatLine {
    pub id: String,
    pub name: String,
    pub kind: Option<Kind>,
    pub group: String,
    pub grade: u8,
    pub need: i64,
    pub have: i64,
    pub short: i64,
    pub capacity: i64,
    /// Needs more than fits in storage at once: craft in batches.
    pub over_cap: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceNote>,
}

/// Collect `collect` of one material, then make the `then` trades with it. Raw shortfalls are
/// farmed as the grade 4 of their category, most encoded ones as Adaptive Encryptors Capture
/// (`astromech_materials::farm::anchor`).
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct FarmStep {
    pub id: String,
    pub name: String,
    pub kind: Option<Kind>,
    pub grade: u8,
    pub collect: i64,
    /// Held now (some of it may be reserved for the plan).
    pub have: i64,
    pub capacity: i64,
    /// `have + collect` is more than storage holds at once: collect and trade in batches.
    pub over_cap: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceNote>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<Trade>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Trade {
    pub give_id: String,
    pub give_name: String,
    pub give: i64,
    pub get_id: String,
    pub get_name: String,
    pub get: i64,
    pub trader: String,
}

/// Cost of one target against the ship's current module.
pub fn cost_target(ship: &Ship, t: &Target, rolls: &Rolls) -> TargetCost {
    let fitted = ship.modules.iter().find(|m| m.slot.eq_ignore_ascii_case(&t.slot));
    let bp = data::blueprint(&t.blueprint);
    let ex = t.experimental.as_deref().filter(|e| !e.is_empty()).and_then(data::experimental);
    let mut out = TargetCost {
        slot: t.slot.clone(),
        slot_name: fitted.map(|m| m.slot_name.clone()).unwrap_or_else(|| slot_name(&t.slot)),
        module: fitted.map(|m| m.name.clone()).unwrap_or_default(),
        group: fitted.and_then(|m| m.group.clone()),
        blueprint: bp.map(|(id, _)| id.to_string()).unwrap_or_else(|| t.blueprint.clone()),
        blueprint_name: bp.map(|(_, b)| b.name.clone()).unwrap_or_else(|| t.blueprint.clone()),
        grade: t.grade,
        experimental: ex.map(|(id, _)| id.to_string()),
        experimental_name: ex.map(|(_, e)| e.name.clone()),
        from: fitted.and_then(|m| m.engineering.clone()),
        steps: vec![],
        experimental_needed: false,
        materials: vec![],
        engineers: vec![],
        note: None,
    };
    let Some(m) = fitted else {
        out.note = Some("No module in this slot.".into());
        return out;
    };
    let Some((bp_id, bp)) = bp else {
        out.note = Some(format!("Unknown blueprint {}.", t.blueprint));
        return out;
    };
    let allowed = m.group.as_deref().and_then(data::group);
    if !allowed.is_some_and(|g| g.blueprints.iter().any(|b| b == bp_id)) {
        out.note = Some(format!("{} cannot take {}.", m.name, bp.name));
        return out;
    }
    // Some blueprints have only one grade (Expanded Capacity is G5 only).
    let lowest = bp.grades.iter().map(|g| g.grade).min().unwrap_or(1);
    let target = t.grade.clamp(lowest, bp.max_grade());
    out.grade = target;
    let mut notes: Vec<String> = vec![];
    let same = m.engineering.as_ref().filter(|e| e.blueprint.eq_ignore_ascii_case(bp_id));
    let (start, done_q) = match same {
        Some(e) if e.grade >= lowest => (e.grade, e.quality),
        _ => (lowest, 0.0),
    };
    if same.is_none() && m.engineering.is_some() {
        notes.push(format!("Replaces the current blueprint; starts again at grade {lowest}."));
    }
    let mut mats: BTreeMap<String, i64> = BTreeMap::new();
    if start <= target {
        for g in start..=target {
            let Some(rec) = bp.grade(g) else { continue };
            let r = rolls.of(g);
            let n = if g == start && same.is_some() { ((1.0 - done_q) * r as f64).ceil().max(0.0) as u32 } else { r };
            if n == 0 {
                continue;
            }
            out.steps.push((g, n));
            if rec.materials.is_empty() {
                notes.push(format!("No recipe data for G{g}: its materials are not counted."));
            }
            for (id, c) in &rec.materials {
                *mats.entry(id.clone()).or_default() += c * n as i64;
            }
        }
    } else {
        notes.push(format!("Already grade {start}, above the target."));
    }
    if let Some((ex_id, e)) = ex {
        let has = m
            .engineering
            .as_ref()
            .and_then(|a| a.experimental.as_deref())
            .is_some_and(|x| x.eq_ignore_ascii_case(ex_id));
        let fits = allowed.is_some_and(|g| g.experimentals.iter().any(|x| x == ex_id));
        if !fits {
            notes.push(format!("{} cannot take {}.", m.name, e.name));
        } else if !has || same.is_none() {
            out.experimental_needed = true;
            for (id, c) in &e.materials {
                *mats.entry(id.clone()).or_default() += c;
            }
        }
    }
    out.engineers = allowed.map(|g| g.engineers_for(bp_id, target).to_vec()).unwrap_or_default();
    if out.steps.is_empty() && !out.experimental_needed && notes.is_empty() {
        notes.push("Already done.".into());
    }
    out.note = (!notes.is_empty()).then(|| notes.join(" "));
    out.materials = mats.into_iter().collect();
    out
}

/// The modules once the plan is done: each target's blueprint at its grade, fully rolled (the
/// rolls [`cost_target`] counts finish every grade), with the target's experimental. As in the
/// game, a module already above the target grade on the same blueprint (or at it, fully rolled)
/// keeps its grade and roll, and its experimental stays unless the target names another. A targeted module's
/// journal `Modifiers` are dropped, so its stats follow the planned blueprint and roll, unless
/// the plan leaves it exactly as it is. Targets `cost_target` rejects (no module in the slot, an
/// unknown blueprint, or one the module can't take) change nothing.
pub fn planned_modules(modules: &[ModuleSnap], targets: &[Target]) -> Vec<ModuleSnap> {
    let mut out = modules.to_vec();
    for t in targets {
        let Some(m) = out.iter_mut().find(|m| m.slot.eq_ignore_ascii_case(&t.slot)) else { continue };
        let Some((bp_id, bp)) = data::blueprint(&t.blueprint) else { continue };
        let group = data::module(&m.item).and_then(|i| data::group(&i.group));
        if !group.is_some_and(|g| g.blueprints.iter().any(|b| b == bp_id)) {
            continue;
        }
        let lowest = bp.grades.iter().map(|g| g.grade).min().unwrap_or(1);
        let grade = t.grade.clamp(lowest, bp.max_grade());
        let same = m.engineering.take().filter(|e| e.blueprint.eq_ignore_ascii_case(bp_id));
        // Above the target grade, or at it and fully rolled, the module keeps its grade and roll.
        let (level, quality, kept) = match &same {
            Some(e) if e.level > grade || (e.level == grade && e.quality >= 1.0) => (e.level, e.quality, true),
            _ => (grade, 1.0, false),
        };
        let named = t
            .experimental
            .as_deref()
            .and_then(data::experimental)
            .map(|(id, _)| id)
            .filter(|id| group.is_some_and(|g| g.experimentals.iter().any(|x| x == id)));
        let unchanged = |e: &ModEngineering| {
            kept && named.is_none_or(|id| e.experimental.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(id)))
        };
        let modifiers = same.as_ref().filter(|e| unchanged(e)).map(|e| e.modifiers.clone()).unwrap_or_default();
        let (experimental, experimental_localised) = match (named, same) {
            (Some(id), _) => (Some(id.to_string()), None),
            (None, Some(e)) => (e.experimental, e.experimental_localised),
            (None, None) => (None, None),
        };
        m.engineering = Some(ModEngineering {
            blueprint: bp_id.to_string(),
            level,
            quality,
            experimental,
            experimental_localised,
            engineer: None,
            modifiers,
        });
    }
    out
}

/// A ship with a plan's pending swaps done, and where each swap stands.
#[derive(Debug, Clone)]
pub struct Refit {
    pub ship: Ship,
    pub swaps: Vec<SwapStatus>,
}

const ESTIMATE: &str = "Estimate: the journal doesn't give a stored module's roll or experimental, so its grade \
                        counts as complete and any experimental as still to apply.";

/// `ship` with `swaps` done, using the copies in `stored` they name. A swap the ship already has
/// changes nothing, so the fitted module keeps its real rolls and stats. A new module arrives
/// unengineered; a stored one with its blueprint and grade, taken as fully rolled and with no
/// experimental, which the journal doesn't tell. A swap that can't be done (a slot the ship
/// doesn't have, a module that doesn't fit it) is left out with a note.
pub fn refit(ship: &Ship, swaps: &[ModuleSwap], stored: &[Stored]) -> Refit {
    refit_with(ship, swaps, stored, &mut BTreeSet::new())
}

/// [`refit`], leaving alone the stored copies in `taken` (by [`Stored::key`]) and adding the ones
/// it uses.
fn refit_with(ship: &Ship, swaps: &[ModuleSwap], stored: &[Stored], taken: &mut BTreeSet<String>) -> Refit {
    let mut ship = ship.clone();
    let mut out = vec![];
    for (i, swap) in swaps.iter().enumerate() {
        if swaps[i + 1..].iter().any(|later| later.slot.eq_ignore_ascii_case(&swap.slot)) {
            continue;
        }
        let known = ship.slots.iter().find(|k| k.slot.eq_ignore_ascii_case(&swap.slot)).cloned();
        let mut status = SwapStatus {
            slot: known.as_ref().map_or(&swap.slot, |k| &k.slot).clone(),
            slot_name: slot_name(known.as_ref().map_or(&swap.slot, |k| &k.slot)),
            item: swap.item.clone(),
            name: swap.item.as_deref().map(module_name),
            state: SwapState::Ignored,
            stored: None,
            note: None,
        };
        let Some(known) = known else {
            status.note = Some("This ship has no such slot.".into());
            out.push(status);
            continue;
        };
        let at = ship.loadout.iter().position(|m| m.slot.eq_ignore_ascii_case(&known.slot));
        let Some(item) = swap.item.as_deref() else {
            status.state = if at.is_some() { SwapState::Strip } else { SwapState::Done };
            ship.loadout.retain(|m| !m.slot.eq_ignore_ascii_case(&known.slot));
            ship.modules.retain(|m| !m.slot.eq_ignore_ascii_case(&known.slot));
            out.push(status);
            continue;
        };
        let copy = swap.stored.as_ref().and_then(|r| find_stored(r, item, stored, taken));
        let fitted = at.map(|i| &ship.loadout[i]);
        if fitted.is_some_and(|m| is_done(m, item, copy)) {
            status.state = SwapState::Done;
        } else if let Some(why) = misfit(&ship, &known, item) {
            status.note = Some(why);
        } else {
            status.state = if copy.is_some() { SwapState::Stored } else { SwapState::Buy };
            if copy.is_none() && swap.stored.is_some() {
                status.note = Some("That stored module is gone or already used; counted as a new one.".into());
            }
            let copy = copy.map(|(c, _)| c);
            taken.extend(copy.map(|c| c.key.clone()));
            status.stored = copy.map(|c| c.key.clone());
            let new = ModuleSnap {
                slot: known.slot.clone(),
                item: item.to_string(),
                on: true,
                priority: fitted.map_or(0, |m| m.priority),
                engineering: copy.and_then(|c| {
                    Some(ModEngineering {
                        blueprint: c.blueprint.clone()?,
                        level: c.grade.unwrap_or(0),
                        quality: 1.0,
                        experimental: None,
                        experimental_localised: None,
                        engineer: None,
                        modifiers: vec![],
                    })
                }),
            };
            ship.modules.retain(|m| !m.slot.eq_ignore_ascii_case(&known.slot));
            ship.modules.push(fitted_module(&new));
            sort_modules(&mut ship.modules);
            match at {
                Some(i) => ship.loadout[i] = new,
                None => ship.loadout.push(new),
            }
        }
        out.push(status);
    }
    Refit { ship, swaps: out }
}

/// The copy `r` names that isn't `taken`, and whether it is surely that one: the journal's
/// `StorageSlot` says so. Otherwise it is a copy just like it, since the slot numbers and the
/// system change as modules are stored and moved.
fn find_stored<'a>(
    r: &StoredRef,
    item: &str,
    stored: &'a [Stored],
    taken: &BTreeSet<String>,
) -> Option<(&'a Stored, bool)> {
    let blueprint = r.blueprint.as_deref().map(data::canonical_blueprint);
    let free: Vec<&Stored> = stored
        .iter()
        .filter(|s| s.item.eq_ignore_ascii_case(item) && s.item.eq_ignore_ascii_case(&r.item))
        .filter(|s| blueprint.is_none() || s.blueprint == blueprint)
        .filter(|s| r.grade.is_none() || s.grade == r.grade)
        .filter(|s| !taken.contains(&s.key))
        .collect();
    let same_key = |s: &Stored| r.key.as_deref() == Some(s.key.as_str());
    let same_slot = |s: &Stored| {
        s.storage_slot.is_some()
            && match r.storage_slot {
                // A key that says otherwise means the slot has another copy now.
                Some(_) => s.storage_slot == r.storage_slot && (r.key.is_none() || same_key(s)),
                None => same_key(s),
            }
    };
    if let Some(s) = free.iter().find(|s| same_slot(s)) {
        return Some((s, true));
    }
    let alike = |s: &Stored| s.blueprint == blueprint && s.grade == r.grade;
    free.iter()
        .find(|s| same_key(s))
        .or_else(|| free.iter().find(|s| alike(s) && s.system == r.system))
        .or_else(|| free.iter().find(|s| alike(s)))
        .map(|s| (*s, false))
}

/// Whether fitted module `m` is already what a swap to `item` asks for, given the stored copy it
/// named if one is still there ([`find_stored`]). A copy surely still in storage isn't fitted yet.
/// One only just like it is the other of a pair when `m` has at least its engineering: `m` is
/// then the one the swap meant, and must keep the rolls made on it since.
fn is_done(m: &ModuleSnap, item: &str, copy: Option<(&Stored, bool)>) -> bool {
    m.item.eq_ignore_ascii_case(item)
        && match copy {
            None => true,
            Some((_, true)) => false,
            Some((c, false)) => c.blueprint.as_deref().is_none_or(|b| {
                m.engineering.as_ref().is_some_and(|e| e.blueprint.eq_ignore_ascii_case(b) && Some(e.level) >= c.grade)
            }),
        }
}

fn module_name(item: &str) -> String {
    data::module(item).map(|i| i.display()).unwrap_or_else(|| item.to_string())
}

/// Why `item` can't go in `slot`, if it can't. A module the catalogue doesn't have is let
/// through, and the ship's stats then list it as unresolved.
///
/// The size of a core or military bay is not checked, except for life support and sensors: the
/// journal doesn't give it, `ships.json` has no bays (generating them is a deferred catalogue
/// item), and these take smaller modules, so the fitted one says only what the bay takes at least.
/// An oversize module there gives stats the ship can't reach; refusing it would block a real one.
fn misfit(ship: &Ship, slot: &KnownSlot, item: &str) -> Option<String> {
    let bay = bay(&slot.slot)?;
    if let Some(info) = data::module(item) {
        let symbol = item.to_ascii_lowercase();
        let class = info.class.unwrap_or(0);
        let core = matches!(info.group.as_str(), "pp" | "t" | "fsd" | "ls" | "pd" | "s");
        let goes = match bay {
            Bay::Armour => symbol.starts_with(&format!("{}_armour_", ship.ship_type)),
            Bay::Core(group) => info.group == group,
            Bay::Weapon(_) => symbol.starts_with("hpt_") && class > 0,
            Bay::Utility => symbol.starts_with("hpt_") && class == 0,
            Bay::Internal(_) => symbol.starts_with("int_") && !core,
        };
        if !goes {
            return Some(format!("{} doesn't go in {}.", info.display(), slot_name(&slot.slot)));
        }
    }
    let most = match bay {
        Bay::Armour => None,
        Bay::Utility => Some(0),
        Bay::Weapon(size) | Bay::Internal(Some(size)) => Some(size),
        // The game fits these two only at the bay's own size.
        Bay::Core("ls" | "s") => slot.class,
        Bay::Core(_) | Bay::Internal(None) => None,
    };
    let (most, class) = most.zip(data::module_class(item))?;
    (class > most)
        .then(|| format!("{} is too big for {}: it takes class {most}.", module_name(item), slot_name(&slot.slot)))
}

/// The cost of each target on the refitted ship, saying where a swap bears on it.
fn cost_targets(refit: &Refit, plan: &Plan) -> Vec<TargetCost> {
    let mut targets: Vec<TargetCost> = plan.targets.iter().map(|t| cost_target(&refit.ship, t, &plan.rolls)).collect();
    for t in &mut targets {
        let Some(swap) = refit.swaps.iter().find(|s| s.slot.eq_ignore_ascii_case(&t.slot)) else { continue };
        let more = match swap.state {
            SwapState::Strip | SwapState::Done if swap.item.is_none() => {
                t.note = Some("The plan leaves this slot empty.".into());
                continue;
            }
            SwapState::Stored if t.from.as_ref().is_some_and(|e| e.blueprint == t.blueprint) => ESTIMATE,
            _ => match &swap.note {
                Some(n) => n,
                None => continue,
            },
        };
        t.note = Some(t.note.take().map_or_else(|| more.to_string(), |n| format!("{n} {more}")));
    }
    targets
}

fn needs(targets: &[TargetCost]) -> BTreeMap<String, i64> {
    let mut need = BTreeMap::new();
    for (id, n) in targets.iter().flat_map(|t| &t.materials) {
        *need.entry(id.clone()).or_default() += n;
    }
    need
}

fn mat_lines(need: &BTreeMap<String, i64>, ledger: &Ledger) -> Vec<MatLine> {
    let mut lines: Vec<MatLine> = need.iter().map(|(id, n)| mat_line(id, *n, ledger)).collect();
    lines.sort_by(|a, b| b.grade.cmp(&a.grade).then_with(|| a.name.cmp(&b.name)));
    lines
}

/// What `plan` costs on `ship`, with the modules in `stored` for its swaps.
pub fn evaluate(ship: &Ship, plan: &Plan, stored: &[Stored], ledger: &Ledger) -> PlanResult {
    let refit = refit(ship, &plan.swaps, stored);
    let targets = cost_targets(&refit, plan);
    let need = needs(&targets);
    let (trades, left, spare) = suggest_trades(&need, ledger);
    PlanResult {
        ship_id: plan.ship_id,
        rolls: plan.rolls,
        targets,
        materials: mat_lines(&need, ledger),
        trades,
        farm: farm_route(&left, &spare, ledger),
        swaps: refit.swaps,
        snapshot_ts: ledger.snapshot_ts.clone(),
    }
}

/// What several ships' plans cost together: their needs are summed before the inventory, the
/// trades and the farming are worked out, so no two of them spend the same materials. A stored
/// module two plans name goes to the first.
pub fn evaluate_many(ships: &[Ship], plans: &[Plan], stored: &[Stored], ledger: &Ledger) -> CombinedPlanResult {
    let mut out = vec![];
    let mut not_in_fleet = vec![];
    let mut total: BTreeMap<String, i64> = BTreeMap::new();
    let mut taken = BTreeSet::new();
    for plan in plans {
        let Some(ship) = ships.iter().find(|s| s.id == plan.ship_id) else {
            not_in_fleet.push(plan.ship_id);
            continue;
        };
        let refit = refit_with(ship, &plan.swaps, stored, &mut taken);
        let targets = cost_targets(&refit, plan);
        let need = needs(&targets);
        for (id, n) in &need {
            *total.entry(id.clone()).or_default() += n;
        }
        out.push(ShipNeeds {
            ship_id: plan.ship_id,
            rolls: plan.rolls,
            targets,
            swaps: refit.swaps,
            materials: need.into_iter().collect(),
            shopping: vec![],
        });
    }
    let (trades, left, spare) = suggest_trades(&total, ledger);
    let farm = farm_route(&left, &spare, ledger);
    for ship in &mut out {
        let waits_for = |id: &str| left.contains_key(id) && ship.materials.iter().any(|(m, _)| m == id);
        ship.shopping = farm
            .iter()
            .filter(|f| waits_for(&f.id) || f.then.iter().any(|t| waits_for(&t.get_id)))
            .map(|f| CollectUntil { id: f.id.clone(), until: f.have + f.collect })
            .collect();
    }
    CombinedPlanResult {
        ships: out,
        not_in_fleet,
        materials: mat_lines(&total, ledger),
        trades,
        farm,
        snapshot_ts: ledger.snapshot_ts.clone(),
    }
}

fn mat_line(id: &str, need: i64, ledger: &Ledger) -> MatLine {
    let spec = catalog::lookup(id);
    let have = ledger.count(id);
    let grade = spec.map(|s| s.grade).unwrap_or(1);
    let capacity = catalog::capacity(grade);
    MatLine {
        id: id.to_string(),
        name: spec.map(|s| ledger.display_name(s)).unwrap_or_else(|| id.to_string()),
        kind: spec.map(|s| s.kind),
        group: spec.map(|s| s.group.to_string()).unwrap_or_default(),
        grade,
        need,
        have,
        short: (need - have).max(0),
        capacity,
        over_cap: need > capacity,
        sources: spec.map(astromech_materials::hge::sources_for).unwrap_or_default(),
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Material trader exchange for one trade block: give `.0` of `from` for `.1` of `to`.
/// 6:1 per grade up, 1:3 per grade down, another ×6 when the category changes
/// (same rule as EDDiscovery's trader panel).
pub fn rate(from: &Spec, to: &Spec) -> Option<(i64, i64)> {
    if from.kind != to.kind || !from.on_trader || !to.on_trader || from.id == to.id {
        return None;
    }
    let cross: i64 = if from.group != to.group { 6 } else { 1 };
    let (give, get) = if from.grade < to.grade {
        (6i64.pow((to.grade - from.grade) as u32) * cross, 1)
    } else if from.grade > to.grade {
        (cross, 3i64.pow((from.grade - to.grade) as u32))
    } else {
        (cross, 1)
    };
    let g = gcd(give, get);
    Some((give / g, get / g))
}

/// Value kept per unit traded (1.0 = lossless). Higher is better.
fn efficiency(from: &Spec, to: &Spec, give: i64, get: i64) -> f64 {
    let v = |s: &Spec| 6f64.powi(s.grade as i32 - 1);
    (v(to) * get as f64) / (v(from) * give as f64)
}

/// Greedy trader plan: rarest shortfall first, each from the donor that loses the least value,
/// preferring donors closest to their cap. Only spends what the plan itself does not need.
/// Returns the trades, what is still short, and what is still spare afterwards.
pub fn suggest_trades(
    need: &BTreeMap<String, i64>,
    ledger: &Ledger,
) -> (Vec<Trade>, BTreeMap<String, i64>, BTreeMap<String, i64>) {
    let mut spare: BTreeMap<&'static str, i64> = BTreeMap::new();
    for s in catalog::catalog().iter().filter(|s| s.on_trader) {
        let n = ledger.count(s.id) - need.get(s.id).copied().unwrap_or(0);
        if n > 0 {
            spare.insert(s.id, n);
        }
    }
    let mut short: Vec<(&'static Spec, i64)> = need
        .iter()
        .filter_map(|(id, n)| {
            let s = catalog::lookup(id)?;
            let gap = n - ledger.count(id);
            (gap > 0).then_some((s, gap))
        })
        .collect();
    short.sort_by(|a, b| b.0.grade.cmp(&a.0.grade).then_with(|| a.0.id.cmp(b.0.id)));
    let mut left: BTreeMap<String, i64> =
        need.iter().map(|(id, n)| (id.clone(), (n - ledger.count(id)).max(0))).filter(|(_, n)| *n > 0).collect();
    let mut trades = vec![];
    for (to, mut gap) in short {
        // the trader won't fill past the storage cap
        let mut held = ledger.count(to.id);
        let cap = catalog::capacity(to.grade);
        let mut donors: Vec<(&'static Spec, i64, i64, f64, f64)> = spare
            .iter()
            .filter_map(|(id, n)| {
                let from = catalog::lookup(id)?;
                let (give, get) = rate(from, to)?;
                let fill = *n as f64 / catalog::capacity(from.grade) as f64;
                Some((from, give, get, efficiency(from, to, give, get), fill))
            })
            .collect();
        donors.sort_by(|a, b| {
            b.3.partial_cmp(&a.3)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.4.partial_cmp(&a.4).unwrap_or(std::cmp::Ordering::Equal))
        });
        for (from, give, get, _, _) in donors {
            if gap <= 0 {
                break;
            }
            let avail = spare.get(from.id).copied().unwrap_or(0);
            let blocks = ((gap + get - 1) / get).min(avail / give).min((cap - held).max(0) / get);
            if blocks <= 0 {
                continue;
            }
            *spare.entry(from.id).or_default() -= blocks * give;
            let got = blocks * get;
            gap -= got;
            held += got;
            trades.push(Trade {
                give_id: from.id.to_string(),
                give_name: ledger.display_name(from),
                give: blocks * give,
                get_id: to.id.to_string(),
                get_name: ledger.display_name(to),
                get: got,
                trader: to.kind.trader().to_string(),
            });
        }
        left.insert(to.id.to_string(), gap.max(0));
    }
    left.retain(|_, n| *n > 0);
    let spare = spare.into_iter().filter(|(_, n)| *n > 0).map(|(k, n)| (k.to_string(), n)).collect();
    (trades, left, spare)
}

/// Group the remaining shortfalls by what to farm for them (see [`FarmStep`]).
pub fn farm_route(left: &BTreeMap<String, i64>, spare: &BTreeMap<String, i64>, ledger: &Ledger) -> Vec<FarmStep> {
    struct Acc {
        spec: Option<&'static Spec>,
        direct: i64,
        for_trades: i64,
        then: Vec<Trade>,
    }
    let mut acc: BTreeMap<String, Acc> = BTreeMap::new();
    for (id, &short) in left {
        let spec = catalog::lookup(id);
        let anchor = spec.map(astromech_materials::farm::anchor);
        let rate = spec.zip(anchor).and_then(|(s, a)| rate(a, s).map(|r| (s, a, r)));
        match rate {
            Some((s, a, (give, get))) => {
                let blocks = (short + get - 1) / get;
                let e = acc.entry(a.id.to_string()).or_insert(Acc {
                    spec: Some(a),
                    direct: 0,
                    for_trades: 0,
                    then: vec![],
                });
                e.for_trades += blocks * give;
                e.then.push(Trade {
                    give_id: a.id.to_string(),
                    give_name: ledger.display_name(a),
                    give: blocks * give,
                    get_id: s.id.to_string(),
                    get_name: ledger.display_name(s),
                    get: blocks * get,
                    trader: s.kind.trader().to_string(),
                });
            }
            None => {
                acc.entry(id.clone()).or_insert(Acc { spec, direct: 0, for_trades: 0, then: vec![] }).direct += short;
            }
        }
    }
    let mut out: Vec<FarmStep> = acc
        .into_iter()
        .filter_map(|(id, a)| {
            let total = a.direct + a.for_trades;
            let collect = (total - if a.for_trades > 0 { spare.get(&id).copied().unwrap_or(0) } else { 0 }).max(0);
            if collect == 0 && a.then.is_empty() {
                return None;
            }
            let grade = a.spec.map(|s| s.grade).unwrap_or(1);
            let have = ledger.count(&id);
            let capacity = catalog::capacity(grade);
            Some(FarmStep {
                name: a.spec.map(|s| ledger.display_name(s)).unwrap_or_else(|| id.clone()),
                kind: a.spec.map(|s| s.kind),
                grade,
                collect,
                have,
                capacity,
                over_cap: have + collect > capacity,
                sources: a.spec.map(astromech_materials::hge::sources_for).unwrap_or_default(),
                then: a.then,
                id,
            })
        })
        .collect();
    out.sort_by(|a, b| b.grade.cmp(&a.grade).then_with(|| b.collect.cmp(&a.collect)).then_with(|| a.name.cmp(&b.name)));
    out
}
