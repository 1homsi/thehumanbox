use super::super::networks::NetworksRules;
use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::town::Town;
use crate::sim::simulation::Simulation;
use crate::sim::transport::road_net::{Dest, NetEdge, RAIL_TRAFFIC};
use crate::sim::tribes::eras::Era;
use crate::world::grid::WorldGrid;
use crate::world::grid::ROAD_TRACK;
use crate::world::tiles::Tile;

const OWNER: &str = "owner-tribe";
const PARTNER: &str = "partner-tribe";

/// Grass from x 88 to 170, a dirt road along y = 100 between the two towns, twenty people of the owner
/// tribe and twenty of the partner tribe. Towns are centred at (93, 96) and (150, 96). The owner has
/// reached the industrial age, and a granary stands in each town.
fn two_towns() -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    sim.transport.vehicles.clear();
    for y in 90..=110 {
        for x in 88..=170 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for x in 96..=146 {
        sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_TRACK;
    }
    sim.organisms.truncate(40);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = (if i < 20 { OWNER } else { PARTNER }.to_string()).into();
        o.x = 60.0;
        o.y = 60.0;
    }
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        let home = if i < 20 { 93.0 } else { 150.0 };
        o.home_x = home;
        o.home_y = 96.0;
    }
    sim.tribes.enter_era(OWNER.to_string().into(), Era::Industrial);
    sim.tribes.enter_era(PARTNER.to_string().into(), Era::Industrial);
    for (id, x, owner) in [(9003u32, 92, OWNER), (9004, 149, PARTNER)] {
        let mut b = Building::new(id, BuildingKind::Granary, x, 104, Some(owner.to_string()), 0);
        b.condition = 1.0;
        sim.settlements.buildings_mut().push(b);
    }
    sim
}

fn town(id: u32, lineage: &str, center: [i32; 2]) -> Town {
    Town {
        id,
        lineage: lineage.to_string().into(),
        center,
        streets: Vec::new(),
        founded_tick: 0,
        planned: false,
        growth: 0,
        ..Default::default()
    }
}

fn busy_road(sim: &mut Simulation, traffic: u32) -> u32 {
    sim.settlements.towns_mut().push(town(1, OWNER, [93, 96]));
    sim.settlements.towns_mut().push(town(2, PARTNER, [150, 96]));
    let path: Vec<[i32; 2]> = std::iter::once([93, 96])
        .chain((97..=100).map(|y| [93, y]))
        .chain((94..=150).map(|x| [x, 100]))
        .chain((96..=99).rev().map(|y| [150, y]))
        .collect();
    sim.transport.road_net.edges.push(NetEdge {
        id: 7,
        owner: OWNER.to_string(),
        dest: Dest::Partner,
        from_town: 1,
        to_town: Some(2),
        from: [93, 96],
        to: [150, 96],
        built: path.len() as u16,
        path,
        traffic,
        grade: 1,
        ..Default::default()
    });
    7
}

fn plan(sim: &mut Simulation) -> bool {
    sim.tick_count = RAIL_STEP;
    sim.plan_rail_between(OWNER, (OWNER, [93, 96]), (PARTNER, [150, 96]), None)
}

fn run_to(sim: &mut Simulation, until: u64) {
    for t in 0..=until {
        sim.tick_count = t;
        if t.is_multiple_of(TRAIN_STEP_TICKS) {
            sim.run_trains();
        }
    }
}

fn granary_stock(sim: &Simulation, x: i32) -> u32 {
    sim.settlements
        .buildings()
        .iter()
        .find(|b| b.kind == BuildingKind::Granary && b.x == x)
        .map(|b| b.stock)
        .unwrap_or(0)
}

#[test]
fn no_track_before_the_industrial_age() {
    let mut sim = two_towns();
    sim.tribes.enter_era(OWNER.to_string().into(), Era::Classical);
    sim.tribes.enter_era(PARTNER.to_string().into(), Era::Classical);
    busy_road(&mut sim, RAIL_TRAFFIC * 2);
    sim.tick_count = RAIL_STEP;
    sim.plan_rail_lines();
    assert!(
        sim.transport.rail_lines.is_empty(),
        "no railway before the industrial age"
    );
    assert!(!sim
        .transport
        .vehicles
        .iter()
        .any(|v| v.kind == TransportKind::Train));
}

#[test]
fn a_quiet_road_gets_no_track() {
    let mut sim = two_towns();
    busy_road(&mut sim, RAIL_TRAFFIC - 1);
    sim.tick_count = RAIL_STEP;
    sim.plan_rail_lines();
    assert!(
        sim.transport.rail_lines.is_empty(),
        "a road nobody uses is not worth a railway"
    );
}

#[test]
fn a_busy_road_gets_stations_track_a_stop_and_a_train() {
    let mut sim = two_towns();
    let road = busy_road(&mut sim, RAIL_TRAFFIC);
    sim.settlements.towns_mut().push(town(3, OWNER, [121, 94]));
    sim.tick_count = RAIL_STEP;
    sim.plan_rail_lines();
    assert_eq!(sim.transport.rail_lines.len(), 1, "one line along the road");
    let line = sim.transport.rail_lines[0].clone();
    assert_eq!(line.road, Some(road));
    assert_eq!(line.stops.len(), 1, "a stop at the town on the way");
    assert!(line.path.contains(&line.stops[0]));
    let counts = crate::sim::transport::road_net::net_counts(&sim);
    assert_eq!(
        counts.rail_on_roads, counts.rail_cells,
        "the track keeps beside the road"
    );
    assert_eq!(line.lineage, OWNER);
    assert_eq!(line.towns, [OWNER.to_string(), PARTNER.to_string()]);
    assert_eq!(
        line.a,
        [94, 99],
        "the stop is below a station of three by three at the town centre"
    );
    assert_eq!(line.b, [151, 99]);
    let stations = sim
        .settlements
        .buildings()
        .iter()
        .filter(|b| {
            b.kind == BuildingKind::TrainStation
                && b.is_operational()
                && b.owner_lineage.as_deref() == Some(OWNER)
        })
        .count();
    assert_eq!(stations, 3, "a station at each end and one at the stop");
    assert_eq!(
        crate::sim::transport::networks::network_strays(&sim).stations_without_line,
        0
    );
    assert!(line
        .path
        .iter()
        .all(|&[x, y]| sim.grid.road_at(x, y) == ROAD_RAIL));
    assert_eq!(sim.grid.road_at(line.b[0], line.b[1]), ROAD_RAIL);
    let trains: Vec<&Vehicle> = sim
        .transport
        .vehicles
        .iter()
        .filter(|v| v.kind == TransportKind::Train)
        .collect();
    assert_eq!(trains.len(), 1);
    assert_eq!((trains[0].x, trains[0].y), (line.a[0], line.a[1]));
    assert_eq!(trains[0].rail_line, Some(line.id));
    sim.tick_count = RAIL_STEP * 2;
    sim.plan_rail_lines();
    assert_eq!(sim.transport.rail_lines.len(), 1, "one line along a road only");
}

#[test]
fn a_route_with_no_way_between_is_not_laid() {
    let mut sim = two_towns();
    for x in 96..=146 {
        sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
    }
    assert!(!plan(&mut sim), "the people do not walk there, so no track");
    assert!(sim.transport.rail_lines.is_empty());
}

#[test]
fn a_path_people_have_trodden_is_a_busy_way() {
    let mut sim = two_towns();
    for x in 94..=152 {
        for y in 99..=101 {
            sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
            sim.grid.path_trail[WorldGrid::idx(x, y)] = 0.5;
        }
    }
    assert!(
        plan(&mut sim),
        "a trodden path carries the track even without a road"
    );
}

#[test]
fn the_train_carries_grain_to_the_emptier_town() {
    let mut sim = two_towns();
    assert!(plan(&mut sim));
    for b in sim
        .settlements
        .buildings_mut()
        .iter_mut()
        .filter(|b| b.kind == BuildingKind::Granary && b.x == 92)
    {
        b.stock = 30;
    }
    run_to(&mut sim, RAIL_STEP + 600);
    assert_eq!(
        granary_stock(&sim, 92) + granary_stock(&sim, 149),
        30,
        "grain is moved, not made or lost"
    );
    assert!(
        granary_stock(&sim, 149) >= 12,
        "the far town gets the grain: {}",
        granary_stock(&sim, 149)
    );
    let train = sim
        .transport
        .vehicles
        .iter()
        .find(|v| v.kind == TransportKind::Train)
        .unwrap();
    assert!(train.occupants.is_empty());
    assert_eq!(train.cargo, 0, "the train has unloaded");
}

#[test]
fn people_waiting_at_the_platform_ride_to_the_other_town() {
    let mut sim = two_towns();
    assert!(plan(&mut sim));
    let a = sim.transport.rail_lines[0].a;
    let b = sim.transport.rail_lines[0].b;
    let rider = 0usize;
    sim.organisms[rider].x = a[0] as f32;
    sim.organisms[rider].y = a[1] as f32;
    sim.organisms[rider].begin_journey((a[0], a[1]), WAIT_FOR_TRAIN, RAIL_STEP);
    let id = sim.organisms[rider].id.to_string();
    run_to(&mut sim, RAIL_STEP + DWELL_TICKS + 2);
    let train = sim
        .transport
        .vehicles
        .iter()
        .find(|v| v.kind == TransportKind::Train)
        .unwrap();
    assert!(train.occupants.contains(&id), "the rider boards at the platform");
    assert!(sim.organisms[rider].journey.is_none());
    run_to(&mut sim, RAIL_STEP + 600);
    let o = &sim.organisms[rider];
    assert!(
        (o.x as i32 - b[0]).abs().max((o.y as i32 - b[1]).abs()) <= 1,
        "the rider steps off at the far station, at ({}, {})",
        o.x,
        o.y
    );
    assert!(o.journey.is_none());
}

fn pass_days(sim: &mut Simulation, days: u64) {
    for _ in 0..days {
        sim.tick_count =
            (sim.tick_count / crate::sim::cosmos::DAY_LENGTH + 1) * crate::sim::cosmos::DAY_LENGTH;
        sim.tend_rail();
        crate::sim::settlements::vacancy::tick_vacancy(sim);
    }
}

fn rail_cells(sim: &Simulation) -> usize {
    sim.grid.road.iter().filter(|&&r| r == ROAD_RAIL).count()
}

#[test]
fn a_line_in_use_keeps_its_track_and_mends_a_cut() {
    let mut sim = two_towns();
    assert!(plan(&mut sim));
    let line = sim.transport.rail_lines[0].clone();
    let [gx, gy] = line.path[line.path.len() / 2];
    sim.grid.road[WorldGrid::idx(gx, gy)] = ROAD_TRACK;
    pass_days(&mut sim, 6);
    assert_eq!(
        sim.transport.rail_lines.len(),
        1,
        "the line still joins two towns"
    );
    assert!(line
        .path
        .iter()
        .all(|&[x, y]| sim.grid.road_at(x, y) == ROAD_RAIL));
    let strays = crate::sim::transport::networks::network_strays(&sim);
    assert_eq!(strays.stray_rail, 0);
    assert_eq!(strays.stations_without_line, 0);
    assert!(sim
        .settlements
        .buildings()
        .iter()
        .filter(|b| b.kind == BuildingKind::TrainStation)
        .all(|b| b.is_operational() && b.damage_fraction() == 0.0));
}

#[test]
fn a_line_that_loses_a_station_closes_and_its_track_fades_away() {
    let mut sim = two_towns();
    assert!(plan(&mut sim));
    let line = sim.transport.rail_lines[0].clone();
    let trodden = line.path[3];
    sim.grid.path_trail[WorldGrid::idx(trodden[0], trodden[1])] = 0.5;
    let now = sim.tick_count;
    let station = sim
        .settlements
        .buildings_mut()
        .iter_mut()
        .find(|b| b.kind == BuildingKind::TrainStation && stop_of(*b) == line.b)
        .expect("the far station");
    station.damage = 1.0;
    station.ruined_at_tick = Some(now);
    pass_days(&mut sim, 1);
    assert!(
        sim.transport.rail_lines.is_empty(),
        "a line with a ruined station closes"
    );
    assert!(!sim
        .transport
        .vehicles
        .iter()
        .any(|v| v.kind == TransportKind::Train));
    assert!(rail_cells(&sim) > 0, "its track lies a day before it goes");
    pass_days(&mut sim, 1);
    assert_eq!(rail_cells(&sim), 0, "no rail outside a live line after two days");
    pass_days(&mut sim, 4);
    assert_eq!(
        sim.grid.road_at(trodden[0], trodden[1]),
        ROAD_TRACK,
        "a path people walk stays"
    );
    let [x, y] = line.path[line.path.len() / 2];
    assert_eq!(sim.grid.road_at(x, y), ROAD_NONE, "the rest of the bed is gone");
    assert!(sim.transport.rail_remnants.is_empty());
}

#[test]
fn a_station_with_no_line_falls_to_ruin_and_crumbles_away() {
    let mut sim = two_towns();
    let id = sim.settlements.next_building_id();
    *sim.settlements.next_building_id_mut() += 1;
    let mut station = Building::new(
        id,
        BuildingKind::TrainStation,
        120,
        92,
        Some(OWNER.to_string()),
        0,
    );
    station.condition = 1.0;
    sim.settlements.buildings_mut().push(station);
    pass_days(&mut sim, 4);
    let station = sim
        .settlements
        .buildings()
        .iter()
        .find(|b| b.id == id)
        .expect("still standing");
    assert!(station.is_ruined(), "a station no train calls at falls in");
    pass_days(&mut sim, 21);
    assert!(
        !sim.settlements.buildings().iter().any(|b| b.id == id),
        "and its ruin crumbles away"
    );
}

#[test]
fn someone_waiting_for_the_other_end_does_not_ride_from_here() {
    let mut sim = two_towns();
    assert!(plan(&mut sim));
    let a = sim.transport.rail_lines[0].a;
    let b = sim.transport.rail_lines[0].b;
    sim.organisms[0].x = a[0] as f32;
    sim.organisms[0].y = a[1] as f32;
    sim.organisms[0].begin_journey((b[0], b[1]), WAIT_FOR_TRAIN, RAIL_STEP);
    run_to(&mut sim, RAIL_STEP + DWELL_TICKS + 2);
    let train = sim
        .transport
        .vehicles
        .iter()
        .find(|v| v.kind == TransportKind::Train)
        .unwrap();
    assert!(
        train.occupants.is_empty(),
        "the train leaves a without someone waiting for b"
    );
}
