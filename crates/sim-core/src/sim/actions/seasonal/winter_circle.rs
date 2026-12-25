use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::config::DAY_LENGTH;
use crate::world::{grid::WorldGrid, tiles::Tile};

fn free(o: &Organism, day: u64) -> bool {
    o.alive
        && o.winter_circle_day != Some(day)
        && o.energy >= 0.35
        && o.hydration >= 0.3
        && o.journey.is_none()
        && o.work.is_none()
        && o.travel.mounted_vehicle().is_none()
        && o.water_ticks == 0
}

fn safe(grid: &WorldGrid, x: i32, y: i32) -> bool {
    grid.hazard_at(x, y) < 0.45
        && !(-1..=1).any(|dx| (-1..=1).any(|dy| grid.get(x + dx, y + dy) == Tile::Fire))
}

/// Tending the fire costs one wood through the existing deferred charge.
/// A storyteller instead uses an already burning hearth beside the hut.
pub(super) fn gather(ctx: &mut ActionCtx, story: bool) -> f32 {
    let day = ctx.tick / DAY_LENGTH;
    let grid = &ctx.sim.grid;
    if ctx.sim.season() != "scarcity"
        || !ctx.is_night()
        || !free(ctx.org(), day)
        || !safe(grid, ctx.ix, ctx.iy)
        || (!story && ctx.org().belongings.wood() == 0)
    {
        return 0.;
    }
    let mut guests = Vec::new();
    for (dx, dy) in [(0, 0), (0, 1), (0, -1), (-1, 0), (1, 0)] {
        let (x, y) = (ctx.ix + dx, ctx.iy + dy);
        if grid.get(x, y) != Tile::Campfire || !safe(grid, x, y) {
            continue;
        }
        let group: Vec<_> = ctx
            .kin
            .iter()
            .copied()
            .filter(|&i| {
                let o = &ctx.sim.organisms[i];
                let (a, b) = (o.x as i32, o.y as i32);
                free(o, day) && a.abs_diff(x).max(b.abs_diff(y)) <= 1 && safe(grid, a, b)
            })
            .collect();
        if group.len() > guests.len() {
            guests = group;
        }
    }
    if guests.len() < if story { 2 } else { 1 } {
        return 0.;
    }
    let host = ctx.org();
    let name = host.name.clone();
    let id = host.id.to_string();
    let tick = ctx.tick;
    guests.push(ctx.idx);
    for i in guests {
        let o = &mut ctx.sim.organisms[i];
        o.winter_circle_day = Some(day);
        o.loneliness = (o.loneliness - 0.06).max(0.);
        if story {
            o.boredom = (o.boredom - 0.09).max(0.);
            if i != ctx.idx {
                o.log_life_rel(
                    tick,
                    "family",
                    format!("heard a winter story from {name}"),
                    Some(id.clone()),
                    Some(name.clone()),
                );
            }
        } else {
            o.comfort = (o.comfort + 0.07).min(1.);
        }
    }
    if story {
        ctx.think("telling stories by the winter fire");
        ctx.event("culture", "told a winter story by the hearth");
    } else {
        ctx.think("tending the winter fire");
        ctx.event("culture", "gathered family around the winter fire");
    }
    0.01
}
