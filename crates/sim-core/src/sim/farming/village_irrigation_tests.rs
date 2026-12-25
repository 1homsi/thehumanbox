use super::*;
use crate::sim::simulation::Simulation;

fn tribe(lineage: &str) -> Tribe {
    Tribe {
        lineage: lineage.to_string(),
        members: Vec::new(),
        dwellings: vec![(50, 50)],
    }
}

/// Open grass on a wide patch (the natural map has water nearby, so all of it is cleared), with a lake
/// whose west shore is at `shore_x`.
fn lakeside(shore_x: i32) -> Simulation {
    let mut sim = Simulation::new(9);
    sim.tick_count = DIG_STEP * 10;
    for y in 10..90 {
        for x in 10..90 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for y in 30..70 {
        for x in shore_x + 1..shore_x + 4 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    sim
}

fn field(sim: &mut Simulation, id: u32, x: i32, y: i32) {
    sim.farming.farms.push(crate::sim::farming::agriculture::Farm {
        id,
        x,
        y,
        owner_lineage: "clan".to_string(),
        crop: crate::sim::farming::agriculture::CropKind::Wheat,
        planted_tick: sim.tick_count - 100,
        ready_tick: sim.tick_count + 1_000,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    });
}

#[test]
fn a_dry_field_gets_a_channel_from_the_nearest_shore() {
    let mut sim = lakeside(44);
    field(&mut sim, 1, 36, 50);
    assert!(!irrigated(&sim, 36, 50), "the field starts dry");
    dig_for_fields(&mut sim, &tribe("clan"));
    assert!(irrigated(&sim, 36, 50), "the channel did not reach the field");
    let canal: Vec<(i32, i32)> = (10..90)
        .flat_map(|y| (10..90).map(move |x| (x, y)))
        .filter(|&(x, y)| sim.grid.road_at(x, y) == ROAD_CANAL)
        .collect();
    assert!(!canal.is_empty());
    assert!(
        canal.iter().all(|&(x, y)| CARDINAL
            .iter()
            .any(|&(dx, dy)| sim.grid.road_at(x + dx, y + dy) == ROAD_CANAL)),
        "a channel cell is cut off from the rest: {canal:?}"
    );
    assert!(
        canal.iter().any(|&(x, _)| x == 44),
        "the channel does not start on the shore at x=44: {canal:?}"
    );
    assert!(sim.events.iter().any(|e| e.detail.contains("irrigation channel")));
}

#[test]
fn nothing_is_dug_for_a_field_water_already_reaches_or_when_the_shore_is_far() {
    let mut watered = lakeside(44);
    field(&mut watered, 1, 43, 50);
    assert!(irrigated(&watered, 43, 50), "two cells from the lake is watered");
    dig_for_fields(&mut watered, &tribe("clan"));
    assert!(!(10..90).any(|x| (10..90).any(|y| watered.grid.road_at(x, y) == ROAD_CANAL)));

    let mut far = lakeside(60);
    field(&mut far, 1, 31, 31);
    dig_for_fields(&mut far, &tribe("clan"));
    assert!(!(10..90).any(|x| (10..90).any(|y| far.grid.road_at(x, y) == ROAD_CANAL)));
}
