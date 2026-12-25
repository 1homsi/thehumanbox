//! Each tribe's own history, for its card: raids and wars, ages reached, famines, arrivals and splits,
//! crafts learned, and leaders lost, each with the place it happened.
//!
//! This is for the player to read. No part of the world reads it, and it is not in the save, so a loaded
//! game starts the history afresh. Every entry is written where the world already decides the event.

use super::customs::Traditions;
use super::ports::*;
use std::collections::{BTreeMap, VecDeque};

/// Entries kept for each tribe; the oldest go first.
pub const KEEP_PER_TRIBE: usize = 40;
/// Tribes that keep a history at once; the one whose last entry is oldest goes first.
pub const KEEP_TRIBES: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct ChronicleEntry {
    pub tick: u64,
    /// `raid`, `war`, `era`, `famine`, `arrival`, `split`, `craft`, `leader_died` or `extinct`.
    pub kind: &'static str,
    /// The other tribe in a raid, war or split.
    pub other: Option<String>,
    /// An era, craft or leader's name, where the kind has one. For `extinct`, the death cause the sim recorded
    /// for the tribe's last member (`old_age`, `starvation`, `war`, ...), when it has one.
    pub word: Option<String>,
    /// Where it happened, in tiles.
    pub place: Option<(i32, i32)>,
}

#[derive(Clone, Debug, Default)]
pub struct TribeChronicle {
    by_tribe: BTreeMap<String, VecDeque<ChronicleEntry>>,
}

impl TribeChronicle {
    pub fn record(&mut self, lineage: &str, entry: ChronicleEntry) {
        if !self.by_tribe.contains_key(lineage) && self.by_tribe.len() >= KEEP_TRIBES {
            let quietest = self
                .by_tribe
                .iter()
                .min_by_key(|(_, entries)| entries.back().map_or(0, |e| e.tick))
                .map(|(lid, _)| lid.clone());
            if let Some(lid) = quietest {
                self.by_tribe.remove(&lid);
            }
        }
        let entries = self.by_tribe.entry(lineage.to_string()).or_default();
        entries.push_back(entry);
        while entries.len() > KEEP_PER_TRIBE {
            entries.pop_front();
        }
    }

    /// Every tribe's history, oldest entry first.
    pub fn tribes(&self) -> impl Iterator<Item = (&str, &VecDeque<ChronicleEntry>)> {
        self.by_tribe.iter().map(|(lid, entries)| (lid.as_str(), entries))
    }
}

pub(crate) trait Chronicles: World {
    /// Writes one entry into a tribe's history. An empty lineage id is no tribe, so nothing is written.
    fn chronicle(
        &mut self,
        lineage: &str,
        kind: &'static str,
        other: Option<&str>,
        word: Option<&str>,
        place: Option<(i32, i32)>,
    ) {
        if lineage.is_empty() {
            return;
        }
        let entry = ChronicleEntry {
            tick: self.now(),
            kind,
            other: other.map(str::to_string),
            word: word.map(str::to_string),
            place,
        };
        self.tribes_mut().tribe_chronicle.record(lineage, entry);
    }

    /// Where a tribe's home was first found, for entries that happen to the tribe as a whole.
    fn chronicle_home(&self, lineage: &str) -> Option<(i32, i32)> {
        self.tribes().lineage_homes.get(lineage).map(|h| (h[0], h[1]))
    }

    /// Leaders a battle just killed get a `leader_died` entry. Battle deaths skip the mortality phase that
    /// writes it for other deaths. `standing` is who was alive before the battles were fought.
    fn record_fallen_leaders(&mut self, standing: &[bool]) {
        let fallen: Vec<(String, String, (i32, i32))> = self
            .people()
            .iter()
            .zip(standing)
            .filter(|(o, &was)| was && !o.alive() && o.office().is_leader())
            .map(|(o, _)| {
                (
                    o.lineage_id().to_string(),
                    o.name().to_string(),
                    (o.x().round() as i32, o.y().round() as i32),
                )
            })
            .collect();
        for (lineage, name, place) in fallen {
            self.chronicle(&lineage, "leader_died", None, Some(&name), Some(place));
        }
    }

    /// A tribe whose last living member has just died. Its history gets an `extinct` entry at the place that
    /// member died, with the death cause the sim recorded for them. The member who died last is the one whose
    /// life log has the latest death.
    fn record_extinction(&mut self, lineage: &str) {
        let last = self
            .people()
            .iter()
            .filter(|o| !o.alive() && o.lineage_id() == lineage)
            .max_by_key(|o| o.death_tick().unwrap_or(0));
        let (cause, place) = match last {
            Some(o) => (
                (!o.death_cause().is_empty()).then(|| o.death_cause().replace(' ', "_")),
                Some((o.x().round() as i32, o.y().round() as i32)),
            ),
            None => (None, None),
        };
        self.chronicle(lineage, "extinct", None, cause.as_deref(), place);
        self.forget_customs(lineage);
    }

    /// A battle that has just begun: each side's history names the other and the place.
    fn chronicle_battle(&mut self, battle: &Battle) {
        let kind = if battle.raid { "raid" } else { "war" };
        let place = Some(battle.location);
        for a in battle.attackers {
            for d in battle.defenders {
                self.chronicle(a, kind, Some(d), None, place);
                self.chronicle(d, kind, Some(a), None, place);
            }
        }
    }
}
impl<T: World> Chronicles for T {}

#[cfg(test)]
#[path = "tribe_chronicle_tests.rs"]
mod tests;
