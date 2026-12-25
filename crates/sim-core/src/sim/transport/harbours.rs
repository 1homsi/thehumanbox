//! Harbour works. A tribe's harbour (the water where its boats moor, see `fleet.rs`) grows with
//! its town. A shipyard stands on the land beside it from the Bronze age: the boats are built there,
//! from wood the tribe brings to the quay, and each hull takes time on the slip. A warehouse follows
//! from the Iron age: trade boats unload their goods into it, and the goods feed the tribe (see
//! `village_stores.rs`). Piers grow with the people who live near the harbour, and a pier is a berth:
//! a boat is launched only when one is free.
//!
//! Everything here walks buildings, people and boats in a fixed order and draws no random numbers.
use super::fleet::{harbour_near, on_quay, MAX_FLEET, MAX_PER_TRIBE, MIN_TRIBE_FOR_BOAT};
use super::ports::*;
use super::transportation::{TransportKind, Vehicle};
use crate::intern::Sym;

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
pub fn piers_at(sim: &impl World, harbour: (i32, i32), lineage: &str) -> u32 {
    piers_at_each(sim, &[(harbour, lineage)])[0]
}

/// [`piers_at`] for several harbours, in the order given, from one walk over the people. The frame
/// sends every boat's piers, and a walk over everyone for each boat was a quarter of a frame's cost
/// at 3,000 people.
pub fn piers_at_each(sim: &impl World, harbours: &[((i32, i32), &str)]) -> Vec<u32> {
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
    for o in sim.people().iter().filter(|o| o.alive()) {
        for (k, (&(harbour, _), tribe)) in harbours.iter().zip(&tribes).enumerate() {
            if *tribe == Some(o.lineage_id())
                && (o.home_x() - harbour.0 as f32)
                    .abs()
                    .max((o.home_y() - harbour.1 as f32).abs())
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
fn yard_in_town(sim: &impl World, harbour: (i32, i32)) -> bool {
    sim.buildings().iter().any(|b| {
        b.kind() == BuildingKind::Shipyard
            && b.is_operational()
            && (b.x() - harbour.0).abs().max((b.y() - harbour.1).abs()) <= YARD_TOWN_REACH
    })
}

/// Index of an operational building of `kind` that `lineage` owns within `reach` of `at`.
fn building_within(
    sim: &impl World,
    kind: BuildingKind,
    lineage: &str,
    at: (i32, i32),
    reach: i32,
) -> Option<usize> {
    sim.buildings().iter().position(|b| {
        b.kind() == kind
            && b.is_operational()
            && b.owner() == Some(lineage)
            && (b.x() - at.0).abs().max((b.y() - at.1).abs()) <= reach
    })
}

/// Takes up to `want` measures of goods out of the warehouse `lineage` holds near `at`. Returns what it gave.
pub(crate) fn take_from_warehouse(sim: &mut impl World, lineage: &str, at: (i32, i32), want: u32) -> u32 {
    let Some(i) = building_within(sim, BuildingKind::Warehouse, lineage, at, PORT_REACH) else {
        return 0;
    };
    let b = sim.site_mut(i);
    let got = b.stock().min(want);
    b.store(b.stock() - got);
    got
}

/// Puts cargo from a boat of `from` into a warehouse held by another tribe near `quay`. Returns the
/// cargo that did not fit (all of it when there is no such warehouse).
pub(crate) fn unload_into_warehouse(sim: &mut impl World, from: &str, quay: (i32, i32), cargo: u32) -> u32 {
    let found = sim.buildings().iter().position(|b| {
        b.kind() == BuildingKind::Warehouse
            && b.is_operational()
            && b.owner().is_some_and(|o| o != from)
            && (b.x() - quay.0).abs().max((b.y() - quay.1).abs()) <= PORT_REACH
    });
    let Some(i) = found else {
        return cargo;
    };
    let b = sim.site_mut(i);
    let put = WAREHOUSE_CAP.saturating_sub(b.stock()).min(cargo);
    b.store(b.stock() + put);
    cargo - put
}

/// Runs the harbour works of every tribe that fishes from a harbour: the yard and the warehouse are
/// raised beside it when the era allows, wood comes in from the quay, and hulls are laid and launched.
pub(crate) fn tick_ports(sim: &mut impl World) {
    let now = sim.now();
    if !crate::sim::beat::falls(now, PORT_CHECK_TICKS) {
        return;
    }
    let mut fleet_total = sim
        .network()
        .vehicles
        .iter()
        .filter(|v| v.harbour.is_some())
        .count();
    let mut tribes: Vec<(String, Vec<usize>)> = Vec::new();
    let mut slot: crate::hashing::FxHashMap<&str, usize> = Default::default();
    for (i, o) in sim.people().iter().enumerate().filter(|(_, o)| o.alive()) {
        let k = *slot.entry(o.lineage_id().as_str()).or_insert_with(|| {
            tribes.push((o.lineage_id().to_string(), Vec::new()));
            tribes.len() - 1
        });
        tribes[k].1.push(i);
    }
    drop(slot);
    for (tribe, members) in tribes {
        let fisher = members.iter().any(|&i| sim.people()[i].knows("fishing"));
        if members.len() < MIN_TRIBE_FOR_BOAT || !fisher {
            continue;
        }
        let harbour = members.iter().find_map(|&i| {
            let o = &sim.people()[i];
            harbour_near(sim.land(), o.home_x().round() as i32, o.home_y().round() as i32)
        });
        let Some(harbour) = harbour else { continue };
        // The first boat is a canoe hewn on the quay from wood the people there carry: no yard needed.
        let owned = sim
            .network()
            .vehicles
            .iter()
            .filter(|v| v.harbour.is_some() && v.owner_lineage == tribe)
            .count();
        let moored = sim
            .network()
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
        let era = sim.age(&tribe);
        if era >= YARD_ERA && !yard_in_town(sim, harbour) {
            build_port_work(sim, &tribe, harbour, BuildingKind::Shipyard);
        }
        let Some(yard) = building_within(sim, BuildingKind::Shipyard, &tribe, harbour, YARD_TOWN_REACH)
        else {
            continue;
        };
        let slip_before = slip_stage(sim.buildings()[yard].hull_work());
        if era >= WAREHOUSE_ERA
            && building_within(sim, BuildingKind::Warehouse, &tribe, harbour, PORT_REACH).is_none()
        {
            build_port_work(sim, &tribe, harbour, BuildingKind::Warehouse);
        }
        // Wood from the people on the quay, up to what the yard can keep.
        let room = YARD_WOOD_CAP
            .saturating_sub(sim.buildings()[yard].stock())
            .min(WOOD_PER_CHECK);
        let mut taken = 0u32;
        for o in sim
            .people_mut()
            .iter_mut()
            .filter(|o| o.alive() && o.lineage_id() == tribe && on_quay(*o, harbour))
        {
            while o.inv_wood() > 0 && taken < room {
                o.set_inv_wood(o.inv_wood() - 1);
                taken += 1;
            }
            if taken >= room {
                break;
            }
        }
        let total = sim.buildings()[yard].stock() + taken;
        sim.site_mut(yard).store(total);
        // A hull goes on the slip when the yard has wood for one and the tribe may keep another boat.
        let owned = sim
            .network()
            .vehicles
            .iter()
            .filter(|v| v.harbour.is_some() && v.owner_lineage == tribe)
            .count();
        let cap = MAX_PER_TRIBE.min(1 + members.len() / 12);
        if sim.buildings()[yard].hull_work().is_none()
            && sim.buildings()[yard].stock() >= HULL_WOOD
            && owned < cap
            && fleet_total < MAX_FLEET
        {
            let total = sim.buildings()[yard].stock() - HULL_WOOD;
            sim.site_mut(yard).store(total);
            sim.site_mut(yard).work(Some(HULL_TICKS));
        }
        // Labour: someone on the quay works the slip for this check.
        let crew = members.iter().any(|&i| on_quay(&sim.people()[i], harbour));
        let Some(work) = sim.buildings()[yard].hull_work() else {
            continue;
        };
        let work = if crew {
            work.saturating_sub(PORT_CHECK_TICKS)
        } else {
            work
        };
        sim.site_mut(yard).work(Some(work));
        // A finished hull is launched into a free berth.
        let moored = sim
            .network()
            .vehicles
            .iter()
            .filter(|v| v.harbour == Some(harbour))
            .count() as u32;
        if work == 0 && fleet_total < MAX_FLEET && moored < piers_at(sim, harbour, &tribe) {
            launch_boat(sim, &tribe, harbour);
            fleet_total += 1;
            sim.site_mut(yard).work(None);
        }
        // The slip is drawn from the frame's buildings, so a hull laid, grown or launched resends them.
        if slip_stage(sim.buildings()[yard].hull_work()) != slip_before {
            sim.changed();
        }
    }
}

/// Takes exactly `want` wood from the people on the quay at `harbour`, if they carry that much between them.
fn take_quay_wood(sim: &mut impl World, lineage: &str, harbour: (i32, i32), want: u32) -> bool {
    let carried: u32 = sim
        .people()
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == lineage && on_quay(*o, harbour))
        .map(|o| u32::from(o.inv_wood()))
        .sum();
    if carried < want {
        return false;
    }
    let mut left = want;
    for o in sim
        .people_mut()
        .iter_mut()
        .filter(|o| o.alive() && o.lineage_id() == lineage && on_quay(*o, harbour))
    {
        let give = left.min(u32::from(o.inv_wood()));
        o.set_inv_wood(o.inv_wood() - give as u8);
        left -= give;
        if left == 0 {
            break;
        }
    }
    true
}

/// Launches a new boat from the yard at `harbour`, moored at its berth.
fn launch_boat(sim: &mut impl World, lineage: &str, harbour: (i32, i32)) {
    let id = sim.network().next_vehicle_id;
    let vehicle = Vehicle {
        id,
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
    };
    sim.network_mut().vehicles.push(vehicle);
    sim.network_mut().next_vehicle_id += 1;
    let tick = sim.now();
    let name = tribe_name(sim, lineage);
    sim.event(tick, "build", &name, "launched a new boat from the shipyard");
}

/// Raises a shipyard or a warehouse on open grass two to four tiles from the harbour.
fn build_port_work(sim: &mut impl World, lineage: &str, harbour: (i32, i32), kind: BuildingKind) -> bool {
    let occupied = sim.occupied();
    // A shipyard's slip runs into the water, so it must have open water along its side, and it may
    // look further along the coast for that; both keep clear of the moorings and the quay right
    // beside them, where the town fishes and draws water.
    let (near, far) = if kind == BuildingKind::Shipyard {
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
                if sim.fits(x, y, kind, &occupied) && sim.water_for(kind, x, y) {
                    site = Some((x, y));
                    break 'search;
                }
            }
        }
    }
    let Some((x, y)) = site else { return false };
    let tick = sim.now();
    let id = sim
        .buildings()
        .iter()
        .map(|b| b.id())
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    sim.build(id, kind, (x, y), lineage.to_string(), tick, 1.0);
    let name = tribe_name(sim, lineage);
    let what = match kind {
        BuildingKind::Shipyard => "raised a shipyard on the quay, where the boats are built",
        _ => "raised a warehouse on the quay for the goods that come by boat",
    };
    sim.event(tick, "build", &name, what);
    true
}

fn tribe_name(sim: &impl World, lineage: &str) -> String {
    sim.name(lineage).unwrap_or_else(|| "a tribe".to_string())
}

#[cfg(test)]
#[path = "harbours_tests.rs"]
mod tests;
