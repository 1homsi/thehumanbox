use super::ports::*;
use crate::world::tiles::Tile;

pub(crate) fn tick_settlements(world: &mut impl World) {
    super::snapshots::tick(world);
}

/// Claim all non-water tiles within `radius` of `(cx, cy)` for lineage `lid`.
/// Caps each lineage at 400 tiles - evicts tiles farthest from the claimed center.
pub(crate) fn claim_territory(world: &mut impl World, lid: &str, cx: i32, cy: i32, radius: i32) {
    const MAX_TERRITORY: usize = 400;
    // Pre-compute the tile list so we can update both maps without
    // holding two mutable borrows on `world` simultaneously.
    let mut to_claim: Vec<(i32, i32)> = Vec::new();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy > radius * radius {
                continue;
            }
            let tx = (cx + dx).clamp(0, WIDTH as i32 - 1);
            let ty = (cy + dy).clamp(0, HEIGHT as i32 - 1);
            if matches!(world.tile(tx, ty), Tile::Water | Tile::Void) {
                continue;
            }
            to_claim.push((tx, ty));
        }
    }
    if !world.settlements().territory.contains_key(lid) {
        world
            .settlements_mut()
            .territory
            .insert(lid.to_string().into(), Default::default());
    }
    let Some(tiles) = world.settlements_mut().territory.get_mut(lid) else {
        return;
    };
    for p in &to_claim {
        tiles.insert(*p);
    }
    let mut evicted: Vec<(i32, i32)> = Vec::new();
    if tiles.len() > MAX_TERRITORY {
        // The tiles farthest from the claimed center go. Ties at the same
        // distance are broken by coordinates, never by the order the set
        // yields them: that order is random per set, so using it would let
        // the same world evict different tiles from run to run.
        let mut ranked: Vec<(i32, i32, i32)> = tiles
            .iter()
            .map(|&(x, y)| (-((x - cx) * (x - cx) + (y - cy) * (y - cy)), x, y))
            .collect();
        // Only the `excess` farthest are wanted: pick them out rather than sorting all.
        let excess = ranked.len() - MAX_TERRITORY;
        ranked.select_nth_unstable(excess);
        ranked.truncate(excess);
        for (_, x, y) in ranked {
            tiles.swap_remove(&(x, y));
            evicted.push((x, y));
        }
    }
    // Update the inverse map. New claims overwrite (most-recent
    // wins). Evictions only clear the inverse entry if it was
    // owned by *this* lineage - another lineage may have a more
    // recent claim on the same tile.
    for p in to_claim {
        match world.settlements_mut().tile_owner.get_mut(&p) {
            Some(owner) if owner == lid => {}
            Some(owner) => {
                *owner = lid.into();
            }
            None => {
                world.settlements_mut().tile_owner.insert(p, lid.into());
            }
        }
    }
    for p in evicted {
        if let Some(owner) = world.settlements().tile_owner.get(&p) {
            if owner == lid {
                world.settlements_mut().tile_owner.swap_remove(&p);
            }
        }
    }
}

pub(crate) fn apply_conquests(world: &mut impl World) {
    let conquests = world.conquests();
    for (loser, winner, (lx, ly)) in conquests {
        let Some(loser_tiles) = world.settlements().territory.get(loser.as_str()).cloned() else {
            continue;
        };
        let r = 14;
        let taken: Vec<(i32, i32)> = loser_tiles
            .iter()
            .copied()
            .filter(|&(x, y)| (x - lx).abs() <= r && (y - ly).abs() <= r)
            .collect();
        if taken.len() < 4 {
            continue;
        }
        if let Some(lset) = world.settlements_mut().territory.get_mut(loser.as_str()) {
            for t in &taken {
                lset.swap_remove(t);
            }
        }
        let wset = world
            .settlements_mut()
            .territory
            .entry(winner.clone().into())
            .or_default();
        for &t in &taken {
            wset.insert(t);
        }
        let taken_set: crate::hashing::FxHashSet<(i32, i32)> = taken.iter().copied().collect();
        let mut buildings_captured = false;
        let winner_towns: Vec<(u32, super::town::Town)> = world
            .settlements()
            .towns
            .iter()
            .filter(|t| t.lineage == winner)
            .map(|t| (t.id, t.clone()))
            .collect();
        for b in world.settlements_mut().buildings.iter_mut() {
            if taken_set.contains(&(b.x, b.y)) {
                b.owner_lineage = Some(winner.clone().into());
                b.town = winner_towns
                    .iter()
                    .map(|(id, t)| (t.distance(b.x, b.y), *id))
                    .filter(|&(d, _)| d <= super::town::PARENT_REACH)
                    .min()
                    .map(|(_, id)| id);
                buildings_captured = true;
            }
        }
        if buildings_captured {
            world.settlements_mut().buildings_changed();
        }
        let wname = world.tribe_name(&winner, &winner);
        let lname = world.tribe_name(&loser, &loser);
        let line = format!(
            "\u{2694}\u{FE0F} The {} conquered {} tiles of {} land.",
            wname,
            taken.len(),
            lname
        );
        world.event("milestone", "world", &line);
        world.headline(line);
    }
}
