//! What people do about the water: they raise the banks where it has come over, and build their homes
//! where it has not.

use super::*;
use std::collections::BTreeMap;

const MAX_DYKES: usize = 1500;
/// A dyke nobody mends is worn away in eight years.
const DYKE_LASTS: u64 = 8 * crate::sim::cosmos::YEAR_LENGTH_TICKS;
/// How far someone with a stone goes to lay it on the bank.
const DYKE_REACH: i32 = 6;
/// Most cells of bank one tribe raises in a day.
const DYKES_A_DAY: u32 = 4;

/// Open land at the water's edge.
pub(crate) fn is_bank(grid: &impl Ground, x: i32, y: i32) -> bool {
    soft(grid.get(x, y))
        && SIDES
            .iter()
            .any(|&(dx, dy)| grid.get(x + dx, y + dy) == Tile::Water)
}

pub(crate) trait Banks: World {
    /// Raises the bank at (x, y). False when it is already raised, or is no bank.
    fn raise_dyke(&mut self, x: i32, y: i32) -> bool {
        if !is_bank(self.land(), x, y) || self.state().waters.dykes.len() >= MAX_DYKES {
            return false;
        }
        let at = [x, y];
        let Err(slot) = self.state().waters.dykes.binary_search_by_key(&at, |d| d.at) else {
            return false;
        };
        let tick = self.now();
        self.state_mut().waters.dykes.insert(slot, Dyke { at, tick });
        self.state_mut().waters.stats.dykes_raised += 1;
        true
    }

    /// Once a day, people carrying stone lay it along the banks the river has come over.
    fn raise_dykes(&mut self) {
        let now = self.now();
        self.state_mut()
            .waters
            .dykes
            .retain(|d| now.saturating_sub(d.tick) <= DYKE_LASTS);
        if self.state().waters.high_water.is_empty() || self.state().weather.kind == 2 {
            return;
        }
        let mut today: BTreeMap<crate::intern::Sym, u32> = BTreeMap::new();
        for i in 0..self.people().len() {
            let o = &self.people()[i];
            if !o.alive()
                || o.stone() == 0
                || o.energy() < 0.5
                || o.health() < 0.5
                || !o.adult()
                || today.get(&o.lineage_id()).is_some_and(|&n| n >= DYKES_A_DAY)
            {
                continue;
            }
            let (x, y, tribe) = (o.x() as i32, o.y() as i32, o.lineage_id());
            let bank = (-DYKE_REACH..=DYKE_REACH)
                .flat_map(|dx| (-DYKE_REACH..=DYKE_REACH).map(move |dy| (x + dx, y + dy)))
                .filter(|&(bx, by)| {
                    self.state().waters.flooded_since(bx, by).is_some()
                        && !self.state().waters.dyke_at(bx, by)
                        && is_bank(self.land(), bx, by)
                })
                .min_by_key(|&(bx, by)| ((bx - x).abs().max((by - y).abs()), bx, by));
            let Some((bx, by)) = bank else {
                continue;
            };
            if !self.raise_dyke(bx, by) {
                continue;
            }
            *today.entry(tribe).or_default() += 1;
            let o = &mut self.people_mut()[i];
            o.set_stone(o.stone() - 1);
            o.set_energy(o.energy() - 0.04);
            o.discover("levee");
            o.think("raising the bank against the river", now);
        }
    }

    /// True where people know better than to build: ground a flood covered within living memory.
    fn flood_ground(&self, kind: BuildingKind, shore: bool, size: (u8, u8), x: i32, y: i32) -> bool {
        if self.state().waters.high_water.is_empty() || shore {
            return false;
        }
        if matches!(
            kind,
            BuildingKind::Bridge | BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Aqueduct
        ) {
            return false;
        }
        let (w, h) = size;
        (y..y + i32::from(h))
            .any(|ty| (x..x + i32::from(w)).any(|tx| self.state().waters.flooded_since(tx, ty).is_some()))
    }
}
