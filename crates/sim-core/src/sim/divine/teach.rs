//! The gods can teach a tribe the next secret it lacks for its next age. The
//! card already says what a tribe still has to learn; this lets the player
//! act on it, at the price of waiting: a tribe cannot be taught again for
//! a season, so the gods cannot simply hand it the ages.

use super::ports::*;
use super::prayers::PrayerKind;

/// Ticks before the same tribe can be taught again.
pub const TEACH_COOLDOWN: u64 = 3_000;

pub(crate) trait TeachRules: World + super::prayers::PrayersRules {
    /// The next discovery a tribe lacks for its next age, if any.
    fn next_missing_discovery(&self, lineage: &str) -> Option<&'static str> {
        self.requirements(lineage)?.iter().copied().find(|d| {
            !self
                .people()
                .iter()
                .any(|o| o.alive() && o.lineage_id() == lineage && o.knows(d))
        })
    }

    /// Teach every living member of a tribe its next missing secret. False
    /// when the tribe lacks nothing, was taught within the season, or has
    /// no one alive.
    fn teach_tribe(&mut self, lineage: &str) -> bool {
        let now = self.now();
        if self
            .divine()
            .teach_cooldown
            .get(lineage)
            .is_some_and(|&t| now.saturating_sub(t) < TEACH_COOLDOWN)
        {
            return false;
        }
        let Some(secret) = self.next_missing_discovery(lineage) else {
            return false;
        };
        let mut people = 0usize;
        let (mut sx, mut sy) = (0.0f32, 0.0f32);
        for o in self
            .people_mut()
            .iter_mut()
            .filter(|o| o.alive() && o.lineage_id() == lineage)
        {
            o.discover(secret);
            o.think("the gods taught us a secret", now);
            people += 1;
            sx += o.x();
            sy += o.y();
        }
        if people == 0 {
            return false;
        }
        self.divine_mut().teach_cooldown.insert(lineage.to_string(), now);
        let name = self.name_of(lineage).unwrap_or_else(|| "a tribe".to_string());
        self.event(
            "answered",
            &name,
            &format!(
                "were taught the secret of {} by the gods",
                secret.replace(['-', '_'], " ")
            ),
        );
        // A tribe that was praying for knowledge has been heard.
        self.answer_prayers(
            &[PrayerKind::Knowledge],
            Some((sx / people as f32, sy / people as f32)),
        );
        true
    }
}

#[cfg(test)]
#[path = "teach_tests.rs"]
mod tests;
