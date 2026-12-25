//! Homes follow the people who live in them. A tribe builds a home only
//! while it is short of room, moves into an empty home before building a
//! new one, and homes nobody lives in fall to ruin and crumble away. Without
//! this every hut ever raised stood forever, and an old world was a carpet
//! of empty villages.

use super::ports::*;

use super::buildings::BuildingKind;
use crate::hashing::{FxHashMap, FxHashSet};
use crate::math::DetMath;
use crate::sim::cosmos::DAY_LENGTH;

/// Days an empty hut stands before it falls in. Sturdier homes last longer
/// in proportion to their service life.
const HUT_NEGLECT_DAYS: f32 = 40.0;
/// Ticks a fallen-in empty home lies as a ruin before it crumbles away.
pub(crate) const CRUMBLE_TICKS: u64 = DAY_LENGTH * 20;
/// Ticks after a repair before a ruin can crumble.
const REPAIR_GRACE_TICKS: u64 = 600;
const STALE_SITE_TICKS: u64 = DAY_LENGTH * 2;
/// Furthest an empty home may lie from a tribe's centre for it to move in.
const MOVE_IN_RADIUS: i32 = 30;

/// Buildings people live in.
pub(crate) fn is_home(kind: BuildingKind) -> bool {
    use BuildingKind::*;
    matches!(
        kind,
        Hut | House | Longhouse | Manor | TownHouse | Apartment | Skyscraper
    )
}

/// Spare beds a tribe keeps beyond one per person, so newlyweds and
/// newborns have somewhere to sleep before the next home is finished.
fn spare_beds(population: usize) -> usize {
    (population / 4).max(2)
}

struct Tribe {
    population: usize,
    x: f32,
    y: f32,
}

thread_local! {
    static CENSUS: std::cell::RefCell<Option<FxHashMap<String, (f32, f32)>>> =
        const { std::cell::RefCell::new(None) };
    static UNCLAIMED: std::cell::RefCell<Option<(u64, Vec<usize>)>> =
        const { std::cell::RefCell::new(None) };
}

pub(crate) fn with_one_census<W: World, R>(world: &mut W, run: impl FnOnce(&mut W) -> R) -> R {
    let census = living_tribes(world)
        .into_iter()
        .map(|(lineage, t)| (lineage.to_string(), (t.x, t.y)))
        .collect();
    CENSUS.set(Some(census));
    UNCLAIMED.set(None);
    let out = run(world);
    CENSUS.set(None);
    UNCLAIMED.set(None);
    out
}

fn living_tribes(world: &impl World) -> FxHashMap<&str, Tribe> {
    let mut tribes: FxHashMap<&str, Tribe> = FxHashMap::default();
    for o in world.people().iter().filter(|o| o.alive()) {
        let t = tribes.entry(o.lineage_id().as_str()).or_insert(Tribe {
            population: 0,
            x: 0.0,
            y: 0.0,
        });
        t.population += 1;
        t.x += o.x();
        t.y += o.y();
    }
    for t in tribes.values_mut() {
        t.x /= t.population as f32;
        t.y /= t.population as f32;
    }
    tribes
}

/// Beds in a tribe's standing homes, finished or not.
pub(crate) fn housing_capacity(world: &impl World, lineage: &str) -> usize {
    let Some(lineage) = crate::intern::Sym::existing(lineage) else {
        return 0;
    };
    world
        .settlements()
        .buildings
        .iter()
        .filter(|b| !b.decorative && !b.is_ruined() && is_home(b.kind))
        .filter(|b| b.owner_lineage == Some(lineage))
        .map(|b| usize::from(b.kind.capacity()))
        .sum()
}

/// True while a tribe has fewer beds than people: only then does anyone
/// set out to build another home.
pub(crate) fn short_of_housing(world: &impl World, lineage: &str) -> bool {
    let Some(lineage) = crate::intern::Sym::existing(lineage) else {
        return false;
    };
    let capacity = housing_capacity(world, &lineage);
    world
        .people()
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == lineage)
        .nth(capacity)
        .is_some()
}

/// Indices of standing homes nobody lives in: every home of a tribe that
/// has died out, and a living tribe's homes beyond what its people fill,
/// the ones farthest from its centre first.
pub(crate) fn empty_homes(world: &impl World) -> FxHashSet<usize> {
    let tribes = living_tribes(world);
    let mut empty = FxHashSet::default();
    let mut by_tribe: FxHashMap<&str, Vec<(f32, usize)>> = FxHashMap::default();
    for (i, b) in world.settlements().buildings.iter().enumerate() {
        if b.decorative || b.is_ruined() || !b.is_complete() || !is_home(b.kind) {
            continue;
        }
        match b.owner_lineage.as_deref().and_then(|l| tribes.get_key_value(l)) {
            Some((&lineage, t)) => {
                let d = (b.x as f32 - t.x).det_hypot(b.y as f32 - t.y);
                by_tribe.entry(lineage).or_default().push((d, i));
            }
            None => {
                empty.insert(i);
            }
        }
    }
    for (lineage, mut homes) in by_tribe {
        let t = &tribes[lineage];
        let wanted = t.population + spare_beds(t.population);
        homes.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut beds = 0usize;
        for (_, i) in homes {
            if beds >= wanted {
                empty.insert(i);
            } else {
                beds += usize::from(world.settlements().buildings[i].kind.capacity());
            }
        }
    }
    empty
}

/// Hand a tribe the nearest standing building a vanished tribe left within
/// reach that `wanted` accepts. Returns its kind when it took one over.
fn take_over(
    world: &mut impl World,
    lineage: &str,
    wanted: impl Fn(BuildingKind) -> bool,
    verb: &str,
) -> Option<BuildingKind> {
    let usable = |b: &super::buildings::Building| !b.decorative && b.is_complete() && !b.is_ruined();
    let standing = |b: &super::buildings::Building| usable(b) && wanted(b.kind);
    let orphaned = |living: &dyn Fn(&str) -> bool, keep: &dyn Fn(&super::buildings::Building) -> bool| {
        world
            .settlements()
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| keep(b) && b.owner_lineage.as_deref().is_none_or(|l| !living(l)))
            .map(|(i, _)| i)
            .collect::<Vec<usize>>()
    };
    let nearest = |centre: (f32, f32), candidates: Vec<usize>| {
        if candidates.is_empty() {
            return None;
        }
        let (cx, cy) = super::town::main_town(world, lineage)
            .map_or(centre, |town| (town.center[0] as f32, town.center[1] as f32));
        candidates
            .into_iter()
            .map(|i| {
                let b = &world.settlements().buildings[i];
                ((b.x as f32 - cx).det_hypot(b.y as f32 - cy), i)
            })
            .filter(|(d, _)| *d <= MOVE_IN_RADIUS as f32)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    };
    let counted = CENSUS.with_borrow(|census| {
        census.as_ref().map(|c| {
            c.get(lineage).map(|&centre| {
                let version = world.settlements().buildings.version();
                let candidates = UNCLAIMED.with_borrow_mut(|cache| {
                    if cache.as_ref().is_none_or(|(built_for, _)| *built_for != version) {
                        *cache = Some((version, orphaned(&|l| c.contains_key(l), &usable)));
                    }
                    cache.as_ref().map_or_else(Vec::new, |(_, list)| {
                        list.iter()
                            .copied()
                            .filter(|&i| wanted(world.settlements().buildings[i].kind))
                            .collect()
                    })
                });
                nearest(centre, candidates)
            })
        })
    });
    let best = match counted {
        Some(found) => found?,
        None => {
            if !world.settlements().buildings.iter().any(standing) {
                return None;
            }
            let tribes = living_tribes(world);
            let t = tribes.get(lineage)?;
            nearest((t.x, t.y), orphaned(&|l| tribes.contains_key(l), &standing))
        }
    };
    let (_, i) = best?;
    let kind = world.settlements().buildings[i].kind;
    world.settlements_mut().buildings[i].owner_lineage = Some(lineage.to_string().into());
    world.settlements_mut().buildings[i].town = super::town::parent_for(
        world,
        lineage,
        world.settlements().buildings[i].x,
        world.settlements().buildings[i].y,
    );
    world.settlements_mut().buildings_changed();
    let name = world.tribe_name(lineage, "a tribe");
    let detail = format!(
        "{verb} empty {} left by those who came before",
        kind.name().replace('_', " ")
    );
    world.event("life", &name, &detail);
    Some(kind)
}

/// Move a tribe that needs room into the nearest empty home a vanished
/// tribe left behind. True when it moved.
pub(crate) fn move_into_empty_home(world: &mut impl World, lineage: &str) -> bool {
    take_over(world, lineage, is_home, "moved into an").is_some()
}

/// Before raising a `kind`, a tribe takes over one a vanished tribe left
/// standing nearby: a town hall stands empty only until someone needs one.
pub(crate) fn take_over_empty(world: &mut impl World, lineage: &str, kind: BuildingKind) -> bool {
    take_over(world, lineage, |k| k == kind, "took over the").is_some()
}

/// Buildings whose ruins stay as the world's history instead of crumbling.
fn landmark(kind: BuildingKind) -> bool {
    use BuildingKind::*;
    matches!(
        kind,
        Cathedral
            | Castle
            | Pyramid
            | Ziggurat
            | Coliseum
            | University
            | Observatory
            | Stadium
            | Museum
            | Temple
            | Monument
            | Obelisk
            | Mausoleum
            | GraveStone
    )
}

/// Wells, fountains and bridges reshape the land and serve whoever comes by;
/// they are never left to fall in.
fn weathers(kind: BuildingKind) -> bool {
    !matches!(
        kind,
        BuildingKind::Well | BuildingKind::Fountain | BuildingKind::Bridge
    )
}

/// Indices of standing buildings other than homes whose tribe has died out.
pub(crate) fn abandoned_buildings(world: &impl World) -> Vec<usize> {
    let living: FxHashSet<&str> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().as_str())
        .collect();
    world
        .settlements()
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.decorative && b.is_complete() && !b.is_ruined())
        .filter(|(_, b)| !is_home(b.kind) && weathers(b.kind))
        .filter(|(_, b)| b.owner_lineage.as_deref().is_none_or(|l| !living.contains(l)))
        .map(|(i, _)| i)
        .collect()
}

/// Wear on the empty homes of a village that is dying out is multiplied by this,
/// so its homes fall in within about two weeks rather than six.
const DECLINE_WEAR: f32 = 3.0;
/// A tribe has to have reached this many people before losing most of them counts as decline.
const DECLINE_MIN_PEAK: u32 = 8;

/// True when a home's owner has died out (or it has no owner), or a tribe that
/// once reached `DECLINE_MIN_PEAK` now has under a third of its peak.
fn declining_village(world: &impl World, people: &FxHashMap<String, u32>, owner: Option<&str>) -> bool {
    let Some(lineage) = owner else {
        return true;
    };
    let now = people.get(lineage).copied().unwrap_or(0);
    if now == 0 {
        return true;
    }
    let peak = world.peak_population(lineage);
    peak >= DECLINE_MIN_PEAK && now * 3 <= peak
}

/// Once a day: empty homes weather without anyone to mend them, and the
/// ruins of homes nobody needs crumble away.
pub(crate) fn tick_vacancy(world: &mut impl World) {
    let now = world.now();
    let mut neglected: Vec<usize> = empty_homes(world).into_iter().collect();
    neglected.extend(abandoned_buildings(world));
    let orphans = world.orphans();
    let already: FxHashSet<usize> = neglected.iter().copied().collect();
    neglected.extend(
        world
            .settlements()
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                (orphans.contains_key(&b.id) && b.is_complete() && !b.is_ruined() && !already.contains(&i))
                    .then_some(i)
            }),
    );
    let mut people: FxHashMap<String, u32> = FxHashMap::default();
    for o in world.people().iter().filter(|o| o.alive()) {
        *people.entry(o.lineage_id().to_string()).or_insert(0) += 1;
    }
    // Empty homes of a village that is dying out fall in sooner, so its ruins show.
    let fast: Vec<bool> = neglected
        .iter()
        .map(|&i| {
            let b = &world.settlements().buildings[i];
            is_home(b.kind) && declining_village(world, &people, b.owner_lineage.as_deref())
        })
        .collect();
    let mut changed = false;
    for (&i, &hurried) in neglected.iter().zip(&fast) {
        let b = &mut world.settlements_mut().buildings[i];
        let life = f32::from(b.kind.service_life_years().max(1));
        let mut wear = 1.0 / (HUT_NEGLECT_DAYS * life / 50.0);
        if hurried {
            wear *= DECLINE_WEAR;
        }
        if let Some(&orphan_wear) = orphans.get(&b.id) {
            wear = wear.max(orphan_wear);
        }
        b.damage = (b.damage_fraction() + wear).min(1.0);
        b.last_damage_tick = Some(now);
        if b.damage >= 1.0 && b.ruined_at_tick.is_none() {
            b.ruined_at_tick = Some(now);
        }
        changed = true;
    }

    let living: FxHashSet<String> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    // A tribe still short of room may yet rebuild its fallen homes.
    let needs_room: FxHashSet<String> = living_tribes(world)
        .iter()
        .filter(|(lineage, t)| housing_capacity(world, lineage) < t.population)
        .map(|(lineage, _)| lineage.to_string())
        .collect();
    let gone: Vec<bool> = world
        .settlements()
        .buildings
        .iter()
        .map(|b| {
            let gone_tribe = b.owner_lineage.as_deref().is_none_or(|l| !living.contains(l));
            (is_home(b.kind)
                || orphans.contains_key(&b.id)
                || (gone_tribe && weathers(b.kind) && !landmark(b.kind)))
                && (!b.decorative || orphans.contains_key(&b.id))
                && b.ruined_at_tick
                    .is_some_and(|t| now.saturating_sub(t) >= CRUMBLE_TICKS)
                && b.last_repair_tick
                    .is_none_or(|t| now.saturating_sub(t) > REPAIR_GRACE_TICKS)
                && (orphans.contains_key(&b.id)
                    || b.owner_lineage.as_deref().is_none_or(|l| !needs_room.contains(l)))
        })
        .collect();
    let crumbled = gone.iter().filter(|&&g| g).count();
    let homes = world
        .settlements()
        .buildings
        .iter()
        .zip(&gone)
        .filter(|(b, &g)| g && is_home(b.kind))
        .count();
    if crumbled > 0 {
        let mut i = 0;
        world.settlements_mut().buildings.retain(|_| {
            i += 1;
            !gone[i - 1]
        });
        changed = true;
        let detail = match (crumbled, homes == crumbled) {
            (1, true) => "an empty home crumbled back into the earth".to_string(),
            (1, false) => "an abandoned building crumbled back into the earth".to_string(),
            (n, true) => format!("{n} empty homes crumbled back into the earth"),
            (n, false) => format!("{n} abandoned buildings crumbled back into the earth"),
        };
        world.event("life", "the old village", &detail);
    }
    let before = world.settlements().buildings.len();
    world.settlements_mut().buildings.retain(|b| {
        b.is_complete()
            || !orphans.contains_key(&b.id)
            || now.saturating_sub(b.built_at_tick) <= STALE_SITE_TICKS
    });
    changed |= world.settlements().buildings.len() != before;
    if changed {
        world.settlements_mut().buildings_changed();
    }
}

#[cfg(test)]
#[path = "vacancy_tests.rs"]
mod tests;
