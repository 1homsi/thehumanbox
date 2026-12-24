use super::ctx::ActionCtx;
use super::exploration::{build_cairn, map_landmark};

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    if matches!(action, 1440..=1455 | 1459..=1465 | 1467..=1473 | 1489) {
        return start_travel(action, ctx);
    }
    match action {
        1440 => ctx.pastime("walk to next village"),
        1441 => ctx.pastime("walk to neighbor camp"),
        1442 => ctx.pastime("seek pilgrimage"),
        1443 => ctx.pastime("visit ancestor grave"),
        1444 => ctx.pastime("visit holy site"),
        1445 => ctx.pastime("visit hot spring"),
        1446 => ctx.pastime("visit oasis"),
        1447 => ctx.pastime("cross desert"),
        1448 => ctx.pastime("cross steppe"),
        1449 => ctx.pastime("cross tundra"),
        1450 => ctx.pastime("cross mountain"),
        1451 => ctx.pastime("cross jungle"),
        1452 => ctx.pastime("cross swamp"),
        1453 => ctx.pastime("ford river"),
        1454 => ctx.pastime("portage canoe"),
        1455 => ctx.pastime("trek with pack"),
        1456 => ctx.pastime("camp overnight"),
        1457 => ctx.pastime("camp two nights"),
        1458 => ctx.pastime("build temporary shelter"),
        1459 => ctx.pastime("scout ridge"),
        1460 => ctx.pastime("scout valley"),
        1461 => ctx.pastime("scout river bend"),
        1462 => ctx.pastime("scout coast"),
        1463 => ctx.pastime("scout island"),
        1464 => ctx.pastime("scout ruins"),
        1465 => ctx.pastime("scout cave"),
        1466 => super::sightings::look(ctx, 1466, "follow animal trail"),
        1467 => ctx.pastime("tag along caravan"),
        1468 => ctx.pastime("join pilgrimage"),
        1469 => ctx.pastime("join traders"),
        1470 => ctx.pastime("map canyon"),
        1471 => ctx.pastime("map island"),
        1472 => ctx.pastime("map shoreline"),
        1473 => ctx.pastime("map cavern"),
        1474 => ctx.pastime("photograph overlook"),
        1475 => ctx.pastime("paint overlook"),
        1476 => ctx.pastime("chart constellations"),
        1477 => ctx.pastime("stargaze alone"),
        1478 => ctx.pastime("sunbathe"),
        1479 => ctx.pastime("lie in grass"),
        1480 => map_landmark::apply(ctx),
        1481 => ctx.pastime("name creek"),
        1482 => ctx.pastime("name hill"),
        1483 => ctx.pastime("name bay"),
        1484 | 1486 | 1487 => build_cairn::leave(ctx),
        1485 => ctx.pastime("blaze trail"),
        1488 => ctx.pastime("leave token"),
        1489 => ctx.pastime("return home"),
        _ => 0.0,
    }
}

// Travel must change where a person is going. The old generated handlers
// awarded comfort for staying on the same tile and merely saying "scout".
fn start_travel(action: usize, ctx: &mut ActionCtx) -> f32 {
    use crate::world::{
        grid::{WorldGrid, HEIGHT, WIDTH},
        tiles::{Biome, Tile},
    };
    use rand::RngExt;

    if ctx.org().journey.is_some() {
        return 0.0;
    }
    let origin = (ctx.ix, ctx.iy);
    let home = (ctx.org().home_x as i32, ctx.org().home_y as i32);
    let description = match action {
        1440 | 1441 | 1467 | 1469 => "visiting another settlement",
        1442 | 1444 | 1468 => "travelling on pilgrimage",
        1443 => "returning to ancestral land",
        1445 | 1446 | 1453 | 1454 | 1461 | 1462 | 1472 => "exploring the shoreline",
        1447 => "exploring the desert",
        1448 => "crossing the grasslands",
        1449 => "exploring the tundra",
        1450 | 1459 | 1465 | 1470 | 1473 => "scouting the hills",
        1451 => "exploring the forest",
        1452 => "exploring the wetlands",
        1464 => "scouting old ruins",
        1489 => "returning home",
        _ => "scouting new land",
    };
    let destination = if matches!(action, 1443 | 1489) {
        ctx.sim.nearest_land_from(home.0, home.1, 4)
    } else if matches!(action, 1442 | 1444 | 1468) {
        use crate::sim::settlements::buildings::BuildingKind;
        let destination = ctx
            .sim
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.ruined_at_tick.is_none()
                    && b.condition >= 1.0
                    && matches!(
                        b.kind,
                        BuildingKind::Temple | BuildingKind::Cathedral | BuildingKind::Shrine
                    )
            })
            .filter(|b| (b.x - origin.0).abs() + (b.y - origin.1).abs() >= 12)
            .min_by_key(|b| (b.x - origin.0).abs() + (b.y - origin.1).abs())
            .map(|b| (b.x, b.y));
        destination.and_then(|(x, y)| ctx.sim.nearest_land_from(x, y, 5))
    } else if matches!(action, 1440 | 1441 | 1467 | 1469) {
        let destination = ctx
            .sim
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id != ctx.lid)
            .map(|o| (o.home_x as i32, o.home_y as i32))
            .filter(|&(x, y)| (x - origin.0).abs() + (y - origin.1).abs() >= 12)
            .min_by_key(|&(x, y)| (x - origin.0).abs() + (y - origin.1).abs());
        destination.and_then(|(x, y)| ctx.sim.nearest_land_from(x, y, 5))
    } else {
        let mut selected = None;
        let mut best = f32::NEG_INFINITY;
        // Fixed work budget, independent of world size or population.
        for _ in 0..96 {
            let x = (origin.0 + ctx.sim.rng.random_range(-64..=64)).clamp(5, WIDTH as i32 - 5);
            let y = (origin.1 + ctx.sim.rng.random_range(-64..=64)).clamp(5, HEIGHT as i32 - 5);
            let distance = (x - origin.0).abs().max((y - origin.1).abs());
            if distance < 12 || !ctx.sim.is_good_land_target(x, y) {
                continue;
            }
            let grid = &ctx.sim.grid;
            let biome = grid.biome_at(x, y);
            let matches = match action {
                1447 => biome == Biome::Desert,
                1448 => matches!(biome, Biome::Grassland | Biome::Savanna),
                1449 => biome == Biome::Tundra,
                1451 => biome.wooded(),
                1452 => biome == Biome::Wetland,
                1445 | 1446 | 1453 | 1454 | 1461 | 1462 | 1472 => {
                    (-2..=2).any(|dx| (-2..=2).any(|dy| grid.get(x + dx, y + dy) == Tile::Water))
                }
                1450 | 1459 | 1465 | 1470 | 1473 => grid.elevation[WorldGrid::idx(x, y)] > 0.6,
                1464 => ctx
                    .sim
                    .settlements
                    .buildings
                    .iter()
                    .any(|b| b.ruined_at_tick.is_some() && (b.x - x).abs() + (b.y - y).abs() < 8),
                _ => true,
            };
            if !matches {
                continue;
            }
            let novelty = 1.0 - grid.pressure[WorldGrid::idx(x, y)].clamp(0.0, 1.0);
            let score = novelty - (distance as f32 - 32.0).abs() * 0.01;
            if score > best {
                best = score;
                selected = Some((x, y));
            }
        }
        selected
    };
    let Some(target) = destination else {
        ctx.think("looking for a route");
        return -0.005;
    };
    if (target.0 - origin.0).abs().max((target.1 - origin.1).abs()) <= 2 {
        return 0.0;
    }
    let tick = ctx.tick;
    ctx.org_mut().begin_journey(target, description, tick);
    // Only a small planning reward. Arrival and actual movement matter more.
    0.001
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    use crate::world::{grid::WorldGrid, tiles::Tile};

    #[test]
    fn scouting_starts_a_real_journey_that_survives_save_and_completes() {
        let mut sim = Simulation::new(42);
        sim.organisms.truncate(1);
        sim.organisms[0].x = 100.0;
        sim.organisms[0].y = 100.0;
        for x in 30..170 {
            for y in 30..170 {
                sim.grid.set(x, y, Tile::Sand);
                sim.grid.hazard[WorldGrid::idx(x, y)] = 0.0;
            }
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        assert!(apply(1460, &mut ctx) > 0.0);
        let target = sim.organisms[0].journey.as_ref().unwrap().target;
        assert!((target.0 - 100).abs().max((target.1 - 100).abs()) >= 12);
        let saved = sim.to_save_state();
        let mut restored = Simulation::from_save(42, saved);
        assert_eq!(restored.organisms[0].journey.as_ref().unwrap().target, target);
        restored.organisms[0].x = target.0 as f32;
        restored.organisms[0].y = target.1 as f32;
        restored.validate_or_assign_wander_target(0, None, None);
        assert!(restored.organisms[0].journey.is_none());
        assert!(restored.organisms[0].wander_target.is_none());
    }

    #[test]
    fn expired_journey_is_released() {
        let mut sim = Simulation::new(42);
        sim.organisms[0].begin_journey((100, 100), "exploring", 0);
        sim.tick_count = 1000;
        sim.validate_or_assign_wander_target(0, None, None);
        assert!(sim.organisms[0].journey.is_none());
    }
}
