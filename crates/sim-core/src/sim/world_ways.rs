//! The ways of this world: when each kind of work goes well. In one world the fish bite at first light and in
//! another late in the day; here rain drives the game into the open, there it washes out every track. Each world
//! has its own, set by its seed, and nobody in it is told. People find them out by working, by watching, and from
//! those who found out before them (see `organism::insight`), and plan their days by what they believe.
//!
//! The good and the bad of it balance over a day and a year, so a people who know nothing of it live as they
//! always did, and a people who know it live better.

use crate::organism::insight::When;
use crate::organism::skills::Skill;
use crate::sim::cosmos::DAY_LENGTH;

/// How much the hour or the rain changes the odds of a try, and how much the season does.
const BY_THE_DAY: f32 = 0.45;
const BY_THE_SEASON: f32 = 0.3;

const SEASONS: [When; 4] = [When::Abundance, When::Decline, When::Scarcity, When::Recovery];

/// The work the ways of the world bear on.
pub const WORK: [Skill; 5] = [
    Skill::Fishing,
    Skill::Foraging,
    Skill::Hunting,
    Skill::Woodcutting,
    Skill::Quarrying,
];

fn roll(seed: u64, skill: Skill, salt: u64) -> u64 {
    let mut z = seed
        ^ (skill as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// How much better (above nothing) or worse than usual `skill` goes at `when` in the world of `seed`.
pub fn way_of(seed: u64, skill: Skill, when: When) -> f32 {
    if !WORK.contains(&skill) {
        return 0.0;
    }
    let daily = roll(seed, skill, 1) % 6;
    let sign = |up: bool| if up { 1.0 } else { -1.0 };
    match when {
        When::Morning if daily < 4 => BY_THE_DAY * sign(daily < 2),
        When::Afternoon if daily < 4 => BY_THE_DAY * sign(daily >= 2),
        When::Rain if daily >= 4 => BY_THE_DAY * sign(daily == 4),
        _ => {
            let best = (roll(seed, skill, 2) % 4) as usize;
            match SEASONS.iter().position(|&s| s == when) {
                Some(at) if at == best => BY_THE_SEASON,
                Some(at) if at == (best + 2) % 4 => -BY_THE_SEASON,
                _ => 0.0,
            }
        }
    }
}

/// The odds of a try at `skill` in these circumstances, for someone whose odds are otherwise `usual`. The shift is as
/// large up as down whatever their skill, so nobody loses by it over a day; a master depends on the hour the least.
pub(crate) fn odds(seed: u64, skill: Skill, now: &[When], usual: f32) -> f32 {
    let shift: f32 = now.iter().map(|&w| way_of(seed, skill, w)).sum();
    (usual + shift.clamp(-1.0, 1.0) * usual.min(1.0 - usual)).clamp(0.0, 1.0)
}

/// The hour, the weather and the season, as far as they bear on work.
pub(crate) fn circumstances(tick: u64, raining: bool, season: &str) -> Vec<When> {
    let mut now = Vec::with_capacity(3);
    match (tick % DAY_LENGTH) as f32 / DAY_LENGTH as f32 {
        hour if hour < 0.37 => now.push(When::Morning),
        hour if hour < 0.7 => now.push(When::Afternoon),
        _ => {}
    }
    if raining {
        now.push(When::Rain);
    }
    now.extend(SEASONS.into_iter().find(|s| s.tag() == season));
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_world_has_its_own_ways_and_they_balance() {
        let ways = |seed: u64| -> Vec<f32> {
            let when = [When::Morning, When::Afternoon, When::Rain];
            WORK.into_iter()
                .flat_map(|s| when.into_iter().chain(SEASONS).map(move |w| way_of(seed, s, w)))
                .collect()
        };
        assert_eq!(ways(7), ways(7));
        assert_ne!(ways(7), ways(8));
        for seed in 0..50 {
            for skill in WORK {
                let day = way_of(seed, skill, When::Morning) + way_of(seed, skill, When::Afternoon);
                let year: f32 = SEASONS.into_iter().map(|s| way_of(seed, skill, s)).sum();
                assert_eq!((day, year), (0.0, 0.0), "seed {seed} {skill:?}");
            }
            assert_eq!(way_of(seed, Skill::Healing, When::Morning), 0.0);
        }
    }

    #[test]
    fn the_shift_in_the_odds_balances_at_every_skill() {
        for usual in [0.12, 0.5, 0.9, 1.0] {
            let at = |when| odds(7, Skill::Fishing, &[when], usual);
            let mean = (at(When::Morning) + at(When::Afternoon)) / 2.0;
            assert!((mean - usual).abs() < 1e-6, "{usual}: {mean}");
        }
    }

    #[test]
    fn the_hour_the_rain_and_the_season_are_what_counts() {
        let now = circumstances(DAY_LENGTH / 5, true, "decline");
        assert_eq!(now, [When::Morning, When::Rain, When::Decline]);
        assert_eq!(circumstances(DAY_LENGTH - 1, false, "?"), []);
    }
}
