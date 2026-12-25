//! Harbour works. A tribe's harbour (the water where its boats moor, see `fleet.rs`) grows with
//! its town. A shipyard stands on the land beside it from the Bronze age: the boats are built there,
//! from wood the tribe brings to the quay, and each hull takes time on the slip. A warehouse follows
//! from the Iron age: trade boats unload their goods into it, and the goods feed the tribe (see
//! `village_stores.rs`). Piers grow with the people who live near the harbour, and a pier is a berth:
//! a boat is launched only when one is free.
//!
//! Everything here walks buildings, people and boats in a fixed order and draws no random numbers.
use crate::intern::Sym;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::village_stores::{fits, OccupiedMap};
use crate::sim::simulation::Simulation;
use crate::sim::transport::fleet::{harbour_near, on_quay, MAX_FLEET, MAX_PER_TRIBE, MIN_TRIBE_FOR_BOAT};
use crate::sim::transport::transportation::{TransportKind, Vehicle};
use crate::sim::tribes::eras::Era;

/// How often the harbour works are checked, in ticks.
const PORT_CHECK_TICKS: u64 = 50;
/// How close to a harbour a yard or a warehouse stands, in tiles (a square search box).
pub(crate) const PORT_REACH: i32 = 6;
/// One shipyard serves a harbour town: a yard of any tribe within this reach of a quay is the town's yard, so
/// a coast with several quays, or several tribes at one quay, does not get a yard at each. The other tribes
/// keep to their canoes.
const YARD_TOWN_REACH: i32 = 12;
/// The ring of tiles around a harbour a yard or a warehouse is built on, in tiles from the harbour.
const BUILD_RING: (i32, i32) = (2, 4);
/// How far along the shore from a harbour a shipyard may stand: the water's edge near the moorings is
/// often taken by homes, so the yard looks a little further along the coast.
const YARD_SHORE_REACH: i32 = 8;
/// How far from a harbour a home may be and still count among its town, in tiles.
const TOWN_REACH: i32 = 12;
/// One pier, then one more for each this many townsfolk, up to `MAX_PIERS`.
const PEOPLE_PER_PIER: usize = 8;
/// Piers a harbour holds at most.
pub(crate) const MAX_PIERS: u32 = 4;
/// The era a shipyard is built in (boats have sailed since the Bronze age).
const YARD_ERA: Era = Era::Bronze;
/// The era a warehouse is built in.
const WAREHOUSE_ERA: Era = Era::Iron;
/// Measures of goods a warehouse holds.
pub(crate) const WAREHOUSE_CAP: u32 = 60;
/// Wood a hull takes off the slip when it is laid down.
const HULL_WOOD: u32 = 6;
/// Ticks of work a hull takes on the slip before the boat is launched. The work is done only while
/// someone of the tribe stands on the quay (the labour), so an empty quay stops the hull.
const HULL_TICKS: u64 = 300;
/// The stages a hull shows on the slip, from a bare keel to a planked hull waiting for a berth.
pub(crate) const SLIP_STAGES: u64 = 3;

/// What a shipyard's slip shows: `None` when it is empty, else the hull's stage, 1 (the keel is
/// laid) to `SLIP_STAGES` (planked, ready to launch). A hull counts as planked once its work is done,
/// so one waiting for a free berth stays on the slip whole.
pub(crate) fn slip_stage(hull_work: Option<u64>) -> Option<u8> {
    let done = HULL_TICKS.saturating_sub(hull_work?.min(HULL_TICKS));
    Some(1 + (done * SLIP_STAGES / HULL_TICKS).min(SLIP_STAGES - 1) as u8)
}

/// Wood the people on a quay hew into a canoe, the first boat of a tribe (no yard needed for it).
const CANOE_WOOD: u32 = 4;
/// Wood a shipyard takes from its quay at each check, at most.
const WOOD_PER_CHECK: u32 = 2;
/// Wood a shipyard keeps in store, at most (two hulls' worth).
const YARD_WOOD_CAP: u32 = 12;

/// The piers at a harbour: one, and one more for each `PEOPLE_PER_PIER` people of `lineage` who
/// live within `TOWN_REACH` of it, up to `MAX_PIERS`.
pub fn piers_at(sim: &Simulation, harbour: (i32, i32), lineage: &str) -> u32 {
    piers_at_each(sim, &[(harbour, lineage)])[0]
}

/// [`piers_at`] for several harbours, in the order given, from one walk over the people. The frame
/// sends every boat's piers, and a walk over everyone for each boat was a quarter of a frame's cost
/// at 3,000 people.
pub fn piers_at_each(sim: &Simulation, harbours: &[((i32, i32), &str)]) -> Vec<u32> {
    if harbours.is_empty() {
        return Vec::new();
    }
    let reach = TOWN_REACH as f32;
    // Every person's tribe is an interned name, so a tribe no one was ever named for has no townsfolk,
    // and the rest compare by address instead of by text.
    let tribes: Vec<Option<Sym>> = harbours
        .iter()
        .map(|&(_, lineage)| Sym::existing(lineage))
        .collect();
    let mut town = vec![0usize; harbours.len()];
    for o in sim.organisms.iter().filter(|o| o.alive) {
        for (k, (&(harbour, _), tribe)) in harbours.iter().zip(&tribes).enumerate() {
            if *tribe == Some(o.lineage_id)
                && (o.home_x - harbour.0 as f32)
                    .abs()
                    .max((o.home_y - harbour.1 as f32).abs())
                    <= reach
            {
                town[k] += 1;
            }
        }
    }
    town.into_iter()
        .map(|town| (1 + (town / PEOPLE_PER_PIER) as u32).min(MAX_PIERS))
        .collect()
}

/// Whether a shipyard of any tribe already stands in the town of `harbour`.
fn yard_in_town(sim: &Simulation, harbour: (i32, i32)) -> bool {
    sim.settlements.buildings.iter().any(|b| {
        b.kind == BuildingKind::Shipyard
            && b.is_operational()
            && (b.x - harbour.0).abs().max((b.y - harbour.1).abs()) <= YARD_TOWN_REACH
    })
}

/// Index of an operational building of `kind` that `lineage` owns within `reach` of `at`.
fn building_within(
    sim: &Simulation,
    kind: BuildingKind,
    lineage: &str,
    at: (i32, i32),
    reach: i32,
) -> Option<usize> {
    sim.settlements.buildings.iter().position(|b| {
        b.kind == kind
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(lineage)
            && (b.x - at.0).abs().max((b.y - at.1).abs()) <= reach
    })
}

/// Takes up to `want` measures of goods out of the warehouse `lineage` holds near `at`. Returns what it gave.
pub(crate) fn take_from_warehouse(sim: &mut Simulation, lineage: &str, at: (i32, i32), want: u32) -> u32 {
    let Some(i) = building_within(sim, BuildingKind::Warehouse, lineage, at, PORT_REACH) else {
        return 0;
    };
    let b = &mut sim.settlements.buildings[i];
    let got = b.stock.min(want);
    b.stock -= got;
    got
}

/// Puts cargo from a boat of `from` into a warehouse held by another tribe near `quay`. Returns the
/// cargo that did not fit (all of it when there is no such warehouse).
pub(crate) fn unload_into_warehouse(sim: &mut Simulation, from: &str, quay: (i32, i32), cargo: u32) -> u32 {
    let found = sim.settlements.buildings.iter().position(|b| {
        b.kind == BuildingKind::Warehouse
            && b.is_operational()
            && b.owner_lineage.as_deref().is_some_and(|o| o != from)
            && (b.x - quay.0).abs().max((b.y - quay.1).abs()) <= PORT_REACH
    });
    let Some(i) = found else {
        return cargo;
    };
    let b = &mut sim.settlements.buildings[i];
    let put = WAREHOUSE_CAP.saturating_sub(b.stock).min(cargo);
    b.stock += put;
    cargo - put
}

/// Runs the harbour works of every tribe that fishes from a harbour: the yard and the warehouse are
/// raised beside it when the era allows, wood comes in from the quay, and hulls are laid and launched.
pub(crate) fn tick_ports(sim: &mut Simulation) {
    let now = sim.tick_count;
    if !crate::sim::beat::falls(now, PORT_CHECK_TICKS) {
        return;
    }
    let mut fleet_total = sim
        .transport
        .vehicles
        .iter()
        .filter(|v| v.harbour.is_some())
        .count();
    let mut tribes: Vec<(String, Vec<usize>)> = Vec::new();
    let mut slot: crate::hashing::FxHashMap<&str, usize> = Default::default();
    for (i, o) in sim.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
        let k = *slot.entry(o.lineage_id.as_str()).or_insert_with(|| {
            tribes.push((o.lineage_id.to_string(), Vec::new()));
            tribes.len() - 1
        });
        tribes[k].1.push(i);
    }
    drop(slot);
    for (tribe, members) in tribes {
        let fisher = members
            .iter()
            .any(|&i| sim.organisms[i].knowledge.discoveries().contains("fishing"));
        if members.len() < MIN_TRIBE_FOR_BOAT || !fisher {
            continue;
        }
        let harbour = members.iter().find_map(|&i| {
            let o = &sim.organisms[i];
            harbour_near(&sim.grid, o.home_x.round() as i32, o.home_y.round() as i32)
        });
        let Some(harbour) = harbour else { continue };
        // The first boat is a canoe hewn on the quay from wood the people there carry: no yard needed.
        let owned = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.harbour.is_some() && v.owner_lineage == tribe)
            .count();
        let moored = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.harbour == Some(harbour))
            .count() as u32;
        if owned == 0
            && fleet_total < MAX_FLEET
            && moored < piers_at(sim, harbour, &tribe)
            && take_quay_wood(sim, &tribe, harbour, CANOE_WOOD)
        {
            launch_boat(sim, &tribe, harbour);
            fleet_total += 1;
        }
        let era = sim.era(&tribe);
        if era >= YARD_ERA && !yard_in_town(sim, harbour) {
            build_port_work(sim, &tribe, harbour, BuildingKind::Shipyard);
        }
        let Some(yard) = building_within(sim, BuildingKind::Shipyard, &tribe, harbour, YARD_TOWN_REACH)
        else {
            continue;
        };
        let slip_before = slip_stage(sim.settlements.buildings[yard].hull_work);
        if era >= WAREHOUSE_ERA
            && building_within(sim, BuildingKind::Warehouse, &tribe, harbour, PORT_REACH).is_none()
        {
            build_port_work(sim, &tribe, harbour, BuildingKind::Warehouse);
        }
        // Wood from the people on the quay, up to what the yard can keep.
        let room = YARD_WOOD_CAP
            .saturating_sub(sim.settlements.buildings[yard].stock)
            .min(WOOD_PER_CHECK);
        let mut taken = 0u32;
        for o in sim
            .organisms
            .iter_mut()
            .filter(|o| o.alive && o.lineage_id == tribe && on_quay(o, harbour))
        {
            while o.inv_wood > 0 && taken < room {
                o.inv_wood -= 1;
                taken += 1;
            }
            if taken >= room {
                break;
            }
        }
        sim.settlements.buildings[yard].stock += taken;
        // A hull goes on the slip when the yard has wood for one and the tribe may keep another boat.
        let owned = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.harbour.is_some() && v.owner_lineage == tribe)
            .count();
        let cap = MAX_PER_TRIBE.min(1 + members.len() / 12);
        if sim.settlements.buildings[yard].hull_work.is_none()
            && sim.settlements.buildings[yard].stock >= HULL_WOOD
            && owned < cap
            && fleet_total < MAX_FLEET
        {
            sim.settlements.buildings[yard].stock -= HULL_WOOD;
            sim.settlements.buildings[yard].hull_work = Some(HULL_TICKS);
        }
        // Labour: someone on the quay works the slip for this check.
        let crew = members.iter().any(|&i| on_quay(&sim.organisms[i], harbour));
        let Some(work) = sim.settlements.buildings[yard].hull_work else {
            continue;
        };
        let work = if crew {
            work.saturating_sub(PORT_CHECK_TICKS)
        } else {
            work
        };
        sim.settlements.buildings[yard].hull_work = Some(work);
        // A finished hull is launched into a free berth.
        let moored = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.harbour == Some(harbour))
            .count() as u32;
        if work == 0 && fleet_total < MAX_FLEET && moored < piers_at(sim, harbour, &tribe) {
            launch_boat(sim, &tribe, harbour);
            fleet_total += 1;
            sim.settlements.buildings[yard].hull_work = None;
        }
        // The slip is drawn from the frame's buildings, so a hull laid, grown or launched resends them.
        if slip_stage(sim.settlements.buildings[yard].hull_work) != slip_before {
            sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
        }
    }
}

/// Takes exactly `want` wood from the people on the quay at `harbour`, if they carry that much between them.
fn take_quay_wood(sim: &mut Simulation, lineage: &str, harbour: (i32, i32), want: u32) -> bool {
    let carried: u32 = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage && on_quay(o, harbour))
        .map(|o| u32::from(o.inv_wood))
        .sum();
    if carried < want {
        return false;
    }
    let mut left = want;
    for o in sim
        .organisms
        .iter_mut()
        .filter(|o| o.alive && o.lineage_id == lineage && on_quay(o, harbour))
    {
        let give = left.min(u32::from(o.inv_wood));
        o.inv_wood -= give as u8;
        left -= give;
        if left == 0 {
            break;
        }
    }
    true
}

/// Launches a new boat from the yard at `harbour`, moored at its berth.
fn launch_boat(sim: &mut Simulation, lineage: &str, harbour: (i32, i32)) {
    sim.transport.vehicles.push(Vehicle {
        id: sim.transport.next_vehicle_id,
        kind: TransportKind::Boat,
        owner_lineage: lineage.to_string(),
        x: harbour.0,
        y: harbour.1,
        occupants: Vec::new(),
        cargo: 0,
        route: Vec::new(),
        ready_tick: 0,
        harbour: Some(harbour),
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    });
    sim.transport.next_vehicle_id += 1;
    let tick = sim.tick_count;
    let name = tribe_name(sim, lineage);
    crate::sim::nature::world_events::push_event(
        &mut sim.events,
        tick,
        "build",
        &name,
        "launched a new boat from the shipyard",
    );
}

/// Raises a shipyard or a warehouse on open grass two to four tiles from the harbour.
fn build_port_work(sim: &mut Simulation, lineage: &str, harbour: (i32, i32), kind: BuildingKind) -> bool {
    let occupied = OccupiedMap::of(sim);
    // A shipyard's slip runs into the water, so it must have open water along its side, and it may
    // look further along the coast for that; both keep clear of the moorings and the quay right
    // beside them, where the town fishes and draws water.
    let (near, far) = if kind.needs_shore() {
        (BUILD_RING.0, YARD_SHORE_REACH)
    } else {
        BUILD_RING
    };
    let mut site = None;
    'search: for reach in near..=far {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                if dx.abs().max(dy.abs()) != reach {
                    continue;
                }
                let (x, y) = (harbour.0 + dx, harbour.1 + dy);
                if fits(sim, x, y, kind, &occupied) && kind.has_water_for(&sim.grid, x, y) {
                    site = Some((x, y));
                    break 'search;
                }
            }
        }
    }
    let Some((x, y)) = site else { return false };
    let tick = sim.tick_count;
    let id = sim
        .settlements
        .buildings
        .iter()
        .map(|b| b.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let mut building = Building::new(id, kind, x, y, Some(lineage.to_string()), tick);
    building.condition = 1.0;
    sim.settlements.buildings.push(building);
    let name = tribe_name(sim, lineage);
    let what = match kind {
        BuildingKind::Shipyard => "raised a shipyard on the quay, where the boats are built",
        _ => "raised a warehouse on the quay for the goods that come by boat",
    };
    crate::sim::nature::world_events::push_event(&mut sim.events, tick, "build", &name, what);
    true
}

fn tribe_name(sim: &Simulation, lineage: &str) -> String {
    sim.tribes
        .lineage_names
        .get(lineage)
        .cloned()
        .unwrap_or_else(|| "a tribe".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::transport::transportation::Vehicle;
    use crate::sim::tribes::eras::Era;
    use crate::world::tiles::Tile;

    /// A lake with a grass shore on its western edge, and forty people of one tribe on the shore at
    /// (89, 100), a fisher among them.
    fn coastal_sim() -> (Simulation, String) {
        let mut sim = Simulation::new(42);
        sim.wildlife.clear_animals();
        for y in 90..=110 {
            for x in 90..=120 {
                sim.grid.set(x, y, Tile::Water);
            }
        }
        for y in 88..=112 {
            for x in 80..=89 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.organisms.truncate(40);
        assert_eq!(sim.organisms.len(), 40, "the world starts with forty people");
        let lineage = sim.organisms[0].lineage_id;
        for o in sim.organisms.iter_mut() {
            o.lineage_id = lineage;
            o.alive = true;
            o.home_x = 89.0;
            o.home_y = 100.0;
            o.x = 89.0;
            o.y = 100.0;
        }
        sim.organisms[0].discover("fishing");
        sim.transport.vehicles.clear();
        (sim, lineage.to_string())
    }

    /// Runs the harbour works at each check tick from `from` to `to`, inclusive.
    fn run_works(sim: &mut Simulation, from: u64, to: u64) {
        for t in (from..=to).step_by(50) {
            sim.tick_count = t;
            tick_ports(sim);
        }
    }

    fn yard_stock(sim: &Simulation, lineage: &str) -> u32 {
        let i = building_within(sim, BuildingKind::Shipyard, lineage, (90, 100), PORT_REACH).unwrap();
        sim.settlements.buildings[i].stock
    }

    #[test]
    fn a_harbour_town_shares_one_shipyard() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes
            .lineage_eras
            .insert(lineage.clone().into(), Era::Bronze);
        for o in sim.organisms.iter_mut() {
            o.inv_wood = 9;
        }
        // A second quay of the same tribe a few tiles along the shore, with its own yard already there.
        let mut yard = Building::new(900, BuildingKind::Shipyard, 80, 100, Some(lineage.clone()), 0);
        yard.condition = 1.0;
        sim.settlements.buildings.push(yard);
        run_works(&mut sim, 0, 600);
        let yards = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.kind == BuildingKind::Shipyard && b.owner_lineage.as_deref() == Some(lineage.as_str())
            })
            .count();
        assert_eq!(
            yards, 1,
            "the quay in reach of the yard uses it: no second yard in the same town"
        );
    }

    #[test]
    fn a_shipyard_stands_on_the_shore_with_open_water_along_its_side() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes
            .lineage_eras
            .insert(lineage.clone().into(), Era::Bronze);
        run_works(&mut sim, 0, 100);
        let i = building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH)
            .expect("a bronze fishing tribe raises a yard");
        let yard = &sim.settlements.buildings[i];
        assert!(
            sim.grid.open_water_around(yard.x, yard.y, 2, 2)
                >= crate::sim::settlements::buildings::SHORE_WATER_TILES,
            "the yard at ({}, {}) fronts the water",
            yard.x,
            yard.y
        );
    }

    #[test]
    fn no_shipyard_before_the_bronze_age_and_no_boat_without_one() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes
            .lineage_eras
            .insert(lineage.clone().into(), Era::PreStone);
        for o in sim.organisms.iter_mut() {
            o.inv_wood = 9;
        }
        run_works(&mut sim, 0, 600);
        assert!(building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH).is_none());
        assert_eq!(
            sim.transport.vehicles.len(),
            1,
            "without a shipyard a tribe has its canoe and no more"
        );
    }

    #[test]
    fn a_bronze_tribe_raises_a_shipyard_and_builds_its_next_boat_from_wood_and_time() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes
            .lineage_eras
            .insert(lineage.clone().into(), Era::Bronze);
        for o in sim.organisms.iter_mut() {
            o.inv_wood = 10;
        }
        run_works(&mut sim, 0, 0);
        assert!(building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH).is_some());
        assert_eq!(
            sim.transport.vehicles.len(),
            1,
            "the first boat is a canoe hewn from four wood on the quay"
        );
        assert_eq!(
            yard_stock(&sim, &lineage),
            2,
            "two wood a check comes off the quay"
        );
        run_works(&mut sim, 50, 100);
        assert_eq!(
            yard_stock(&sim, &lineage),
            0,
            "six wood lays a hull, which takes the wood off the store"
        );
        let i = building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH).unwrap();
        assert_eq!(
            sim.settlements.buildings[i].hull_work,
            Some(HULL_TICKS - PORT_CHECK_TICKS),
            "the crew works on the quay at once"
        );
        run_works(&mut sim, 150, 300);
        assert_eq!(sim.transport.vehicles.len(), 1, "the hull takes time on the slip");
        run_works(&mut sim, 350, 350);
        let boats: Vec<&Vehicle> = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.harbour.is_some())
            .collect();
        assert_eq!(boats.len(), 2, "the yard launches the second boat");
        assert!(boats
            .iter()
            .all(|b| b.harbour == Some((90, 100)) && b.owner_lineage == lineage));
        let i = building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH).unwrap();
        assert!(sim.settlements.buildings[i].hull_work.is_none());
    }

    #[test]
    fn the_slip_shows_a_keel_then_ribs_then_a_planked_hull() {
        assert_eq!(slip_stage(None), None, "an empty slip shows no hull");
        assert_eq!(
            slip_stage(Some(HULL_TICKS)),
            Some(1),
            "a hull just laid is a keel"
        );
        assert_eq!(slip_stage(Some(HULL_TICKS - 50)), Some(1));
        assert_eq!(
            slip_stage(Some(HULL_TICKS / 2)),
            Some(2),
            "half done, the ribs stand"
        );
        assert_eq!(slip_stage(Some(50)), Some(3), "nearly done, the hull is planked");
        assert_eq!(
            slip_stage(Some(0)),
            Some(3),
            "a finished hull waiting for a berth stays planked"
        );
        assert_eq!(
            slip_stage(Some(HULL_TICKS * 4)),
            Some(1),
            "more work than a hull takes is still a keel"
        );
    }

    #[test]
    fn laying_growing_and_launching_a_hull_resend_the_buildings() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes
            .lineage_eras
            .insert(lineage.clone().into(), Era::Bronze);
        for o in sim.organisms.iter_mut() {
            o.inv_wood = 10;
        }
        run_works(&mut sim, 0, 50);
        let yard = building_within(&sim, BuildingKind::Shipyard, &lineage, (90, 100), PORT_REACH).unwrap();
        assert!(
            sim.settlements.buildings[yard].hull_work.is_none(),
            "no hull yet: the store is short of wood"
        );
        let mut stages = vec![];
        let mut revision = sim.settlements.building_state_revision;
        for t in (100..=350).step_by(50) {
            sim.tick_count = t;
            tick_ports(&mut sim);
            let stage = slip_stage(sim.settlements.buildings[yard].hull_work);
            if stages.last() != Some(&stage) {
                assert_ne!(
                    sim.settlements.building_state_revision, revision,
                    "a new slip stage at tick {t} resends the buildings"
                );
                stages.push(stage);
            } else {
                assert_eq!(
                    sim.settlements.building_state_revision, revision,
                    "an unchanged slip at tick {t} sends nothing"
                );
            }
            revision = sim.settlements.building_state_revision;
        }
        assert_eq!(
            stages,
            vec![Some(1), Some(2), Some(3), None],
            "the hull goes keel, ribs, planks, and the slip empties at the launch"
        );
    }

    #[test]
    fn piers_for_many_harbours_match_a_walk_over_everyone_for_each() {
        let (mut sim, lineage) = coastal_sim();
        let other = sim.organisms[39].lineage_id;
        let other = if other.as_str() == lineage {
            crate::intern::Sym::new("ports-test-other-tribe")
        } else {
            other
        };
        // Townsfolk of two tribes spread along the coast, some dead, some out of reach.
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.home_x = 70.0 + (i * 7 % 30) as f32;
            o.home_y = 85.0 + (i * 11 % 30) as f32;
            o.alive = i % 9 != 0;
            if i % 3 == 0 {
                o.lineage_id = other;
            }
        }
        let harbours: Vec<((i32, i32), &str)> = vec![
            ((90, 100), lineage.as_str()),
            ((90, 100), other.as_str()),
            ((84, 96), lineage.as_str()),
            ((100, 112), other.as_str()),
            ((90, 100), "a tribe no one belongs to"),
            ((90, 100), lineage.as_str()),
        ];
        let walked: Vec<u32> = harbours
            .iter()
            .map(|&(harbour, tribe)| {
                let town = sim
                    .organisms
                    .iter()
                    .filter(|o| {
                        o.alive
                            && o.lineage_id == tribe
                            && (o.home_x - harbour.0 as f32)
                                .abs()
                                .max((o.home_y - harbour.1 as f32).abs())
                                <= TOWN_REACH as f32
                    })
                    .count();
                (1 + (town / PEOPLE_PER_PIER) as u32).min(MAX_PIERS)
            })
            .collect();
        assert_eq!(piers_at_each(&sim, &harbours), walked);
        assert!(
            walked.iter().any(|&piers| piers > 1),
            "the test has a harbour with more than one pier: {walked:?}"
        );
        for (&(harbour, tribe), &piers) in harbours.iter().zip(&walked) {
            assert_eq!(piers_at(&sim, harbour, tribe), piers);
        }
        assert!(piers_at_each(&sim, &[]).is_empty());
    }

    #[test]
    fn piers_grow_with_the_townsfolk_who_live_near_the_harbour() {
        let (mut sim, lineage) = coastal_sim();
        for o in sim.organisms.iter_mut().skip(8) {
            o.home_x = 10.0;
        }
        assert_eq!(
            piers_at(&sim, (90, 100), &lineage),
            2,
            "eight townsfolk make a second pier"
        );
        for o in sim.organisms.iter_mut() {
            o.home_x = 10.0;
        }
        assert_eq!(
            piers_at(&sim, (90, 100), &lineage),
            1,
            "a town out of reach leaves one pier"
        );
        for o in sim.organisms.iter_mut() {
            o.home_x = 89.0;
        }
        assert_eq!(
            piers_at(&sim, (90, 100), &lineage),
            MAX_PIERS,
            "forty townsfolk fill the piers up to the most a harbour holds"
        );
    }

    #[test]
    fn a_warehouse_takes_another_tribes_goods_and_gives_them_back_to_its_own_tribe() {
        let (mut sim, lineage) = coastal_sim();
        sim.tribes.lineage_eras.insert(lineage.clone().into(), Era::Iron);
        run_works(&mut sim, 0, 0);
        assert!(building_within(&sim, BuildingKind::Warehouse, &lineage, (90, 100), PORT_REACH).is_some());
        assert_eq!(
            unload_into_warehouse(&mut sim, &lineage, (90, 100), 5),
            5,
            "a tribe's own boat is not a stranger"
        );
        assert_eq!(
            unload_into_warehouse(&mut sim, "a stranger", (90, 100), 5),
            0,
            "a stranger's cargo fits"
        );
        assert_eq!(take_from_warehouse(&mut sim, &lineage, (90, 100), 3), 3);
        assert_eq!(take_from_warehouse(&mut sim, &lineage, (90, 100), 9), 2);
    }
}
