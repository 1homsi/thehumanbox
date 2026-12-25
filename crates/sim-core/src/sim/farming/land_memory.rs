use super::ports::*;
use serde::{Deserialize, Serialize};

use crate::hashing::{FxHashMap, FxHashSet};
use crate::sim::cosmos::DAY_LENGTH;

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

use crate::world::tiles::Tile;

pub const LAND_STEP: u64 = DAY_LENGTH;
const LAND_PHASE: u64 = DAY_LENGTH / 3;
const CLEAR_PEOPLE: usize = 5;
const CLEAR_REACH: i32 = 7;
const TIMBER_REACH: i32 = 9;
const CLEAR_PER_PASS: u32 = 2;
const TIMBER_PER_PASS: u32 = 3;
const CLEAR_CHANCE: f32 = 0.05;
const REGROW_TICKS: u64 = 8 * DAY_LENGTH;
const REGROW_CLEAR: i32 = 20;
const MAX_CLEARED: usize = 4096;
const RUIN_DAYS: [u64; 3] = [5, 20, 40];
const RUIN_REACH: i32 = 12;
pub const RESETTLE_REACH: i32 = 14;
const LIVED_IN: i32 = 8;
const MAX_RUINS: usize = 256;
const RUIN_MIN_AGE: u64 = 2 * DAY_LENGTH;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearedForest {
    pub at: [i32; 2],
    pub biome: u8,
    pub tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TownRuin {
    pub id: u32,
    pub lineage: String,
    pub name: String,
    pub center: [i32; 2],
    pub abandoned_tick: u64,
    pub role: TownRole,
}

impl TownRuin {
    pub fn stage(&self, now: u64) -> u8 {
        let days = now.saturating_sub(self.abandoned_tick) / DAY_LENGTH;
        RUIN_DAYS.iter().filter(|&&d| days >= d).count() as u8
    }

    pub fn stage_name(stage: u8) -> &'static str {
        match stage {
            0 => "empty",
            1 => "ruined",
            2 => "foundations",
            _ => "overgrown",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LandStats {
    pub forest_cleared: u32,
    pub forest_regrown: u32,
    pub belt_fields: u32,
    pub towns_abandoned: u32,
    pub ruins_resettled: u32,
    pub ruins_overgrown: u32,
    pub migrations: [u32; 2],
    pub refugees: u32,
    pub welcomed: u32,
    pub turned_away: u32,
    pub settled: u32,
    pub people_welcomed: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LandMemory {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<ClearedForest>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ruins: Vec<TownRuin>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub migrations: Vec<Migration>,
    pub next_migration: u32,
    /// Slow global response to industrial smoke, in hundredths of a degree.
    pub warming: u16,
    #[serde(skip)]
    pub stats: LandStats,
}

impl PartialEq for LandMemory {
    fn eq(&self, other: &Self) -> bool {
        self.cleared == other.cleared
            && self.ruins == other.ruins
            && self.migrations == other.migrations
            && self.next_migration == other.next_migration
            && self.warming == other.warming
    }
}

impl LandMemory {
    pub fn is_empty(&self) -> bool {
        self.cleared.is_empty()
            && self.ruins.is_empty()
            && self.migrations.is_empty()
            && self.next_migration == 0
            && self.warming == 0
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        let move_by = |p: &mut [i32; 2]| {
            p[0] += dx;
            p[1] += dy;
        };
        self.cleared.iter_mut().for_each(|c| move_by(&mut c.at));
        self.ruins.iter_mut().for_each(|r| move_by(&mut r.center));
        for m in &mut self.migrations {
            move_by(&mut m.from);
            move_by(&mut m.to);
            m.path.iter_mut().for_each(move_by);
        }
    }
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

pub(crate) fn tick_forests(sim: &mut impl Countryside) {
    let residents = sim.residents();
    let mut towns: Vec<(u32, [i32; 2], TownRole)> = sim
        .towns()
        .iter()
        .filter(|t| residents.get(&t.id()).copied().unwrap_or(0) >= CLEAR_PEOPLE)
        .map(|t| (t.id(), t.center(), t.role()))
        .collect();
    towns.sort_unstable_by_key(|t| t.0);
    let now = sim.tick();
    for (_, [cx, cy], role) in towns {
        let (reach, cap) = if role == TownRole::Timber {
            (TIMBER_REACH, TIMBER_PER_PASS)
        } else {
            (CLEAR_REACH, CLEAR_PER_PASS)
        };
        let mut cleared = 0;
        'scan: for dy in -reach..=reach {
            for dx in -reach..=reach {
                if cleared >= cap {
                    break 'scan;
                }
                let (x, y) = (cx + dx, cy + dy);
                if !Map::in_bounds(x, y) {
                    continue;
                }
                let biome = sim.soil().biome_at(x, y);
                if matches!(biome, Biome::Forest | Biome::Taiga | Biome::Jungle) && sim.roll() < CLEAR_CHANCE
                {
                    let i = Map::idx(x, y);
                    sim.soil_mut().change_biome(i, Biome::Grassland as u8);
                    sim.fields_mut().land.cleared.push(ClearedForest {
                        at: [x, y],
                        biome: biome as u8,
                        tick: now,
                    });
                    sim.fields_mut().land.stats.forest_cleared += 1;
                    cleared += 1;
                }
            }
        }
    }
    if sim.fields().land.cleared.len() > MAX_CLEARED {
        let extra = sim.fields().land.cleared.len() - MAX_CLEARED;
        sim.fields_mut().land.cleared.drain(..extra);
    }
}

fn covered_tiles(sim: &Turn<'_, impl Countryside>) -> FxHashSet<(i32, i32)> {
    let mut covered = FxHashSet::default();
    for b in sim.world.buildings() {
        let (w, h) = b.footprint();
        for dy in 0..i32::from(h) {
            for dx in 0..i32::from(w) {
                covered.insert((b.x() + dx, b.y() + dy));
            }
        }
    }
    for f in &sim.farming.farms {
        covered.insert((f.x, f.y));
    }
    covered
}

impl<W: Countryside> Turn<'_, W> {
    pub(crate) fn tick_land_memory(&mut self) {
        for _ in 0..crate::sim::beat::beats(self.tick_count, LAND_STEP, LAND_PHASE) {
            self.land_memory_day();
        }
    }

    fn land_memory_day(&mut self) {
        let emissions = self.world.emissions();
        // Approach the current emissions target over many seasons. Clean
        // technology allows the anomaly to decay on the same time scale.
        let target = (emissions * 4.).clamp(0., 250.) as u16;
        let old = self.farming.land.warming;
        self.farming.land.warming = if old < target {
            old + 1
        } else if old > target {
            old - 1
        } else {
            old
        };
        if old < 100 && self.farming.land.warming >= 100 {
            self.world.event(
                "milestone",
                "Climate",
                "industrial haze has warmed the seasons by one degree",
            );
        }
        self.survey_ruins();
        self.regrow_forests();
        self.age_ruins();
    }

    /// A scholar can recover the old town's name from its surviving foundations.
    /// The find remains in their life story even after the last stones disappear.
    fn survey_ruins(&mut self) {
        let now = self.tick_count;
        for ruin in &self.farming.land.ruins {
            if ruin.stage(now) != 2 {
                continue;
            }
            let Some(i) = self.world.people().iter().position(|o| {
                o.alive()
                    && o.specialty() == Some("scholar")
                    && chebyshev(ruin.center, [o.x() as i32, o.y() as i32]) <= 4
            }) else {
                continue;
            };
            let scholar = &mut self.world.people_mut()[i];
            let key = format!("survey:{}:{}", ruin.id, ruin.abandoned_tick);
            if !scholar.survey(key) {
                continue;
            }
            let story = format!(
                "traced the foundations of {} and recovered the town's name",
                ruin.name
            );
            scholar.read(0.03, 1.);
            scholar.learned(now, story.clone());
            scholar.think("reading the old stones", now);
            let who = scholar.name().to_owned();
            self.world.event("milestone", &who, &story);
        }
    }

    fn regrow_forests(&mut self) {
        if self.farming.land.cleared.is_empty() {
            return;
        }
        let now = self.tick_count;
        let centres: Vec<[i32; 2]> = self.world.towns().iter().map(|t| t.center()).collect();
        let covered = covered_tiles(self);
        let mut regrown = 0;
        let grid = self.world.soil_mut();
        self.farming.land.cleared.retain(|c| {
            if now.saturating_sub(c.tick) < REGROW_TICKS
                || centres.iter().any(|&t| chebyshev(t, c.at) <= REGROW_CLEAR)
            {
                return true;
            }
            let [x, y] = c.at;
            if !matches!(grid.get(x, y), Tile::Grass | Tile::Food | Tile::Snow) {
                return false;
            }
            if covered.contains(&(x, y)) || grid.road_at(x, y) != ROAD_NONE {
                return true;
            }
            grid.change_biome(Map::idx(x, y), c.biome);
            regrown += 1;
            false
        });
        self.farming.land.stats.forest_regrown += regrown;
    }

    pub(crate) fn note_abandoned_towns(&mut self, dropped: &[impl Village]) {
        let now = self.tick_count;
        for town in dropped {
            if !town.planned() || now.saturating_sub(town.founded_tick()) < RUIN_MIN_AGE {
                continue;
            }
            let name = self.world.tribe_name(&town.lineage());
            self.farming.land.ruins.push(TownRuin {
                id: town.id(),
                lineage: town.lineage().to_string(),
                name: name.clone(),
                center: town.center(),
                abandoned_tick: now,
                role: town.role(),
            });
            self.farming.land.stats.towns_abandoned += 1;
            let detail = format!("\u{1F3DA}\u{FE0F} A town of the {name} stands empty.");
            self.world.event("milestone", &name, &detail);
        }
        if self.farming.land.ruins.len() > MAX_RUINS {
            let extra = self.farming.land.ruins.len() - MAX_RUINS;
            self.farming.land.ruins.drain(..extra);
        }
    }

    pub(crate) fn resettle_ruin(&mut self, lineage: &str, at: [i32; 2]) -> Option<[i32; 2]> {
        let (i, _) = self
            .farming
            .land
            .ruins
            .iter()
            .enumerate()
            .map(|(i, r)| (i, (chebyshev(r.center, at), r.id)))
            .filter(|(_, (d, _))| *d <= RESETTLE_REACH)
            .min_by_key(|(_, key)| *key)?;
        let ruin = self.farming.land.ruins.remove(i);
        self.farming.land.stats.ruins_resettled += 1;
        let name = self.world.tribe_name(lineage);
        let detail = if ruin.lineage == lineage {
            format!("\u{1F3D7}\u{FE0F} The {name} came back to their old town and built it up again.")
        } else {
            format!(
                "\u{1F3D7}\u{FE0F} The {name} settled in the ruins of an old town of the {}.",
                ruin.name
            )
        };
        self.world.event("milestone", &name, &detail);
        Some(ruin.center)
    }

    fn age_ruins(&mut self) {
        if self.farming.land.ruins.is_empty() {
            return;
        }
        let now = self.tick_count;
        let lived_in: Vec<(String, [i32; 2])> = self
            .farming
            .land
            .ruins
            .iter()
            .filter_map(|r| {
                self.world
                    .towns()
                    .iter()
                    .filter(|t| chebyshev(t.center(), r.center) <= LIVED_IN)
                    .min_by_key(|t| (chebyshev(t.center(), r.center), t.id()))
                    .map(|t| (t.lineage().to_string(), r.center))
            })
            .collect();
        for (lineage, at) in lived_in {
            self.resettle_ruin(&lineage, at);
        }
        let living: FxHashSet<&str> = self
            .world
            .people()
            .iter()
            .filter(|o| o.alive())
            .map(|o| o.lineage_id().as_str())
            .collect();
        let mut gone: Vec<TownRuin> = Vec::new();
        self.farming.land.ruins.retain(|r| {
            if r.stage(now) >= 3 {
                gone.push(r.clone());
                false
            } else {
                true
            }
        });
        if gone.is_empty() {
            return;
        }
        let mut cleared: FxHashMap<usize, ()> = FxHashMap::default();
        for (i, b) in self.world.buildings().iter().enumerate() {
            let dead = b.owner().as_deref().is_none_or(|l| !living.contains(l));
            if b.ruined()
                && dead
                && gone
                    .iter()
                    .any(|r| chebyshev(r.center, [b.x(), b.y()]) <= RUIN_REACH)
            {
                cleared.insert(i, ());
            }
        }
        if !cleared.is_empty() {
            let mut i = 0;
            self.world.retain_buildings(|| {
                i += 1;
                !cleared.contains_key(&(i - 1))
            });
        }
        for r in gone {
            self.farming.land.stats.ruins_overgrown += 1;
            let detail = format!("\u{1F33F} Grass has grown over the old town of the {}.", r.name);
            self.world.event("life", &r.name, &detail);
        }
    }
}

#[cfg(test)]
#[path = "land_memory_tests.rs"]
mod tests;
