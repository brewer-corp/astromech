//! # astromech-engineering
//!
//! Ship engineering planner (ARCHITECTURE.md §18.7 M3): every owned ship and its fitted
//! modules from journal history, a build plan per ship (blueprint, grade and experimental per
//! slot), and the materials it costs against the inventory from `astromech-materials`, with
//! trader swaps from surplus and farming notes for the rest.

pub mod data;
pub mod engineers;
pub mod fleet;
pub mod links;
pub mod plan;
pub mod search;
pub mod trip;
pub mod unlocks;

pub use engineers::EngineerView;
pub use fleet::{
    from_journal_dir, from_journal_dir_at, Applied, Fitted, Fleet, FleetBuilder, KnownSlot, Settled, Ship, ShipLinks,
    Stored, FLEET_EVENTS,
};
pub use plan::{
    evaluate, evaluate_many, planned_modules, refit, CollectUntil, CombinedPlanResult, FarmStep, MatLine, ModuleSwap,
    Plan, PlanResult, Refit, Rolls, ShipNeeds, StoredRef, SwapState, SwapStatus, Target, TargetCost, Trade,
};
pub use trip::{plan_trip, Hop, Trip};

/// Fleet read from the crate's fake journal fixtures (app window sample).
pub fn sample_fleet() -> Fleet {
    let mut f = from_journal_dir(&fixture_dir());
    f.source = "Sample journal".into();
    f
}

/// A sample plan for the current fixture ship, evaluated against the fixture inventory.
pub fn sample_plan() -> PlanResult {
    let fleet = from_journal_dir(&fixture_dir());
    let ledger = astromech_materials::replay_journal_dir(&fixture_dir());
    let ship = fleet.ships.iter().find(|s| s.id == 7).expect("fixture ship");
    evaluate(ship, &sample_plan_input(), &fleet.stored_modules, &ledger)
}

pub fn sample_plan_input() -> Plan {
    Plan {
        ship_id: 7,
        targets: vec![
            Target {
                slot: "FrameShiftDrive".into(),
                blueprint: "FSD_LongRange".into(),
                grade: 5,
                experimental: Some("special_fsd_heavy".into()),
            },
            Target {
                slot: "MainEngines".into(),
                blueprint: "Engine_Dirty".into(),
                grade: 5,
                experimental: Some("special_engine_overloaded".into()),
            },
        ],
        rolls: Rolls::default(),
        swaps: vec![],
    }
}

fn fixture_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)
mod tests {
    use super::*;
    use astromech_materials::catalog;

    #[test]
    fn catalogue_materials_resolve() {
        let c = data::catalog();
        let ids = c
            .blueprints
            .values()
            .flat_map(|b| b.grades.iter().flat_map(|g| g.materials.keys()))
            .chain(c.experimentals.values().flat_map(|e| e.materials.keys()));
        for id in ids {
            assert!(catalog::lookup(id).is_some(), "material {id} not in astromech-materials catalogue");
        }
        assert_eq!(data::blueprint("fsd_longrange").unwrap().1.name, "Increased range");
        assert_eq!(data::module("Int_Hyperdrive_Size5_Class5").unwrap().display(), "5A Frame Shift Drive");
        assert_eq!(data::ship_name("krait_mkii"), "Krait MkII");
        // Every weapon's name says how it is mounted, as its symbol does; nothing else's does.
        let mounts = [("fixed", " (fixed)"), ("gimbal", " (gimballed)"), ("turret", " (turreted)")];
        for (item, m) in &c.modules {
            let weapon = item.starts_with("hpt_") && !item.contains("_tiny") && !item.contains("_size0_");
            let said = mounts.iter().find(|(part, _)| weapon && item.split('_').any(|p| p == *part));
            assert_eq!(weapon, said.is_some(), "{item}");
            let name = m.display();
            assert_eq!(mounts.iter().find(|(_, end)| name.ends_with(end)), said, "{item}: {name}");
        }
        for g in c.groups.values() {
            for b in &g.blueprints {
                assert!(data::blueprint(b).is_some(), "{b}");
            }
        }
    }

    #[test]
    fn fleet_from_history() {
        let f = from_journal_dir(&fixture_dir());
        let ids: Vec<i64> = f.ships.iter().map(|s| s.id).collect();
        // current first, then flown ships, then stored-only; the Cobra was sold
        assert_eq!(ids, vec![3, 7, 12]);
        let ana = &f.ships[0];
        assert!(ana.current);
        assert_eq!(ana.system.as_deref(), None);
        let krait = &f.ships[1];
        assert_eq!(krait.type_name, "Krait MkII");
        assert_eq!(krait.name.as_deref(), Some("Long Way Round"));
        assert_eq!(krait.modules[0].slot_name, "Armour");
        assert!(krait.modules.iter().all(|m| !m.item.starts_with("paintjob")));
        let fsd = krait.modules.iter().find(|m| m.slot == "FrameShiftDrive").unwrap();
        assert_eq!(fsd.group.as_deref(), Some("fsd"));
        let e = fsd.engineering.as_ref().unwrap();
        assert_eq!((e.blueprint_name.as_str(), e.grade), ("Increased range", 3));
        let thr = krait.modules.iter().find(|m| m.slot == "MainEngines").unwrap();
        assert_eq!(thr.engineering.as_ref().unwrap().experimental_name.as_deref(), Some("Drag Drives"));
        let sb = krait.modules.iter().find(|m| m.slot == "TinyHardpoint1").unwrap();
        assert_eq!(sb.slot_name, "Utility 1");
        let asp = &f.ships[2];
        assert_eq!(asp.loadout_ts, None);
        assert_eq!(asp.system.as_deref(), Some("Sol"));
        assert!(f.groups.contains_key("fsd") && f.groups.contains_key("t"));
    }

    #[test]
    fn grades_remaining_and_shopping_list() {
        let r = sample_plan();
        let fsd = &r.targets[0];
        // G3 at 25% → ceil(0.75 × 3) = 3 rolls, then G4 ×4, G5 ×5, plus Mass Manager
        assert_eq!(fsd.steps, vec![(3, 3), (4, 4), (5, 5)]);
        assert!(fsd.experimental_needed);
        let n = |id: &str| fsd.materials.iter().find(|(m, _)| m == id).map(|x| x.1).unwrap_or(0);
        assert_eq!(n("wakesolutions"), 3);
        assert_eq!(n("hyperspacetrajectories"), 4 + 1); // G4 rolls + Mass Manager
        assert_eq!(n("dataminedwake"), 5);
        let thr = &r.targets[1];
        // Dirty drives G3 at 50%: ceil(1.5) = 2 rolls; Drag Drives already on → not needed
        assert_eq!(thr.steps[0], (3, 2));
        assert!(!thr.experimental_needed);
        let dw = r.materials.iter().find(|m| m.id == "dataminedwake").unwrap();
        assert_eq!((dw.have, dw.short), (0, 5));
        // 300 sulphur (full) trades up for the cadmium the thrusters need, 6:1 per grade
        let cd = r.trades.iter().find(|t| t.get_id == "cadmium").unwrap();
        assert_eq!((cd.give_id.as_str(), cd.give, cd.get), ("sulphur", 180, 5));
        // trades never spend more than is spare
        let csu: i64 = r.trades.iter().filter(|t| t.give_id == "chemicalstorageunits").map(|t| t.give).sum();
        assert!(csu <= 200);
        // what trades cover is not in the farm list; G5 wake data is farmed directly (wake scans)
        assert!(r.farm.iter().all(|f| f.id != "cadmium" && f.then.iter().all(|t| t.get_id != "cadmium")));
        let dw = r.farm.iter().find(|f| f.id == "dataminedwake").unwrap();
        assert_eq!((dw.collect, dw.sources[0].kind.as_str()), (5, "wake_scan"));
        // the encoded firmware the thrusters need is either collected at Jameson or traded
        // from Adaptive Encryptors; the leftover raw comes from grade 4 of its category
        let ae = r.farm.iter().find(|f| f.id == "adaptiveencryptors");
        let ind = r.farm.iter().find(|f| f.id == "industrialfirmware").unwrap();
        assert_eq!((ind.collect, ind.sources[0].kind.as_str()), (5, "jameson"));
        assert!(ae.is_none() || ae.unwrap().then.iter().all(|t| t.give_id == "adaptiveencryptors"));
        for f in &r.farm {
            for t in &f.then {
                assert_eq!(t.give_id, f.id);
            }
        }
    }

    #[test]
    fn farm_route_trades_down_from_anchors() {
        let ledger = astromech_materials::Ledger::default();
        let need: std::collections::BTreeMap<String, i64> =
            [("arsenic", 10), ("mercury", 5), ("polonium", 1), ("shieldfrequencydata", 2), ("dataminedwake", 3)]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect();
        let (trades, left, spare) = plan::suggest_trades(&need, &ledger);
        assert!(trades.is_empty());
        let route = plan::farm_route(&left, &spare, &ledger);
        let po = route.iter().find(|f| f.id == "polonium").unwrap();
        // 1 for itself + arsenic 1:9 ×2 blocks + mercury 1:3 ×2 blocks
        assert_eq!(po.collect, 1 + 2 + 2);
        assert_eq!(
            po.then.iter().map(|t| (t.get_id.as_str(), t.give, t.get)).collect::<Vec<_>>(),
            vec![("arsenic", 2, 18), ("mercury", 2, 6)]
        );
        assert_eq!(po.sources[0].kind, "brain_tree");
        // G5 → G5 across categories: 6:1
        let ae = route.iter().find(|f| f.id == "adaptiveencryptors").unwrap();
        assert_eq!((ae.collect, ae.then[0].get), (12, 2));
        assert!(route.iter().any(|f| f.id == "dataminedwake" && f.collect == 3 && f.then.is_empty()));
    }

    fn engineers_with(set: &[(&str, &str, Option<u8>)]) -> Vec<EngineerView> {
        let mut b = engineers::EngineerBuilder::default();
        let snaps = set
            .iter()
            .map(|(n, p, r)| astromech_journal::EngineerSnap {
                engineer: n.to_string(),
                engineer_id: None,
                progress: p.to_string(),
                rank: *r,
                rank_progress: None,
            })
            .collect();
        b.apply(&astromech_journal::JournalEvent::EngineerProgress { engineers: snaps });
        b.build()
    }

    fn straight(range: f64) -> impl Fn([f64; 3], [f64; 3]) -> Hop {
        move |a, b| {
            let ly = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            Hop { ly, jumps: (ly / range).ceil() as u32, exact: false }
        }
    }

    #[test]
    fn ship_links_follow_the_loadout_until_a_craft() {
        let loadout: serde_json::Value = serde_json::from_str(include_str!("../tests/links/loadout-asp.json")).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("Journal.2026-10-03T090000.01.log");
        let line = serde_json::to_string(&loadout).unwrap();
        std::fs::write(&log, format!("{line}\n")).unwrap();
        let ship = from_journal_dir(dir.path()).ships.remove(0);
        let links = ship.links.expect("a flown ship has links");
        assert_eq!(links.coriolis, links::coriolis_url(&loadout));
        assert_eq!(links.edsy, links::edsy_url(&loadout));

        let craft = r#"{"timestamp":"2026-10-03T09:30:00Z","event":"EngineerCraft","Slot":"FrameShiftDrive","Module":"int_hyperdrive_size5_class5","Engineer":"Felicity Farseer","BlueprintName":"FSD_LongRange","Level":5,"Quality":1.0}"#;
        std::fs::write(&log, format!("{line}\n{craft}\n")).unwrap();
        assert_eq!(from_journal_dir(dir.path()).ships[0].links, None, "the saved Loadout is stale after a craft");

        // The game writes a new Loadout after the craft: the links are back, for the new build.
        let mut newer = loadout.clone();
        newer["timestamp"] = "2026-10-03T09:45:00Z".into();
        let newer_line = serde_json::to_string(&newer).unwrap();
        std::fs::write(&log, format!("{line}\n{craft}\n{newer_line}\n")).unwrap();
        let links = from_journal_dir(dir.path()).ships.remove(0).links.expect("a later Loadout restores the links");
        assert_eq!(links.coriolis, links::coriolis_url(&newer));
    }

    #[test]
    fn trip_in_person_stops_and_remote_note() {
        let r = sample_plan();
        let engs = engineers_with(&[
            ("Felicity Farseer", "Unlocked", Some(5)),
            ("Professor Palin", "Unlocked", Some(3)),
            ("Elvira Martuuk", "Invited", None),
        ]);
        assert!(engineers::info("Felicity Farseer").is_some());
        let hop = straight(20.0);
        let trip = plan_trip(&r.targets, &engs, Some(("Sol", [0.0; 3])), 20.0, &hop);
        // FSD G4–G5 needs Felicity (Palin stops at G3); Palin does Dirty drives and, as he
        // works on FSDs too, can take Mass Manager: two stops
        let names: Vec<&str> = trip.stops.iter().map(|s| s.engineer.as_str()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        let fel = trip.stops.iter().find(|s| s.engineer == "Felicity Farseer").unwrap();
        let fsd = fel.jobs.iter().find(|j| j.what == "Increased range G3 → G5").unwrap();
        // Felicity is rank 5: the grades could be remote if pinned there
        assert!(fsd.note.as_deref().unwrap().contains("pinned at Felicity Farseer"));
        let palin = trip.stops.iter().find(|s| s.engineer == "Professor Palin").unwrap();
        let dirty = palin.jobs.iter().find(|j| j.kind == "grades").unwrap();
        assert!(dirty.note.as_deref().unwrap().contains("rank 3"));
        assert_eq!(trip.total_jumps, trip.stops.iter().map(|s| s.hop.jumps).sum::<u32>());
        assert!(trip.blocked.is_empty());

        // nobody unlocked → everything blocked, with who to unlock
        let none = engineers_with(&[]);
        let trip = plan_trip(&r.targets, &none, None, 20.0, &hop);
        assert!(trip.stops.is_empty());
        assert_eq!(trip.blocked.len(), 3);
        assert!(trip.blocked[0].unlock.iter().any(|(n, _)| n == "Felicity Farseer"));
    }

    /// A Vulture with a medium beam laser, from a synthetic `Loadout`.
    fn beam_vulture() -> Ship {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Journal.2026-10-16T090000.01.log"),
            r#"{"timestamp":"2026-10-16T09:00:00Z","event":"Loadout","Ship":"vulture","ShipID":9,"ShipName":"Beam","ShipIdent":"BM-01","HullValue":1,"ModulesValue":1,"HullHealth":1.0,"UnladenMass":300.0,"CargoCapacity":0,"MaxJumpRange":12.0,"FuelCapacity":{"Main":8.0,"Reserve":0.5},"Rebuy":1,"Modules":[{"Slot":"MediumHardpoint1","Item":"hpt_beamlaser_fixed_medium","On":true,"Priority":0,"Health":1.0}]}"#,
        )
        .unwrap();
        from_journal_dir(dir.path()).ships.remove(0)
    }

    #[test]
    fn trip_skips_engineers_capped_below_the_grade_for_this_module() {
        // Overcharged G4 on a beam laser: Broo Tarquin and Mel Brandon go to G5; The Dweller
        // stops at G3 on beam lasers (he does G4 on pulse lasers). Tod McQuinn doesn't work on
        // lasers at all.
        let ship = beam_vulture();
        let plan = Plan {
            ship_id: ship.id,
            targets: vec![Target {
                slot: "MediumHardpoint1".into(),
                blueprint: "Weapon_Overcharged".into(),
                grade: 4,
                experimental: Some("special_thermal_vent".into()),
            }],
            rolls: Rolls::default(),
            swaps: vec![],
        };
        let r = evaluate(&ship, &plan, &[], &astromech_materials::Ledger::default());
        assert!(r.targets[0].note.is_none(), "{:?}", r.targets[0].note);
        let engs = engineers_with(&[
            ("The Dweller", "Unlocked", Some(5)),
            ("Tod 'The Blaster' McQuinn", "Unlocked", Some(5)),
            ("Broo Tarquin", "Known", None),
            ("Mel Brandon", "Invited", None),
        ]);
        let trip = plan_trip(&r.targets, &engs, Some(("Sol", [0.0; 3])), 20.0, &straight(20.0));
        let grades =
            trip.blocked.iter().find(|b| b.job.kind == "grades").expect("grades blocked, not sent to The Dweller");
        let who: Vec<&str> = grades.unlock.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(who, ["Broo Tarquin", "Mel Brandon"]);
        // the experimental: The Dweller works on beam lasers, Tod McQuinn doesn't
        let stops: Vec<(&str, Vec<&str>)> = trip
            .stops
            .iter()
            .map(|s| (s.engineer.as_str(), s.jobs.iter().map(|j| j.kind.as_str()).collect()))
            .collect();
        assert_eq!(stops, [("The Dweller", vec!["experimental"])]);
        assert_eq!(r.targets[0].engineers, ["Broo Tarquin", "Mel Brandon"], "who can apply G4 here");

        // Overcharged G3: The Dweller can do it
        let plan = Plan { targets: vec![Target { grade: 3, ..plan.targets[0].clone() }], ..plan };
        let r = evaluate(&ship, &plan, &[], &astromech_materials::Ledger::default());
        let trip = plan_trip(&r.targets, &engs, Some(("Sol", [0.0; 3])), 20.0, &straight(20.0));
        assert!(trip.blocked.is_empty(), "{:?}", trip.blocked);
        assert_eq!(trip.stops.len(), 1);
        assert_eq!(trip.stops[0].engineer, "The Dweller");
    }

    #[test]
    fn engineer_grades_are_per_module() {
        let o = engineers::offers;
        assert_eq!(o("The Dweller", "Weapon_Overcharged", "pl"), 4);
        assert_eq!(o("The Dweller", "Weapon_Overcharged", "bl"), 3);
        assert_eq!(o("Broo Tarquin", "Weapon_Overcharged", "mc"), 0, "no lasers engineer on multi-cannons");
        assert_eq!(o("Felicity Farseer", "FSD_LongRange", "fsd"), 5);
        // corrected from the wiki (scripts/check-engineer-grades.py)
        assert_eq!(o("Ram Tah", "HatchBreakerLimpet_LightWeight", "hb"), 3);
        assert_eq!(o("Bill Turner", "Misc_LightWeight", "cs"), 3);
        assert_eq!(o("Etienne Dorn", "Scanner_LongRange", "cs"), 5);
        assert_eq!(o("Lei Cheung", "Misc_LightWeight", "cs"), 0);
    }

    #[test]
    fn experimental_never_before_its_blueprint() {
        // New blueprint (Faster boot G5: Felicity) plus Mass Manager on the FSD, and Dirty
        // drives G5 (only Palin). Starting at Palin, the cheapest route visits Palin first; he
        // could apply Mass Manager, but the new blueprint at Felicity afterwards would wipe it.
        let fleet = from_journal_dir(&fixture_dir());
        let ship = fleet.ships.iter().find(|s| s.id == 7).unwrap();
        let plan = Plan {
            ship_id: 7,
            targets: vec![
                Target {
                    slot: "FrameShiftDrive".into(),
                    blueprint: "FSD_FastBoot".into(),
                    grade: 5,
                    experimental: Some("special_fsd_heavy".into()),
                },
                Target { slot: "MainEngines".into(), blueprint: "Engine_Dirty".into(), grade: 5, experimental: None },
            ],
            rolls: Rolls::default(),
            swaps: vec![],
        };
        let ledger = astromech_materials::Ledger::default();
        let r = evaluate(ship, &plan, &[], &ledger);
        let engs =
            engineers_with(&[("Felicity Farseer", "Unlocked", Some(5)), ("Professor Palin", "Unlocked", Some(5))]);
        let arque = engineers::info("Professor Palin").unwrap().coords;
        let trip = plan_trip(&r.targets, &engs, Some(("Arque", arque)), 20.0, &straight(20.0));
        let stop_of =
            |what: &str| trip.stops.iter().position(|s| s.jobs.iter().any(|j| j.what.contains(what))).unwrap();
        assert_eq!(trip.stops[0].engineer, "Professor Palin");
        assert!(stop_of("Mass Manager") >= stop_of("Faster boot"), "{:?}", trip.stops);
        assert_eq!(trip.stops[stop_of("Mass Manager")].engineer, "Felicity Farseer");
        // no start: first leg is not claimed exact
        let trip = plan_trip(&r.targets, &engs, None, 20.0, &straight(20.0));
        assert!(!trip.stops[0].hop.exact);
    }

    #[test]
    fn fixture_fleet_lists_every_ship_and_stored_module() {
        let f = sample_fleet();
        let ships: Vec<_> =
            f.ships.iter().map(|s| (s.id, s.system.as_deref(), s.value, s.rebuy, s.max_jump_range)).collect();
        assert_eq!(
            ships,
            vec![
                (3, None, Some(165_000_000), Some(12_000_000), Some(26.128349)),
                (7, Some("Shinrarta Dezhra"), Some(134_000_000), Some(6_700_000), Some(27.239661)),
                (12, Some("Sol"), Some(6_000_000), None, None),
            ]
        );
        let markets: Vec<_> = f.ships.iter().map(|s| (s.id, s.market_id)).collect();
        assert_eq!(markets, vec![(3, None), (7, Some(128_666_762)), (12, Some(128_016_640))]);
        // Only a station docked at in these journals has a name.
        let named: Vec<_> = f.ships.iter().map(|s| s.station.as_deref()).collect();
        assert_eq!(named, vec![None, Some("Jameson Memorial"), None]);
        let stored: Vec<_> = f
            .stored_modules
            .iter()
            .map(|m| (m.name.as_str(), m.system.as_deref(), m.blueprint_name.as_deref(), m.grade))
            .collect();
        assert_eq!(
            stored,
            vec![
                ("5A Frame Shift Drive", Some("Shinrarta Dezhra"), Some("Increased range"), Some(3)),
                ("5A Shield Generator", Some("Sol"), None, None),
                ("2F Pulse Laser (gimballed)", None, None, None),
            ]
        );
    }

    #[test]
    fn transfer_marks_a_ship_in_transit_to_where_we_are() {
        let mut b = FleetBuilder::default();
        for p in astromech_journal::journal_logs(&fixture_dir()) {
            for l in astromech_journal::parse_file(&p) {
                b.apply(&l.timestamp, &l.event);
            }
        }
        let l = astromech_journal::parse_line(
            r#"{"timestamp":"t","event":"ShipyardTransfer","ShipType":"asp","ShipID":12,"System":"Sol"}"#,
        )
        .unwrap();
        b.apply(&l.timestamp, &l.event);
        let asp = b.build("test").ships.into_iter().find(|s| s.id == 12).unwrap();
        assert!(asp.in_transit);
        assert_eq!(asp.system.as_deref(), Some("Shinrarta Dezhra"));
        assert_eq!(asp.market_id, None, "in transit, so at no station");
    }

    /// A fresh builder fed these journal lines in order.
    fn fold(lines: &[&str]) -> FleetBuilder {
        let mut b = FleetBuilder::default();
        for line in lines {
            let l = astromech_journal::parse_line(line).unwrap();
            b.apply(&l.timestamp, &l.event);
        }
        b
    }

    /// (item, system) of the stored modules, in order.
    fn stored(b: &FleetBuilder) -> Vec<(String, Option<String>)> {
        b.build("test").stored_modules.into_iter().map(|m| (m.item, m.system)).collect()
    }

    const DOCK_SOL: &str = r#"{"timestamp":"2026-10-10T10:00:00Z","event":"Docked","StationName":"Abraham Lincoln","StarSystem":"Sol","MarketID":1}"#;
    const DOCK_LHS: &str = r#"{"timestamp":"2026-10-10T11:00:00Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#;
    const STORED: &str = r#"{"timestamp":"2026-10-10T10:01:00Z","event":"StoredModules","MarketID":1,"StarSystem":"Sol","Items":[{"Name":"$hpt_pulselaser_fixed_small_name;","StorageSlot":1,"StarSystem":"Sol","BuyPrice":10,"Hot":true},{"Name":"$int_shieldgenerator_size5_class5_name;","StorageSlot":2,"StarSystem":"LHS 3447","BuyPrice":20}]}"#;

    #[test]
    fn stored_modules_follow_store_retrieve_and_remote_sale() {
        let b = fold(&[DOCK_SOL, STORED]);
        assert_eq!(stored(&b).len(), 2);
        // Storing a fitted module here adds it, in the system we are docked in.
        let b = fold(&[
            DOCK_SOL,
            STORED,
            r#"{"timestamp":"2026-10-10T10:02:00Z","event":"ModuleStore","Slot":"Slot02_Size4","Ship":"asp","ShipID":4,"StoredItem":"$int_powerplant_size4_class5_name;","Hot":false}"#,
        ]);
        assert_eq!(stored(&b).last().unwrap(), &("int_powerplant_size4_class5".to_string(), Some("Sol".to_string())));
        // Retrieving the laser removes it; the module it replaced goes into storage here.
        let b = fold(&[
            DOCK_SOL,
            STORED,
            r#"{"timestamp":"2026-10-10T10:03:00Z","event":"ModuleRetrieve","Slot":"SmallHardpoint1","Ship":"asp","ShipID":4,"RetrievedItem":"$hpt_pulselaser_fixed_small_name;","Hot":true,"SwapOutItem":"$hpt_beamlaser_fixed_small_name;"}"#,
        ]);
        assert_eq!(
            stored(&b),
            [
                ("int_shieldgenerator_size5_class5".to_string(), Some("LHS 3447".to_string())),
                ("hpt_beamlaser_fixed_small".to_string(), Some("Sol".to_string())),
            ]
        );
        // Selling the shield generator from afar removes it.
        let b = fold(&[
            DOCK_SOL,
            STORED,
            r#"{"timestamp":"2026-10-10T10:04:00Z","event":"ModuleSellRemote","StorageSlot":2,"SellItem":"$int_shieldgenerator_size5_class5_name;","ServerId":9,"SellPrice":5}"#,
        ]);
        assert_eq!(stored(&b), [("hpt_pulselaser_fixed_small".to_string(), Some("Sol".to_string()))]);
    }

    #[test]
    fn fetched_module_is_in_transit_until_its_transfer_time_passes() {
        let fetch = r#"{"timestamp":"2026-10-10T11:01:00Z","event":"FetchRemoteModule","StorageSlot":2,"StoredItem":"$hpt_pulselaser_fixed_small_name;","ServerId":9,"TransferCost":500,"TransferTime":300,"Ship":"asp","ShipID":4}"#;
        let mut b = fold(&[DOCK_SOL, STORED, DOCK_LHS, fetch]);
        let laser =
            |b: &FleetBuilder| stored(b).into_iter().find(|(i, _)| i == "hpt_pulselaser_fixed_small").unwrap().1;
        assert_eq!(laser(&b), None, "on its way");
        // An event before the arrival does not settle it; one after does.
        let l = astromech_journal::parse_line(r#"{"timestamp":"2026-10-10T11:04:00Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#).unwrap();
        b.apply(&l.timestamp, &l.event);
        assert_eq!(laser(&b), None);
        let l = astromech_journal::parse_line(r#"{"timestamp":"2026-10-10T11:06:00Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#).unwrap();
        b.apply(&l.timestamp, &l.event);
        assert_eq!(laser(&b).as_deref(), Some("LHS 3447"));
    }

    #[test]
    fn transferred_ship_arrives_after_its_transfer_time() {
        let loadout = r#"{"timestamp":"2026-10-10T09:00:00Z","event":"Loadout","Ship":"asp","ShipID":4,"ShipName":"A","ShipIdent":"X","Modules":[]}"#;
        let stored_ships = r#"{"timestamp":"2026-10-10T11:00:30Z","event":"StoredShips","StarSystem":"LHS 3447","MarketID":2,"ShipsHere":[],"ShipsRemote":[{"ShipID":12,"ShipType":"anaconda","StarSystem":"Sol","ShipMarketID":1}]}"#;
        let transfer = r#"{"timestamp":"2026-10-10T11:01:00Z","event":"ShipyardTransfer","ShipType":"anaconda","ShipID":12,"System":"Sol","Distance":10.0,"TransferPrice":1200,"TransferTime":600}"#;
        let ship = |b: &FleetBuilder| b.build("test").ships.into_iter().find(|s| s.id == 12).unwrap();
        let mut b = fold(&[loadout, DOCK_LHS, stored_ships, transfer]);
        let s = ship(&b);
        assert_eq!((s.in_transit, s.system.as_deref(), s.market_id), (true, Some("LHS 3447"), None));
        b.settle(1_791_630_060 + 599);
        assert!(ship(&b).in_transit, "ten minutes have not passed");
        let l = astromech_journal::parse_line(r#"{"timestamp":"2026-10-10T11:11:01Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#).unwrap();
        b.apply(&l.timestamp, &l.event);
        let s = ship(&b);
        assert_eq!((s.in_transit, s.system.as_deref(), s.market_id), (false, Some("LHS 3447"), Some(2)));
    }

    fn at(b: &mut FleetBuilder, line: &str) {
        let l = astromech_journal::parse_line(line).unwrap();
        b.apply(&l.timestamp, &l.event);
    }

    #[test]
    fn a_shipyard_reopened_mid_transfer_keeps_the_arrival() {
        let stored_ships = |ts: &str| {
            format!(
                r#"{{"timestamp":"{ts}","event":"StoredShips","StarSystem":"LHS 3447","MarketID":2,"ShipsHere":[],"ShipsRemote":[{{"ShipID":12,"ShipType":"anaconda","InTransit":true,"TransferPrice":1200,"TransferTime":300}}]}}"#
            )
        };
        let transfer = r#"{"timestamp":"2026-10-10T11:01:00Z","event":"ShipyardTransfer","ShipType":"anaconda","ShipID":12,"System":"Sol","TransferPrice":1200,"TransferTime":600}"#;
        let mut b = fold(&[DOCK_LHS, transfer]);
        at(&mut b, &stored_ships("2026-10-10T11:05:00Z"));
        let ship = |b: &FleetBuilder| b.build("t").ships.into_iter().find(|s| s.id == 12).unwrap();
        let s = ship(&b);
        assert_eq!((s.in_transit, s.system.as_deref()), (true, Some("LHS 3447")), "still on its way, to here");
        let l = r#"{"timestamp":"2026-10-10T11:11:30Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#;
        at(&mut b, l);
        let s = ship(&b);
        assert_eq!((s.in_transit, s.market_id), (false, Some(2)), "landed at the ten-minute mark");
    }

    #[test]
    fn a_shipyard_listing_a_ship_at_a_station_ends_its_transfer() {
        let transfer = r#"{"timestamp":"2026-10-10T11:01:00Z","event":"ShipyardTransfer","ShipType":"anaconda","ShipID":12,"System":"LHS 3447","TransferPrice":1200,"TransferTime":600}"#;
        // Reopened at Sol, which lists the ship there: it never made the trip.
        let listed = r#"{"timestamp":"2026-10-10T11:05:00Z","event":"StoredShips","StarSystem":"Sol","MarketID":1,"ShipsHere":[{"ShipID":12,"ShipType":"anaconda"}],"ShipsRemote":[]}"#;
        let mut b = fold(&[DOCK_LHS, transfer, listed]);
        let ship = |b: &FleetBuilder| b.build("t").ships.into_iter().find(|s| s.id == 12).unwrap();
        let s = ship(&b);
        assert_eq!((s.in_transit, s.system.as_deref(), s.market_id), (false, Some("Sol"), Some(1)));
        b.settle(i64::MAX);
        let s = ship(&b);
        assert_eq!(
            (s.in_transit, s.system.as_deref(), s.market_id),
            (false, Some("Sol"), Some(1)),
            "settling moved it"
        );
    }

    #[test]
    fn a_refreshed_module_list_keeps_a_transfer_under_way() {
        let fetch = r#"{"timestamp":"2026-10-10T11:01:00Z","event":"FetchRemoteModule","StorageSlot":2,"StoredItem":"$int_shieldgenerator_size5_class5_name;","TransferCost":500,"TransferTime":300}"#;
        let refresh = r#"{"timestamp":"2026-10-10T11:02:00Z","event":"StoredModules","MarketID":2,"StarSystem":"LHS 3447","Items":[{"Name":"$hpt_pulselaser_fixed_small_name;","StorageSlot":1,"StarSystem":"Sol"},{"Name":"$int_shieldgenerator_size5_class5_name;","StorageSlot":2,"InTransit":true}]}"#;
        let mut b = fold(&[DOCK_SOL, STORED, DOCK_LHS, fetch, refresh]);
        let shield = |b: &FleetBuilder| stored(b).into_iter().find(|(i, _)| i.starts_with("int_shield")).unwrap().1;
        assert_eq!(shield(&b), None);
        at(
            &mut b,
            r#"{"timestamp":"2026-10-10T11:07:00Z","event":"Docked","StationName":"Hub","StarSystem":"LHS 3447","MarketID":2}"#,
        );
        assert_eq!(shield(&b).as_deref(), Some("LHS 3447"));
    }

    #[test]
    fn remote_sale_and_fetch_follow_the_storage_slot() {
        let list = r#"{"timestamp":"2026-10-10T10:01:00Z","event":"StoredModules","MarketID":1,"StarSystem":"Sol","Items":[{"Name":"$hpt_x_name;","StorageSlot":1,"StarSystem":"Sol","MarketID":1},{"Name":"$hpt_x_name;","StorageSlot":2,"StarSystem":"Sol","MarketID":9,"EngineerModifications":"Weapon_Overcharged","Level":3}]}"#;
        // The engineered copy (slot 2) is sold; the plain one stays.
        let sold = r#"{"timestamp":"2026-10-10T10:02:00Z","event":"ModuleSellRemote","StorageSlot":2,"SellItem":"$hpt_x_name;","SellPrice":1}"#;
        let b = fold(&[DOCK_SOL, list, sold]);
        let left: Vec<_> = b.build("t").stored_modules.into_iter().map(|m| m.blueprint_name).collect();
        assert_eq!(left, [None]);
        // Another station in the same system: the fetch still finds slot 2, not slot 1.
        let mut b2 = fold(&[DOCK_SOL, list]);
        let fetch = r#"{"timestamp":"2026-10-10T10:03:00Z","event":"FetchRemoteModule","StorageSlot":2,"StoredItem":"$hpt_x_name;","TransferCost":1,"TransferTime":60}"#;
        at(&mut b2, fetch);
        let systems: Vec<_> = b2.build("t").stored_modules.into_iter().map(|m| m.system).collect();
        assert_eq!(systems, [Some("Sol".to_string()), None], "slot 2 is on its way");
    }

    #[test]
    fn mass_store_and_buy_keep_the_stored_list_current() {
        let loadout = r#"{"timestamp":"2026-10-10T09:00:00Z","event":"Loadout","Ship":"asp","ShipID":4,"Modules":[{"Slot":"PowerPlant","Item":"int_powerplant_size4_class5","On":true,"Priority":1,"Engineering":{"BlueprintName":"PowerPlant_Boosted","Level":2,"Quality":0.5}}]}"#;
        let mass = r#"{"timestamp":"2026-10-10T10:02:00Z","event":"MassModuleStore","MarketID":1,"Ship":"asp","ShipID":4,"Items":[{"Slot":"Slot02_Size4","Name":"$int_cargorack_size4_class1_name;","Hot":false},{"Slot":"Slot03_Size2","Name":"$int_cargorack_size2_class1_name;","Hot":true}]}"#;
        let b = fold(&[loadout, DOCK_SOL, mass]);
        assert_eq!(stored(&b).len(), 2);
        // Buying over the engineered power plant keeps the old one in storage, engineering and all.
        let buy = r#"{"timestamp":"2026-10-10T10:03:00Z","event":"ModuleBuy","Slot":"PowerPlant","BuyItem":"$int_powerplant_size4_class5_name;","StoredItem":"$int_powerplant_size4_class5_name;","MarketID":1,"BuyPrice":9,"Ship":"asp","ShipID":4}"#;
        let b = fold(&[loadout, DOCK_SOL, mass, buy]);
        let m = b.build("t").stored_modules;
        assert_eq!(m.len(), 3);
        assert_eq!(m[2].grade, Some(2));
        assert!(m[2].blueprint_name.is_some());
    }

    #[test]
    fn a_swapped_out_module_keeps_its_engineering() {
        let loadout = r#"{"timestamp":"2026-10-10T09:00:00Z","event":"Loadout","Ship":"asp","ShipID":4,"Modules":[{"Slot":"PowerPlant","Item":"int_powerplant_size4_class5","On":true,"Priority":1,"Engineering":{"BlueprintName":"PowerPlant_Boosted","Level":4,"Quality":0.5}}]}"#;
        let list = r#"{"timestamp":"2026-10-10T10:01:00Z","event":"StoredModules","MarketID":1,"StarSystem":"Sol","Items":[{"Name":"$hpt_x_name;","StorageSlot":1,"StarSystem":"Sol"}]}"#;
        let retrieve = r#"{"timestamp":"2026-10-10T10:02:00Z","event":"ModuleRetrieve","MarketID":1,"Slot":"PowerPlant","RetrievedItem":"$hpt_x_name;","Ship":"asp","ShipID":4,"SwapOutItem":"$int_powerplant_size4_class5_name;"}"#;
        let b = fold(&[loadout, DOCK_SOL, list, retrieve]);
        let m = b.build("t").stored_modules;
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].item.as_str(), m[0].grade), ("int_powerplant_size4_class5", Some(4)));
    }

    #[test]
    fn a_journal_folder_replays_the_stored_events() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stored");
        let f = from_journal_dir(&dir);
        let mods: Vec<_> = f.stored_modules.iter().map(|m| (m.item.as_str(), m.system.as_deref(), m.grade)).collect();
        // Slot 1 laser retrieved, slot 2 laser sold, the engineered power plant and the cargo
        // rack stored, the old shield generator put away, the size 5 shield fetched to Sol, then a bought-over
        // power plant and a module bought straight into storage. The last Docked is after every
        // transfer is due, so nothing here depends on the clock.
        assert_eq!(
            mods,
            [
                ("int_shieldgenerator_size5_class5", Some("Sol"), None),
                ("int_powerplant_size4_class5", Some("Sol"), Some(2)),
                ("int_shieldgenerator_size4_class3", Some("Sol"), None),
                ("int_cargorack_size2_class1", Some("Sol"), None),
                ("int_powerplant_size4_class4", Some("Sol"), None),
                ("hpt_beamlaser_fixed_small", Some("Sol"), None),
            ]
        );
        let anaconda = f.ships.iter().find(|s| s.id == 12).unwrap();
        assert_eq!(
            (anaconda.in_transit, anaconda.system.as_deref(), anaconda.market_id),
            (false, Some("Sol"), Some(1))
        );
    }

    #[test]
    fn crafts_update_the_fleet_and_shrink_the_trip() {
        use astromech_journal::JournalEvent;
        let craft = |bp: &str, level: u8, quality: f64, slot: &str, exp: Option<&str>| JournalEvent::EngineerCraft {
            engineer: "Felicity Farseer".into(),
            engineer_id: Some(300100),
            blueprint: bp.into(),
            level,
            quality,
            slot: Some(slot.into()),
            experimental: exp.map(str::to_string),
            experimental_localised: None,
            modifiers: vec![],
            preview: false,
            ingredients: vec![],
        };
        let mut b = FleetBuilder::default();
        for p in astromech_journal::journal_logs(&fixture_dir()) {
            for l in astromech_journal::parse_file(&p) {
                b.apply(&l.timestamp, &l.event);
            }
        }
        // the fixture's current ship is the Anaconda (3); switch to the Krait by flying it
        let krait_loadout = astromech_journal::parse_file(&fixture_dir().join("Journal.2026-09-20T180000.01.log"))
            .into_iter()
            .find(|l| matches!(l.event, JournalEvent::Loadout { ship_id: Some(7), .. }))
            .unwrap();
        b.apply("2026-10-04T10:00:00Z", &krait_loadout.event);
        // FSD G5 at full progress plus Mass Manager, rolled remotely or not: same events
        b.apply("2026-10-04T10:05:00Z", &craft("FSD_LongRange", 5, 1.0, "FrameShiftDrive", Some("special_fsd_heavy")));
        // a preview changes nothing
        let mut preview = craft("Engine_Dirty", 5, 1.0, "MainEngines", None);
        if let JournalEvent::EngineerCraft { preview: p, .. } = &mut preview {
            *p = true;
        }
        b.apply("2026-10-04T10:06:00Z", &preview);
        let fleet = b.build("test");
        let krait = fleet.ships.iter().find(|s| s.id == 7).unwrap();
        let fsd = krait.modules.iter().find(|m| m.slot == "FrameShiftDrive").unwrap().engineering.clone().unwrap();
        assert_eq!((fsd.grade, fsd.quality, fsd.experimental.as_deref()), (5, 1.0, Some("special_fsd_heavy")));
        let thr = krait.modules.iter().find(|m| m.slot == "MainEngines").unwrap().engineering.clone().unwrap();
        assert_eq!(thr.grade, 3, "preview ignored");
        assert_eq!(thr.experimental.as_deref(), Some("special_engine_overloaded"));
        assert_eq!(krait.loadout_ts.as_deref(), Some("2026-10-04T10:05:00Z"));
        // the FSD target is now done, so the trip only has the thrusters
        let ledger = astromech_materials::replay_journal_dir(&fixture_dir());
        let r = evaluate(krait, &sample_plan_input(), &[], &ledger);
        assert_eq!(r.targets[0].note.as_deref(), Some("Already done."));
        let engs =
            engineers_with(&[("Felicity Farseer", "Unlocked", Some(5)), ("Professor Palin", "Unlocked", Some(3))]);
        let trip = plan_trip(&r.targets, &engs, Some(("Sol", [0.0; 3])), 20.0, &straight(20.0));
        let jobs: Vec<&str> = trip.stops.iter().flat_map(|s| s.jobs.iter().map(|j| j.what.as_str())).collect();
        assert_eq!(jobs, vec!["Dirty G3 → G5"]);
    }

    #[test]
    fn crafts_replace_the_modules_modifiers() {
        let mut b = FleetBuilder::default();
        let mut apply = |line: &str| {
            let l = astromech_journal::parse_line(line).unwrap();
            b.apply(&l.timestamp, &l.event);
        };
        apply(
            r#"{"timestamp":"t","event":"Loadout","Ship":"krait_mkii","ShipID":7,"Modules":[{"Slot":"FrameShiftDrive","Item":"Int_Hyperdrive_Size5_Class5","Engineering":{"BlueprintName":"FSD_LongRange","Level":5,"Quality":0.0,"Modifiers":[{"Label":"FSDOptimalMass","Value":1501.5,"OriginalValue":1050.0,"LessIsGood":0}]}},{"Slot":"PowerPlant","Item":"Int_Powerplant_Size7_Class5","Engineering":{"BlueprintName":"PowerPlant_Boosted","Level":3,"Quality":0.0,"Modifiers":[{"Label":"PowerCapacity","Value":45.0,"OriginalValue":40.0,"LessIsGood":0}]}}]}"#,
        );
        apply(
            r#"{"timestamp":"t","event":"EngineerCraft","Slot":"FrameShiftDrive","Engineer":"Felicity Farseer","BlueprintName":"FSD_LongRange","Level":5,"Quality":0.2,"Modifiers":[{"Label":"FSDOptimalMass","Value":1522.5,"OriginalValue":1050.0,"LessIsGood":0}]}"#,
        );
        apply(
            r#"{"timestamp":"t","event":"EngineerCraft","Slot":"PowerPlant","Engineer":"Felicity Farseer","BlueprintName":"PowerPlant_Boosted","Level":4,"Quality":0.1}"#,
        );
        let fleet = b.build("t");
        let eng =
            |slot: &str| fleet.ships[0].loadout.iter().find(|m| m.slot == slot).unwrap().engineering.clone().unwrap();
        assert_eq!(eng("FrameShiftDrive").modifiers[0].value, 1522.5);
        // A craft that doesn't report the stats leaves them to the blueprint and roll.
        assert!(eng("PowerPlant").modifiers.is_empty());
    }

    #[test]
    fn single_grade_blueprints_and_vehicles() {
        // Expanded Capacity exists only at G5: no phantom G1–G4 steps
        let mut b = FleetBuilder::default();
        let l = astromech_journal::parse_line(
            r#"{"timestamp":"t","event":"Loadout","Ship":"krait_mkii","ShipID":7,"Modules":[{"Slot":"Slot01_Size6","Item":"Int_CargoRack_Size6_Class1"}]}"#,
        )
        .unwrap();
        b.apply(&l.timestamp, &l.event);
        // a taxi's Loadout is not a ship of the fleet
        let taxi = astromech_journal::parse_line(
            r#"{"timestamp":"t","event":"Loadout","Ship":"adder_taxi","ShipID":99,"Modules":[]}"#,
        )
        .unwrap();
        b.apply(&taxi.timestamp, &taxi.event);
        let fleet = b.build("t");
        assert_eq!(fleet.ships.len(), 1);
        assert!(fleet.ships[0].current);
        let t = Target {
            slot: "Slot01_Size6".into(),
            blueprint: "CargoRack_IncreasedCapacity".into(),
            grade: 5,
            experimental: None,
        };
        let c = plan::cost_target(&fleet.ships[0], &t, &Rolls::default());
        assert_eq!(c.steps.iter().map(|s| s.0).collect::<Vec<_>>(), vec![5]);
        assert!(
            fleet::is_vehicle("testbuggy") && fleet::is_vehicle("federation_fighter") && !fleet::is_vehicle("anaconda")
        );
    }

    #[test]
    fn trades_and_farm_respect_storage_caps() {
        // 280 carbon (cap 300) and plenty of yttrium: a G4→G1 block gives 27, which would
        // overflow, so the trade is skipped and the 20 are farmed
        let mut ledger = astromech_materials::Ledger::default();
        ledger.counts.insert("carbon".into(), 280);
        ledger.counts.insert("yttrium".into(), 100);
        let need: std::collections::BTreeMap<String, i64> = [("carbon".to_string(), 300)].into_iter().collect();
        let (trades, left, _) = plan::suggest_trades(&need, &ledger);
        assert!(trades.iter().all(|t| t.get_id != "carbon" || 280 + t.get <= 300), "{trades:?}");
        assert_eq!(left.get("carbon"), Some(&20));
        // anchor already full: collecting more for trade-downs is flagged
        let mut ledger = astromech_materials::Ledger::default();
        ledger.counts.insert("polonium".into(), 150);
        let need: std::collections::BTreeMap<String, i64> =
            [("polonium".to_string(), 150), ("arsenic".to_string(), 10)].into_iter().collect();
        let (_, left, spare) = plan::suggest_trades(&need, &ledger);
        let route = plan::farm_route(&left, &spare, &ledger);
        let po = route.iter().find(|f| f.id == "polonium").unwrap();
        assert_eq!((po.collect, po.have, po.over_cap), (2, 150, true));
    }

    #[test]
    fn trader_rates() {
        let s = |id| catalog::lookup(id).unwrap();
        assert_eq!(plan::rate(s("iron"), s("nickel")), Some((6, 1))); // same grade, other category
        assert_eq!(plan::rate(s("nickel"), s("germanium")), Some((6, 1))); // G1 → G2, same category
        assert_eq!(plan::rate(s("chemicalstorageunits"), s("chemicalmanipulators")), Some((216, 1)));
        assert_eq!(plan::rate(s("chemicalmanipulators"), s("chemicalstorageunits")), Some((1, 27)));
        assert_eq!(plan::rate(s("dataminedwake"), s("fsdtelemetry")), Some((1, 27)));
        // down one grade across categories: 6:3 → 2:1
        assert_eq!(plan::rate(s("fsdtelemetry"), s("shieldcyclerecordings")), Some((2, 1)));
        assert_eq!(plan::rate(s("iron"), s("emissiondata")), None);
    }

    #[test]
    fn other_blueprint_restarts_and_bad_targets() {
        let f = from_journal_dir(&fixture_dir());
        let krait = f.ships.iter().find(|s| s.id == 7).unwrap();
        let rolls = Rolls::default();
        let t =
            |slot: &str, bp: &str, g| Target { slot: slot.into(), blueprint: bp.into(), grade: g, experimental: None };
        let c = plan::cost_target(krait, &t("FrameShiftDrive", "FSD_FastBoot", 2), &rolls);
        assert_eq!(c.steps, vec![(1, 1), (2, 2)]);
        assert!(c.note.unwrap().contains("grade 1"));
        let c = plan::cost_target(krait, &t("PowerPlant", "PowerPlant_Boosted", 5), &rolls);
        assert!(c.steps.is_empty() && c.materials.is_empty());
        assert_eq!(c.note.as_deref(), Some("Already done."));
        let c = plan::cost_target(krait, &t("FrameShiftDrive", "Engine_Dirty", 5), &rolls);
        assert!(c.note.unwrap().contains("cannot take"));
        assert!(c.materials.is_empty());
    }
    #[test]
    fn planned_modules_follow_the_plan_like_the_game() {
        let f = from_journal_dir(&fixture_dir());
        let krait = f.ships.iter().find(|s| s.id == 7).unwrap();
        let t = |slot: &str, bp: &str, g, x: Option<&str>| Target {
            slot: slot.into(),
            blueprint: bp.into(),
            grade: g,
            experimental: x.map(Into::into),
        };
        let eng = |mods: &[astromech_journal::ModuleSnap], slot: &str| {
            let e = mods.iter().find(|m| m.slot == slot).unwrap().engineering.clone();
            e.map(|e| (e.blueprint, e.level, e.quality, e.experimental))
        };
        // Up to the target grade, fully rolled, with the target's experimental.
        let p = planned_modules(&krait.loadout, &[t("FrameShiftDrive", "fsd_longrange", 5, Some("special_fsd_heavy"))]);
        assert_eq!(
            eng(&p, "FrameShiftDrive"),
            Some(("FSD_LongRange".into(), 5, 1.0, Some("special_fsd_heavy".into())))
        );
        // Already above the target on the same blueprint: grade, roll and experimental stay.
        let p = planned_modules(&krait.loadout, &[t("MainEngines", "Engine_Dirty", 2, None)]);
        assert_eq!(
            eng(&p, "MainEngines"),
            Some(("Engine_Dirty".into(), 3, 0.5, Some("special_engine_overloaded".into())))
        );
        // Same blueprint, higher grade: the experimental stays; another blueprint drops it.
        let p = planned_modules(&krait.loadout, &[t("MainEngines", "Engine_Dirty", 5, None)]);
        assert_eq!(
            eng(&p, "MainEngines"),
            Some(("Engine_Dirty".into(), 5, 1.0, Some("special_engine_overloaded".into())))
        );
        let p = planned_modules(&krait.loadout, &[t("MainEngines", "Engine_Reinforced", 5, None)]);
        assert_eq!(eng(&p, "MainEngines"), Some(("Engine_Reinforced".into(), 5, 1.0, None)));
        // A grade past the blueprint's top clamps to it; an experimental the module can't take is
        // ignored; targets cost_target rejects change nothing.
        let p = planned_modules(
            &krait.loadout,
            &[
                t("TinyHardpoint1", "ShieldBooster_Thermic", 9, Some("special_fsd_heavy")),
                t("FrameShiftDrive", "Engine_Dirty", 5, None),
                t("PowerPlant", "Not_A_Blueprint", 5, None),
                t("Slot09_Size1", "FSD_LongRange", 5, None),
            ],
        );
        assert_eq!(eng(&p, "TinyHardpoint1"), Some(("ShieldBooster_Thermic".into(), 5, 1.0, None)));
        assert_eq!(eng(&p, "FrameShiftDrive"), eng(&krait.loadout, "FrameShiftDrive"));
        assert_eq!(eng(&p, "PowerPlant"), eng(&krait.loadout, "PowerPlant"));
        assert_eq!(p.len(), krait.loadout.len());
        // The journal's stats stay only on a module the plan leaves as it is.
        let mut fitted = krait.loadout.clone();
        let thr = fitted.iter_mut().find(|m| m.slot == "MainEngines").unwrap();
        thr.engineering.as_mut().unwrap().modifiers = vec![astromech_journal::EngModifier {
            label: "EngineOptimalMass".into(),
            value: 1600.0,
            original_value: 1440.0,
        }];
        let mods = |p: &[astromech_journal::ModuleSnap]| {
            p.iter().find(|m| m.slot == "MainEngines").unwrap().engineering.as_ref().unwrap().modifiers.len()
        };
        assert_eq!(mods(&planned_modules(&fitted, &[t("MainEngines", "Engine_Dirty", 2, None)])), 1);
        let same_x_at = |g| t("MainEngines", "Engine_Dirty", g, Some("special_engine_overloaded"));
        assert_eq!(mods(&planned_modules(&fitted, &[same_x_at(2)])), 1);
        let other_x = t("MainEngines", "Engine_Dirty", 2, Some("special_engine_lightweight"));
        assert_eq!(mods(&planned_modules(&fitted, &[other_x])), 0);
        assert_eq!(mods(&planned_modules(&fitted, &[t("MainEngines", "Engine_Dirty", 5, None)])), 0);
        // At the target grade and fully rolled, with the same experimental: nothing changes, so
        // the journal's stats stay (astromech-ikwr). Not fully rolled: the plan rolls it.
        let e = fitted.iter_mut().find(|m| m.slot == "MainEngines").unwrap().engineering.as_mut().unwrap();
        e.quality = 1.0;
        assert_eq!(mods(&planned_modules(&fitted, &[t("MainEngines", "Engine_Dirty", 3, None)])), 1);
        assert_eq!(mods(&planned_modules(&fitted, &[same_x_at(3)])), 1);
        let e = fitted.iter_mut().find(|m| m.slot == "MainEngines").unwrap().engineering.as_mut().unwrap();
        e.quality = 0.5;
        assert_eq!(mods(&planned_modules(&fitted, &[t("MainEngines", "Engine_Dirty", 3, None)])), 0);
    }
}
