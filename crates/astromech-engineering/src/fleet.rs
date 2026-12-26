//! Every owned ship with its fitted modules, from journal history.
//!
//! The game writes `Loadout` only for the ship being flown, but a ship can only be refitted or
//! engineered while flown, so the newest `Loadout` per `ShipID` stays true until that ship is
//! flown again. `StoredShips` (each shipyard visit) lists the rest of the fleet and drops ships
//! sold while no journal was kept; `ShipyardSell` / `SellShipOnRebuy` drop them as they happen.
//! `ModuleStore`, `ModuleRetrieve`, `ModuleSellRemote` and `FetchRemoteModule` keep the stored
//! modules current between outfitting visits, and a `TransferTime` settles ships and modules
//! ordered to a station.
//! Each `EngineerCraft` (in person or remote) updates the flown ship's module straight away, so
//! the plan and trip follow engineering without waiting for the next `Loadout`.

use crate::{data, links};
use astromech_journal::{JournalEvent, ModEngineering, ModuleSnap, StoredModule, StoredShip};
use astromech_proto::Clock;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Fleet {
    pub source: String,
    pub ships: Vec<Ship>,
    /// Modules in storage, from the last `StoredModules`.
    pub stored_modules: Vec<Stored>,
    /// Engineering options for every module group that can be engineered, fitted or not: a plan may
    /// swap in a module no ship has yet.
    pub groups: BTreeMap<String, GroupOptions>,
    /// Module group id in `groups` by journal symbol (lowercase), for every module that can be
    /// engineered.
    pub module_groups: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Ship {
    pub id: i64,
    pub ship_type: String,
    pub type_name: String,
    pub name: Option<String>,
    pub ident: Option<String>,
    pub system: Option<String>,
    pub current: bool,
    /// Being moved to a shipyard; `system` is where it is going, if known.
    pub in_transit: bool,
    /// Market id of the station a stored ship is at, for the Spansh station link.
    pub market_id: Option<i64>,
    /// That station's name, from the last time the commander docked there: `StoredShips` gives only
    /// the id. `None` when no journal kept says.
    pub station: Option<String>,
    /// When this loadout was last seen. `None`: never flown while a journal was kept.
    pub loadout_ts: Option<String>,
    /// Unladen maximum from the last `Loadout`.
    pub max_jump_range: Option<f64>,
    /// What the ship is worth: the shipyard's value for a stored ship, else hull plus modules.
    pub value: Option<i64>,
    /// Insurance excess if the ship is lost, from its last `Loadout`.
    pub rebuy: Option<i64>,
    pub modules: Vec<Fitted>,
    /// The `Loadout` modules as the journal wrote them, crafts since included: what ship stats
    /// are worked out from.
    #[serde(skip)]
    pub loadout: Vec<ModuleSnap>,
    /// Every outfitting slot this ship's `Loadout`s have listed, also ones empty now: the journal
    /// leaves an empty slot out, so this is how a plan can fill one again. In outfitting's order.
    pub slots: Vec<KnownSlot>,
    /// Builder links for this loadout. `None` when the raw `Loadout` was not kept, or an
    /// `EngineerCraft` since then means it no longer matches the ship.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub links: Option<ShipLinks>,
}

/// An outfitting slot a ship is known to have.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct KnownSlot {
    pub slot: String,
    pub slot_name: String,
    /// The largest module class seen in it: no more than a lower bound on the slot's size, unless
    /// it can't take a smaller module.
    pub class: Option<u8>,
}

/// A module in storage.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Stored {
    /// Names this copy, telling identical ones apart. It holds while the journal gives the copy
    /// the same `storage_slot`; without one, copies are numbered in the order they were stored.
    pub key: String,
    /// Its place in the last `StoredModules`; `None` for one stored since.
    pub storage_slot: Option<i64>,
    pub item: String,
    pub name: String,
    /// `None` while in transit.
    pub system: Option<String>,
    pub value: Option<i64>,
    /// Blueprint id, name and grade when engineered. The journal gives neither the roll nor the
    /// experimental of a stored module.
    pub blueprint: Option<String>,
    pub blueprint_name: Option<String>,
    pub grade: Option<u8>,
}

/// Where to open a ship's build in the community outfitting tools.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct ShipLinks {
    pub coriolis: String,
    pub edsy: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Fitted {
    pub slot: String,
    pub slot_name: String,
    pub item: String,
    pub name: String,
    /// Module group id in [`Fleet::groups`]; `None` if the module cannot be engineered.
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub engineering: Option<Applied>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Applied {
    pub blueprint: String,
    pub blueprint_name: String,
    pub grade: u8,
    pub quality: f64,
    pub experimental: Option<String>,
    pub experimental_name: Option<String>,
    pub engineer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct GroupOptions {
    pub name: String,
    pub blueprints: Vec<Choice>,
    pub experimentals: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct Choice {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_grade: Option<u8>,
}

#[derive(Debug, Clone)]
struct Seen {
    ts: String,
    ship_type: String,
    name: Option<String>,
    ident: Option<String>,
    max_jump_range: Option<f64>,
    rebuy: Option<i64>,
    value: Option<i64>,
    modules: Vec<ModuleSnap>,
    /// Every outfitting slot listed so far, with the largest class seen in it.
    slots: BTreeMap<String, Option<u8>>,
    /// The `Loadout` line as written, for the builder links.
    raw: Option<Value>,
    /// An `EngineerCraft` changed a module since `raw` was written.
    crafted: bool,
}

/// A transfer in progress: when it lands (epoch seconds), and where.
#[derive(Debug, Clone)]
struct Arrival {
    at: i64,
    system: Option<String>,
    market_id: Option<i64>,
}

fn epoch(ts: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(ts).ok().map(|t| t.timestamp())
}

/// Folds fleet events in journal order.
#[derive(Debug, Default)]
pub struct FleetBuilder {
    loadouts: HashMap<i64, Seen>,
    stored: HashMap<i64, StoredShip>,
    /// With the epoch second a module ordered to us arrives, and the system it arrives in.
    stored_modules: Vec<(StoredModule, Option<Arrival>)>,
    /// When ships ordered to us arrive.
    ship_arrivals: HashMap<i64, Arrival>,
    current: Option<i64>,
    /// System of the last dock, for a ship left behind by a swap.
    here: Option<String>,
    /// Market id of the last dock, for the same.
    here_market: Option<i64>,
    /// The name of every station docked at, by market id.
    stations: HashMap<i64, String>,
}

impl FleetBuilder {
    pub fn apply(&mut self, ts: &str, ev: &JournalEvent) {
        if let Some(now) = epoch(ts) {
            self.settle(now);
        }
        match ev {
            JournalEvent::Loadout {
                ship_id: Some(id),
                ship,
                ship_name,
                ship_ident,
                modules,
                max_jump_range,
                rebuy,
                hull_value,
                modules_value,
                ..
            } if !is_vehicle(ship.as_deref().unwrap_or("")) => {
                // Flying out of another ship leaves it where we are docked: StoredShips was
                // written before the swap and does not list it.
                if let Some(prev) = self.current.filter(|p| p != id) {
                    if let Some(old) = self.loadouts.get(&prev) {
                        self.stored.entry(prev).or_insert_with(|| StoredShip {
                            ship_id: prev,
                            ship_type: old.ship_type.clone(),
                            name: old.name.clone(),
                            system: self.here.clone(),
                            in_transit: false,
                            value: old.value,
                            market_id: self.here_market,
                            transfer_cost: None,
                            transfer_time: None,
                        });
                    }
                }
                self.current = Some(*id);
                self.stored.remove(id);
                let mut slots = self.loadouts.remove(id).map(|s| s.slots).unwrap_or_default();
                for m in modules.iter().filter(|m| bay(&m.slot).is_some()) {
                    let class = slots.entry(m.slot.clone()).or_default();
                    *class = (*class).max(data::module_class(&m.item));
                }
                self.loadouts.insert(
                    *id,
                    Seen {
                        ts: ts.to_string(),
                        ship_type: ship.clone().unwrap_or_default().to_ascii_lowercase(),
                        name: ship_name.clone(),
                        ident: ship_ident.clone(),
                        max_jump_range: *max_jump_range,
                        rebuy: *rebuy,
                        value: hull_value.map(|h| h + modules_value.unwrap_or(0)),
                        modules: modules.clone(),
                        slots,
                        raw: None,
                        crafted: false,
                    },
                );
            }
            JournalEvent::StoredShips { ships } => {
                self.stored = ships.iter().map(|s| (s.ship_id, s.clone())).collect();
                // A transfer still under way stays one; the list puts the rest at a station.
                for (id, a) in std::mem::take(&mut self.ship_arrivals) {
                    if let Some(s) = self.stored.get_mut(&id).filter(|s| s.in_transit) {
                        s.system = a.system.clone();
                        self.ship_arrivals.insert(id, a);
                    }
                }
                let current = self.current;
                self.loadouts.retain(|id, _| Some(*id) == current || self.stored.contains_key(id));
            }
            JournalEvent::Docked { star_system, station_name, market_id, .. } => {
                self.here = Some(star_system.clone());
                self.here_market = *market_id;
                if let Some(id) = market_id {
                    self.stations.insert(*id, station_name.clone());
                }
            }
            JournalEvent::Location { star_system, docked, station_name, market_id, .. } => {
                self.here = docked.then(|| star_system.clone());
                self.here_market = market_id.filter(|_| *docked);
                if let Some((id, name)) = self.here_market.zip(station_name.as_ref()) {
                    self.stations.insert(id, name.clone());
                }
            }
            JournalEvent::ShipTransfer { ship_id, ship_type, transfer_time, .. } => {
                // It arrives where we are: in transit until `TransferTime` has passed.
                let here = self.here.clone();
                let s = self.stored.entry(*ship_id).or_insert_with(|| StoredShip {
                    ship_id: *ship_id,
                    ship_type: ship_type.clone(),
                    name: None,
                    system: None,
                    in_transit: false,
                    value: None,
                    market_id: None,
                    transfer_cost: None,
                    transfer_time: None,
                });
                s.system = here.clone();
                s.market_id = None;
                s.in_transit = true;
                self.ship_arrivals.remove(ship_id);
                if let Some(at) = epoch(ts).zip(*transfer_time).map(|(t, secs)| t + secs) {
                    self.ship_arrivals.insert(*ship_id, Arrival { at, system: here, market_id: self.here_market });
                }
            }
            JournalEvent::StoredModules { items } => {
                // The list is the truth about where each module is. One it still reports on its
                // way (same slot, same item) keeps the arrival we worked out.
                let old = std::mem::take(&mut self.stored_modules);
                self.stored_modules = items
                    .iter()
                    .map(|m| {
                        let arrival = m
                            .system
                            .is_none()
                            .then(|| {
                                old.iter().find(|(o, a)| {
                                    a.is_some()
                                        && m.storage_slot.is_some()
                                        && o.storage_slot == m.storage_slot
                                        && o.item == m.item
                                })
                            })
                            .flatten()
                            .and_then(|(_, a)| a.clone());
                        (m.clone(), arrival)
                    })
                    .collect();
            }
            JournalEvent::ModuleStore { module, .. } => self.store_module(module.clone()),
            JournalEvent::MassModuleStore { items } => {
                for (_, module) in items {
                    self.store_module(module.clone());
                }
            }
            JournalEvent::ModuleBuy { slot, stored: Some(old) } => {
                let old = self.as_fitted(slot, old);
                self.store_module(old);
            }
            JournalEvent::ModuleRetrieve { slot, module, swapped_out } => {
                self.take_module(|m| {
                    m.item == module.item && m.blueprint == module.blueprint && m.level == module.level
                });
                if let Some(old) = swapped_out {
                    let old = self.as_fitted(slot, old);
                    self.store_module(old);
                }
            }
            JournalEvent::ModuleSellRemote { item, storage_slot } => {
                if let Some(i) = self.find_module(item, *storage_slot) {
                    self.stored_modules.remove(i);
                }
            }
            JournalEvent::ModuleFetch { item, storage_slot, transfer_time, .. } => {
                let at = epoch(ts).zip(*transfer_time).map(|(t, secs)| t + secs);
                let here = self.here.clone();
                // Without a slot that matches, take a copy that is not already on its way,
                // preferring one from elsewhere.
                let by_slot = storage_slot.and_then(|slot| {
                    self.stored_modules.iter().position(|(m, _)| m.storage_slot == Some(slot) && m.item == *item)
                });
                let i = by_slot.or_else(|| {
                    let idle =
                        |(m, a): &(StoredModule, Option<Arrival>)| m.item == *item && a.is_none() && m.system.is_some();
                    let elsewhere = self.stored_modules.iter().position(|e| idle(e) && e.0.system != here);
                    elsewhere.or_else(|| self.stored_modules.iter().position(idle))
                });
                if let Some((m, arrival)) = i.and_then(|i| self.stored_modules.get_mut(i)) {
                    m.system = None;
                    *arrival = at.map(|at| Arrival { at, system: here, market_id: None });
                }
            }
            JournalEvent::EngineerCraft {
                engineer,
                blueprint,
                level,
                quality,
                slot: Some(slot),
                experimental,
                experimental_localised,
                modifiers,
                preview: false,
                ..
            } => {
                let Some(seen) = self.current.and_then(|id| self.loadouts.get_mut(&id)) else { return };
                let Some(m) = seen.modules.iter_mut().find(|m| m.slot.eq_ignore_ascii_case(slot)) else { return };
                let same = m.engineering.as_ref().is_some_and(|e| e.blueprint.eq_ignore_ascii_case(blueprint));
                // An experimental stays unless the craft names one or the blueprint changed.
                let kept = if same { m.engineering.as_ref().and_then(|e| e.experimental.clone()) } else { None };
                let kept_name =
                    if same { m.engineering.as_ref().and_then(|e| e.experimental_localised.clone()) } else { None };
                m.engineering = Some(ModEngineering {
                    blueprint: blueprint.clone(),
                    level: *level,
                    quality: *quality,
                    experimental: experimental.clone().or(kept),
                    experimental_localised: experimental_localised.clone().or(kept_name),
                    engineer: Some(engineer.clone()),
                    // The craft reports the module's stats after it; none means the stats
                    // follow the blueprint and roll.
                    modifiers: modifiers.clone(),
                });
                seen.ts = ts.to_string();
                seen.crafted = true;
            }
            JournalEvent::ShipSold { ship_id } => {
                self.loadouts.remove(ship_id);
                self.stored.remove(ship_id);
                if self.current == Some(*ship_id) {
                    self.current = None;
                }
            }
            _ => {}
        }
    }

    /// Put `module` into storage where we are docked.
    fn store_module(&mut self, module: StoredModule) {
        self.stored_modules.push((StoredModule { system: self.here.clone(), storage_slot: None, ..module }, None));
    }

    /// `module`, the one a purchase or retrieval just took out of ship slot `slot`, with the
    /// engineering the flown ship's last `Loadout` has in that slot when it is the same module.
    fn as_fitted(&self, slot: &str, module: &StoredModule) -> StoredModule {
        let fitted = self
            .current
            .and_then(|id| self.loadouts.get(&id))
            .and_then(|seen| seen.modules.iter().find(|m| m.slot.eq_ignore_ascii_case(slot) && m.item == module.item))
            .and_then(|m| m.engineering.as_ref());
        match fitted {
            Some(e) if module.blueprint.is_none() => {
                StoredModule { blueprint: Some(e.blueprint.clone()), level: Some(e.level), ..module.clone() }
            }
            _ => module.clone(),
        }
    }

    /// The stored module a remote sale or fetch means: the one in that `StorageSlot` if it is
    /// the named item, else the first copy of the item.
    fn find_module(&self, item: &str, storage_slot: Option<i64>) -> Option<usize> {
        storage_slot
            .and_then(|slot| {
                self.stored_modules.iter().position(|(m, _)| m.storage_slot == Some(slot) && m.item == item)
            })
            .or_else(|| self.stored_modules.iter().position(|(m, _)| m.item == item))
    }

    /// Remove the first stored module `pred` accepts, preferring one stored where we are docked.
    fn take_module(&mut self, pred: impl Fn(&StoredModule) -> bool) {
        let at = |(m, _): &&(StoredModule, Option<Arrival>)| pred(m) && m.system.is_some() && m.system == self.here;
        let i = self
            .stored_modules
            .iter()
            .position(|e| at(&e))
            .or_else(|| self.stored_modules.iter().position(|(m, _)| pred(m)));
        if let Some(i) = i {
            self.stored_modules.remove(i);
        }
    }

    /// Land every transfer due by `now` (epoch seconds): ships and modules ordered to a station
    /// stay in transit for their `TransferTime`, and the journal says nothing when they arrive.
    pub fn settle(&mut self, now: i64) {
        let due: Vec<i64> = self.ship_arrivals.iter().filter(|(_, a)| a.at <= now).map(|(id, _)| *id).collect();
        for id in due {
            let Some(a) = self.ship_arrivals.remove(&id) else { continue };
            if let Some(s) = self.stored.get_mut(&id) {
                s.in_transit = false;
                s.system = a.system;
                s.market_id = a.market_id;
            }
        }
        for (m, arrival) in &mut self.stored_modules {
            if arrival.as_ref().is_some_and(|a| a.at <= now) {
                m.system = arrival.take().and_then(|a| a.system);
            }
        }
    }

    /// When the next transfer still under way lands (epoch seconds), if any: after that moment a
    /// fleet built before it is out of date even though the journal didn't change.
    pub fn next_arrival(&self) -> Option<i64> {
        let ships = self.ship_arrivals.values().map(|a| a.at);
        let modules = self.stored_modules.iter().filter_map(|(_, a)| a.as_ref().map(|a| a.at));
        ships.chain(modules).min()
    }

    /// Keep the raw `Loadout` line that was just applied (`ts` and `ship_id` must match it).
    pub fn keep_raw(&mut self, ts: &str, raw: Value) {
        let Some(id) = raw.get("ShipID").and_then(Value::as_i64) else { return };
        if let Some(seen) = self.loadouts.get_mut(&id).filter(|s| s.ts == ts) {
            seen.raw = Some(raw);
        }
    }

    pub fn build(&self, source: impl Into<String>) -> Fleet {
        let mut ids: Vec<i64> = self.loadouts.keys().chain(self.stored.keys()).copied().collect();
        ids.sort();
        ids.dedup();
        let mut ships: Vec<Ship> = ids.into_iter().map(|id| self.ship(id)).collect();
        ships.sort_by(|a, b| {
            b.current.cmp(&a.current).then_with(|| b.loadout_ts.is_some().cmp(&a.loadout_ts.is_some())).then_with(
                || {
                    let an = a.name.as_deref().unwrap_or(&a.type_name).to_lowercase();
                    let bn = b.name.as_deref().unwrap_or(&b.type_name).to_lowercase();
                    an.cmp(&bn)
                },
            )
        });
        let c = data::catalog();
        let groups = c.groups.keys().filter_map(|g| Some((g.clone(), group_options(g)?))).collect();
        let module_groups = c
            .modules
            .iter()
            .filter(|(_, m)| c.groups.contains_key(&m.group))
            .map(|(item, m)| (item.clone(), m.group.clone()))
            .collect();
        let mut stored_modules: Vec<Stored> = vec![];
        let mut copies: HashMap<String, u32> = HashMap::new();
        for (m, _) in &self.stored_modules {
            let mut s = stored_module(m);
            let n = copies.entry(s.key.clone()).or_default();
            if s.storage_slot.is_none() || *n > 0 {
                s.key = format!("{}|{n}", s.key);
            }
            *n += 1;
            stored_modules.push(s);
        }
        Fleet { source: source.into(), ships, stored_modules, groups, module_groups }
    }

    fn ship(&self, id: i64) -> Ship {
        let seen = self.loadouts.get(&id);
        let stored = self.stored.get(&id);
        let ship_type =
            seen.map(|s| s.ship_type.clone()).or_else(|| stored.map(|s| s.ship_type.clone())).unwrap_or_default();
        let mut modules: Vec<Fitted> = seen.map(|s| s.modules.iter().filter_map(fitted).collect()).unwrap_or_default();
        sort_modules(&mut modules);
        Ship {
            id,
            type_name: data::ship_name(&ship_type),
            ship_type,
            name: seen.and_then(|s| s.name.clone()).or_else(|| stored.and_then(|s| s.name.clone())),
            ident: seen.and_then(|s| s.ident.clone()),
            system: stored.and_then(|s| s.system.clone()),
            current: self.current == Some(id),
            in_transit: stored.is_some_and(|s| s.in_transit),
            market_id: stored.and_then(|s| s.market_id),
            station: stored.and_then(|s| s.market_id).and_then(|id| self.stations.get(&id).cloned()),
            loadout_ts: seen.map(|s| s.ts.clone()),
            max_jump_range: seen.and_then(|s| s.max_jump_range),
            value: stored.and_then(|s| s.value).or_else(|| seen.and_then(|s| s.value)),
            rebuy: seen.and_then(|s| s.rebuy),
            modules,
            loadout: seen.map(|s| s.modules.clone()).unwrap_or_default(),
            slots: seen.map(|s| known_slots(&s.slots)).unwrap_or_default(),
            links: seen
                .filter(|s| !s.crafted)
                .and_then(|s| s.raw.as_ref())
                .map(|raw| ShipLinks { coriolis: links::coriolis_url(raw), edsy: links::edsy_url(raw) }),
        }
    }
}

pub fn group_options(id: &str) -> Option<GroupOptions> {
    let g = data::group(id)?;
    Some(GroupOptions {
        name: g.name.clone(),
        blueprints: g
            .blueprints
            .iter()
            .filter_map(|b| data::blueprint(b))
            .map(|(id, b)| Choice { id: id.to_string(), name: b.name.clone(), max_grade: Some(b.max_grade()) })
            .collect(),
        experimentals: g
            .experimentals
            .iter()
            .filter_map(|e| data::experimental(e))
            .map(|(id, e)| Choice { id: id.to_string(), name: e.name.clone(), max_grade: None })
            .collect(),
    })
}

fn stored_module(m: &StoredModule) -> Stored {
    let name =
        data::module(&m.item).map(|i| i.display()).or_else(|| m.localised.clone()).unwrap_or_else(|| m.item.clone());
    let bp = m.blueprint.as_deref();
    let blueprint = bp.map(data::canonical_blueprint);
    let grade = bp.and(m.level);
    // The engineering is part of the name, so a slot reused for another copy is not taken for it.
    let what = format!(
        "{}|{}|{}",
        m.item,
        blueprint.as_deref().unwrap_or_default(),
        grade.map(|g| g.to_string()).unwrap_or_default()
    );
    let key = match m.storage_slot {
        Some(n) => format!("slot:{n}|{what}"),
        None => format!("{what}|{}", m.system.as_deref().unwrap_or_default()),
    };
    Stored {
        key,
        storage_slot: m.storage_slot,
        item: m.item.clone(),
        name,
        system: m.system.clone(),
        value: m.value,
        blueprint,
        blueprint_name: bp
            .map(|b| data::blueprint(b).map(|(_, d)| d.name.clone()).unwrap_or_else(|| b.replace('_', " "))),
        grade,
    }
}

fn fitted(m: &ModuleSnap) -> Option<Fitted> {
    let info = data::module(&m.item);
    // Paint, decals, cockpit and the like are not in the outfitting catalogue: skip them.
    if info.is_none() && m.engineering.is_none() {
        return None;
    }
    Some(fitted_module(m))
}

/// `m` as the ship lists it, also when the outfitting catalogue doesn't have it.
pub(crate) fn fitted_module(m: &ModuleSnap) -> Fitted {
    let info = data::module(&m.item);
    let group = info.map(|i| i.group.clone()).filter(|g| data::group(g).is_some());
    let engineering = m.engineering.as_ref().map(|e| {
        let bp = data::blueprint(&e.blueprint);
        let ex = e.experimental.as_deref().map(|x| (x, data::experimental(x)));
        Applied {
            blueprint: bp.map(|(id, _)| id.to_string()).unwrap_or_else(|| e.blueprint.clone()),
            blueprint_name: bp.map(|(_, b)| b.name.clone()).unwrap_or_else(|| e.blueprint.replace('_', " ")),
            grade: e.level,
            quality: e.quality,
            experimental: ex.map(|(x, d)| d.map(|(id, _)| id.to_string()).unwrap_or_else(|| x.to_string())),
            experimental_name: ex.map(|(x, d)| {
                d.map(|(_, d)| d.name.clone())
                    .or_else(|| e.experimental_localised.clone())
                    .unwrap_or_else(|| x.to_string())
            }),
            engineer: e.engineer.clone(),
        }
    });
    Fitted {
        slot: m.slot.clone(),
        slot_name: slot_name(&m.slot),
        item: m.item.clone(),
        name: info.map(|i| i.display()).unwrap_or_else(|| m.item.clone()),
        group,
        engineering,
    }
}

fn known_slots(seen: &BTreeMap<String, Option<u8>>) -> Vec<KnownSlot> {
    let mut slots: Vec<KnownSlot> = seen
        .iter()
        .map(|(slot, class)| KnownSlot { slot: slot.clone(), slot_name: slot_name(slot), class: *class })
        .collect();
    slots.sort_by_key(|k| slot_order(&k.slot));
    slots
}

/// In outfitting's order: core, hardpoints largest first, utility, optional.
pub(crate) fn sort_modules(modules: &mut [Fitted]) {
    modules.sort_by_key(|m| slot_order(&m.slot));
}

/// What a slot takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Bay {
    Armour,
    /// The one module group a core slot takes.
    Core(&'static str),
    /// A weapon hardpoint, by its size.
    Weapon(u8),
    Utility,
    /// An optional or military slot, by its size when the name has it.
    Internal(Option<u8>),
}

/// What the journal's `slot` takes; `None` for cosmetics and the slots outfitting can't change.
pub(crate) fn bay(slot: &str) -> Option<Bay> {
    let s = slot.to_ascii_lowercase();
    let (stem, number) = trailing_number(&s);
    Some(match s.as_str() {
        "armour" => Bay::Armour,
        "powerplant" => Bay::Core("pp"),
        "mainengines" => Bay::Core("t"),
        "frameshiftdrive" => Bay::Core("fsd"),
        "lifesupport" => Bay::Core("ls"),
        "powerdistributor" => Bay::Core("pd"),
        "radar" => Bay::Core("s"),
        "fueltank" => Bay::Core("ft"),
        _ => match (stem, number) {
            ("tinyhardpoint", Some(_)) => Bay::Utility,
            ("smallhardpoint", Some(_)) => Bay::Weapon(1),
            ("mediumhardpoint", Some(_)) => Bay::Weapon(2),
            ("largehardpoint", Some(_)) => Bay::Weapon(3),
            ("hugehardpoint", Some(_)) => Bay::Weapon(4),
            ("military" | "cargo" | "limpetcontroller" | "fighterbay", Some(_)) => Bay::Internal(None),
            (stem, Some(n)) if stem.starts_with("slot") && stem.ends_with("_size") => {
                Bay::Internal(u8::try_from(n).ok())
            }
            _ => return None,
        },
    })
}

/// Taxis, SRVs and fighters write `Loadout` too; they are not part of the fleet.
pub fn is_vehicle(ship_type: &str) -> bool {
    let s = ship_type.to_ascii_lowercase();
    s.ends_with("_taxi") || s.contains("buggy") || s.contains("_srv") || s.ends_with("_fighter")
}

const CORE: &[(&str, &str)] = &[
    ("Armour", "Armour"),
    ("PowerPlant", "Power plant"),
    ("MainEngines", "Thrusters"),
    ("FrameShiftDrive", "Frame shift drive"),
    ("LifeSupport", "Life support"),
    ("PowerDistributor", "Power distributor"),
    ("Radar", "Sensors"),
    ("FuelTank", "Fuel tank"),
];

fn trailing_number(s: &str) -> (&str, Option<u32>) {
    let i = s.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    (&s[..i], s[i..].parse().ok())
}

/// "HugeHardpoint1" → "Huge hardpoint 1", "TinyHardpoint2" → "Utility 2",
/// "Slot03_Size5" → "Optional 3 (size 5)", "Military01" → "Military 1".
pub fn slot_name(slot: &str) -> String {
    if let Some((_, n)) = CORE.iter().find(|(k, _)| k.eq_ignore_ascii_case(slot)) {
        return n.to_string();
    }
    let (stem, n) = trailing_number(slot);
    let num = n.map(|n| format!(" {n}")).unwrap_or_default();
    if let Some(size) = stem.strip_suffix("Hardpoint") {
        return if size == "Tiny" { format!("Utility{num}") } else { format!("{size} hardpoint{num}") };
    }
    if let Some(rest) = slot.strip_prefix("Slot") {
        if let Some((n, size)) = rest.split_once("_Size") {
            return format!("Optional {} (size {size})", n.trim_start_matches('0'));
        }
    }
    if stem == "Military" {
        return format!("Military{num}");
    }
    slot.to_string()
}

fn slot_order(slot: &str) -> (u8, u8, String) {
    if let Some(i) = CORE.iter().position(|(k, _)| k.eq_ignore_ascii_case(slot)) {
        return (0, i as u8, String::new());
    }
    let (stem, _) = trailing_number(slot);
    let rank = match stem {
        "HugeHardpoint" => 0,
        "LargeHardpoint" => 1,
        "MediumHardpoint" => 2,
        "SmallHardpoint" => 3,
        _ => 0,
    };
    let class = if stem == "TinyHardpoint" {
        2
    } else if stem.ends_with("Hardpoint") {
        1
    } else {
        3
    };
    (class, rank, slot.to_string())
}

/// Journal lines `from_journal_dir` reads (quoted event names).
pub const FLEET_EVENTS: &[&str] = &[
    "\"Loadout\"",
    "\"StoredShips\"",
    "\"StoredModules\"",
    "\"ShipyardTransfer\"",
    "\"ModuleStore\"",
    "\"MassModuleStore\"",
    "\"ModuleBuy\"",
    "\"ModuleBuyAndStore\"",
    "\"ModuleRetrieve\"",
    "\"ModuleSellRemote\"",
    "\"FetchRemoteModule\"",
    "\"Docked\"",
    "\"Location\"",
    "\"ShipyardSell\"",
    "\"ShipyardBuy\"",
    "\"SellShipOnRebuy\"",
    "\"EngineerCraft\"",
];

/// Replay every journal in `dir`, oldest first. Lines are pre-filtered by event name, so years
/// of journals cost one read each.
pub fn from_journal_dir(dir: &Path) -> Fleet {
    from_journal_dir_at(dir, &astromech_proto::SystemClock).fleet
}

/// [`from_journal_dir`], settling transfers against `clock` and saying when the result next goes
/// out of date (see [`Settled::current`]).
pub fn from_journal_dir_at(dir: &Path, clock: &dyn Clock) -> Settled {
    let mut b = FleetBuilder::default();
    let logs = astromech_journal::journal_logs(dir);
    for p in &logs {
        let Ok(text) = std::fs::read_to_string(p) else { continue };
        for line in text.lines().filter(|l| FLEET_EVENTS.iter().any(|e| l.contains(e))) {
            if let Ok(l) = astromech_journal::parse_line(line.trim()) {
                b.apply(&l.timestamp, &l.event);
                if matches!(l.event, astromech_journal::JournalEvent::Loadout { .. }) {
                    if let Ok(raw) = serde_json::from_str::<Value>(line.trim()) {
                        b.keep_raw(&l.timestamp, raw);
                    }
                }
            }
        }
    }
    let source = if b.loadouts.is_empty() {
        format!("no Loadout event in {}", dir.display())
    } else {
        format!("{} journal files", logs.len())
    };
    // Anything ordered to a station while the journals were being kept may have landed since.
    b.settle(clock.now_s());
    Settled { next_arrival: b.next_arrival(), fleet: b.build(source) }
}

/// A fleet settled against a clock, and when it next goes out of date.
#[derive(Debug, Clone)]
pub struct Settled {
    pub fleet: Fleet,
    /// The epoch second the next transfer under way lands; `None` when none is.
    pub next_arrival: Option<i64>,
}

impl Settled {
    /// Whether a fleet with this `next_arrival` is still right at `clock`'s time. Journal writes
    /// aren't the only thing that changes it: a transfer lands when its `TransferTime` passes.
    pub fn current(next_arrival: Option<i64>, clock: &dyn Clock) -> bool {
        next_arrival.is_none_or(|t| clock.now_s() < t)
    }
}
