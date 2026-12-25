use super::*;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::town::Town;
use crate::sim::simulation::Simulation;
use crate::sim::storage::persistence::SaveState;
use crate::sim::transport::village_roads::VillageRoad;
use crate::sim::tribes::eras::Era;
use crate::world::grid::TrailKind;
use crate::world::grid::WorldGrid;

const OWNER: &str = "road-builders";
const PARTNER: &str = "neighbours";

fn flat(grid: &mut WorldGrid) {
    for y in 60..140 {
        for x in 60..160 {
            grid.set(x, y, Tile::Grass);
            grid.elevation[WorldGrid::idx(x, y)] = 0.5;
            grid.road[WorldGrid::idx(x, y)] = ROAD_NONE;
        }
    }
}

pub(crate) fn town(id: u32, lineage: &str, center: [i32; 2]) -> Town {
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

fn world() -> Simulation {
    let mut sim = Simulation::new(0x80AD);
    sim.settlements.buildings_mut().clear();
    sim.farming.clear_fields();
    sim.transport.rail_lines.clear();
    sim.transport.village_roads.clear();
    sim.settlements.towns_mut().clear();
    flat(&mut sim.grid);
    sim.organisms.truncate(24);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = (if i < 12 { OWNER } else { PARTNER }.to_string()).into();
        o.belongings.set_stone(5);
    }
    sim.settlements.towns_mut().push(town(1, OWNER, [80, 100]));
    sim.settlements.towns_mut().push(town(2, PARTNER, [140, 100]));
    sim
}

fn edge(sim: &mut Simulation, dest: Dest, from: [i32; 2], to: [i32; 2], to_town: Option<u32>) -> u32 {
    let path: Vec<[i32; 2]> = (from[0]..=to[0]).map(|x| [x, from[1]]).collect();
    let id = sim.transport.road_net.next_id.max(1);
    sim.transport.road_net.next_id = id + 1;
    sim.transport.road_net.edges.push(NetEdge {
        id,
        owner: OWNER.to_string(),
        dest,
        from_town: 1,
        to_town,
        from,
        to,
        path,
        last_wanted: sim.tick_count,
        ..Default::default()
    });
    sim.transport.road_net.touched();
    id
}

fn finish(sim: &mut Simulation, id: u32) {
    let e = sim
        .transport
        .road_net
        .edges
        .iter_mut()
        .find(|e| e.id == id)
        .unwrap();
    e.built = e.path.len() as u16;
    for &[x, y] in e.path.clone().iter() {
        sim.grid.road[WorldGrid::idx(x, y)] = ROAD_TRACK;
    }
    sim.transport.road_net.touched();
}

#[test]
fn repeated_footsteps_form_a_path_that_fades_without_travel() {
    let mut sim = world();
    for x in 78..=82 {
        sim.grid.set(x, 85, Tile::Grass);
        sim.grid.road[WorldGrid::idx(x, 85)] = ROAD_NONE;
        for _ in 0..15 {
            sim.grid.stamp_pressure(x, 85);
            sim.grid.leave_trail(x, 85, TrailKind::Path, 0.06);
        }
    }
    sim.grid.set(81, 85, Tile::Water);
    sim.form_footpaths();
    assert_eq!(sim.grid.road_at(80, 85), ROAD_TRACK);
    assert_eq!(sim.grid.road_at(81, 85), ROAD_NONE);
    assert_eq!(sim.grid.road_at(78, 85), ROAD_NONE);
    sim.grid.decay_trails_times(500);
    for _ in 0..WEAR_GONE_PASSES {
        sim.wear_roads();
    }
    assert_eq!(sim.grid.road_at(80, 85), ROAD_NONE);
}

#[test]
fn a_road_keeps_off_buildings_and_fields_and_bridges_a_narrow_river() {
    let mut grid = WorldGrid::new(1);
    flat(&mut grid);
    for y in 60..140 {
        for x in 110..113 {
            grid.set(x, y, Tile::Water);
        }
    }
    let covered: FxHashSet<(i32, i32)> = (95..=105).flat_map(|y| (94..=96).map(move |x| (x, y))).collect();
    let fields: FxHashSet<(i32, i32)> = (90..=104)
        .flat_map(|y| (100..=104).map(move |x| (x, y)))
        .collect();
    let path = plan_road_way(&grid, [80, 100], [130, 100], &covered, &fields).expect("a way");
    assert_eq!(path.first(), Some(&[80, 100]));
    assert_eq!(path.last(), Some(&[130, 100]));
    assert!(path.iter().all(|&[x, y]| !covered.contains(&(x, y))));
    assert!(
        path.iter().all(|&[x, y]| !fields.contains(&(x, y))),
        "the road goes round the field"
    );
    let wet = path
        .iter()
        .filter(|&&[x, y]| grid.get(x, y) == Tile::Water)
        .count();
    assert_eq!(wet, 3, "one straight bridge over the river");
}

#[test]
fn a_road_climbs_round_a_hill_rather_than_over_it() {
    let mut grid = WorldGrid::new(1);
    flat(&mut grid);
    for y in 88i32..=112 {
        for x in 88i32..=112 {
            let d = (y - 100).abs().max((x - 100).abs()) as f32;
            grid.elevation[WorldGrid::idx(x, y)] = 0.5 + (12.0 - d) * 0.03;
        }
    }
    let flatland = FxHashSet::default();
    let path = plan_road_way(&grid, [80, 100], [120, 100], &flatland, &flatland).expect("a way");
    assert!(
        !path.contains(&[100, 100]),
        "the road keeps off the top of the hill"
    );
}

#[test]
fn a_road_is_built_a_few_cells_a_pass_and_costs_stone() {
    let mut sim = world();
    let id = edge(&mut sim, Dest::Partner, [80, 100], [140, 100], Some(2));
    let stone = stone_of(&sim, OWNER);
    sim.build_edges();
    let built = sim.transport.road_net.edge(id).unwrap().built;
    assert!((1..=MAX_CELLS_PER_PASS as u16).contains(&built), "built {built}");
    assert_eq!(sim.grid.road_at(81, 100), ROAD_TRACK);
    assert_eq!(
        sim.grid.road_at(120, 100),
        ROAD_NONE,
        "the far end is not laid yet"
    );
    for _ in 0..40 {
        sim.build_edges();
    }
    assert!(sim.transport.road_net.edge(id).unwrap().complete());
    assert!((80..=140).all(|x| sim.grid.road_at(x, 100) == ROAD_TRACK));
    assert!(stone_of(&sim, OWNER) < stone, "the road took stone");
}

#[test]
fn a_road_nobody_needs_fades_back_to_grass_unless_people_walk_it() {
    let mut sim = world();
    let id = edge(&mut sim, Dest::Quarry, [80, 100], [100, 100], None);
    finish(&mut sim, id);
    sim.grid.path_trail[WorldGrid::idx(90, 100)] = 1.0;
    sim.tick_count = UNWANTED_TICKS + 1;
    let living: FxHashSet<String> = [OWNER.to_string(), PARTNER.to_string()].into_iter().collect();
    sim.retire_edges(&living, &[]);
    assert!(sim.transport.road_net.edges.is_empty());
    assert_eq!(sim.grid.road_at(95, 100), ROAD_TRACK, "the track lies a while");
    for _ in 0..WEAR_GONE_PASSES {
        sim.wear_roads();
    }
    assert_eq!(sim.grid.road_at(95, 100), ROAD_NONE, "then it is gone");
    assert_eq!(sim.grid.road_at(90, 100), ROAD_TRACK, "a path people walk stays");
}

#[test]
fn a_busy_road_is_paved_and_a_quiet_one_falls_back_to_a_track() {
    let mut sim = world();
    sim.tribes.enter_era(OWNER.to_string().into(), Era::Medieval);
    let id = edge(&mut sim, Dest::Partner, [80, 100], [140, 100], Some(2));
    finish(&mut sim, id);
    let grade = |sim: &Simulation| sim.transport.road_net.edge(id).unwrap().grade;
    sim.transport.road_net.edges[0].traffic = 100 * TRIP;
    sim.grade_roads();
    assert_eq!(grade(&sim), 1, "track to road");
    sim.grade_roads();
    assert_eq!(grade(&sim), 2, "road to paved road");
    assert_eq!(
        sim.transport.road_net.grades().get(&WorldGrid::idx(100, 100)),
        Some(&3)
    );
    for _ in 0..80 {
        sim.grade_roads();
    }
    assert_eq!(grade(&sim), 0, "unused, it is a track again");
}

#[test]
fn a_caravan_takes_the_roads_from_town_to_town_in_either_direction() {
    let mut sim = world();
    sim.settlements.towns_mut().push(town(3, PARTNER, [140, 130]));
    let id = edge(&mut sim, Dest::Partner, [80, 100], [140, 100], Some(2));
    let far = edge(&mut sim, Dest::Town, [140, 100], [140, 130], Some(3));
    sim.transport.road_net.edges[1].path = (100..=130).map(|y| [140, y]).collect();
    assert!(
        caravan_way(&sim, [80, 100], [140, 100]).is_none(),
        "not until it is built"
    );
    finish(&mut sim, id);
    finish(&mut sim, far);
    let out = caravan_way(&sim, [80, 100], [140, 130]).expect("the roads");
    assert_eq!(out.legs, vec![(id, false), (far, false)]);
    assert_eq!(out.walk, 90);
    let back = caravan_way(&sim, [140, 130], [80, 100]).expect("the roads back");
    assert_eq!(back.legs, vec![(far, true), (id, true)]);
    assert_eq!(point_along(&sim, &back.legs, 0.0), Some([140, 130]));
    assert_eq!(point_along(&sim, &out.legs, 1.0), Some([140, 130]));
    assert_eq!(point_along(&sim, &out.legs, 30.0 / 91.0), Some([110, 100]));
    assert!(
        caravan_way(&sim, [80, 100], [100, 120]).is_none(),
        "off the network"
    );
}

#[test]
fn carts_on_a_road_count_as_traffic() {
    let mut sim = world();
    let id = edge(&mut sim, Dest::Fields, [80, 100], [100, 100], None);
    finish(&mut sim, id);
    sim.tick_count = 900;
    note_route(&mut sim, &[(85, 100), (86, 100), (86, 101)], 1);
    let e = sim.transport.road_net.edge(id).unwrap();
    assert_eq!((e.traffic, e.last_used), (TRIP, 900));
}

#[test]
fn a_power_line_follows_a_road_from_a_town_with_a_plant() {
    let mut sim = world();
    sim.settlements.towns_mut().push(town(3, OWNER, [80, 130]));
    let id = edge(&mut sim, Dest::Town, [80, 100], [80, 130], Some(3));
    sim.transport.road_net.edges[0].path = (100..=130).map(|y| [80, y]).collect();
    finish(&mut sim, id);
    sim.sync_power_edges();
    assert!(sim
        .transport
        .road_net
        .edges
        .iter()
        .all(|e| e.kind == NetKind::Road));
    let mut plant = crate::sim::settlements::buildings::Building::new(
        900,
        BuildingKind::PowerPlant,
        84,
        96,
        Some(OWNER.to_string()),
        0,
    );
    plant.condition = 1.0;
    sim.settlements.buildings_mut().push(plant);
    sim.sync_power_edges();
    let power: Vec<&NetEdge> = sim
        .transport
        .road_net
        .edges
        .iter()
        .filter(|e| e.kind == NetKind::Power)
        .collect();
    assert_eq!(power.len(), 1);
    assert_eq!(power[0].path, sim.transport.road_net.edge(id).unwrap().path);
}

#[test]
fn the_network_is_saved_and_an_old_save_turns_village_roads_into_fading_edges() {
    let mut sim = world();
    let id = edge(&mut sim, Dest::Partner, [80, 100], [140, 100], Some(2));
    finish(&mut sim, id);
    let json = serde_json::to_string(&sim.to_save_state()).expect("save state serialises");
    let loaded: SaveState = serde_json::from_str(&json).expect("save state parses");
    let back = Simulation::from_save(0x80AD, loaded);
    assert_eq!(back.transport.road_net, sim.transport.road_net);

    let mut old = world();
    for x in 80..=100 {
        old.grid.road[WorldGrid::idx(x, 100)] = ROAD_TRACK;
    }
    old.transport.village_roads.push(VillageRoad {
        lineage: OWNER.to_string(),
        from: [80, 100],
        to: [100, 100],
    });
    let mut value = serde_json::to_value(old.to_save_state()).expect("save state as a value");
    value.as_object_mut().expect("object").remove("road_net");
    let loaded: SaveState = serde_json::from_value(value).expect("an old save parses");
    let mut back = Simulation::from_save(0x80AD, loaded);
    assert!(back.transport.road_net.edges.is_empty());
    back.migrate_legacy_roads();
    assert!(back.transport.village_roads.is_empty());
    let legacy = &back.transport.road_net.edges[0];
    assert_eq!(legacy.dest, Dest::Legacy);
    assert!(legacy.complete() && legacy.path.len() >= 20);
}
