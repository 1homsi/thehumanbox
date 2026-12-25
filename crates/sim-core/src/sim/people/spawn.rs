use crate::math::DetMath;
use crate::sim::people::newcomers::grow_founders;
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;
use rand::RngExt;

/// Mint a short organism/lineage id from the *seeded* stream.
///
/// Ids used to come from `Uuid::new_v4()`, which reads OS entropy rather
/// than `self.rng`. Ids are not cosmetic here: they are hashed into wander
/// schedules (`organism.rs:1075`, `wander.rs:176`), wedding slots
/// (`moments.rs:868`), reflection slots, and the vocabulary seed on load
/// (`persistence.rs:540`). So OS entropy leaked straight into simulation
/// outcomes and `--seed 42` produced a different world on every run.
pub(crate) fn seeded_id(rng: &mut impl RngExt, len: usize) -> String {
    let mut s = String::with_capacity(len);
    while s.len() < len {
        s.push_str(&format!("{:016x}", rng.random::<u64>()));
    }
    s.truncate(len);
    s
}

use crate::organism::organism::{apply_sex_traits, generate_name, generate_tribe_name, Organism, Sex};
use crate::organism::traits::Traits;
use crate::organism::vocabulary::Vocabulary;
use crate::sim::people::growth;
use crate::world::tiles::Tile;

pub(crate) fn spawn_founders(world: &mut impl World) {
    let first = world.people().len();
    place_founders(world);
    grow_founders(world, first);
    Organism::speak_as_one(world.people_mut());
}

fn place_founders(world: &mut impl World) {
    const N_TRIBES: usize = 12;
    const TRIBE_SIZE: usize = 10;
    const TRIBE_RADIUS: i32 = 16;

    let cols = 4i32;
    let rows = 3i32;
    let sw = WIDTH as i32 / cols;
    let sh = HEIGHT as i32 / rows;

    let mut anchors: Vec<(i32, i32)> = Vec::new();
    let mut sector_order: Vec<(i32, i32)> = (0..cols).flat_map(|c| (0..rows).map(move |r| (c, r))).collect();
    for i in (1..sector_order.len()).rev() {
        let j = world.rng().random_range(0..=i);
        sector_order.swap(i, j);
    }

    for (sc, sr) in sector_order {
        if anchors.len() >= N_TRIBES {
            break;
        }
        let x0 = sc * sw + 4;
        let y0 = sr * sh + 4;
        let x1 = ((sc + 1) * sw - 4).min(WIDTH as i32 - 2);
        let y1 = ((sr + 1) * sh - 4).min(HEIGHT as i32 - 2);

        let mut land: Vec<(i32, i32)> = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                if matches!(world.tile(x, y), Tile::Grass | Tile::Food) {
                    land.push((x, y));
                }
            }
        }
        if land.is_empty() {
            continue;
        }
        let pick = land[world.rng().random_range(0..land.len())];
        anchors.push(pick);
    }

    if anchors.len() < N_TRIBES {
        let mut all_land: Vec<(i32, i32)> = (2..(HEIGHT as i32 - 2))
            .flat_map(|y| (2..(WIDTH as i32 - 2)).map(move |x| (x, y)))
            .filter(|&(x, y)| matches!(world.tile(x, y), Tile::Grass | Tile::Food))
            .collect();
        let n = all_land.len();
        let mut placed = anchors.len();
        let mut i = 0usize;
        while placed < N_TRIBES && i < n {
            let j = i + world.rng().random_range(0..(n - i));
            all_land.swap(i, j);
            let (x, y) = all_land[i];
            let far_enough = anchors
                .iter()
                .all(|&(ax, ay)| (ax - x).abs() + (ay - y).abs() >= 40);
            if far_enough {
                anchors.push((x, y));
                placed += 1;
            }
            i += 1;
        }
    }
    anchors.truncate(N_TRIBES);

    let mut tribe_anchor: crate::hashing::FxHashMap<String, (f32, f32)> =
        crate::hashing::FxHashMap::default();
    for &(ax, ay) in &anchors {
        let lineage_id = seeded_id(world.rng(), 8);
        let tribe_name = generate_tribe_name(world.rng());
        world.name_tribe(lineage_id.clone(), tribe_name);
        tribe_anchor.insert(lineage_id.clone(), (ax as f32, ay as f32));

        let mut land: Vec<(i32, i32)> = Vec::new();
        for dx in -TRIBE_RADIUS..=TRIBE_RADIUS {
            for dy in -TRIBE_RADIUS..=TRIBE_RADIUS {
                let nx = ax + dx;
                let ny = ay + dy;
                if !Map::in_bounds(nx, ny) {
                    continue;
                }
                if matches!(world.tile(nx, ny), Tile::Grass | Tile::Food) {
                    land.push((nx, ny));
                }
            }
        }
        if land.is_empty() {
            continue;
        }

        let n = land.len();
        let take = TRIBE_SIZE.min(n);
        for i in 0..take {
            let j = i + world.rng().random_range(0..(n - i));
            land.swap(i, j);
        }
        for k in 0..take {
            let (lx, ly) = land[k];
            let (land, people, rng) = world.settling();
            growth::spawn_organism_with_home(
                land,
                people,
                lx as f32,
                ly as f32,
                ax as f32,
                ay as f32,
                lineage_id.clone(),
                rng,
            );
        }
    }

    let target = N_TRIBES * TRIBE_SIZE;
    let still_needed = target.saturating_sub(world.people().len());
    if still_needed > 0 {
        // Sorted: `lineage_names` is a std HashMap, so hash order decided
        // which tribe absorbed the spillover founders.
        let mut tribe_ids: Vec<String> = world.tribe_ids();
        tribe_ids.sort();
        let n_tribes = tribe_ids.len();
        let mut all_land: Vec<(i32, i32)> = (2..(HEIGHT as i32 - 2))
            .flat_map(|y| (2..(WIDTH as i32 - 2)).map(move |x| (x, y)))
            .filter(|&(x, y)| matches!(world.tile(x, y), Tile::Grass | Tile::Food))
            .collect();
        let n = all_land.len();
        let mut spawned = 0;
        let mut i = 0usize;
        while spawned < still_needed && i < n {
            let j = i + world.rng().random_range(0..(n - i));
            all_land.swap(i, j);
            let (x, y) = all_land[i];
            let lid = tribe_ids[spawned % n_tribes].clone();
            let (hx, hy) = tribe_anchor.get(&lid).copied().unwrap_or((x as f32, y as f32));
            let (land, people, rng) = world.settling();
            growth::spawn_organism_with_home(land, people, x as f32, y as f32, hx, hy, lid, rng);
            spawned += 1;
            i += 1;
        }
    }
}

pub(crate) fn spawn_immigrant_tribe(world: &mut impl World) {
    let mut candidates: Vec<(i32, i32, f32)> = Vec::new();
    for y in 4..(HEIGHT as i32 - 4) {
        for x in 4..(WIDTH as i32 - 4) {
            if !matches!(world.tile(x, y), Tile::Grass | Tile::Food) {
                continue;
            }
            let fert = world.land().fertility_at(x, y);
            if fert < 0.4 {
                continue;
            }
            let mut water_near = false;
            'wn: for dx in -4i32..=4 {
                for dy in -4i32..=4 {
                    if Map::in_bounds(x + dx, y + dy) && matches!(world.tile(x + dx, y + dy), Tile::Water) {
                        water_near = true;
                        break 'wn;
                    }
                }
            }
            if !water_near {
                continue;
            }
            candidates.push((x, y, fert));
        }
    }
    if candidates.is_empty() {
        return;
    }
    // Score each candidate by fertility AND distance to the nearest
    // alive organism. Heavily favour remote tiles so a new tribe lands
    // somewhere the existing population isn't, not next door to the
    // densest cluster.
    let scored: Vec<(i32, i32, f32)> = candidates
        .into_iter()
        .map(|(x, y, fert)| {
            let nearest_org_d2: f32 = world
                .people()
                .iter()
                .filter(|o| o.alive)
                .map(|o| (o.x - x as f32).det_powi(2) + (o.y - y as f32).det_powi(2))
                .fold(f32::INFINITY, f32::min);
            let dist = if nearest_org_d2.is_finite() {
                nearest_org_d2.sqrt()
            } else {
                9999.0
            };
            // Saturate the distance term at 80 tiles - beyond that, more
            // distance doesn't matter; we already have isolation.
            let dist_score = (dist / 80.0).min(1.0);
            let score = dist_score * 0.7 + (fert.min(1.0)) * 0.3;
            (x, y, score)
        })
        .collect();
    let mut scored = scored;
    scored.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    let top = scored.len().clamp(1, 12);
    let (anchor_x, anchor_y, _) = scored[world.rng().random_range(0..top)];

    let tribe_size = world.rng().random_range(8usize..=14);
    let lineage_id = seeded_id(world.rng(), 8);
    let tribe_name = generate_tribe_name(world.rng());
    world.name_tribe(lineage_id.clone(), tribe_name.clone());

    let mut land: Vec<(i32, i32)> = Vec::new();
    for dx in -6i32..=6 {
        for dy in -6i32..=6 {
            let nx = anchor_x + dx;
            let ny = anchor_y + dy;
            if !Map::in_bounds(nx, ny) {
                continue;
            }
            if matches!(world.tile(nx, ny), Tile::Grass | Tile::Food) {
                land.push((nx, ny));
            }
        }
    }
    if land.is_empty() {
        return;
    }
    let take = tribe_size.min(land.len());

    let start_idx = world.people().len();
    for k in 0..take {
        let j = k + world.rng().random_range(0..(land.len() - k));
        land.swap(k, j);
        let (lx, ly) = land[k];

        let id = seeded_id(world.rng(), 8);
        let sex = if k % 2 == 0 { Sex::Male } else { Sex::Female };
        let mut traits = Traits::random(world.rng());
        apply_sex_traits(&mut traits, sex);
        let max_age = world.rng().random_range(
            (8000.0 + 4000.0 * traits.resilience) as u32..=(18000.0 + 8000.0 * traits.resilience) as u32,
        );
        let mut org = Organism::new(
            id.clone(),
            generate_name(world.rng(), sex),
            lx as f32,
            ly as f32,
            0,
            String::new(),
            lineage_id.clone(),
            max_age,
            traits,
        );
        org.home_x = anchor_x as f32;
        org.home_y = anchor_y as f32;
        org.sex = sex;
        // Grown travellers, whatever their lifespan: an absolute age
        // made the long-lived ones arrive as infants.
        org.age = (max_age as f32 * world.rng().random_range(0.35f32..0.45)) as u32;
        org.energy = 0.85;
        org.hydration = 0.85;
        org.health = 0.95;
        org.adopt_words(Vocabulary::generate(world.rng()));
        world.people_mut().push(org);
    }

    Organism::speak_as_one(&mut world.people_mut()[start_idx..]);
    let n = world.people().len() - start_idx;
    for k in (0..n).step_by(2) {
        if k + 1 >= n {
            break;
        }
        let a = start_idx + k;
        let b = start_idx + k + 1;
        let aid = world.people()[a].id;
        let bid = world.people()[b].id;
        world.people_mut()[a].partner_id = Some(bid.to_string());
        world.people_mut()[b].partner_id = Some(aid.to_string());
    }

    world.event(
        "migrate",
        &tribe_name,
        &format!("a wandering tribe arrives ({} souls)", take),
    );
    world.chronicle(&lineage_id, "arrival", None, None, Some((anchor_x, anchor_y)));
}

pub(crate) fn find_far_empty_anchor(world: &mut impl World, fx: i32, fy: i32) -> Option<(i32, i32)> {
    const MIN_DIST_FROM_OTHER_HOMES: i32 = 90;
    const MIN_DIST_FROM_FORKER: i32 = 120;
    for _ in 0..120 {
        let tx = world.rng().random_range(8..(WIDTH as i32 - 8));
        let ty = world.rng().random_range(8..(HEIGHT as i32 - 8));
        if (tx - fx).abs() + (ty - fy).abs() < MIN_DIST_FROM_FORKER {
            continue;
        }
        if !is_good_land_target(world, tx, ty) {
            continue;
        }
        if any_living_home_within(world, tx, ty, MIN_DIST_FROM_OTHER_HOMES) {
            continue;
        }
        return Some((tx, ty));
    }
    None
}

pub(crate) fn fork_new_tribe(world: &mut impl World, idx: usize, anchor_x: i32, anchor_y: i32) {
    let new_lid = seeded_id(world.rng(), 8);
    let new_name = generate_tribe_name(world.rng());
    world.name_tribe(new_lid.clone(), new_name.clone());

    let founder_name = world.people()[idx].name.clone();
    let old_name = world
        .known_name(world.people()[idx].lineage_id.as_str())
        .cloned()
        .unwrap_or_default();

    // A founder leaves with a small band (partner first, then nearby
    // adult kin) and they travel together. Lone founders rarely had
    // anyone to raise a family with, so most new tribes died out.
    let old_lid = world.people()[idx].lineage_id;
    let (fx, fy) = (world.people()[idx].x, world.people()[idx].y);
    let partner = world.people()[idx].partner_id.clone();
    let mut band: Vec<(bool, f32, usize)> = world
        .people()
        .iter()
        .enumerate()
        .filter(|&(i, o)| {
            i != idx
                && o.alive
                && o.lineage_id == old_lid
                && o.age >= 700
                && !matches!(
                    o.age_stage(),
                    crate::sim::people::age_stage::AgeStage::Infant
                        | crate::sim::people::age_stage::AgeStage::Child
                )
                && (o.x - fx).det_hypot(o.y - fy) <= 10.0
        })
        .map(|(i, o)| {
            (
                partner.as_deref() != Some(o.id.as_str()),
                (o.x - fx).det_hypot(o.y - fy),
                i,
            )
        })
        .collect();
    band.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let followers: Vec<usize> = band.into_iter().take(4).map(|(_, _, i)| i).collect();

    let tick = world.now();
    for &member in std::iter::once(&idx).chain(followers.iter()) {
        let o = &mut world.people_mut()[member];
        o.found_people(new_lid.as_str().into());
        o.home_x = anchor_x as f32;
        o.home_y = anchor_y as f32;
        o.begin_journey((anchor_x, anchor_y), "founding new tribe", tick);
    }
    world.refresh_lineages();
    world.hand_down_customs(old_lid.as_str(), &new_lid);
    world.inherit_era(old_lid.as_str(), &new_lid);
    world.people_mut()[idx].log_event(format!(
        "broke from the {} and set out with {} others to found the {}",
        old_name,
        followers.len(),
        new_name
    ));
    world.event(
        "migrate",
        &founder_name,
        &format!("breaks off to found the {}", new_name),
    );
    world.chronicle(
        &new_lid,
        "split",
        Some(&old_lid),
        None,
        Some((anchor_x, anchor_y)),
    );
    world.life_mut().forget_homes();
}

/// Distinct living homes, sorted by x then y. A camp shares one home, so the
/// founding search checks each place once.
///
/// Homes are not in the hot columns (those hold position, life and tribe).
/// This list is filled from the organism structs on the sequential sense
/// pass, after the parallel neighbour reads, and dropped when a fork moves
/// a camp. The parallel passes never touch it.
fn ensure_home_spots(world: &mut impl World) {
    if world.life().home_spots_ok {
        return;
    }
    let mut homes = std::mem::take(&mut world.life_mut().home_spots);
    homes.clear();
    homes.extend(
        world
            .people()
            .iter()
            .filter(|o| o.alive)
            .map(|o| (o.home_x as i32, o.home_y as i32)),
    );
    homes.sort_unstable();
    homes.dedup();
    let life = world.life_mut();
    life.home_spots = homes;
    life.home_spots_ok = true;
}

/// True when some living person's home is within `dist` Manhattan tiles.
/// Same answer as scanning `organisms` in order: the check is a boolean.
pub(crate) fn any_living_home_within(world: &mut impl World, tx: i32, ty: i32, dist: i32) -> bool {
    ensure_home_spots(world);
    if dist <= 0 || world.life().home_spots.is_empty() {
        return false;
    }
    let reach = dist - 1;
    let lo = world.life().home_spots.partition_point(|&(x, _)| x < tx - reach);
    let hi = world.life().home_spots.partition_point(|&(x, _)| x <= tx + reach);
    world.life().home_spots[lo..hi]
        .iter()
        .any(|&(hx, hy)| (hx - tx).abs() + (hy - ty).abs() < dist)
}

#[cfg(test)]
#[path = "spawn_home_spot_tests.rs"]
mod home_spot_tests;
