use super::ports::*;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::buildings::BuildingKind;
use super::town::PARENT_REACH;
use crate::sim::cosmos::DAY_LENGTH;

pub const MIGRATION_STEP: u64 = DAY_LENGTH / 2;
const MIGRATION_PHASE: u64 = DAY_LENGTH / 6;
const MOVE_STEP: u64 = 20;
const MOVE_PHASE: u64 = 7;
const MIN_TOWN: usize = 4;
const FAMINE_SHARE: f32 = 0.4;
const FAMINE_FOOD: u32 = 1;
const HUNGRY_ENERGY: f32 = 0.5;
pub(crate) const SETTLING: &str = "settling new land";
const GROUP_MIN: usize = 2;
const GROUP_MAX: usize = 10;
const REACH: i32 = 120;
const OVERLAND: i32 = 60;
const HOST_FOOD: u32 = 3;
const HOST_MIN: usize = 3;
const WAR_REACH: i32 = 20;
const ARRIVE: i32 = 6;
const TIMEOUT: u64 = 4 * DAY_LENGTH;
const LEAD: usize = 10;
const MAX_MIGRATIONS: usize = 24;
const WELCOME_MOOD: f32 = -0.1;
const NEUTRAL: f32 = -0.05;
const STRANGER: u8 = 1;
/// Shared understanding from which newcomers are not strangers.
const UNDERSTOOD: f32 = 0.4;
const FRIENDLY: f32 = 0.2;
/// A camp this close to a ruined town is in it.
const RUIN_CAMP: i32 = 14;
const SETTLE_REACH: i32 = 40;
const SETTLE_AWAY: i32 = 12;
const MAX_PATH: usize = 240;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationCause {
    #[default]
    Famine,
    War,
    Settlement,
    Work,
}

impl MigrationCause {
    pub fn name(self) -> &'static str {
        match self {
            MigrationCause::Famine => "famine",
            MigrationCause::War => "war",
            MigrationCause::Settlement => "settlement",
            MigrationCause::Work => "work",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Migration {
    pub id: u32,
    pub lineage: String,
    pub cause: MigrationCause,
    pub members: Vec<String>,
    pub from_town: u32,
    pub to_town: u32,
    pub host: String,
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub path: Vec<[i32; 2]>,
    pub departed: u64,
    pub tries: u8,
}

/// What has become of the people who left their towns, since the world was loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MigrationStats {
    pub migrations: [u32; 2],
    pub refugees: u32,
    pub welcomed: u32,
    pub turned_away: u32,
    pub settled: u32,
    pub people_welcomed: u32,
}

#[derive(Clone, Debug, Default)]
struct Place {
    id: u32,
    lineage: String,
    centre: [i32; 2],
    people: Vec<usize>,
    hungry: usize,
    food: u32,
}

impl Place {
    fn food_each(&self) -> u32 {
        self.food / self.people.len().max(1) as u32
    }

    fn famine(&self) -> bool {
        self.people.len() >= MIN_TOWN
            && self.hungry as f32 >= FAMINE_SHARE * self.people.len() as f32
            && self.food_each() < FAMINE_FOOD
    }
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn near(o: &impl Resident, to: [i32; 2]) -> bool {
    chebyshev([o.x() as i32, o.y() as i32], to) <= ARRIVE * 2
}

fn straight(from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]> {
    let steps = chebyshev(from, to).max(1);
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            [
                from[0] + ((to[0] - from[0]) as f32 * t).round() as i32,
                from[1] + ((to[1] - from[1]) as f32 * t).round() as i32,
            ]
        })
        .collect()
}

fn thin(mut path: Vec<[i32; 2]>) -> Vec<[i32; 2]> {
    path.dedup();
    if path.len() <= MAX_PATH {
        return path;
    }
    let step = path.len().div_ceil(MAX_PATH);
    let last = *path.last().unwrap_or(&[0, 0]);
    let mut out: Vec<[i32; 2]> = path.into_iter().step_by(step).collect();
    if out.last() != Some(&last) {
        out.push(last);
    }
    out
}

pub(crate) fn tick_migrations(world: &mut impl World) {
    if world.now() == 0 {
        return;
    }
    if crate::sim::beat::lands(world.now(), MOVE_STEP, MOVE_PHASE)
        && !world.settlements().migrations.is_empty()
    {
        walk_migrations(world);
    }
    if crate::sim::beat::lands(world.now(), MIGRATION_STEP, MIGRATION_PHASE) {
        start_migrations(world);
    }
}

fn places(world: &impl World) -> Vec<Place> {
    let mut places: Vec<Place> = world
        .settlements()
        .towns
        .iter()
        .map(|t| Place {
            id: t.id,
            lineage: t.lineage.to_string(),
            centre: t.center,
            ..Default::default()
        })
        .collect();
    let mut by_lineage: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, t) in world.settlements().towns.iter().enumerate() {
        by_lineage.entry(t.lineage.as_str()).or_default().push(i);
    }
    let moving: BTreeSet<&str> = world
        .settlements()
        .migrations
        .iter()
        .flat_map(|m| m.members.iter().map(String::as_str))
        .collect();
    for (idx, o) in world.people().iter().enumerate().filter(|(_, o)| o.alive()) {
        if moving.contains(o.id().as_str()) {
            continue;
        }
        let home = [o.home_x() as i32, o.home_y() as i32];
        let Some(&i) = by_lineage.get(o.lineage_id().as_str()).and_then(|list| {
            list.iter()
                .filter(|&&i| chebyshev(world.settlements().towns[i].center, home) <= PARENT_REACH)
                .min_by_key(|&&i| {
                    (
                        chebyshev(world.settlements().towns[i].center, home),
                        world.settlements().towns[i].id,
                    )
                })
        }) else {
            continue;
        };
        let p = &mut places[i];
        p.people.push(idx);
        p.food += u32::from(o.inv_food());
        if o.inv_food() == 0 && o.energy() < HUNGRY_ENERGY {
            p.hungry += 1;
        }
    }
    let index: BTreeMap<u32, usize> = world
        .settlements()
        .towns
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id, i))
        .collect();
    for b in &world.settlements().buildings {
        if !matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse) || !b.is_operational() {
            continue;
        }
        if let Some(&i) = b.town.and_then(|id| index.get(&id)) {
            if b.owner_lineage.as_deref() == Some(places[i].lineage.as_str()) {
                places[i].food += b.stock;
            }
        }
    }
    places
}

fn kinship(world: &impl World, from: &str, to: &str) -> u8 {
    if from == to {
        return 5;
    }
    if world.road_closed_by_war(from, to) {
        return 0;
    }
    if world.same_side(from, to) {
        return 4;
    }
    if world.friendly_treaty(from, to) {
        return 3;
    }
    let standing = world.standing(from, to);
    if standing >= FRIENDLY {
        2
    } else {
        u8::from(standing >= NEUTRAL)
    }
}

fn way_between(world: &impl World, from: [i32; 2], to: [i32; 2]) -> Option<Vec<[i32; 2]>> {
    let cells = world.road_between(from, to);
    if !cells.is_empty() {
        let mut path = vec![from];
        path.extend(cells);
        path.push(to);
        return Some(thin(path));
    }
    (chebyshev(from, to) <= OVERLAND).then(|| thin(straight(from, to)))
}

fn pick_host(
    world: &impl World,
    places: &[Place],
    from: usize,
    at: [i32; 2],
    skip: &str,
) -> Option<(usize, Vec<[i32; 2]>)> {
    let lineage = &places[from].lineage;
    let mut options: Vec<(u8, bool, i32, u32, usize)> = places
        .iter()
        .enumerate()
        .filter(|&(i, p)| {
            i != from
                && p.lineage != skip
                && p.people.len() >= HOST_MIN
                && !p.famine()
                && p.food_each() >= HOST_FOOD
                && chebyshev(p.centre, at) <= REACH
        })
        .filter_map(|(i, p)| {
            let kin = kinship(world, lineage, &p.lineage);
            (kin > 0).then(|| {
                // Among hosts of equal standing, go where they are understood.
                let foreign = world.understanding(lineage, &p.lineage) < UNDERSTOOD;
                (u8::MAX - kin, foreign, chebyshev(p.centre, at), p.id, i)
            })
        })
        .collect();
    options.sort_unstable();
    let reachable = |options: &[(u8, bool, i32, u32, usize)]| {
        options
            .iter()
            .take(4)
            .find_map(|&(_, _, _, _, i)| way_between(world, at, places[i].centre).map(|path| (i, path)))
    };
    // With no way to any of those, the nearest of the same standing, whatever they speak.
    reachable(&options).or_else(|| {
        options.sort_unstable_by_key(|&(kin, _, distance, id, _)| (kin, distance, id));
        reachable(&options)
    })
}

fn lost_battle_near(world: &impl World, lineage: &str, centre: [i32; 2]) -> bool {
    world.losing_near(lineage, centre, WAR_REACH, MIGRATION_STEP)
}

// Send a small party over dry land. Their homes stay in the old town
// until they arrive, so interrupted journeys cannot found ghost towns.
fn expand_from(world: &mut impl World, place: &Place) {
    if place.people.len() < 18
        || place.famine()
        || world.age(&place.lineage) < Age::Iron
        || world
            .settlements()
            .towns
            .iter()
            .filter(|t| t.lineage.as_str() == place.lineage)
            .count()
            >= 5
        || world
            .settlements()
            .migrations
            .iter()
            .any(|m| m.lineage == place.lineage)
    {
        return;
    }
    let group: Vec<_> = place
        .people
        .iter()
        .copied()
        .filter(|&i| {
            let o = &world.people()[i];
            o.grown() && o.energy() > 0.4 && o.health() > 0.5 && !o.travelling()
        })
        .take(8)
        .collect();
    if group.len() < 6 {
        return;
    }
    let [x, y] = place.centre;
    let mut options = Vec::new();
    for d in [36, 52, 68] {
        for [dx, dy] in [
            [1, 0],
            [-1, 0],
            [0, 1],
            [0, -1],
            [1, 1],
            [1, -1],
            [-1, 1],
            [-1, -1],
        ] {
            let to = [x + d * dx, y + d * dy];
            let distance = world
                .settlements()
                .towns
                .iter()
                .map(|t| chebyshev(t.center, to))
                .min()
                .unwrap_or(0);
            if distance < 34
                || world
                    .settlements()
                    .migrations
                    .iter()
                    .any(|m| chebyshev(m.to, to) < 34)
            {
                continue;
            }
            let [a, b] = to;
            if !(a - 1..=a + 1)
                .all(|u| (b - 1..=b + 1).all(|v| Map::in_bounds(u, v) && world.tile(u, v).road_ground()))
            {
                continue;
            }
            let fertility = (world.ground().fertility_at(a, b) * 100.) as i32;
            options.push((fertility + distance - d / 2, to));
        }
    }
    options.sort_unstable();
    for (_, to) in options.into_iter().rev().take(4) {
        let Some(path) = world.plan_road(place.centre, to) else {
            continue;
        };
        if path.is_empty() || path.len() > MAX_PATH {
            continue;
        }
        let id = world.settlements().next_migration.max(1);
        world.settlements_mut().next_migration = id + 1;
        for &idx in &group {
            let o = &mut world.people_mut()[idx];
            o.leave_work();
            o.stop_wandering();
            o.forget_last_action();
        }
        let party = Migration {
            id,
            lineage: place.lineage.clone(),
            host: place.lineage.clone(),
            cause: MigrationCause::Settlement,
            members: group
                .iter()
                .map(|&i| world.people()[i].id().to_string())
                .collect(),
            from_town: place.id,
            from: place.centre,
            to,
            path,
            departed: world.now(),
            ..Default::default()
        };
        world.settlements_mut().migrations.push(party);
        break;
    }
}

fn vacancy_in(world: &impl World, place: &Place) -> Option<&'static str> {
    let era = world.age(&place.lineage);
    world
        .settlements()
        .buildings
        .iter()
        .filter(|b| {
            b.town == Some(place.id)
                && b.unsold_suppers < world.closes_after()
                && b.owner_lineage.as_deref() == Some(place.lineage.as_str())
                && b.is_operational()
                && b.damage < 0.5
        })
        .filter_map(|b| world.trade_at(b.kind))
        .find(|&(from, job)| {
            from <= era
                && !place
                    .people
                    .iter()
                    .any(|&i| world.people()[i].specialty() == Some(job))
        })
        .map(|(_, job)| job)
}

// Once every three days recruit one independent adult per receiving
// town. No new home or specialty is granted until the traveler arrives.
fn seek_work(world: &mut impl World, places: &[Place]) {
    let mut busy: BTreeSet<u32> = world
        .settlements()
        .migrations
        .iter()
        .flat_map(|m| [m.from_town, m.to_town])
        .collect();
    for dest in places {
        if world.settlements().migrations.len() >= MAX_MIGRATIONS {
            break;
        }
        if busy.contains(&dest.id)
            || dest.food_each() < HOST_FOOD
            || dest.famine()
            || dest.people.len() < HOST_MIN
        {
            continue;
        }
        let Some(job) = vacancy_in(world, dest) else {
            continue;
        };
        let slump = world.in_recession(&dest.lineage);
        let mut applicants: Vec<_> = places
            .iter()
            .filter(|p| {
                p.lineage == dest.lineage
                    && p.id != dest.id
                    && !busy.contains(&p.id)
                    && p.people.len() > MIN_TOWN
                    && !p.famine()
                    && (ARRIVE * 2..=REACH).contains(&chebyshev(p.centre, dest.centre))
            })
            .filter_map(|p| {
                p.people
                    .iter()
                    .filter(|&&i| {
                        let o = &world.people()[i];
                        o.seeks_work()
                            && o.energy() >= 0.6
                            && o.health() >= 0.6
                            && !o.travelling()
                            && !o.riding()
                            && !o.is_leader()
                            && !o.has_partner()
                    })
                    .min_by_key(|&&i| if slump { world.people()[i].wealth() } else { 0 })
                    .map(|&i| (p, i))
            })
            .collect();
        // Compare need across towns, not only within the nearest town.
        applicants.sort_unstable_by_key(|(p, i)| {
            let cash = if slump { world.people()[*i].wealth() } else { 0 };
            (cash, chebyshev(p.centre, dest.centre), p.id)
        });
        let Some((origin, worker, path)) = applicants
            .into_iter()
            .find_map(|(p, i)| way_between(world, p.centre, dest.centre).map(|path| (p, i, path)))
        else {
            continue;
        };
        let id = world.settlements().next_migration.max(1);
        world.settlements_mut().next_migration = id + 1;
        let now = world.now();
        let o = &mut world.people_mut()[worker];
        o.stop_wandering();
        o.leave_work();
        o.think("moving for work", now);
        let (member, name) = (o.id().to_string(), o.name().to_owned());
        world.settlements_mut().migrations.push(Migration {
            id,
            lineage: origin.lineage.clone(),
            cause: MigrationCause::Work,
            members: vec![member],
            from_town: origin.id,
            to_town: dest.id,
            host: dest.lineage.clone(),
            from: origin.centre,
            to: dest.centre,
            path,
            departed: now,
            tries: 0,
        });
        busy.extend([origin.id, dest.id]);
        world.event("life", &name, &format!("set out to find work as a {job}"));
    }
}

fn start_migrations(world: &mut impl World) {
    if world.settlements().migrations.len() >= MAX_MIGRATIONS || world.settlements().towns.is_empty() {
        return;
    }
    let places = places(world);
    let (helped, relieved) = world.food_on_the_way();
    let leaving: BTreeSet<u32> = world
        .settlements()
        .migrations
        .iter()
        .map(|m| m.from_town)
        .collect();
    let mut starts: Vec<(usize, MigrationCause)> = Vec::new();
    for (i, p) in places.iter().enumerate() {
        if leaving.contains(&p.id) || p.people.len() < MIN_TOWN {
            continue;
        }
        if p.famine() && !helped.contains(&p.centre) && !relieved.contains(p.lineage.as_str()) {
            starts.push((i, MigrationCause::Famine));
        } else if lost_battle_near(world, &p.lineage, p.centre) {
            starts.push((i, MigrationCause::War));
        } else if (world.now() / MIGRATION_STEP).is_multiple_of(6)
            && world.settlements().migrations.len() < MAX_MIGRATIONS
        {
            expand_from(world, p);
        }
    }
    for (i, cause) in starts {
        if world.settlements().migrations.len() >= MAX_MIGRATIONS {
            break;
        }
        let Some((host, path)) = pick_host(world, &places, i, places[i].centre, "") else {
            continue;
        };
        let place = &places[i];
        let share = match cause {
            MigrationCause::Famine => place.people.len() / 3,
            MigrationCause::War => place.people.len() / 2,
            MigrationCause::Settlement | MigrationCause::Work => continue,
        };
        let count = share.clamp(GROUP_MIN, GROUP_MAX);
        let mut group: Vec<(u32, String, usize)> = place
            .people
            .iter()
            .map(|&idx| {
                let o = &world.people()[idx];
                ((o.energy() * 1000.0) as u32, o.id().to_string(), idx)
            })
            .collect();
        group.sort_unstable();
        group.truncate(count);
        let members: Vec<usize> = group.iter().map(|g| g.2).collect();
        let to = places[host].centre;
        let id = world.settlements().next_migration.max(1);
        world.settlements_mut().next_migration = id + 1;
        let host_name = world.tribe_name(&places[host].lineage, "a tribe");
        let name = world.tribe_name(&place.lineage, "a tribe");
        let tick = world.now();
        for &idx in &members {
            let o = &mut world.people_mut()[idx];
            o.leave_work();
            o.stop_wandering();
            o.stop_journey();
            o.forget_last_action();
            o.move_home(to[0] as f32, to[1] as f32);
        }
        world.settlements_mut().migrations.push(Migration {
            id,
            lineage: place.lineage.clone(),
            cause,
            members: group.into_iter().map(|g| g.1).collect(),
            from_town: place.id,
            to_town: places[host].id,
            host: places[host].lineage.clone(),
            from: place.centre,
            to,
            path,
            departed: tick,
            tries: 0,
        });
        let stats = &mut world.settlements_mut().migration_stats;
        stats.migrations[usize::from(cause == MigrationCause::War)] += 1;
        stats.refugees += members.len() as u32;
        let why = match cause {
            MigrationCause::Famine => "Famine",
            MigrationCause::War => "War",
            MigrationCause::Settlement | MigrationCause::Work => continue,
        };
        let towards = if places[host].lineage == place.lineage {
            "another of their towns".to_string()
        } else {
            format!("the {host_name}")
        };
        let detail = format!(
            "\u{1F9F3} {why} drove {} of the {name} from their town; they set out on the road to {towards}.",
            members.len()
        );
        world.event("milestone", &name, &detail);
    }
    if (world.now() / MIGRATION_STEP) % 6 == 3 && places.len() > 1 {
        seek_work(world, &places);
    }
}

fn walk_migrations(world: &mut impl World) {
    let tick = world.now();
    let wanted: BTreeSet<&str> = world
        .settlements()
        .migrations
        .iter()
        .flat_map(|m| m.members.iter().map(String::as_str))
        .collect();
    let index: BTreeMap<String, usize> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive() && wanted.contains(o.id().as_str()))
        .map(|(i, o)| (o.id().to_string(), i))
        .collect();
    let mut arrived: Vec<usize> = Vec::new();
    let mut empty: Vec<usize> = Vec::new();
    let all = std::mem::take(&mut world.settlements_mut().migrations);
    for (m, migration) in all.iter().enumerate() {
        let walkers: Vec<usize> = migration
            .members
            .iter()
            .filter_map(|id| index.get(id).copied())
            .collect();
        if walkers.is_empty() {
            empty.push(m);
            continue;
        }
        let n = walkers.len() as f32;
        let cx = walkers.iter().map(|&i| world.people()[i].x()).sum::<f32>() / n;
        let cy = walkers.iter().map(|&i| world.people()[i].y()).sum::<f32>() / n;
        let centre = [cx as i32, cy as i32];
        let reached = if migration.cause == MigrationCause::Settlement {
            walkers
                .iter()
                .filter(|&&i| {
                    chebyshev(
                        [world.people()[i].x() as i32, world.people()[i].y() as i32],
                        migration.to,
                    ) <= ARRIVE
                })
                .count()
                >= 6
        } else {
            chebyshev(centre, migration.to) <= ARRIVE
        };
        if reached || tick.saturating_sub(migration.departed) >= TIMEOUT {
            arrived.push(m);
            continue;
        }
        let near = migration
            .path
            .iter()
            .enumerate()
            .min_by_key(|(k, p)| (chebyshev(**p, centre), usize::MAX - k))
            .map_or(0, |(k, _)| k);
        let target = if migration.cause == MigrationCause::Settlement {
            // Each pioneer takes the dry route from their own position.
            Some(migration.to)
        } else {
            migration
                .path
                .get((near + LEAD).min(migration.path.len().saturating_sub(1)))
                .copied()
        };
        let Some([tx, ty]) = target else { continue };
        let label = if migration.cause == MigrationCause::Settlement {
            SETTLING.to_string()
        } else if migration.cause == MigrationCause::Work {
            "moving for work".to_string()
        } else {
            format!("fleeing to {}", migration.host)
        };
        let label = crate::text::prefix_chars(&label, 24).to_string();
        let needing: Vec<usize> = walkers
            .iter()
            .copied()
            .filter(|&i| world.people()[i].destination() != Some((tx, ty)))
            .collect();
        let trips: Vec<_> = needing
            .iter()
            .map(|&i| {
                (
                    (world.people()[i].x() as i32, world.people()[i].y() as i32),
                    (tx, ty),
                )
            })
            .collect();
        let routes = world.plan_routes(&trips);
        for (&i, steps) in needing.iter().zip(routes) {
            let o = &mut world.people_mut()[i];
            o.leave_work();
            if !o.march_prepared(steps, (tx, ty), &label, tick) {
                o.begin_journey((tx, ty), &label, tick);
            }
        }
    }
    let mut done: Vec<Migration> = Vec::new();
    for (m, migration) in all.into_iter().enumerate() {
        if arrived.contains(&m) {
            done.push(migration);
        } else if !empty.contains(&m) {
            world.settlements_mut().migrations.push(migration);
        }
    }
    for migration in done {
        receive_refugees(world, migration, &index);
    }
}

fn receive_refugees(world: &mut impl World, mut migration: Migration, index: &BTreeMap<String, usize>) {
    let tick = world.now();
    let walkers: Vec<usize> = migration
        .members
        .iter()
        .filter_map(|id| index.get(id).copied())
        .collect();
    if walkers.is_empty() {
        return;
    }
    if migration.cause == MigrationCause::Work {
        let i = walkers[0];
        let o = &world.people()[i];
        let job = places(world)
            .iter()
            .find(|p| p.id == migration.to_town && p.lineage == migration.lineage && !p.famine())
            .and_then(|p| vacancy_in(world, p));
        let arrived = chebyshev([o.x() as i32, o.y() as i32], migration.to) <= ARRIVE;
        let o = &mut world.people_mut()[i];
        o.stop_journey();
        if arrived
            && o.lineage_id().as_str() == migration.lineage
            && o.specialty().is_none()
            && o.aspiration() != "wanderer"
        {
            if let Some(job) = job {
                o.move_home(migration.to[0] as f32, migration.to[1] as f32);
                o.take_trade(job);
                o.log_life_rel(
                    tick,
                    "apprenticeship",
                    format!("moved to take up work as a {job}"),
                    None,
                    None,
                );
            }
        }
        return;
    }
    if migration.cause == MigrationCause::Settlement {
        let arrived = walkers
            .iter()
            .filter(|&&i| near(&world.people()[i], migration.to))
            .count();
        let [x, y] = migration.to;
        let settle = arrived >= 6
            && world.tile(x, y).road_ground()
            && world
                .settlements()
                .towns
                .iter()
                .all(|t| chebyshev(t.center, migration.to) > 28);
        for i in walkers {
            let o = &mut world.people_mut()[i];
            o.stop_journey();
            if settle && near(o, migration.to) {
                o.move_home(x as f32, y as f32);
                o.stop_wandering();
            }
        }
        if settle {
            world.settlements_mut().migration_stats.settled += 1;
            let name = world.tribe_name(&migration.lineage, "a tribe");
            world.event(
                "milestone",
                &name,
                &format!("{arrived} settlers of the {name} made a new home at {x}, {y}."),
            );
        }
        return;
    }
    let places = places(world);
    let host = places.iter().position(|p| p.id == migration.to_town);
    let name = world.tribe_name(&migration.lineage, "a tribe");
    let host_name = world.tribe_name(&migration.host, "a tribe");
    let welcome = migration.host == migration.lineage
        || host.is_some_and(|h| {
            let p = &places[h];
            let strangers = kinship(world, &p.lineage, &migration.lineage) <= STRANGER
                && world.understanding(&p.lineage, &migration.lineage) < UNDERSTOOD;
            let (food, room) = if strangers {
                (2 * HOST_FOOD, p.people.len() / 2)
            } else {
                (HOST_FOOD, p.people.len())
            };
            p.food_each() >= food
                && walkers.len() <= room
                && world.standing(&p.lineage, &migration.lineage) >= WELCOME_MOOD
                && !world.road_closed_by_war(&p.lineage, &migration.lineage)
        });
    if welcome {
        let host_lineage = migration.host.clone();
        for &i in &walkers {
            let o = &mut world.people_mut()[i];
            o.join_people(host_lineage.as_str().into());
            o.stop_journey();
            o.stop_wandering();
        }
        world.settlements_mut().migration_stats.welcomed += 1;
        world.settlements_mut().migration_stats.people_welcomed += walkers.len() as u32;
        if host_lineage != migration.lineage {
            world.remember(&migration.lineage, &host_lineage, Memory::Relief, 0.3);
            world.remember(&host_lineage, &migration.lineage, Memory::Gift, 0.05);
            let detail = format!(
                "\u{1F3E0} The {host_name} took in {} refugees of the {name}.",
                walkers.len()
            );
            world.event("milestone", &host_name, &detail);
        }
        return;
    }
    world.settlements_mut().migration_stats.turned_away += 1;
    world.remember(&migration.lineage, &migration.host, Memory::Betrayal, -0.2);
    let detail = format!(
        "\u{1F6AB} The {host_name} turned away {} refugees of the {name}.",
        walkers.len()
    );
    world.event("milestone", &host_name, &detail);
    let n = walkers.len() as f32;
    let at = [
        (walkers.iter().map(|&i| world.people()[i].x()).sum::<f32>() / n) as i32,
        (walkers.iter().map(|&i| world.people()[i].y()).sum::<f32>() / n) as i32,
    ];
    if migration.tries == 0 {
        let from = places.iter().position(|p| p.id == migration.from_town);
        if let Some((next, path)) = from.and_then(|f| pick_host(world, &places, f, at, &migration.host)) {
            migration.tries = 1;
            migration.to_town = places[next].id;
            migration.host = places[next].lineage.clone();
            migration.to = places[next].centre;
            migration.path = path;
            migration.departed = tick;
            for &i in &walkers {
                world.people_mut()[i].move_home(migration.to[0] as f32, migration.to[1] as f32);
            }
            world.settlements_mut().migrations.push(migration);
            return;
        }
    }
    let ruin = world.ruin_near(at, SETTLE_REACH);
    let home = ruin.unwrap_or_else(|| {
        let dx = (at[0] - migration.to[0]).signum();
        let dy = (at[1] - migration.to[1]).signum();
        let (dx, dy) = if dx == 0 && dy == 0 { (1, 0) } else { (dx, dy) };
        [at[0] + dx * SETTLE_AWAY, at[1] + dy * SETTLE_AWAY]
    });
    let home = [
        home[0].clamp(0, WIDTH as i32 - 1),
        home[1].clamp(0, HEIGHT as i32 - 1),
    ];
    for &i in &walkers {
        let o = &mut world.people_mut()[i];
        o.move_home(home[0] as f32, home[1] as f32);
        o.stop_journey();
        o.stop_wandering();
    }
    world.settlements_mut().migration_stats.settled += 1;
    let place = if ruin.is_some_and(|r| chebyshev(r, home) <= RUIN_CAMP) {
        "in the ruins of an old town"
    } else {
        "on open land"
    };
    let detail = format!("\u{26FA} The refugees of the {name} made camp {place}.");
    world.event("milestone", &name, &detail);
}

#[cfg(test)]
#[path = "migration_tests.rs"]
mod tests;
