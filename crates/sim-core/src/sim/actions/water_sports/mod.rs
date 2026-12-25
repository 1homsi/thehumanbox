use super::ctx::ActionCtx;

/// What the water, the season and their own things allow. None when they can go ahead.
fn held_back(action: usize, ctx: &mut ActionCtx) -> Option<&'static str> {
    let boat = |ctx: &ActionCtx| {
        ["canoe", "raft"]
            .iter()
            .any(|&d| ctx.org().knowledge.discoveries().contains(d))
    };
    match action {
        4530..=4534 => {
            let sails = ["sailing", "raft_building", "navigation"]
                .iter()
                .any(|&d| ctx.org().knowledge.discoveries().contains(d));
            return (!sails).then_some("no boat to sail");
        }
        4520..=4529 => return (!boat(ctx)).then_some("no boat to paddle"),
        _ => {}
    }
    if ctx.sim.water_is_cold(ctx.ix, ctx.iy) {
        return Some("the water is too cold");
    }
    if (4535..=4544).contains(&action) {
        if !open_water_beside(&ctx.sim.grid, ctx.ix, ctx.iy) {
            return Some("no surf here");
        }
        if ctx.good("surfboard") == 0 {
            if ctx.org().belongings.wood() == 0 {
                return Some("no board to ride");
            }
            ctx.org_mut().belongings.take_wood(1);
            ctx.add_good("surfboard", 1);
        }
    }
    None
}

/// Waves need a long reach of open water, wider than any river: a sea or a great lake.
fn open_water_beside(grid: &crate::world::grid::WorldGrid, x: i32, y: i32) -> bool {
    use crate::sim::nature::waters::RIVER_WIDTH;
    use crate::world::tiles::Tile;
    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
        (2..=14).all(|d: i32| {
            // Close in, the shore may curve round the rider.
            let across = if d < 6 { 0 } else { RIVER_WIDTH / 2 };
            (-across..=across).all(|w| grid.get(x + dx * d + dy * w, y + dy * d + dx * w) == Tile::Water)
        })
    })
}

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    if let Some(why) = held_back(action, ctx) {
        ctx.think(why);
        return 0.0;
    }
    let reward = stroke(action, ctx);
    // Paddling and sailing keep people out of the water; the rest is time spent in it.
    if !(4520..=4534).contains(&action) {
        ctx.sim.practise_swimming(ctx.idx, 1.0);
    }
    reward
}

fn stroke(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        4500 => ctx.pastime("swim freestyle"),
        4501 => ctx.pastime("swim breaststroke"),
        4502 => ctx.pastime("swim backstroke"),
        4503 => ctx.pastime("swim butterfly"),
        4504 => ctx.pastime("tread water"),
        4505 => ctx.pastime("surface dive"),
        4506 => ctx.pastime("duck dive"),
        4507 => ctx.pastime("flutter kick"),
        4508 => ctx.pastime("scissor kick"),
        4509 => ctx.pastime("frog kick"),
        4510 => ctx.pastime("catch pull"),
        4511 => ctx.pastime("push through"),
        4512 => ctx.pastime("recovery stroke"),
        4513 => ctx.pastime("bilateral breathe"),
        4514 => ctx.pastime("sighting open water"),
        4515 => ctx.pastime("start dive block"),
        4516 => ctx.pastime("flip turn"),
        4517 => ctx.pastime("open turn"),
        4518 => ctx.pastime("streamline kick"),
        4519 => ctx.pastime("streamline glide"),
        4520 => ctx.pastime("paddle canoe correctly"),
        4521 => ctx.pastime("draw stroke"),
        4522 => ctx.pastime("pry stroke"),
        4523 => ctx.pastime("j stroke"),
        4524 => ctx.pastime("sweep stroke"),
        4525 => ctx.pastime("brace low"),
        4526 => ctx.pastime("brace high"),
        4527 => ctx.pastime("roll kayak"),
        4528 => ctx.pastime("wet exit"),
        4529 => ctx.pastime("reentry kayak"),
        4530 => ctx.pastime("rig sail"),
        4531 => ctx.pastime("trim sail"),
        4532 => ctx.pastime("reef sail"),
        4533 => ctx.pastime("tack again"),
        4534 => ctx.pastime("jibe"),
        4535 => ctx.pastime("ride swell"),
        4536 => ctx.pastime("ride chop"),
        4537 => ctx.pastime("ride wake"),
        4538 => ctx.pastime("surf paddle"),
        4539 => ctx.pastime("pop up surf"),
        4540 => ctx.pastime("duck dive surf"),
        4541 => ctx.pastime("turtle roll surf"),
        4542 => ctx.pastime("bottom turn"),
        4543 => ctx.pastime("surf top turn"),
        4544 => ctx.pastime("cutback surf"),
        4545 => ctx.pastime("snorkel clear"),
        4546 => ctx.pastime("snorkel breathe"),
        4547 => ctx.pastime("equalize ears"),
        4548 => ctx.pastime("dive descent"),
        4549 => ctx.pastime("dive ascent"),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;
    use crate::world::grid::WorldGrid;
    use crate::world::tiles::Tile;

    #[test]
    fn water_sports_need_warm_water_a_boat_or_the_open_sea() {
        const SWIM: usize = 4500;
        const PADDLE: usize = 4520;
        const SURF: usize = 4535;
        let mut sim = Simulation::new(42);
        for y in 80..=120 {
            for x in 80..=120 {
                sim.grid
                    .set(x, y, if x == 101 { Tile::Water } else { Tile::Grass });
                sim.grid.temperature[WorldGrid::idx(x, y)] = 25.0;
            }
        }
        let o = &mut sim.organisms[0];
        (o.x, o.y, o.age, o.max_age) = (100.0, 100.0, 10_000, 20_000);
        o.belongings.set_wood(1);
        *o.knowledge.discoveries_mut() = Default::default();
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        assert!(apply(SWIM, &mut ctx) > 0.0);
        let learned = ctx.org().swim;
        assert!(learned > 0.0, "a swim teaches swimming");
        assert_eq!(apply(PADDLE, &mut ctx), 0.0);
        ctx.org_mut().discover("canoe");
        assert!(apply(PADDLE, &mut ctx) > 0.0);
        assert_eq!(apply(SURF, &mut ctx), 0.0, "a river has no surf");
        for x in 101..=120 {
            ctx.sim.grid.set(x, 100, Tile::Water);
        }
        assert_eq!(apply(SURF, &mut ctx), 0.0, "nor has one that runs straight out");
        assert_eq!(ctx.org().belongings.wood(), 1, "no board is made for it");
        for y in 90..=110 {
            for x in 101..=120 {
                ctx.sim.grid.set(x, y, Tile::Water);
            }
        }
        assert!(apply(SURF, &mut ctx) > 0.0);
        assert_eq!(ctx.org().belongings.wood(), 0, "the board took wood");
        for y in 80..=120 {
            for x in 80..=120 {
                ctx.sim.grid.temperature[WorldGrid::idx(x, y)] = -20.0;
            }
        }
        let swam = ctx.org().swim;
        assert_eq!(apply(SWIM, &mut ctx), 0.0, "nobody practises in icy water");
        assert_eq!(ctx.org().swim, swam);
    }
}
