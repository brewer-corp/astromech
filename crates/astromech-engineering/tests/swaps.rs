//! Module swaps in a build plan (astromech-045f): what they cost and where they send the
//! commander, when they count as done, and several ships' plans against one inventory.
#![allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)

use astromech_engineering::engineers::EngineerBuilder;
use astromech_engineering::{
    evaluate, evaluate_many, from_journal_dir, plan_trip, planned_modules, refit, Fleet, FleetBuilder, Hop, ModuleSwap,
    Plan, PlanResult, Rolls, Ship, Stored, StoredRef, SwapState, Target,
};
use astromech_journal::{EngineerSnap, JournalEvent, ModEngineering, ModuleSnap};
use astromech_materials::Ledger;
use std::path::Path;

fn journal(folder: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(folder)
}

/// The fixture journals, then `more` lines.
fn fleet_after(more: &[&str]) -> Fleet {
    let mut b = FleetBuilder::default();
    for p in astromech_journal::journal_logs(&journal("fixtures")) {
        for l in astromech_journal::parse_file(&p) {
            b.apply(&l.timestamp, &l.event);
        }
    }
    for line in more {
        let l = astromech_journal::parse_line(line).unwrap();
        b.apply(&l.timestamp, &l.event);
    }
    b.build("test")
}

fn ship(fleet: &Fleet, id: i64) -> &Ship {
    fleet.ships.iter().find(|s| s.id == id).unwrap()
}

fn target(slot: &str, blueprint: &str, grade: u8, experimental: Option<&str>) -> Target {
    Target { slot: slot.into(), blueprint: blueprint.into(), grade, experimental: experimental.map(Into::into) }
}

fn buy(slot: &str, item: &str) -> ModuleSwap {
    ModuleSwap { slot: slot.into(), item: Some(item.into()), stored: None }
}

fn strip(slot: &str) -> ModuleSwap {
    ModuleSwap { slot: slot.into(), item: None, stored: None }
}

/// The swap the window makes when the commander picks `s`.
fn fetch(slot: &str, s: &Stored) -> ModuleSwap {
    ModuleSwap {
        slot: slot.into(),
        item: Some(s.item.clone()),
        stored: Some(StoredRef {
            storage_slot: s.storage_slot,
            key: Some(s.key.clone()),
            item: s.item.clone(),
            system: s.system.clone(),
            blueprint: s.blueprint.clone(),
            grade: s.grade,
        }),
    }
}

fn plan(ship_id: i64, targets: Vec<Target>, swaps: Vec<ModuleSwap>) -> Plan {
    Plan { ship_id, targets, rolls: Rolls::default(), swaps }
}

fn cost(fleet: &Fleet, plan: &Plan) -> PlanResult {
    evaluate(ship(fleet, plan.ship_id), plan, &fleet.stored_modules, &Ledger::default())
}

fn states(r: &PlanResult) -> Vec<SwapState> {
    r.swaps.iter().map(|s| s.state).collect()
}

#[test]
fn a_plan_saved_before_swaps_reads_and_costs_the_same() {
    let old = r#"{"ship_id":7,"targets":[{"slot":"FrameShiftDrive","blueprint":"FSD_LongRange","grade":5,"experimental":"special_fsd_heavy"},{"slot":"MainEngines","blueprint":"Engine_Dirty","grade":5,"experimental":"special_engine_overloaded"}],"rolls":[1,2,3,4,5]}"#;
    let p: Plan = serde_json::from_str(old).unwrap();
    assert_eq!(p, astromech_engineering::sample_plan_input());
    assert_eq!(serde_json::to_string(&p).unwrap(), old);
    let fleet = from_journal_dir(&journal("fixtures"));
    let ledger = astromech_materials::replay_journal_dir(&journal("fixtures"));
    let r = evaluate(ship(&fleet, 7), &p, &fleet.stored_modules, &ledger);
    assert_eq!(r, astromech_engineering::sample_plan());
    assert!(r.swaps.is_empty());
}

/// A Vulture with a pulse laser, and nothing else in the fleet.
const VULTURE: &str = r#"{"timestamp":"2026-10-16T09:00:00Z","event":"Loadout","Ship":"vulture","ShipID":9,"Modules":[{"Slot":"LargeHardpoint1","Item":"hpt_pulselaser_fixed_large","On":true,"Priority":2,"Engineering":{"BlueprintName":"Weapon_Overcharged","Level":5,"Quality":1.0}}]}"#;

fn vulture() -> Fleet {
    let mut b = FleetBuilder::default();
    let l = astromech_journal::parse_line(VULTURE).unwrap();
    b.apply(&l.timestamp, &l.event);
    b.build("test")
}

#[test]
fn a_group_no_ship_has_can_be_swapped_in_costed_and_visited() {
    let fleet = vulture();
    let beam = "hpt_beamlaser_fixed_large";
    let group = &fleet.groups[&fleet.module_groups[beam]];
    assert_eq!(group.name, "Beam Laser");
    assert!(group.blueprints.iter().any(|b| b.id == "Weapon_Overcharged" && b.max_grade == Some(5)));
    assert!(group.experimentals.iter().any(|x| x.id == "special_thermal_vent"));
    // Every group a module can point at has its options.
    assert!(fleet.module_groups.values().all(|g| fleet.groups.contains_key(g)));

    // The pulse laser's grade 5 stays behind: the beam starts again.
    let overcharged = target("LargeHardpoint1", "Weapon_Overcharged", 3, Some("special_thermal_vent"));
    let r = cost(&fleet, &plan(9, vec![overcharged], vec![buy("LargeHardpoint1", beam)]));
    assert_eq!(states(&r), [SwapState::Buy]);
    let t = &r.targets[0];
    assert_eq!((t.module.as_str(), t.note.as_deref()), ("3C Beam Laser (fixed)", None));
    assert_eq!(t.steps, [(1, 1), (2, 2), (3, 3)]);
    assert!(t.experimental_needed && t.from.is_none() && !r.materials.is_empty());

    // The Dweller overcharges beam lasers to G3 only (pulse lasers to G4), so G3 is a stop there.
    let mut engs = EngineerBuilder::default();
    engs.apply(&JournalEvent::EngineerProgress {
        engineers: vec![EngineerSnap {
            engineer: "The Dweller".into(),
            engineer_id: None,
            progress: "Unlocked".into(),
            rank: Some(5),
            rank_progress: None,
        }],
    });
    let hop = |_: [f64; 3], _: [f64; 3]| Hop { ly: 1.0, jumps: 1, exact: false };
    let trip = plan_trip(&r.targets, &engs.build(), None, 20.0, &hop);
    assert_eq!(trip.stops.len(), 1);
    assert_eq!(trip.stops[0].engineer, "The Dweller");
    assert!(trip.stops[0].jobs.iter().all(|j| j.module == "3C Beam Laser (fixed)"), "{:?}", trip.stops[0].jobs);
    let g4 = target("LargeHardpoint1", "Weapon_Overcharged", 4, None);
    let r = cost(&fleet, &plan(9, vec![g4], vec![buy("LargeHardpoint1", beam)]));
    let trip = plan_trip(&r.targets, &engs.build(), None, 20.0, &hop);
    assert!(trip.stops.is_empty());
    assert_eq!(trip.blocked[0].job.module, "3C Beam Laser (fixed)");
}

#[test]
fn a_stored_module_carries_on_from_its_grade_until_it_is_fitted() {
    let fleet = fleet_after(&[]);
    // The recorded StoredModules: slot 1 holds a 5A drive with G3 Increased range.
    let drive = &fleet.stored_modules[0];
    assert_eq!(
        (drive.storage_slot, drive.blueprint.as_deref(), drive.grade),
        (Some(1), Some("FSD_LongRange"), Some(3))
    );
    let range = target("FrameShiftDrive", "FSD_LongRange", 5, Some("special_fsd_heavy"));
    let p = plan(7, vec![range], vec![fetch("FrameShiftDrive", drive)]);
    let r = cost(&fleet, &p);
    assert_eq!(states(&r), [SwapState::Stored]);
    assert_eq!(r.swaps[0].stored.as_ref(), Some(&drive.key));
    let t = &r.targets[0];
    // G3 counts as complete, unlike the fitted drive's G3 at 25%.
    assert_eq!(t.steps, [(4, 4), (5, 5)]);
    assert!(t.experimental_needed);
    assert!(t.note.as_deref().unwrap().contains("Estimate"), "{:?}", t.note);
    // The slot number alone finds it, and the core reads the engineering itself.
    let mut bare = p.clone();
    let r = bare.swaps[0].stored.as_mut().unwrap();
    (r.key, r.system, r.blueprint, r.grade) = (None, None, None, None);
    assert_eq!(cost(&fleet, &bare), cost(&fleet, &p));

    // Fetched and fitted, then crafted: the swap is done and the real rolls count.
    let retrieve = r#"{"timestamp":"2026-10-04T10:00:00Z","event":"ModuleRetrieve","Slot":"FrameShiftDrive","RetrievedItem":"$int_hyperdrive_size5_class5_name;","Ship":"krait_mkii","ShipID":7,"EngineerModifications":"FSD_LongRange","Level":3}"#;
    let loadout = r#"{"timestamp":"2026-10-04T10:01:00Z","event":"Loadout","Ship":"krait_mkii","ShipID":7,"Modules":[{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size5_class5","On":true,"Priority":0,"Engineering":{"BlueprintName":"FSD_LongRange","Level":3,"Quality":0.4}}]}"#;
    let craft = r#"{"timestamp":"2026-10-04T10:05:00Z","event":"EngineerCraft","Slot":"FrameShiftDrive","Engineer":"Felicity Farseer","BlueprintName":"FSD_LongRange","Level":4,"Quality":0.5,"Modifiers":[{"Label":"FSDOptimalMass","Value":1500.0,"OriginalValue":1050.0,"LessIsGood":0}]}"#;
    let fleet = fleet_after(&[retrieve, loadout, craft]);
    let r = cost(&fleet, &p);
    assert_eq!(states(&r), [SwapState::Done]);
    let t = &r.targets[0];
    assert_eq!(t.steps, [(4, 2), (5, 5)]);
    assert_eq!(t.note, None);
    let krait = ship(&fleet, 7);
    assert_eq!(refit(krait, &p.swaps, &fleet.stored_modules).ship, *krait, "the journal's stats stay");
}

/// Two identical plain drives in storage, and an engineered one.
const COPIES: &str = r#"{"timestamp":"2026-10-04T09:00:00Z","event":"StoredModules","MarketID":1,"StarSystem":"Sol","Items":[{"Name":"$int_hyperdrive_size5_class4_name;","StorageSlot":4,"StarSystem":"Sol"},{"Name":"$int_hyperdrive_size5_class4_name;","StorageSlot":5,"StarSystem":"Sol"},{"Name":"$int_hyperdrive_size5_class4_name;","StorageSlot":6,"StarSystem":"Sol","EngineerModifications":"FSD_LongRange","Level":2}]}"#;

fn krait_with_drive(engineering: &str) -> String {
    format!(
        r#"{{"timestamp":"2026-10-04T10:01:00Z","event":"Loadout","Ship":"krait_mkii","ShipID":7,"Modules":[{{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size5_class4","On":true,"Priority":0{engineering}}}]}}"#
    )
}

#[test]
fn identical_stored_copies_are_told_apart() {
    let fleet = fleet_after(&[COPIES]);
    let keys: std::collections::BTreeSet<&str> = fleet.stored_modules.iter().map(|m| m.key.as_str()).collect();
    assert_eq!(keys.len(), 3, "{keys:?}");
    // Copies stored since the last StoredModules have no slot; their keys still differ.
    let store = r#"{"timestamp":"2026-10-04T09:01:00Z","event":"ModuleStore","Slot":"Slot01_Size6","Ship":"krait_mkii","ShipID":7,"StoredItem":"$int_cargorack_size2_class1_name;"}"#;
    let fleet = fleet_after(&[COPIES, store, store]);
    let racks: Vec<&Stored> = fleet.stored_modules.iter().filter(|m| m.storage_slot.is_none()).collect();
    assert_eq!(racks.len(), 2);
    assert_ne!(racks[0].key, racks[1].key);

    // Slot 4 is retrieved and engineered; slot 5, the same module, stays. The swap is done.
    let fleet = fleet_after(&[COPIES]);
    let p = plan(
        7,
        vec![target("FrameShiftDrive", "FSD_LongRange", 5, None)],
        vec![fetch("FrameShiftDrive", &fleet.stored_modules[0])],
    );
    assert_eq!(states(&cost(&fleet, &p)), [SwapState::Stored]);
    let left =
        COPIES.replacen(r#"{"Name":"$int_hyperdrive_size5_class4_name;","StorageSlot":4,"StarSystem":"Sol"},"#, "", 1);
    let crafted = krait_with_drive(r#","Engineering":{"BlueprintName":"FSD_LongRange","Level":2,"Quality":1.0}"#);
    let fleet = fleet_after(&[&left, &crafted]);
    assert_eq!(fleet.stored_modules.len(), 2);
    let r = cost(&fleet, &p);
    assert_eq!(states(&r), [SwapState::Done]);
    assert_eq!(r.targets[0].steps, [(3, 3), (4, 4), (5, 5)]);

    // The same model fitted plain, and the engineered copy still in storage: that swap is to do.
    let fleet = fleet_after(&[COPIES, &krait_with_drive("")]);
    let p = plan(7, vec![], vec![fetch("FrameShiftDrive", &fleet.stored_modules[2])]);
    assert_eq!(states(&cost(&fleet, &p)), [SwapState::Stored]);
    // Also when storage has been renumbered since the plan was made.
    let moved = COPIES.replace(r#""StorageSlot":6"#, r#""StorageSlot":8"#);
    let fleet = fleet_after(&[&moved, &krait_with_drive("")]);
    let r = cost(&fleet, &p);
    assert_eq!((states(&r)[0], r.swaps[0].stored.as_ref()), (SwapState::Stored, Some(&fleet.stored_modules[2].key)));
}

#[test]
fn a_stored_copy_that_is_gone_or_used_twice_is_bought() {
    let fleet = fleet_after(&[COPIES]);
    let engineered = fleet.stored_modules[2].clone();
    let p =
        plan(7, vec![target("FrameShiftDrive", "FSD_LongRange", 3, None)], vec![fetch("FrameShiftDrive", &engineered)]);
    let gone = evaluate(ship(&fleet, 7), &p, &fleet.stored_modules[..2], &Ledger::default());
    assert_eq!(states(&gone), [SwapState::Buy]);
    assert_eq!(gone.targets[0].steps, [(1, 1), (2, 2), (3, 3)], "a new module has no grades");
    assert!(gone.targets[0].note.as_deref().unwrap().contains("counted as a new one"));
    // Two ships' plans name one copy: the first gets it.
    let krait = ship(&fleet, 7).clone();
    let twin = Ship { id: 70, ..krait.clone() };
    let plans = [p.clone(), Plan { ship_id: 70, ..p }];
    let both = evaluate_many(&[krait, twin], &plans, &fleet.stored_modules, &Ledger::default());
    let got: Vec<SwapState> = both.ships.iter().map(|s| s.swaps[0].state).collect();
    assert_eq!(got, [SwapState::Stored, SwapState::Buy]);
}

#[test]
fn a_bought_module_is_done_once_fitted() {
    let p = plan(
        7,
        vec![target("FrameShiftDrive", "FSD_LongRange", 3, None)],
        vec![buy("FrameShiftDrive", "Int_Hyperdrive_Size5_Class4")],
    );
    let r = cost(&fleet_after(&[]), &p);
    assert_eq!((states(&r), r.targets[0].steps.len()), (vec![SwapState::Buy], 3));
    let crafted = krait_with_drive(r#","Engineering":{"BlueprintName":"FSD_LongRange","Level":3,"Quality":1.0}"#);
    let r = cost(&fleet_after(&[&crafted]), &p);
    assert_eq!((states(&r), r.targets[0].note.as_deref()), (vec![SwapState::Done], Some("Already done.")));
}

#[test]
fn a_stripped_slot_costs_nothing_and_can_be_filled_again() {
    let fleet = vulture();
    let p = plan(9, vec![target("LargeHardpoint1", "Weapon_Focused", 5, None)], vec![strip("largehardpoint1")]);
    let r = cost(&fleet, &p);
    assert_eq!(states(&r), [SwapState::Strip]);
    assert!(r.materials.is_empty() && r.farm.is_empty() && r.targets[0].steps.is_empty());
    assert_eq!(r.targets[0].note.as_deref(), Some("The plan leaves this slot empty."));
    assert!(refit(ship(&fleet, 9), &p.swaps, &[]).ship.modules.is_empty());

    // Emptied in the game, the journal no longer lists the slot: done, and it still takes a module.
    let mut b = FleetBuilder::default();
    for line in [
        VULTURE,
        r#"{"timestamp":"2026-10-16T10:00:00Z","event":"Loadout","Ship":"vulture","ShipID":9,"Modules":[{"Slot":"PowerPlant","Item":"int_powerplant_size4_class5"}]}"#,
    ] {
        let l = astromech_journal::parse_line(line).unwrap();
        b.apply(&l.timestamp, &l.event);
    }
    let fleet = b.build("test");
    assert_eq!(states(&cost(&fleet, &p)), [SwapState::Done]);
    let refilled = Plan { swaps: vec![buy("LargeHardpoint1", "hpt_beamlaser_fixed_large")], ..p };
    let r = cost(&fleet, &refilled);
    assert_eq!((states(&r), r.targets[0].module.as_str()), (vec![SwapState::Buy], "3C Beam Laser (fixed)"));
}

/// The window draws an emptied slot from `slots`, since the journal's `Loadout` leaves it out. In
/// outfitting's order, and without the cosmetics, which no plan can change.
#[test]
fn the_window_is_told_of_every_slot_seen_also_one_emptied_since() {
    let fleet = fleet_after(&[
        r#"{"timestamp":"2026-10-16T09:00:00Z","event":"Loadout","Ship":"vulture","ShipID":9,"Modules":[{"Slot":"Slot02_Size5","Item":"int_cargorack_size5_class1"},{"Slot":"LargeHardpoint1","Item":"hpt_pulselaser_fixed_large"},{"Slot":"PowerPlant","Item":"int_powerplant_size4_class5"},{"Slot":"PaintJob","Item":"paintjob_vulture_black"}]}"#,
        r#"{"timestamp":"2026-10-16T10:00:00Z","event":"Loadout","Ship":"vulture","ShipID":9,"Modules":[{"Slot":"PowerPlant","Item":"int_powerplant_size4_class5"}]}"#,
    ]);
    let window = serde_json::to_value(ship(&fleet, 9)).unwrap();
    assert_eq!(window["modules"].as_array().unwrap().len(), 1);
    assert_eq!(
        window["slots"],
        serde_json::json!([
            { "slot": "PowerPlant", "slot_name": "Power plant", "class": 4 },
            { "slot": "LargeHardpoint1", "slot_name": "Large hardpoint 1", "class": 3 },
            { "slot": "Slot02_Size5", "slot_name": "Optional 2 (size 5)", "class": 5 },
        ])
    );
}

/// The journal never gives the size of a core or military bay, and most take a smaller module than
/// they could, so what has been fitted there is no limit.
#[test]
fn a_smaller_module_can_be_sized_up_where_the_slot_names_no_size() {
    let mut b = FleetBuilder::default();
    let l = astromech_journal::parse_line(
        r#"{"timestamp":"2026-10-16T09:00:00Z","event":"Loadout","Ship":"anaconda","ShipID":3,"Modules":[{"Slot":"PowerPlant","Item":"int_powerplant_size5_class5"},{"Slot":"LifeSupport","Item":"int_lifesupport_size5_class2"},{"Slot":"Radar","Item":"int_sensors_size8_class2"},{"Slot":"Military01","Item":"int_hullreinforcement_size4_class2"}]}"#,
    )
    .unwrap();
    b.apply(&l.timestamp, &l.event);
    let fleet = b.build("test");
    let swaps = vec![
        buy("PowerPlant", "int_powerplant_size8_class5"),
        buy("Military01", "int_hullreinforcement_size5_class2"),
        // The game never lets these two be smaller than their bay, so the fitted size is the limit.
        buy("LifeSupport", "int_lifesupport_size6_class2"),
        buy("Radar", "int_sensors_size7_class2"),
    ];
    let r = cost(&fleet, &plan(3, vec![], swaps));
    assert_eq!(states(&r), [SwapState::Buy, SwapState::Buy, SwapState::Ignored, SwapState::Buy], "{:?}", r.swaps);
}

#[test]
fn swaps_that_cannot_be_done_change_nothing_and_say_why() {
    let fleet = fleet_after(&[]);
    let krait = ship(&fleet, 7);
    let slot = |s: &str| krait.modules.iter().find(|m| m.slot == s).unwrap().item.clone();
    let bad = [
        buy("HugeHardpoint9", "hpt_beamlaser_fixed_huge"), // no such slot
        strip("Slot09_Size1"),
        buy("Slot01_Size6", "int_shieldgenerator_size7_class5"), // bigger than the slot
        buy("FrameShiftDrive", "int_powerplant_size5_class5"),   // another kind of module
        buy("Armour", "python_armour_grade3"),                   // another hull's
        buy("TinyHardpoint1", "hpt_beamlaser_fixed_small"),
    ];
    let p = plan(7, vec![target("FrameShiftDrive", "FSD_LongRange", 5, None)], bad.to_vec());
    let r = cost(&fleet, &p);
    assert!(r.swaps.iter().all(|s| s.state == SwapState::Ignored && s.note.is_some()), "{:?}", r.swaps);
    assert_eq!(
        r.swaps[2].note.as_deref(),
        Some("7A Shield Generator is too big for Optional 1 (size 6): it takes class 6.")
    );
    assert_eq!(refit(krait, &p.swaps, &[]).ship, *krait);
    assert_eq!(r.targets[0].steps[0], (3, 3), "costed on the fitted drive");
    assert!(r.targets[0].note.as_deref().unwrap().contains("doesn't go in"));
    // Two swaps of one slot: the later one counts.
    let twice = [buy("PowerPlant", "int_powerplant_size2_class1"), buy("powerplant", &slot("PowerPlant"))];
    let done = refit(krait, &twice, &[]);
    assert_eq!((done.swaps.len(), done.swaps[0].state), (1, SwapState::Done));
}

#[test]
fn several_ships_plans_spend_the_inventory_once() {
    let fleet = fleet_after(&[]);
    let krait = ship(&fleet, 7).clone();
    let twin = Ship { id: 70, ..krait.clone() };
    let p = |id| plan(id, vec![target("FrameShiftDrive", "FSD_LongRange", 5, None)], vec![]);
    let one = evaluate(&krait, &p(7), &[], &Ledger::default());
    let need = |id: &str| one.materials.iter().find(|m| m.id == id).unwrap().need;
    let (short, held) = ("arsenic", "dataminedwake");
    // Enough for one ship: its dataminedwake, and sulphur to trade for its arsenic.
    let donor = "sulphur";
    let mut ledger = Ledger::default();
    ledger.counts.insert(held.into(), need(held));
    ledger.counts.insert(donor.into(), 6 * need(short));
    let alone = evaluate(&krait, &p(7), &[], &ledger);
    assert_eq!(alone.materials.iter().find(|m| m.id == held).unwrap().short, 0);
    let spent =
        |t: &[astromech_engineering::Trade]| t.iter().filter(|t| t.give_id == donor).map(|t| t.give).sum::<i64>();
    assert!(spent(&alone.trades) * 2 > ledger.count(donor), "one ship uses more than half the surplus");

    let both = evaluate_many(&[krait, twin], &[p(7), p(70), p(99)], &[], &ledger);
    assert_eq!(both.not_in_fleet, [99]);
    let line = both.materials.iter().find(|m| m.id == held).unwrap();
    assert_eq!((line.need, line.have, line.short), (2 * need(held), need(held), need(held)));
    assert!(spent(&both.trades) <= ledger.count(donor), "{:?}", both.trades);
    // What is still short is farmed once for both, and both ships wait for it.
    let wake = both.farm.iter().find(|f| f.id == held).unwrap();
    assert_eq!(wake.collect, need(held));
    for s in &both.ships {
        let w = s.shopping.iter().find(|w| w.id == held).unwrap();
        assert_eq!(w.until, 2 * need(held));
        assert_eq!(s.materials, one.targets[0].materials);
    }
    // One plan alone comes out as `evaluate` has it.
    let single = evaluate_many(&fleet.ships, &[p(7)], &[], &ledger);
    assert_eq!((single.materials, single.trades, single.farm), (alone.materials, alone.trades, alone.farm));
}

#[test]
fn a_ship_waits_only_for_what_its_own_plan_needs() {
    let fleet = fleet_after(&[]);
    let krait = ship(&fleet, 7).clone();
    let twin = Ship { id: 70, ..krait.clone() };
    let plans = [
        plan(7, vec![target("FrameShiftDrive", "FSD_LongRange", 5, None)], vec![]),
        plan(70, vec![target("MainEngines", "Engine_Dirty", 5, None)], vec![]),
    ];
    let r = evaluate_many(&[krait, twin], &plans, &[], &Ledger::default());
    let waits = |i: usize, id: &str| r.ships[i].shopping.iter().any(|w| w.id == id);
    assert!(waits(0, "dataminedwake") && !waits(1, "dataminedwake"));
    // Between them the ships wait for all of the farming.
    assert!(r.farm.iter().all(|f| waits(0, &f.id) || waits(1, &f.id)));
}

/// The window draws a planned module before and beside the core's replies, which don't carry its
/// engineering, so both read the same cases: a change here that the window doesn't follow fails there.
#[test]
fn a_planned_module_comes_out_as_the_window_draws_it() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("planned-modules.json")).unwrap();
    let text = |v: &serde_json::Value| v.as_str().map(String::from);
    let engineering = |v: &serde_json::Value| {
        v.is_array().then(|| ModEngineering {
            blueprint: text(&v[0]).unwrap(),
            level: v[1].as_u64().unwrap() as u8,
            quality: v[2].as_f64().unwrap(),
            experimental: text(&v[3]),
            experimental_localised: None,
            engineer: None,
            modifiers: vec![],
        })
    };
    let module = |slot: &str, item: &str, now| ModuleSnap {
        slot: slot.into(),
        item: item.into(),
        on: true,
        priority: 0,
        engineering: now,
    };
    for c in cases["targets"].as_array().unwrap() {
        let fitted = module("MainEngines", c["item"].as_str().unwrap(), engineering(&c["now"]));
        let t = &c["target"];
        let t = target("MainEngines", t[0].as_str().unwrap(), t[1].as_u64().unwrap() as u8, t[2].as_str());
        assert_eq!(planned_modules(&[fitted], &[t])[0].engineering, engineering(&c["then"]), "{}", c["case"]);
    }
    let fleet = fleet_after(&[]);
    let krait = ship(&fleet, 7);
    for c in cases["swaps"].as_array().unwrap() {
        let copy = Stored {
            key: "copy".into(),
            storage_slot: Some(1),
            item: "int_hyperdrive_size4_class5".into(),
            name: "4A Frame Shift Drive".into(),
            system: Some("Sol".into()),
            value: None,
            blueprint: text(&c["stored"][0]),
            blueprint_name: None,
            grade: c["stored"][1].as_u64().map(|g| g as u8),
        };
        let swap = fetch("FrameShiftDrive", &copy);
        let there = if c["there"].as_bool().unwrap() { vec![copy] } else { vec![] };
        let r = refit(krait, &[swap], &there);
        assert_eq!(serde_json::to_value(r.swaps[0].state).unwrap(), c["state"], "{}", c["case"]);
        let drive = r.ship.loadout.iter().find(|m| m.slot == "FrameShiftDrive").unwrap();
        assert_eq!(drive.engineering, engineering(&c["then"]), "{}", c["case"]);
    }
}
