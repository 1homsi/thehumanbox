//! Fields follow the farmers who work them. A ripe crop nobody harvests rots
//! and goes to seed, a fallow plot nobody works goes back to the wild, a
//! vanished tribe's fields go first, and a tribe opens new ground only while
//! it has fewer plots than mouths. Before this every plot ever dug stayed on
//! the map: an old world had four for every person, most of them bare.

use super::ports::*;
use crate::hashing::{FxHashMap, FxHashSet};
use crate::math::DetMath;

use crate::world::tiles::Tile;

/// Ticks between field upkeep passes.
pub(crate) const FIELD_STEP: u64 = 300;
/// Ticks a ripe crop waits in the field before it rots.
pub(crate) const ROT_AFTER: u64 = 1_500;
/// Ticks a fallow plot lies unworked before it goes back to the wild.
pub(crate) const WILD_AFTER: u64 = 9_000;
/// Ticks before a vanished tribe's fallow plots go wild.
pub(crate) const ABANDONED_WILD_AFTER: u64 = 3_000;

/// Ticks' worth of chance that a grazing herd finds a ripe, unprotected crop.
const RAID_CHANCE: f32 = 0.25;
/// How near a wild grazer must be to a field to raid it, in tiles.
const RAID_REACH: f32 = 3.0;
/// How near a fence or wall must stand to keep the grazers off a field.
pub(crate) const FENCE_REACH: i32 = 2;

/// True when a standing fence, wall or gate of the plot's own tribe guards
/// the ground around (x, y).
pub(crate) fn fenced(sim: &impl Countryside, x: i32, y: i32, owner: &str) -> bool {
    use BuildingKind::{Fence, Gate, Wall};
    sim.buildings().iter().any(|b| {
        matches!(b.kind(), Fence | Wall | Gate)
            && b.operational()
            && b.owner().as_deref() == Some(owner)
            && (b.x() - x).abs() <= FENCE_REACH
            && (b.y() - y).abs() <= FENCE_REACH
    })
}

/// Wild grazers eat ripe crops they can reach, unless a fence guards them.
/// Without this fences and walls did nothing for a farm, and wild animals
/// and fields never met.
fn raid_crops(sim: &mut impl Countryside, living: &FxHashSet<String>) {
    let now = sim.tick();
    let grazers: Vec<(f32, f32)> = sim
        .animals()
        .iter()
        .filter(|a| {
            a.alive()
                && !a.bonded()
                && !a.is_kept()
                && !a.sleeping()
                && !a.away()
                && matches!(
                    a.kind(),
                    AnimalKind::Deer
                        | AnimalKind::Rabbit
                        | AnimalKind::Boar
                        | AnimalKind::Sheep
                        | AnimalKind::Cow
                )
        })
        .map(|a| (a.x(), a.y()))
        .collect();
    if grazers.is_empty() {
        return;
    }
    let mut eaten: Vec<usize> = Vec::new();
    for (i, f) in sim.fields().farms.iter().enumerate() {
        if !f.is_mature(now) {
            continue;
        }
        let near = grazers
            .iter()
            .any(|&(gx, gy)| (gx - f.x as f32).det_hypot(gy - f.y as f32) <= RAID_REACH);
        if near && !fenced(sim, f.x, f.y, &f.owner_lineage) {
            // Deterministic per plot and time, so reruns agree.
            let roll = ((f.id as u64)
                .wrapping_mul(2654435761)
                .wrapping_add(now / FIELD_STEP)
                % 100) as f32
                / 100.0;
            if roll < RAID_CHANCE {
                eaten.push(i);
            }
        }
    }
    let mut by_tribe: FxHashMap<String, usize> = FxHashMap::default();
    for &i in &eaten {
        let f = &mut sim.fields_mut().farms[i];
        f.harvested = true;
        f.prepared = false;
        f.ready_tick = now;
        if living.contains(&f.owner_lineage) {
            *by_tribe.entry(f.owner_lineage.clone()).or_insert(0) += 1;
        }
    }
    let mut by_tribe: Vec<(String, usize)> = by_tribe.into_iter().filter(|(_, n)| *n >= 2).collect();
    by_tribe.sort();
    for (lineage, n) in by_tribe {
        let name = sim
            .lineage_name(&lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        sim.event(
            "life",
            &name,
            &format!("lost {n} ripe fields to wild grazers; a fence would keep them out"),
        );
    }
}

/// Plots a tribe may keep: one per person and a few to rotate through.
pub(crate) fn plot_allowance(population: usize) -> usize {
    population + 4
}

/// True when a tribe may break new ground rather than reuse a plot it has.
pub(crate) fn tribe_people_and_plots(
    sim: &impl Countryside,
) -> FxHashMap<crate::intern::Sym, (usize, usize)> {
    let mut tribes: FxHashMap<crate::intern::Sym, (usize, usize)> = FxHashMap::default();
    for o in sim.people().iter().filter(|o| o.alive()) {
        tribes.entry(o.lineage_id()).or_insert((0, 0)).0 += 1;
    }
    for farm in &sim.fields().farms {
        if let Some(tribe) = tribes.get_mut(farm.owner_lineage.as_str()) {
            tribe.1 += 1;
        }
    }
    tribes
}

pub(crate) fn can_open_new_plot(sim: &impl Countryside, lineage: &str) -> bool {
    if let Some((population, plots)) = sim.choosing(lineage) {
        return plots < plot_allowance(population);
    }
    let population = sim
        .people()
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == lineage)
        .count();
    let plots = sim
        .fields()
        .farms
        .iter()
        .filter(|f| f.owner_lineage == lineage)
        .count();
    plots < plot_allowance(population)
}

/// Last time anyone did anything with a plot.
fn last_worked(farm: &super::agriculture::Farm) -> u64 {
    farm.planted_tick.max(farm.ready_tick)
}

pub(crate) fn tick_fields(sim: &mut impl Countryside) {
    let now = sim.tick();
    let mut population: FxHashMap<&str, usize> = FxHashMap::default();
    for o in sim.people().iter().filter(|o| o.alive()) {
        *population.entry(o.lineage_id().as_str()).or_insert(0) += 1;
    }
    let living: FxHashSet<String> = population.keys().map(|l| l.to_string()).collect();
    let allowance: FxHashMap<String, usize> = population
        .iter()
        .map(|(l, &n)| (l.to_string(), plot_allowance(n)))
        .collect();

    // Ripe crops left standing rot, and the grain they drop seeds wild food.
    let mut rotted: FxHashMap<String, usize> = FxHashMap::default();
    let mut seeded = Vec::new();
    for farm in sim.fields_mut().farms.iter_mut() {
        if farm.is_mature(now) && now.saturating_sub(farm.ready_tick) >= ROT_AFTER {
            farm.harvested = true;
            farm.prepared = false;
            farm.ready_tick = now;
            seeded.push((farm.x, farm.y));
            if living.contains(&farm.owner_lineage) {
                *rotted.entry(farm.owner_lineage.clone()).or_insert(0) += 1;
            }
        }
    }
    for (x, y) in seeded {
        if sim.soil().get(x, y) == Tile::Grass {
            sim.soil_mut().set(x, y, Tile::Food);
        }
    }

    raid_crops(sim, &living);

    // Fallow plots nobody works go back to the wild; a tribe with more plots
    // than it can use lets the longest-idle ones go first.
    let mut idle: Vec<(u64, usize)> = sim
        .fields()
        .farms
        .iter()
        .enumerate()
        .filter(|(_, f)| f.harvested && !f.prepared)
        .map(|(i, f)| (now.saturating_sub(last_worked(f)), i))
        .collect();
    idle.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut kept: FxHashMap<String, usize> = FxHashMap::default();
    for f in &sim.fields().farms {
        *kept.entry(f.owner_lineage.clone()).or_insert(0) += 1;
    }
    let mut wild: FxHashSet<usize> = FxHashSet::default();
    for (idle_for, i) in idle {
        let farm = &sim.fields().farms[i];
        let owner = &farm.owner_lineage;
        let gone = !living.contains(owner);
        let surplus = kept.get(owner).copied().unwrap_or(0) > allowance.get(owner).copied().unwrap_or(0);
        let limit = if gone { ABANDONED_WILD_AFTER } else { WILD_AFTER };
        if idle_for >= limit || (surplus && idle_for >= ABANDONED_WILD_AFTER) {
            wild.insert(i);
            if let Some(n) = kept.get_mut(owner) {
                *n = n.saturating_sub(1);
            }
        }
    }
    if !wild.is_empty() {
        let mut i = 0;
        let mut soil = Vec::new();
        sim.fields_mut().farms.retain(|f| {
            let keep = !wild.contains(&i);
            if !keep {
                soil.push((f.x, f.y));
            }
            i += 1;
            keep
        });
        // Rested ground recovers a little as the wild takes it back.
        for (x, y) in soil {
            sim.soil_mut().restore_fertility(x, y, 0.05);
        }
    }

    let mut rotted: Vec<(String, usize)> = rotted.into_iter().filter(|(_, n)| *n >= 3).collect();
    rotted.sort();
    for (lineage, n) in rotted {
        let name = sim
            .lineage_name(&lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        sim.event("life", &name, &format!("let {n} ripe fields rot unharvested"));
    }
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
