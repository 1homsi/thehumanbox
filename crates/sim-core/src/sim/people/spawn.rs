use crate::math::DetMath;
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
use crate::sim::nature::world_events::push_event;
use crate::sim::people::growth;
use crate::sim::simulation::Simulation;
use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
use crate::world::tiles::Tile;

impl Simulation {
    pub(crate) fn spawn_founders(&mut self) {
        let first = self.organisms.len();
        self.place_founders();
        self.grow_founders(first);
        crate::sim::culture::tongues::speak_as_one(&mut self.organisms);
    }

    fn place_founders(&mut self) {
        const N_TRIBES: usize = 12;
        const TRIBE_SIZE: usize = 10;
        const TRIBE_RADIUS: i32 = 16;

        let cols = 4i32;
        let rows = 3i32;
        let sw = WIDTH as i32 / cols;
        let sh = HEIGHT as i32 / rows;

        let mut anchors: Vec<(i32, i32)> = Vec::new();
        let mut sector_order: Vec<(i32, i32)> =
            (0..cols).flat_map(|c| (0..rows).map(move |r| (c, r))).collect();
        for i in (1..sector_order.len()).rev() {
            let j = self.rng.random_range(0..=i);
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
                    if matches!(self.grid.get(x, y), Tile::Grass | Tile::Food) {
                        land.push((x, y));
                    }
                }
            }
            if land.is_empty() {
                continue;
            }
            let pick = land[self.rng.random_range(0..land.len())];
            anchors.push(pick);
        }

        if anchors.len() < N_TRIBES {
            let mut all_land: Vec<(i32, i32)> = (2..(HEIGHT as i32 - 2))
                .flat_map(|y| (2..(WIDTH as i32 - 2)).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(self.grid.get(x, y), Tile::Grass | Tile::Food))
                .collect();
            let n = all_land.len();
            let mut placed = anchors.len();
            let mut i = 0usize;
            while placed < N_TRIBES && i < n {
                let j = i + self.rng.random_range(0..(n - i));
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
            let lineage_id = seeded_id(&mut self.rng, 8);
            let tribe_name = generate_tribe_name(&mut self.rng);
            self.tribes.lineage_names.insert(lineage_id.clone(), tribe_name);
            tribe_anchor.insert(lineage_id.clone(), (ax as f32, ay as f32));

            let mut land: Vec<(i32, i32)> = Vec::new();
            for dx in -TRIBE_RADIUS..=TRIBE_RADIUS {
                for dy in -TRIBE_RADIUS..=TRIBE_RADIUS {
                    let nx = ax + dx;
                    let ny = ay + dy;
                    if !WorldGrid::in_bounds(nx, ny) {
                        continue;
                    }
                    if matches!(self.grid.get(nx, ny), Tile::Grass | Tile::Food) {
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
                let j = i + self.rng.random_range(0..(n - i));
                land.swap(i, j);
            }
            for k in 0..take {
                let (lx, ly) = land[k];
                growth::spawn_organism_with_home(
                    &self.grid,
                    &mut self.organisms,
                    lx as f32,
                    ly as f32,
                    ax as f32,
                    ay as f32,
                    lineage_id.clone(),
                    &mut self.rng,
                );
            }
        }

        let target = N_TRIBES * TRIBE_SIZE;
        let still_needed = target.saturating_sub(self.organisms.len());
        if still_needed > 0 {
            // Sorted: `lineage_names` is a std HashMap, so hash order decided
            // which tribe absorbed the spillover founders.
            let mut tribe_ids: Vec<String> = self.tribes.lineage_names.keys().cloned().collect();
            tribe_ids.sort();
            let n_tribes = tribe_ids.len();
            let mut all_land: Vec<(i32, i32)> = (2..(HEIGHT as i32 - 2))
                .flat_map(|y| (2..(WIDTH as i32 - 2)).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(self.grid.get(x, y), Tile::Grass | Tile::Food))
                .collect();
            let n = all_land.len();
            let mut spawned = 0;
            let mut i = 0usize;
            while spawned < still_needed && i < n {
                let j = i + self.rng.random_range(0..(n - i));
                all_land.swap(i, j);
                let (x, y) = all_land[i];
                let lid = tribe_ids[spawned % n_tribes].clone();
                let (hx, hy) = tribe_anchor.get(&lid).copied().unwrap_or((x as f32, y as f32));
                growth::spawn_organism_with_home(
                    &self.grid,
                    &mut self.organisms,
                    x as f32,
                    y as f32,
                    hx,
                    hy,
                    lid,
                    &mut self.rng,
                );
                spawned += 1;
                i += 1;
            }
        }
    }

    pub(crate) fn spawn_immigrant_tribe(&mut self) {
        let mut candidates: Vec<(i32, i32, f32)> = Vec::new();
        for y in 4..(HEIGHT as i32 - 4) {
            for x in 4..(WIDTH as i32 - 4) {
                if !matches!(self.grid.get(x, y), Tile::Grass | Tile::Food) {
                    continue;
                }
                let fert = self.grid.fertility_at(x, y);
                if fert < 0.4 {
                    continue;
                }
                let mut water_near = false;
                'wn: for dx in -4i32..=4 {
                    for dy in -4i32..=4 {
                        if WorldGrid::in_bounds(x + dx, y + dy)
                            && matches!(self.grid.get(x + dx, y + dy), Tile::Water)
                        {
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
                let nearest_org_d2: f32 = self
                    .organisms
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
        let (anchor_x, anchor_y, _) = scored[self.rng.random_range(0..top)];

        let tribe_size = self.rng.random_range(8usize..=14);
        let lineage_id = seeded_id(&mut self.rng, 8);
        let tribe_name = generate_tribe_name(&mut self.rng);
        self.tribes
            .lineage_names
            .insert(lineage_id.clone(), tribe_name.clone());

        let mut land: Vec<(i32, i32)> = Vec::new();
        for dx in -6i32..=6 {
            for dy in -6i32..=6 {
                let nx = anchor_x + dx;
                let ny = anchor_y + dy;
                if !WorldGrid::in_bounds(nx, ny) {
                    continue;
                }
                if matches!(self.grid.get(nx, ny), Tile::Grass | Tile::Food) {
                    land.push((nx, ny));
                }
            }
        }
        if land.is_empty() {
            return;
        }
        let take = tribe_size.min(land.len());

        let start_idx = self.organisms.len();
        for k in 0..take {
            let j = k + self.rng.random_range(0..(land.len() - k));
            land.swap(k, j);
            let (lx, ly) = land[k];

            let id = seeded_id(&mut self.rng, 8);
            let sex = if k % 2 == 0 { Sex::Male } else { Sex::Female };
            let mut traits = Traits::random(&mut self.rng);
            apply_sex_traits(&mut traits, sex);
            let max_age = self.rng.random_range(
                (8000.0 + 4000.0 * traits.resilience) as u32..=(18000.0 + 8000.0 * traits.resilience) as u32,
            );
            let mut org = Organism::new(
                id.clone(),
                generate_name(&mut self.rng, sex),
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
            org.age = (max_age as f32 * self.rng.random_range(0.35f32..0.45)) as u32;
            org.energy = 0.85;
            org.hydration = 0.85;
            org.health = 0.95;
            org.heritage.adopt_words(Vocabulary::generate(&mut self.rng));
            self.organisms.push(org);
        }

        crate::sim::culture::tongues::speak_as_one(&mut self.organisms[start_idx..]);
        let n = self.organisms.len() - start_idx;
        for k in (0..n).step_by(2) {
            if k + 1 >= n {
                break;
            }
            let a = start_idx + k;
            let b = start_idx + k + 1;
            let aid = self.organisms[a].id;
            let bid = self.organisms[b].id;
            self.organisms[a].partner_id = Some(bid.to_string());
            self.organisms[b].partner_id = Some(aid.to_string());
        }

        push_event(
            &mut self.events,
            self.tick_count,
            "migrate",
            &tribe_name,
            &format!("a wandering tribe arrives ({} souls)", take),
        );
        self.chronicle(&lineage_id, "arrival", None, None, Some((anchor_x, anchor_y)));
    }

    pub(crate) fn find_far_empty_anchor(&mut self, fx: i32, fy: i32) -> Option<(i32, i32)> {
        const MIN_DIST_FROM_OTHER_HOMES: i32 = 90;
        const MIN_DIST_FROM_FORKER: i32 = 120;
        for _ in 0..120 {
            let tx = self.rng.random_range(8..(WIDTH as i32 - 8));
            let ty = self.rng.random_range(8..(HEIGHT as i32 - 8));
            if (tx - fx).abs() + (ty - fy).abs() < MIN_DIST_FROM_FORKER {
                continue;
            }
            if !self.is_good_land_target(tx, ty) {
                continue;
            }
            if self.any_living_home_within(tx, ty, MIN_DIST_FROM_OTHER_HOMES) {
                continue;
            }
            return Some((tx, ty));
        }
        None
    }

    pub(crate) fn fork_new_tribe(&mut self, idx: usize, anchor_x: i32, anchor_y: i32) {
        let new_lid = seeded_id(&mut self.rng, 8);
        let new_name = generate_tribe_name(&mut self.rng);
        self.tribes
            .lineage_names
            .insert(new_lid.clone(), new_name.clone());

        let founder_name = self.organisms[idx].name.clone();
        let old_name = self
            .tribes
            .lineage_names
            .get(self.organisms[idx].lineage_id.as_str())
            .cloned()
            .unwrap_or_default();

        // A founder leaves with a small band (partner first, then nearby
        // adult kin) and they travel together. Lone founders rarely had
        // anyone to raise a family with, so most new tribes died out.
        let old_lid = self.organisms[idx].lineage_id;
        let (fx, fy) = (self.organisms[idx].x, self.organisms[idx].y);
        let partner = self.organisms[idx].partner_id.clone();
        let mut band: Vec<(bool, f32, usize)> = self
            .organisms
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

        let tick = self.tick_count;
        for &member in std::iter::once(&idx).chain(followers.iter()) {
            let o = &mut self.organisms[member];
            crate::sim::culture::tongues::found_people(o, new_lid.as_str().into());
            o.home_x = anchor_x as f32;
            o.home_y = anchor_y as f32;
            o.begin_journey((anchor_x, anchor_y), "founding new tribe", tick);
        }
        self.organism_columns.refresh_lineages(&self.organisms);
        self.hand_down_customs(old_lid.as_str(), &new_lid);
        self.inherit_era(old_lid.as_str(), &new_lid);
        self.organisms[idx].log_event(format!(
            "broke from the {} and set out with {} others to found the {}",
            old_name,
            followers.len(),
            new_name
        ));
        push_event(
            &mut self.events,
            self.tick_count,
            "migrate",
            &founder_name,
            &format!("breaks off to found the {}", new_name),
        );
        self.chronicle(
            &new_lid,
            "split",
            Some(&old_lid),
            None,
            Some((anchor_x, anchor_y)),
        );
        self.settlements.home_spots_ok = false;
    }

    /// Distinct living homes, sorted by x then y. A camp shares one home, so the
    /// founding search checks each place once.
    ///
    /// Homes are not in the hot columns (those hold position, life and tribe).
    /// This list is filled from the organism structs on the sequential sense
    /// pass, after the parallel neighbour reads, and dropped when a fork moves
    /// a camp. The parallel passes never touch it.
    fn ensure_home_spots(&mut self) {
        if self.settlements.home_spots_ok {
            return;
        }
        self.settlements.home_spots.clear();
        self.settlements.home_spots.extend(
            self.organisms
                .iter()
                .filter(|o| o.alive)
                .map(|o| (o.home_x as i32, o.home_y as i32)),
        );
        self.settlements.home_spots.sort_unstable();
        self.settlements.home_spots.dedup();
        self.settlements.home_spots_ok = true;
    }

    /// True when some living person's home is within `dist` Manhattan tiles.
    /// Same answer as scanning `organisms` in order: the check is a boolean.
    pub(crate) fn any_living_home_within(&mut self, tx: i32, ty: i32, dist: i32) -> bool {
        self.ensure_home_spots();
        if dist <= 0 || self.settlements.home_spots.is_empty() {
            return false;
        }
        let reach = dist - 1;
        let lo = self
            .settlements
            .home_spots
            .partition_point(|&(x, _)| x < tx - reach);
        let hi = self
            .settlements
            .home_spots
            .partition_point(|&(x, _)| x <= tx + reach);
        self.settlements.home_spots[lo..hi]
            .iter()
            .any(|&(hx, hy)| (hx - tx).abs() + (hy - ty).abs() < dist)
    }
}

#[cfg(test)]
mod home_spot_tests {
    use super::*;
    use crate::organism::traits::Traits;

    fn person(id: &str, home: (f32, f32), alive: bool) -> Organism {
        let mut o = Organism::new(
            id,
            id.to_string(),
            home.0,
            home.1,
            0,
            String::new(),
            "L",
            1000,
            Traits::default(),
        );
        o.home_x = home.0;
        o.home_y = home.1;
        o.alive = alive;
        o
    }

    #[test]
    fn packed_homes_match_a_full_scan_and_skip_the_dead() {
        let mut sim = Simulation::new_blank(1);
        sim.organisms.push(person("a", (10.0, 10.0), true));
        sim.organisms.push(person("a2", (10.2, 10.8), true));
        sim.organisms.push(person("b", (400.0, 200.0), true));
        sim.organisms.push(person("c", (50.0, 10.0), false));
        let brute = |sim: &Simulation, tx: i32, ty: i32, dist: i32| {
            sim.organisms
                .iter()
                .any(|o| o.alive && (o.home_x as i32 - tx).abs() + (o.home_y as i32 - ty).abs() < dist)
        };
        for (tx, ty, dist) in [
            (10, 10, 90),
            (99, 10, 90),
            (100, 10, 90),
            (200, 200, 90),
            (10, 10, 1),
        ] {
            assert_eq!(
                sim.any_living_home_within(tx, ty, dist),
                brute(&sim, tx, ty, dist),
                "{tx},{ty},{dist}"
            );
        }
        sim.organisms[0].home_x = 700.0;
        sim.organisms[1].home_x = 700.0;
        sim.settlements.home_spots_ok = false;
        assert!(!sim.any_living_home_within(10, 10, 90));
        assert!(sim.any_living_home_within(700, 10, 5));
    }

    #[test]
    fn a_fork_drops_packed_homes_and_keeps_the_hot_columns() {
        let mut sim = Simulation::new_blank(3);
        sim.organisms.push(person("founder", (10.0, 10.0), true));
        sim.organisms[0].x = 10.0;
        sim.organisms[0].y = 10.0;
        sim.organisms[0].age = 2000;
        sim.organism_columns.sync_from(&sim.organisms);
        assert!(sim.any_living_home_within(10, 10, 5));
        assert!(sim.settlements.home_spots_ok);
        sim.fork_new_tribe(0, 220, 180);
        assert!(!sim.settlements.home_spots_ok);
        assert_eq!(sim.organism_columns.lineage[0], sim.organisms[0].lineage_id);
        assert!(sim.any_living_home_within(220, 180, 5));
        assert!(!sim.any_living_home_within(10, 10, 5));
    }

    #[test]
    fn a_tribe_that_breaks_away_keeps_its_parents_era_and_time_in_it() {
        use crate::sim::tribes::eras::Era;

        let mut sim = Simulation::new_blank(3);
        sim.organisms.push(person("founder", (10.0, 10.0), true));
        sim.organisms[0].age = 2000;
        sim.organism_columns.sync_from(&sim.organisms);
        let parent = sim.organisms[0].lineage_id;
        sim.tick_count = 9_000;
        sim.tribes.lineage_eras.insert(parent, Era::Iron);
        sim.tribes.lineage_era_since.insert(parent, 7_000);

        sim.fork_new_tribe(0, 220, 180);

        let child = sim.organisms[0].lineage_id;
        assert_ne!(child, parent);
        assert_eq!(sim.tribes.lineage_eras.get(&child), Some(&Era::Iron));
        assert_eq!(sim.tribes.lineage_era_since.get(&child), Some(&7_000));
    }
}
