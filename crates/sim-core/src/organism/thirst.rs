//! Which water people drink. Every way of choosing a drink asks here: clean water first, if they see or
//! know any they can walk to before thirst harms them, and foul water when there is none.

use super::choose_action::THIRST_PER_TICK;
use super::organism::Organism;
use crate::hashing::FxHashMap;
use crate::world::{grid::WorldGrid, tiles::Tile};

/// How far they see water, and how far they walk to clean water they know of, in tiles.
pub(crate) const WATER_LOOK: i32 = 14;
pub(crate) const WATER_WALK: i32 = 24;
/// Thirsty enough to drink water that tastes foul.
pub(crate) const THIRSTY: f32 = 0.55;

impl Organism {
    /// Could walk this far twice over, detours and all, on the water still in them.
    pub(crate) fn has_time_to_walk(&self, steps: i32) -> bool {
        2.0 * (steps as f32 * 1.5 + 30.0) <= self.hydration / THIRST_PER_TICK
    }

    fn steps_to(&self, (x, y): (i32, i32)) -> i32 {
        (x - self.x as i32).abs() + (y - self.y as i32).abs()
    }

    /// Water at `t` they could set off for: no way there has just failed, and nothing bad happened there.
    pub(crate) fn may_fetch(&self, t: (i32, i32)) -> bool {
        !self.route.borrow().recently_blocked(t)
            && self.danger_memory.get(&t).copied().unwrap_or_default() < 0.45
    }

    /// The nearest clean water in reach: in sight, else remembered, else the water by their home.
    pub(crate) fn clean_water(&self, grid: &WorldGrid) -> Option<(i32, i32)> {
        let fit = |t: (i32, i32)| {
            self.may_fetch(t) && self.has_time_to_walk(self.steps_to(t)) && grid.clean_drink(t)
        };
        let walk = |t: (i32, i32)| (WATER_LOOK + 1..=WATER_WALK).contains(&self.steps_to(t)) && fit(t);
        [Tile::Water, Tile::Ice]
            .into_iter()
            .filter_map(|tile| self.nearest_visible_where(grid, tile, WATER_LOOK, fit))
            .min_by_key(|&t| self.steps_to(t))
            .or_else(|| {
                let urgency = (THIRSTY - self.hydration) / THIRSTY;
                let (memory, danger) = (&self.water_memory, &self.danger_memory);
                Self::best_remembered_where(memory, self.x, self.y, danger, urgency, walk)
            })
            .or_else(|| self.routine.and_then(|r| r.water).filter(|&t| walk(t)))
    }

    /// The water they drink from where they stand, if they drink here at all. Nobody drinks foul water
    /// unless they are thirsty and there is no clean water in reach.
    pub(crate) fn drinks_here(&self, grid: &WorldGrid) -> Option<(i32, i32)> {
        let source = grid.drink_at(self.x as i32, self.y as i32)?;
        let drinks = !grid.looks_foul(source.0, source.1)
            || (self.hydration < THIRSTY && self.clean_water(grid).is_none());
        drinks.then_some(source)
    }

    /// The best remembered water that is `usable`, a clean source before any other.
    pub(crate) fn known_water(
        &self,
        grid: &WorldGrid,
        danger: &FxHashMap<(i32, i32), f32>,
        urgency: f32,
        usable: impl Fn((i32, i32)) -> bool,
    ) -> Option<(i32, i32)> {
        let best = |fit: &dyn Fn((i32, i32)) -> bool| {
            Self::best_remembered_where(&self.water_memory, self.x, self.y, danger, urgency, fit)
        };
        grid.has_foul_water()
            .then(|| best(&|t| usable(t) && grid.clean_drink(t)))
            .flatten()
            .or_else(|| best(&|_| true).filter(|&t| usable(t)))
            .or_else(|| grid.has_foul_water().then(|| best(&usable)).flatten())
    }
}
