//! The gods can raise someone who has only just died. It is the surest way
//! to save a tribe's last mother, and it has to be earned by haste and
//! restraint: only the dead of the last season answer the call, nobody
//! whose time simply ran out, and a tribe is raised for only once a season.

use super::ports::*;
use crate::math::DetMath;

/// How long after dying someone can still be raised.
pub const REVIVE_WINDOW: u64 = 3_000;
/// Ticks before the same tribe can be raised for again.
pub const REVIVE_COOLDOWN: u64 = 3_000;
/// How far from the point the dead may lie, in tiles.
const REACH: f32 = 4.0;

pub(crate) trait ReviveRules: World + super::prayers::PrayersRules {
    /// The nearest person within reach who died so lately that they can still be raised.
    fn fallen_near(&self, x: f32, y: f32) -> Option<usize> {
        let now = self.now();
        self.fallen()
            .filter(|(_, died)| now.saturating_sub(*died) <= REVIVE_WINDOW)
            .filter_map(|(id, _)| {
                self.people().iter().position(|o| &o.id() == id).filter(|&i| {
                    let o = &self.people()[i];
                    !o.alive() && (o.max_age() == 0 || o.age() < o.max_age())
                })
            })
            .map(|i| (i, (self.people()[i].x() - x).det_hypot(self.people()[i].y() - y)))
            .filter(|&(_, d)| d <= REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Raise the nearest person who died within the window and the reach.
    /// False when there is no one to raise, or the tribe was raised for lately.
    fn revive_near(&mut self, x: f32, y: f32) -> bool {
        let now = self.now();
        let Some(i) = self.fallen_near(x, y) else {
            self.report("none_dead", 0, None);
            return false;
        };
        let lineage = self.people()[i].lineage_id();
        if self
            .divine()
            .revive_cooldown
            .get(lineage.as_str())
            .is_some_and(|&t| now.saturating_sub(t) < REVIVE_COOLDOWN)
        {
            self.report("revive_cooldown", 0, None);
            return false;
        }
        let o = &mut self.people_mut()[i];
        o.revive();
        o.set_health(0.6);
        o.set_energy(o.energy().max(0.6));
        o.set_hydration(o.hydration().max(0.6));
        o.clear_infection();
        o.set_fear_level(0.0);
        o.think("returned from death by the gods", now);
        let name = o.name().to_owned();
        let id = o.id();
        self.returned(id);
        self.divine_mut().revive_cooldown.insert(lineage.to_string(), now);
        // They will tell of it for generations, but it is the faith they had that paid for it (see `favours`).
        self.adjust_faith(&lineage, 0, "revived");
        let tribe = self
            .name_of(lineage.as_str())
            .unwrap_or_else(|| "a tribe".to_string());
        self.event(
            "answered",
            &tribe,
            &format!("{name} was raised from the dead by the gods"),
        );
        self.report("revived", 1, Some(name.as_str()));
        true
    }
}

#[cfg(test)]
#[path = "revive_tests.rs"]
mod tests;
