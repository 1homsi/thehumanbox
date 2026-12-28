use super::*;

pub const SAVE_SCHEMA_VERSION: u32 = 7;

pub const COMMAND_FOCUS_TICKS: u64 = 150;

/// Whether a system that runs every `period` ticks runs on `tick`, at `phase` in its cycle. The heavy periodic
/// systems each take their own phase: on round periods (240, 600, 1200) they all fell on the same ticks, and a
/// late world's every-1200th tick ran them together at three to four times an ordinary tick's cost, a stall
/// the player saw as everyone freezing at once. The phases below never coincide with each other or with a
/// multiple of ten, where the light periodic systems run.
pub(crate) fn on_beat(tick: u64, period: u64, phase: u64) -> bool {
    crate::sim::beat::lands(tick, period, phase)
}

/// Phase of the era and water-depletion pass (every 600 ticks). Baseline discoveries stay on the multiples.
pub(crate) const ERAS_PHASE: u64 = 151;
/// Phase of village sowing (every `SOW_STEP`, 600 ticks).
pub(crate) const SOW_PHASE: u64 = 433;
/// Phase of the construction pass (every 240 ticks).
pub(crate) const CONSTRUCT_PHASE: u64 = 97;
/// Phase of sending out carts (every `CART_STEP`, 120 ticks).
pub(crate) const CART_PHASE: u64 = 59;
/// Phase of the colonisation check (every 400 ticks).
pub(crate) const COLONY_PHASE: u64 = 211;

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StoryEntry {
    pub tick: u64,
    pub org_name: String,
    pub lineage_id: String,
    pub story: String,
}

pub struct PendingMemoryFlush {
    pub org_id: String,
    pub org_name: String,
    pub lineage_id: String,
    pub flushed_tick: u64,
    pub memories: Vec<crate::organism::memory::MemoryEntry>,
}

impl PendingMemoryFlush {
    pub const KEEP: usize = 8;

    pub fn of(o: &crate::organism::organism::Organism, tick: u64) -> Option<Self> {
        (!o.memories.is_empty()).then(|| PendingMemoryFlush {
            org_id: o.id.to_string(),
            org_name: o.name.clone(),
            lineage_id: o.lineage_id.to_string(),
            flushed_tick: tick,
            memories: o.memories.top(Self::KEEP).into_iter().cloned().collect(),
        })
    }
}

pub use crate::sim::nature::world_events::Event;

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    pub births: u64,
    pub deaths_old_age: u64,
    pub deaths_starvation: u64,
    pub deaths_dehydration: u64,
    pub deaths_sickness: u64,
    pub deaths_combat: u64,
    /// Killed by wolves, bears or monsters.
    pub deaths_beasts: u64,
    pub deaths_drowning: u64,
    pub deaths_fire: u64,
    /// Earthquakes, meteors, floods, storms, volcanoes, collapsing roofs.
    pub deaths_disaster: u64,
    pub sickness_events: u64,
    pub alliances_formed: u64,
    pub challenges_total: u64,
    pub gifts_total: u64,
    #[serde(skip)]
    pub tribe_gifts: Vec<(String, String)>,
    #[serde(skip)]
    pub tribe_quarrels: Vec<(String, String)>,
    pub droughts: u64,
    pub outbreaks: u64,
    #[serde(default)]
    pub era_history: VecDeque<EraEntry>,
    /// Births and deaths in each year of the calendar (index 0 is the first
    /// year), for the stats panel. Counted where `births` and the death
    /// causes are counted; they never change what happens in the world.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub births_by_year: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deaths_by_year: Vec<u32>,
    /// The average wealth gap across the tribes (their Gini, see
    /// `civ/society/inequality.rs`), sampled once at the start of each year.
    /// Zero in a year with no tribe big enough to measure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wealth_gap_by_year: Vec<f32>,
    /// Everyone who ever died of old age, long after the world has forgotten most of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_lives: Option<LongLives>,
}

/// How long people live who die of old age, in ticks.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LongLives {
    pub deaths: u64,
    pub total_age: u64,
    /// The longest life of all, and whose it was.
    pub longest: u32,
    pub name: String,
    pub lineage_id: String,
}

impl History {
    pub fn record_long_life(&mut self, name: &str, lineage: &str, age: u32) {
        let lives = self.long_lives.get_or_insert_default();
        lives.deaths += 1;
        lives.total_age += u64::from(age);
        if age > lives.longest {
            (lives.longest, lives.name, lives.lineage_id) = (age, name.to_string(), lineage.to_string());
        }
    }

    /// Counts a birth in the year `tick` falls in.
    pub fn record_birth(&mut self, tick: u64) {
        bump_year(&mut self.births_by_year, tick);
    }

    /// Counts a death in the year `tick` falls in.
    pub fn record_death(&mut self, tick: u64) {
        bump_year(&mut self.deaths_by_year, tick);
    }

    /// Stores the wealth gap sampled at the start of the year `tick` falls in.
    pub fn record_wealth_gap(&mut self, tick: u64, gap: f32) {
        let year = (tick / crate::sim::cosmos::YEAR_LENGTH_TICKS) as usize;
        if self.wealth_gap_by_year.len() <= year {
            self.wealth_gap_by_year.resize(year + 1, 0.0);
        }
        self.wealth_gap_by_year[year] = gap;
    }
}

fn bump_year(years: &mut Vec<u32>, tick: u64) {
    let year = (tick / crate::sim::cosmos::YEAR_LENGTH_TICKS) as usize;
    if years.len() <= year {
        years.resize(year + 1, 0);
    }
    years[year] = years[year].saturating_add(1);
}

pub use crate::sim::tribes::{StrategyCampaignRecord, StrategyObjective};
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct EraEntry {
    pub tick: u64,
    pub era: String,
}

#[cfg(test)]
mod history_year_tests {
    use super::*;
    use crate::sim::cosmos::YEAR_LENGTH_TICKS;

    #[test]
    fn the_longest_life_is_remembered() {
        let mut h = History::default();
        for (name, age) in [("Ara", 40), ("Bo", 90), ("Cy", 50)] {
            h.record_long_life(name, "river", age);
        }
        let lives = h.long_lives.unwrap();
        assert_eq!(
            (lives.deaths, lives.total_age, lives.longest, lives.name.as_str()),
            (3, 180, 90, "Bo")
        );
    }

    #[test]
    fn births_and_deaths_are_counted_in_the_year_they_happen() {
        let mut h = History::default();
        h.record_birth(0);
        h.record_birth(YEAR_LENGTH_TICKS - 1);
        h.record_birth(YEAR_LENGTH_TICKS);
        h.record_death(3 * YEAR_LENGTH_TICKS + 5);
        assert_eq!(h.births_by_year, vec![2, 1]);
        assert_eq!(h.deaths_by_year, vec![0, 0, 0, 1]);
    }
}

#[cfg(test)]
mod wealth_gap_year_tests {
    use super::*;
    use crate::sim::cosmos::YEAR_LENGTH_TICKS;

    #[test]
    fn the_gap_is_stored_against_the_year_it_was_sampled_in() {
        let mut h = History::default();
        h.record_wealth_gap(0, 0.2);
        h.record_wealth_gap(2 * YEAR_LENGTH_TICKS, 0.6);
        assert_eq!(h.wealth_gap_by_year, vec![0.2, 0.0, 0.6]);
    }

    #[test]
    fn a_run_samples_one_gap_per_year_within_range() {
        // The gap is sampled on the tick a year begins, so the run steps across two year boundaries
        // rather than living through two years (which took minutes).
        let mut sim = Simulation::new(42);
        sim.tick_n(1_000);
        for year in 1..=2 {
            sim.tick_count = year * YEAR_LENGTH_TICKS - 5;
            sim.tick_n(10);
        }
        assert_eq!(sim.history.wealth_gap_by_year.len(), 3);
        for g in &sim.history.wealth_gap_by_year {
            assert!((0.0..=1.0).contains(g), "gap {g} is a Gini in range");
        }
    }
}
