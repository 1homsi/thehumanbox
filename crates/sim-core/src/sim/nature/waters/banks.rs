//! What people do about the water: they raise the banks where it has come over, and build their homes
//! where it has not.

use super::*;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use std::collections::BTreeMap;

const MAX_DYKES: usize = 1500;
/// A dyke nobody mends is worn away in eight years.
const DYKE_LASTS: u64 = 8 * crate::sim::cosmos::YEAR_LENGTH_TICKS;
/// How far someone with a stone goes to lay it on the bank.
const DYKE_REACH: i32 = 6;
/// Most cells of bank one tribe raises in a day.
const DYKES_A_DAY: u32 = 4;

/// Open land at the water's edge.
pub(crate) fn is_bank(grid: &WorldGrid, x: i32, y: i32) -> bool {
    soft(grid.get(x, y))
        && SIDES
            .iter()
            .any(|&(dx, dy)| grid.get(x + dx, y + dy) == Tile::Water)
}

impl Simulation {
    /// Raises the bank at (x, y). False when it is already raised, or is no bank.
    pub(crate) fn raise_dyke(&mut self, x: i32, y: i32) -> bool {
        if !is_bank(&self.grid, x, y) || self.nature.waters.dykes.len() >= MAX_DYKES {
            return false;
        }
        let at = [x, y];
        let Err(slot) = self.nature.waters.dykes.binary_search_by_key(&at, |d| d.at) else {
            return false;
        };
        let tick = self.tick_count;
        self.nature.waters.dykes.insert(slot, Dyke { at, tick });
        self.nature.waters.stats.dykes_raised += 1;
        true
    }

    /// Once a day, people carrying stone lay it along the banks the river has come over.
    pub(crate) fn raise_dykes(&mut self) {
        let now = self.tick_count;
        self.nature
            .waters
            .dykes
            .retain(|d| now.saturating_sub(d.tick) <= DYKE_LASTS);
        if self.nature.waters.high_water.is_empty() || self.nature.weather.kind == 2 {
            return;
        }
        let mut today: BTreeMap<crate::intern::Sym, u32> = BTreeMap::new();
        for i in 0..self.organisms.len() {
            let o = &self.organisms[i];
            if !o.alive
                || o.inv_stone == 0
                || o.energy < 0.5
                || o.health < 0.5
                || o.age_stage() != AgeStage::Adult
                || today.get(&o.lineage_id).is_some_and(|&n| n >= DYKES_A_DAY)
            {
                continue;
            }
            let (x, y, tribe) = (o.x as i32, o.y as i32, o.lineage_id);
            let bank = (-DYKE_REACH..=DYKE_REACH)
                .flat_map(|dx| (-DYKE_REACH..=DYKE_REACH).map(move |dy| (x + dx, y + dy)))
                .filter(|&(bx, by)| {
                    self.nature.waters.flooded_since(bx, by).is_some()
                        && !self.nature.waters.dyke_at(bx, by)
                        && is_bank(&self.grid, bx, by)
                })
                .min_by_key(|&(bx, by)| ((bx - x).abs().max((by - y).abs()), bx, by));
            let Some((bx, by)) = bank else {
                continue;
            };
            if !self.raise_dyke(bx, by) {
                continue;
            }
            *today.entry(tribe).or_default() += 1;
            let o = &mut self.organisms[i];
            o.inv_stone -= 1;
            o.energy -= 0.04;
            o.discover("levee");
            o.think("raising the bank against the river", now);
        }
    }

    /// True where people know better than to build: ground a flood covered within living memory.
    pub(crate) fn flood_ground(&self, kind: BuildingKind, x: i32, y: i32) -> bool {
        if self.nature.waters.high_water.is_empty() || kind.needs_shore() {
            return false;
        }
        if matches!(
            kind,
            BuildingKind::Bridge | BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Aqueduct
        ) {
            return false;
        }
        let (w, h) = kind.footprint();
        (y..y + i32::from(h))
            .any(|ty| (x..x + i32::from(w)).any(|tx| self.nature.waters.flooded_since(tx, ty).is_some()))
    }
}
