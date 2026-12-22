pub mod bilateral_breathe;
pub mod bottom_turn;
pub mod brace_high;
pub mod brace_low;
pub mod catch_pull;
pub mod cutback_surf;
pub mod dive_ascent;
pub mod dive_descent;
pub mod draw_stroke;
pub mod duck_dive;
pub mod duck_dive_surf;
pub mod equalize_ears;
pub mod flip_turn;
pub mod flutter_kick;
pub mod frog_kick;
pub mod j_stroke;
pub mod jibe;
pub mod open_turn;
pub mod paddle_canoe_correctly;
pub mod pop_up_surf;
pub mod pry_stroke;
pub mod push_through;
pub mod recovery_stroke;
pub mod reef_sail;
pub mod reentry_kayak;
pub mod ride_chop;
pub mod ride_swell;
pub mod ride_wake;
pub mod rig_sail;
pub mod roll_kayak;
pub mod scissor_kick;
pub mod sighting_open_water;
pub mod snorkel_breathe;
pub mod snorkel_clear;
pub mod start_dive_block;
pub mod streamline_glide;
pub mod streamline_kick;
pub mod surf_paddle;
pub mod surf_top_turn;
pub mod surface_dive;
pub mod sweep_stroke;
pub mod swim_backstroke;
pub mod swim_breaststroke;
pub mod swim_butterfly;
pub mod swim_freestyle;
pub mod tack_again;
pub mod tread_water;
pub mod trim_sail;
pub mod turtle_roll_surf;
pub mod wet_exit;

use super::ctx::ActionCtx;

/// What the water, the season and their own things allow. None when they can go ahead.
fn held_back(action: usize, ctx: &mut ActionCtx) -> Option<&'static str> {
    let boat = |ctx: &ActionCtx| {
        ["canoe", "raft"]
            .iter()
            .any(|&d| ctx.org().discoveries.contains(d))
    };
    match action {
        4530..=4534 => {
            let sails = ["sailing", "raft_building", "navigation"]
                .iter()
                .any(|&d| ctx.org().discoveries.contains(d));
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
            if ctx.org().inv_wood == 0 {
                return Some("no board to ride");
            }
            ctx.org_mut().inv_wood -= 1;
            ctx.add_good("surfboard", 1);
        }
    }
    None
}

/// Waves need a long reach of open water, wider than any river: a sea or a great lake.
fn open_water_beside(grid: &crate::world::grid::WorldGrid, x: i32, y: i32) -> bool {
    use crate::sim::civ::land::waters::RIVER_WIDTH;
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
        4500 => swim_freestyle::apply(ctx),
        4501 => swim_breaststroke::apply(ctx),
        4502 => swim_backstroke::apply(ctx),
        4503 => swim_butterfly::apply(ctx),
        4504 => tread_water::apply(ctx),
        4505 => surface_dive::apply(ctx),
        4506 => duck_dive::apply(ctx),
        4507 => flutter_kick::apply(ctx),
        4508 => scissor_kick::apply(ctx),
        4509 => frog_kick::apply(ctx),
        4510 => catch_pull::apply(ctx),
        4511 => push_through::apply(ctx),
        4512 => recovery_stroke::apply(ctx),
        4513 => bilateral_breathe::apply(ctx),
        4514 => sighting_open_water::apply(ctx),
        4515 => start_dive_block::apply(ctx),
        4516 => flip_turn::apply(ctx),
        4517 => open_turn::apply(ctx),
        4518 => streamline_kick::apply(ctx),
        4519 => streamline_glide::apply(ctx),
        4520 => paddle_canoe_correctly::apply(ctx),
        4521 => draw_stroke::apply(ctx),
        4522 => pry_stroke::apply(ctx),
        4523 => j_stroke::apply(ctx),
        4524 => sweep_stroke::apply(ctx),
        4525 => brace_low::apply(ctx),
        4526 => brace_high::apply(ctx),
        4527 => roll_kayak::apply(ctx),
        4528 => wet_exit::apply(ctx),
        4529 => reentry_kayak::apply(ctx),
        4530 => rig_sail::apply(ctx),
        4531 => trim_sail::apply(ctx),
        4532 => reef_sail::apply(ctx),
        4533 => tack_again::apply(ctx),
        4534 => jibe::apply(ctx),
        4535 => ride_swell::apply(ctx),
        4536 => ride_chop::apply(ctx),
        4537 => ride_wake::apply(ctx),
        4538 => surf_paddle::apply(ctx),
        4539 => pop_up_surf::apply(ctx),
        4540 => duck_dive_surf::apply(ctx),
        4541 => turtle_roll_surf::apply(ctx),
        4542 => bottom_turn::apply(ctx),
        4543 => surf_top_turn::apply(ctx),
        4544 => cutback_surf::apply(ctx),
        4545 => snorkel_clear::apply(ctx),
        4546 => snorkel_breathe::apply(ctx),
        4547 => equalize_ears::apply(ctx),
        4548 => dive_descent::apply(ctx),
        4549 => dive_ascent::apply(ctx),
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
        (o.x, o.y, o.age, o.max_age, o.inv_wood) = (100.0, 100.0, 10_000, 20_000, 1);
        o.discoveries = Default::default();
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
        assert_eq!(ctx.org().inv_wood, 1, "no board is made for it");
        for y in 90..=110 {
            for x in 101..=120 {
                ctx.sim.grid.set(x, y, Tile::Water);
            }
        }
        assert!(apply(SURF, &mut ctx) > 0.0);
        assert_eq!(ctx.org().inv_wood, 0, "the board took wood");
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
