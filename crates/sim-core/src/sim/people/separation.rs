//! Personal space. People do not walk through one another: when two living
//! people stand closer than `PERSONAL_SPACE` tiles, each is eased half of the
//! overlap away from the other, onto ground they can walk on. It is a gentle
//! push applied once a tick before people act, so a crowd spreads out instead
//! of stacking on one tile. Deterministic: no random numbers.

use crate::organism::organism::Organism;
use crate::sim::people::ports::*;

/// Closest two people may stand before they push apart, in tiles.
pub const PERSONAL_SPACE: f32 = 0.7;
/// Share of the overlap each person is moved by in one tick.
const PUSH_SHARE: f32 = 0.25;

/// Ease overlapping people apart. Caller has synced [`Self::organism_columns`].
pub(crate) fn separate_crowds_indexed(world: &mut impl World) {
    debug_assert!(world.columns().ready_for(world.people().len()));
    if world.columns().alive.iter().filter(|&&a| a != 0).count() < 2 {
        return;
    }
    let index = world.crowd_index(4);
    let mut near: Vec<usize> = Vec::new();
    // Someone aboard a boat stays on it: their boat only sails from the tile beside its next stretch of
    // water, so easing a waiting colonist a tile inland stranded them on the shore.
    let aboard: crate::hashing::FxHashSet<&str> = world.aboard();
    let held: Vec<bool> = if aboard.is_empty() {
        vec![false; world.people().len()]
    } else {
        world
            .people()
            .iter()
            .map(|o| aboard.contains(o.id.as_str()))
            .collect()
    };
    drop(aboard);
    let n = world.people().len();
    for i in 0..n {
        if world.columns().alive[i] == 0 {
            continue;
        }
        // `xi` stays the position at the start of this person's pass. Each
        // neighbour overwrites the result from that same point, matching the
        // spots snapshot the struct loop used.
        let (xi, yi) = (world.columns().x[i], world.columns().y[i]);
        index.query_into(xi as i32, yi as i32, 1, &mut near);
        near.retain(|&j| {
            let (dx, dy) = (xi - world.columns().x[j], yi - world.columns().y[j]);
            j > i && world.columns().alive[j] != 0 && dx * dx + dy * dy < PERSONAL_SPACE * PERSONAL_SPACE
        });
        if near.is_empty() {
            continue;
        }
        near.sort_unstable();
        for &j in &near {
            if j <= i || world.columns().alive[j] == 0 {
                continue;
            }
            let (xj, yj) = (world.columns().x[j], world.columns().y[j]);
            let (dx, dy) = (xi - xj, yi - yj);
            let d2 = dx * dx + dy * dy;
            if d2 >= PERSONAL_SPACE * PERSONAL_SPACE {
                continue;
            }
            // Two people on one spot have no direction between them, so
            // they are eased apart along a fixed axis.
            let (d, ux, uy) = if d2 < 1e-8 {
                (0.0, 1.0, 0.0)
            } else {
                let d = d2.sqrt();
                (d, dx / d, dy / d)
            };
            let push = (PERSONAL_SPACE - d) * PUSH_SHARE;
            let (ni_x, ni_y) = keep_tile(&world.people()[i], xi + ux * push, yi + uy * push);
            let (nj_x, nj_y) = keep_tile(&world.people()[j], xj - ux * push, yj - uy * push);
            if !held[i] && walkable_at(world, ni_x, ni_y) {
                world.people_mut()[i].x = ni_x;
                world.people_mut()[i].y = ni_y;
                world.columns_mut().store_pos(i, ni_x, ni_y);
            }
            if !held[j] && walkable_at(world, nj_x, nj_y) {
                world.people_mut()[j].x = nj_x;
                world.people_mut()[j].y = nj_y;
                world.columns_mut().store_pos(j, nj_x, nj_y);
            }
        }
    }
}

fn walkable_at(world: &impl World, x: f32, y: f32) -> bool {
    let (tx, ty) = (x as i32, y as i32);
    Map::in_bounds(tx, ty)
        && world.tile(tx, ty).walkable()
        && !world.land().is_wet(world.tile(tx, ty), tx, ty)
}

fn keep_tile(o: &Organism, x: f32, y: f32) -> (f32, f32) {
    if o.intent.is_none() && o.journey.is_none() && o.wander_target.is_none() {
        return (x, y);
    }
    let (tx, ty) = (o.x.floor(), o.y.floor());
    (x.clamp(tx, tx + 0.95), y.clamp(ty, ty + 0.95))
}

#[cfg(test)]
#[path = "separation_tests.rs"]
mod tests;
