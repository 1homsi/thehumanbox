//! Settled tribes farm. A tribe that knows agriculture and lives in houses sows
//! a field on open grass a few steps from its dwellings, two plots at most per
//! pass, and brings each field in once it ripens. Before this a farming
//! discovery sat with a handful of people, and a field was a rare accident of
//! one person's choice: no seed run in a whole world of forty tribes.
//!
//! The pass draws no random numbers and walks tribes and tiles in a fixed
//! order, so the same seed still gives the same world.

use super::ports::*;
use crate::hashing::FxHashMap;

use crate::sim::config::SEASON_LENGTH;

use super::agriculture::{plough_for, Plough};
use super::village_failure;
use super::village_livestock;

use crate::world::tiles::Tile;

/// Ticks between village farming passes.
pub(crate) const SOW_STEP: u64 = 600;
/// The season a village sows in: spring (the world calls it "recovery").
pub(crate) const SOWING_SEASON: &str = "recovery";
pub(crate) const HARVEST_SEASON: &str = "decline";
/// Ticks after the autumn season starts when a village field is ripe.
const AUTUMN_LEAD: u64 = 300;

/// The first autumn (the world's "decline" season) after `now`: a field sown in
/// spring is timed to ripen then, so the year reads sow, grow, harvest.
pub(crate) fn next_autumn(now: u64) -> u64 {
    let year = SEASON_LENGTH * 4;
    let mut start = now - now % year + SEASON_LENGTH;
    if start <= now {
        start += year;
    }
    start
}
/// Closest and furthest a new field may lie from a dwelling, in tiles.
const SOW_MIN_REACH: i32 = 2;
const SOW_MAX_REACH: i32 = 6;
/// Fields a tribe may open per pass.
const SOW_PER_PASS: usize = 2;
/// Fields per dwelling a tribe may hold. Ground is cheap, so a village with
/// houses keeps a few plots for its people.
const PLOTS_PER_DWELLING: usize = 2;
const BELT_PEOPLE: usize = 8;
const BELT_PLOTS: usize = 4;
const BELT_REACH: (i32, i32) = (9, 14);
/// Soil below this is left alone (the same bar the farming actions use).
const SOW_MIN_FERTILITY: f32 = 0.30;

/// Living members of each tribe, in index order, and the tribe's operational
/// dwellings sorted by position.
pub(crate) struct Tribe {
    pub(crate) lineage: String,
    pub(crate) members: Vec<usize>,
    pub(crate) dwellings: Vec<(i32, i32)>,
}

fn tribes_with_dwellings(sim: &impl Countryside) -> Vec<Tribe> {
    let mut by_lineage: FxHashMap<&str, Vec<usize>> = FxHashMap::default();
    for (i, org) in sim.people().iter().enumerate() {
        if org.alive() {
            by_lineage.entry(org.lineage_id().as_str()).or_default().push(i);
        }
    }
    let mut dwellings: FxHashMap<&str, Vec<(i32, i32)>> = FxHashMap::default();
    for b in sim.buildings().iter() {
        if !b.operational()
            || !matches!(
                b.kind(),
                BuildingKind::Hut | BuildingKind::House | BuildingKind::Longhouse
            )
        {
            continue;
        }
        if let Some(owner) = b.owner().map(|id| id.as_str()) {
            dwellings.entry(owner).or_default().push((b.x(), b.y()));
        }
    }
    let mut tribes: Vec<Tribe> = by_lineage
        .into_iter()
        .filter_map(|(lineage, members)| {
            let mut spots = dwellings.swap_remove(lineage)?;
            spots.sort_unstable();
            Some(Tribe {
                lineage: lineage.to_string(),
                members,
                dwellings: spots,
            })
        })
        .collect();
    tribes.sort_by(|a, b| a.lineage.cmp(&b.lineage));
    tribes
}

/// The first tile on a ring round a dwelling that can take a new field.
fn field_site(
    sim: &impl Countryside,
    dwellings: &[(i32, i32)],
    occupied: &impl Occupied,
) -> Option<(i32, i32)> {
    for &(hx, hy) in dwellings {
        for reach in SOW_MIN_REACH..=SOW_MAX_REACH {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if dx.abs().max(dy.abs()) != reach {
                        continue;
                    }
                    let (x, y) = (hx + dx, hy + dy);
                    if !in_bounds(x, y) || occupied.contains(x, y) {
                        continue;
                    }
                    if !matches!(sim.soil().get(x, y), Tile::Grass)
                        || sim.soil().road_at(x, y) != ROAD_NONE
                        || sim.soil().fertility_at(x, y) < SOW_MIN_FERTILITY
                    {
                        continue;
                    }
                    return Some((x, y));
                }
            }
        }
    }
    None
}

fn in_bounds(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT
}

pub(crate) fn water_within(sim: &impl Countryside, x: i32, y: i32, reach: i32) -> bool {
    (-reach..=reach)
        .any(|dy| (-reach..=reach).any(|dx| matches!(sim.soil().get(x + dx, y + dy), Tile::Water)))
}

/// Water reaches a field: a river, a lake or the sea within two cells, or a dug irrigation channel
/// within two cells. Such a field yields more (see `farm_ops::harvest_crop`) and lives through a dry spell.
pub(crate) fn irrigated(sim: &impl Countryside, x: i32, y: i32) -> bool {
    const REACH: i32 = 2;
    water_within(sim, x, y, REACH)
        || (-REACH..=REACH)
            .any(|dy| (-REACH..=REACH).any(|dx| sim.soil().road_at(x + dx, y + dy) == ROAD_CANAL))
}

/// Harvest the ripe fields of every tribe that farms, then open or re-sow a
/// couple of plots for each tribe that has the ground and the seed for them.
pub(crate) fn tick_village_fields(sim: &mut impl Countryside) {
    let now = sim.tick();
    let tribes = tribes_with_dwellings(sim);
    let belts = farm_belts(sim);
    for tribe in &tribes {
        let knows = tribe
            .members
            .iter()
            .any(|&i| sim.people()[i].knows("agriculture"));
        if !knows {
            continue;
        }
        village_failure::dry_spell(sim, tribe);
        harvest_ripe(sim, tribe);
        sow_fields(
            sim,
            tribe,
            now,
            belts.get(&tribe.lineage).map_or(&[][..], Vec::as_slice),
        );
        super::village_irrigation::dig_for_fields(sim, tribe);
        sim.bake(tribe);
        sim.ration(tribe);
        village_failure::famine(sim, tribe);
        sim.build_stores(tribe);
        village_livestock::tick_livestock(sim, tribe);
    }
}

fn harvest_ripe(sim: &mut impl Countryside, tribe: &Tribe) {
    let ripe: Vec<(i32, i32, bool)> = sim
        .fields()
        .farms
        .iter()
        .filter(|f| f.owner_lineage == tribe.lineage && f.is_mature(sim.tick()))
        .map(|f| (f.x, f.y, f.withered))
        .collect();
    for (x, y, ruined) in ripe {
        // The person nearest the field brings it in.
        let Some(&actor) = tribe.members.iter().min_by_key(|&&i| {
            let o = &sim.people()[i];
            ((o.x() as i32 - x).abs() + (o.y() as i32 - y).abs(), i)
        }) else {
            continue;
        };
        if ruined {
            // A ruined field gives nothing: it is cut down and lies fallow until the next spring.
            let tick = sim.tick();
            if let Some(farm) = sim.fields_mut().farms.iter_mut().find(|f| f.x == x && f.y == y) {
                farm.harvested = true;
                farm.prepared = false;
                farm.withered = false;
            }
            sim.people_mut()[actor].think("cutting down a ruined field", tick);
            continue;
        }
        let carried = sim.people()[actor].inv_food();
        if let Some(result) = sim.harvest(actor, x, y) {
            // The harvest was credited to the hands that brought it in; it goes into the
            // granary instead (with the granary and windmill bonus), and only what does not
            // fit stays with them.
            let grain = (result as f32 * sim.yield_factor(&tribe.lineage)).round() as u32;
            // A saturated inventory may have accepted only part of the crop.
            sim.people_mut()[actor].carry(carried);
            // With a cart on its roads the harvest waits at the field for it; otherwise it is brought in by hand.
            if !sim.haul(&tribe.lineage, (x, y), grain) {
                let left = sim.deposit(&tribe.lineage, grain);
                let food = sim.people()[actor].inv_food().saturating_add(left.min(255) as u8);
                sim.people_mut()[actor].carry(food);
            }
            let tick = sim.tick();
            sim.people_mut()[actor].think("harvesting the field", tick);
        }
    }
}

fn farm_belts(sim: &impl Countryside) -> std::collections::BTreeMap<String, Vec<(i32, i32)>> {
    let residents = sim.residents();
    let mut out: std::collections::BTreeMap<String, Vec<(i32, i32)>> = std::collections::BTreeMap::new();
    for t in sim.towns() {
        if t.role() == TownRole::Farming && residents.get(&t.id()).copied().unwrap_or(0) >= BELT_PEOPLE {
            out.entry(t.lineage().to_string())
                .or_default()
                .push((t.center()[0], t.center()[1]));
        }
    }
    out
}

fn belt_site(sim: &impl Countryside, belts: &[(i32, i32)], occupied: &impl Occupied) -> Option<(i32, i32)> {
    for &(cx, cy) in belts {
        for reach in BELT_REACH.0..=BELT_REACH.1 {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if dx.abs().max(dy.abs()) != reach {
                        continue;
                    }
                    let (x, y) = (cx + dx, cy + dy);
                    if !in_bounds(x, y) || occupied.contains(x, y) {
                        continue;
                    }
                    if !matches!(sim.soil().get(x, y), Tile::Grass)
                        || sim.soil().road_at(x, y) != ROAD_NONE
                        || sim.soil().fertility_at(x, y) < SOW_MIN_FERTILITY
                    {
                        continue;
                    }
                    return Some((x, y));
                }
            }
        }
    }
    None
}

/// Prefer dedicated seed stock, then draw from the fullest pouch.
/// Reconsider each plot so one household doesn't fund the entire spring.
fn seed_supplier(sim: &impl Countryside, tribe: &Tribe) -> Option<usize> {
    tribe
        .members
        .iter()
        .copied()
        .filter_map(|i| {
            let o = &sim.people()[i];
            if !o.alive() || o.lineage_id().as_str() != tribe.lineage {
                return None;
            }
            let seeds = o.stock("seeds");
            let spare = o.inv_food().saturating_sub(2);
            (seeds > 0 || (spare > 0 && o.energy() >= 0.45)).then_some((seeds, spare, std::cmp::Reverse(i)))
        })
        .max()
        .map(|(_, _, std::cmp::Reverse(i))| i)
}

fn sow_fields(sim: &mut impl Countryside, tribe: &Tribe, now: u64, belts: &[(i32, i32)]) {
    // Fields are sown in spring only; a fallow plot waits for the next spring.
    if sim.season() != SOWING_SEASON {
        return;
    }
    // A plough breaks more ground in a pass and lets each dwelling keep more plots.
    let plough = plough_for(sim.age(&tribe.lineage));
    let per_dwelling = PLOTS_PER_DWELLING + plough.map_or(0, Plough::extra_plots_per_dwelling);
    let home_cap = (tribe.dwellings.len() * per_dwelling).max(1);
    let cap = home_cap + belts.len() * BELT_PLOTS;
    let per_pass = plough.map_or(SOW_PER_PASS, Plough::sows_per_pass);
    let mut sowed = 0usize;
    let mut first_ever = false;
    for _ in 0..per_pass {
        let Some(actor) = seed_supplier(sim, tribe) else {
            break;
        };
        let plots = sim
            .fields()
            .farms
            .iter()
            .filter(|f| f.owner_lineage == tribe.lineage)
            .count();
        // A fallow plot the tribe already owns is re-sown before new ground is broken.
        let fallow = sim
            .fields()
            .farms
            .iter()
            .filter(|f| f.owner_lineage == tribe.lineage && f.harvested)
            .map(|f| (f.x, f.y))
            .next();
        let site = match fallow {
            Some(site) => Some(site),
            None if plots < cap => {
                // Every tile a building covers, not only its origin: a 2x2 house or barn
                // keeps its whole footprint clear, so no field is sown under it.
                let occupied = sim.occupied();
                let near = if plots < home_cap {
                    field_site(sim, &tribe.dwellings, &occupied)
                } else {
                    None
                };
                near.or_else(|| {
                    let site = belt_site(sim, belts, &occupied);
                    if site.is_some() {
                        sim.fields_mut().land.stats.belt_fields += 1;
                    }
                    site
                })
            }
            None => None,
        };
        let Some((x, y)) = site else {
            break;
        };
        let water = irrigated(sim, x, y);
        let crop = sim.crop(actor, x, y, water);
        if !sow_for_autumn(sim, actor, x, y, crop) {
            break;
        }
        sim.people_mut()[actor].think("sowing the field", now);
        if plots == 0 {
            first_ever = true;
        }
        sowed += 1;
    }
    if first_ever && sowed > 0 {
        let name = sim
            .lineage_name(&tribe.lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        sim.event("build", &name, "sowed its first field beside the houses");
    }
}

/// Household and village spring sowing share the same harvest deadline.
pub(crate) fn sow_for_autumn(
    sim: &mut impl Countryside,
    actor: usize,
    x: i32,
    y: i32,
    crop: super::agriculture::CropKind,
) -> bool {
    if sim.season() != SOWING_SEASON || !sim.plant_crop(actor, x, y, crop, false) {
        return false;
    }
    let deadline = next_autumn(sim.tick()) + AUTUMN_LEAD;
    let farm = sim
        .fields_mut()
        .farms
        .iter_mut()
        .find(|f| f.x == x && f.y == y)
        .expect("newly planted field");
    farm.ready_tick = deadline;
    farm.season_timed = true;
    true
}

#[cfg(test)]
#[path = "village_fields_tests.rs"]
mod tests;
