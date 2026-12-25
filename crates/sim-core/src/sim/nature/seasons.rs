//! The year has teeth. Wild food sprouts through spring and summer, thins
//! in autumn and dies back in winter; fresh food spoils in the pouch; the
//! cold drains the unsheltered; and crowded winter camps catch sickness.
//! A tribe that stores food, builds shelter and learns medicine (or has a
//! god who answers its prayers) comes through. One that doesn't, struggles.
use super::ports::*;
use crate::world::tiles::Tile;
use rand::RngExt;

/// Wild food changes in steps this many ticks apart.
pub const WILD_FOOD_STEP: u64 = 300;
/// Share of wild food that rots each step whatever the season.
const ROT: f32 = 0.02;
/// Share of wild food that withers in each winter step.
const WINTER_DIEBACK: f32 = 0.12;
/// Chance that a winter turns out hard.
pub const HARD_WINTER_CHANCE: f32 = 0.3;
/// Extra cold in a hard winter, in degrees.
const HARD_WINTER_CHILL: f32 = 8.0;

/// Most preserved provisions a person keeps for winter.
pub(crate) const PROVISIONS_CAP: u8 = 8;

pub(crate) fn preserve_meal(o: &mut impl Resident) -> bool {
    let stored = o.reserve();
    if !o.alive() || o.food() < 3 || stored >= PROVISIONS_CAP {
        return false;
    }
    o.set_food(o.food() - 1);
    o.store(stored + 1);
    true
}

/// In a lean season, open preserved stores for hungry neighbors. A donor
/// keeps two portions and helps at most one person on each round.
fn share_provisions<P: Resident>(people: &mut [P], tick: u64) {
    let reserve = |o: &P| o.reserve();
    let mut hungry: Vec<_> = people
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive() && o.energy() < 0.4 && o.food() == 0 && reserve(o) == 0)
        .map(|(i, _)| i)
        .collect();
    if hungry.is_empty() || !people.iter().any(|o| o.alive() && reserve(o) > 2) {
        return;
    }
    hungry.sort_by_key(|&i| ((people[i].energy() * 20.) as u32, people[i].can_teach(), i));
    let spatial = P::nearby(people, 8);
    let mut given = vec![false; people.len()];
    for i in hungry {
        let kid = &people[i];
        let here = (kid.x() as i32, kid.y() as i32);
        let donor = spatial
            .query(here.0, here.1, 6)
            .into_iter()
            .filter_map(|j| {
                let o = &people[j];
                if given[j] || !o.alive() || o.energy() < 0.55 || reserve(o) <= 2 {
                    return None;
                }
                let d = (here.0 - o.x() as i32).abs().max((here.1 - o.y() as i32).abs());
                if d > 6 {
                    return None;
                }
                let family = o.kin(kid);
                if !family && kid.lineage_id() != o.lineage_id() && !o.friend(kid.id()) {
                    return None;
                }
                Some((!family, d, std::cmp::Reverse(reserve(o)), j))
            })
            .min();
        let Some((_, _, _, j)) = donor else {
            continue;
        };
        given[j] = true;
        let left = reserve(&people[j]) - 1;
        people[j].store(left);
        let food = people[i].food() + 1;
        people[i].set_food(food);
        let id = people[j].id().to_string();
        let trust = people[i].trust(id);
        *trust = (*trust + 0.05).min(1.);
        people[j].think("sharing winter provisions", tick);
    }
}

/// Autumn is for laying food by: people move spare pouch food into
/// preserved winter stores, far more eagerly when the elders have foretold
/// a hard winter. Stores never spoil.
fn store_for_winter<M: Winter>(
    organisms: &mut [impl Resident],
    eager: bool,
    memories: &crate::hashing::FxHashMap<String, M>,
    tick: u64,
    rng: &mut impl rand::Rng,
) {
    for o in organisms.iter_mut().filter(|o| o.alive() && o.food() >= 3) {
        // A tribe that remembers a hungry winter lays food by as if warned.
        let memory = memories
            .get(o.lineage_id().as_str())
            .map_or(0.0, |m| m.strength());
        let remembering = memory >= M::REMEMBERED;
        let chance = if eager {
            0.8
        } else if remembering {
            0.25 + 0.55 * memory
        } else {
            0.25
        };
        let stored = o.reserve();
        if stored >= PROVISIONS_CAP || rng.random::<f32>() >= chance {
            continue;
        }
        preserve_meal(o);
        if eager {
            o.think("storing food for the hard winter", tick);
        } else if remembering {
            o.think("laying food by, remembering the hungry winter", tick);
        }
    }
}

/// Carried food spoils on this cadence.
pub const SPOIL_STEP: u64 = 600;

/// Fresh food carried in a pouch goes off. Pots slow it; salt or proper
/// preservation stops it. Stored winter provisions are already preserved.
fn spoil_carried_food(organisms: &mut [impl Resident]) {
    for o in organisms.iter_mut().filter(|o| o.alive() && o.food() > 2) {
        if o.knows("food_preservation") || o.knows("salt") || o.knows("salt_harvesting") {
            continue;
        }
        let spare = o.food() - 2;
        let spoiled = if o.knows("pottery") { spare / 8 } else { spare / 4 }.max(1);
        o.set_food(o.food() - spoiled.min(spare));
    }
}

/// How readily wild food sprouts in each season.
pub(crate) fn food_season(season: &str) -> f32 {
    match season {
        "abundance" => 1.6,
        "recovery" => 1.0,
        "decline" => 0.5,
        _ => 0.0,
    }
}

/// Degrees warmer or colder than a tile's usual temperature.
pub(crate) fn season_temperature(season: &str) -> f32 {
    match season {
        "abundance" => 3.0,
        "decline" => -4.0,
        "scarcity" => -12.0,
        _ => -2.0,
    }
}

/// How much a forager finds in each season.
pub(crate) fn forage_season(season: &str) -> f32 {
    match season {
        "abundance" => 1.0,
        "recovery" => 0.8,
        "decline" => 0.5,
        _ => 0.12,
    }
}

pub(crate) trait Seasons: World {
    /// Today's temperature offset: the season, and a hard winter's bite.
    fn season_temperature_now(&self) -> f32 {
        season_temperature(self.season()) + f32::from(self.warming().min(250)) / 100.
            - if self.state().hard_winter {
                HARD_WINTER_CHILL
            } else {
                0.0
            }
    }

    /// Each winter is foretold as autumn begins, giving tribes (and their
    /// gods) a season to prepare; the hard ones arrive as winter does.
    fn tick_winter_omen(&mut self) {
        use crate::sim::config::SEASON_LENGTH;
        for at in crate::sim::beat::ticks(self.now(), SEASON_LENGTH, 0) {
            match at / SEASON_LENGTH % 4 {
                1 => {
                    self.state_mut().hard_winter_ahead = self.rng().random::<f32>() < HARD_WINTER_CHANCE;
                    if self.state().hard_winter_ahead {
                        self.announce_winter(
                            "the elders fear a hard winter",
                            "\u{2744}\u{FE0F} The elders fear a hard winter.",
                        );
                    }
                }
                2 => {
                    self.state_mut().hard_winter = self.state().hard_winter_ahead;
                    self.state_mut().hard_winter_ahead = false;
                    if self.state().hard_winter {
                        self.announce_winter(
                            "a hard winter has come",
                            "\u{2744}\u{FE0F} A hard winter has come.",
                        );
                    }
                }
                3 => self.state_mut().hard_winter = false,
                _ => {}
            }
        }
    }

    fn announce_winter(&mut self, detail: &str, headline: &str) {
        let now = self.now();
        self.event(now, "weather", "the sky", detail);
        self.headline((self.now(), headline.to_string()));
    }

    fn tick_wild_food(&mut self) {
        self.tick_winter_omen();
        if self.season() == "scarcity" && crate::sim::beat::falls(self.now(), 150) {
            let tick = self.now();
            share_provisions(self.people_mut(), tick);
        }
        if self.now() > 0 && crate::sim::beat::falls(self.now(), WILD_FOOD_STEP) && self.season() == "decline"
        {
            let eager = self.state().hard_winter_ahead;
            let tick = self.now();
            let (people, memories, rng) = self.winter_stores();
            store_for_winter(people, eager, memories, tick, rng);
        }
        if self.now() > 0 && crate::sim::beat::falls(self.now(), SPOIL_STEP) {
            spoil_carried_food(self.people_mut());
            self.winter_sickness();
        }
        let (rot_every, rot_steps) = crate::sim::beat::sparse(WILD_FOOD_STEP);
        if !crate::sim::beat::falls(self.now(), rot_every) || self.now() == 0 {
            return;
        }
        let loss = match (self.season(), self.state().hard_winter) {
            ("scarcity", true) => WINTER_DIEBACK * 2.0,
            ("scarcity", false) => WINTER_DIEBACK,
            _ => ROT,
        };
        let loss = if rot_steps > 1 {
            1.0 - (0..rot_steps).fold(1.0f32, |kept, _| kept * (1.0 - loss))
        } else {
            loss
        };
        // A god's fields and orchards keep to their own season.
        for i in 0..WIDTH * HEIGHT {
            if self.land().tiles()[i] != Tile::Food as i8 || self.planted(i as u32) {
                continue;
            }
            if self.rng().random::<f32>() < loss {
                self.land_mut().tiles_mut()[i] = Tile::Grass as i8;
            }
        }
    }

    /// Crowded camps catch sickness in the cold months. Tribes that know
    /// medicine catch it less often.
    fn winter_sickness(&mut self) {
        let chance = match self.season() {
            "scarcity" if self.state().hard_winter => 0.35,
            "scarcity" => 0.22,
            "decline" => 0.06,
            _ => return,
        };
        let mut tribes: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
        for (i, o) in self.people().iter().enumerate() {
            if o.alive() && !o.lineage_id().is_empty() {
                tribes.entry(o.lineage_id().to_string()).or_default().push(i);
            }
        }
        let mut spatial = None;
        let mut camp = Vec::new();
        for (lineage, members) in tribes {
            if members.len() < 12 {
                continue;
            }
            // Keep one roll per lineage. Only look for a camp if the roll
            // could result in illness, even without medical knowledge.
            let roll = self.rng().random::<f32>();
            if roll >= chance {
                continue;
            }
            let index = spatial.get_or_insert_with(|| Self::Person::nearby(self.people(), 8));
            let day = (self.now() / SPOIL_STEP) as usize;
            // Rotate the starting resident so separate settlements get a turn.
            for offset in 0..members.len() {
                let center = &self.people()[members[(day + offset) % members.len()]];
                index.query_into(center.x() as i32, center.y() as i32, 6, &mut camp);
                camp.retain(|&i| {
                    let o = &self.people()[i];
                    o.lineage_id() == center.lineage_id()
                        && (o.x() - center.x()).abs() + (o.y() - center.y()).abs() <= 6.
                });
                if camp.len() >= 12 {
                    break;
                }
            }
            if camp.len() < 12 {
                continue;
            }
            camp.sort_unstable();
            let healers = camp
                .iter()
                .filter(|&&i| self.people()[i].knows("medicine"))
                .count() as f32
                / camp.len() as f32;
            if roll >= chance * (1.0 - healers * 0.6) {
                continue;
            }
            // The illness of the age: fever early on, flu once people
            // crowd into towns, influenza in the modern world.
            let era = self.age(&lineage);
            let illness = if era >= Era::Modern {
                "influenza"
            } else if era >= Era::Bronze {
                "flu"
            } else {
                "fever"
            };
            let sick = (camp.len() / 10).clamp(1, 4);
            let tick = self.now();
            let mut new_cases = 0;
            for k in 0..sick {
                let i = camp[(k * 7 + day) % camp.len()];
                let o = &mut self.people_mut()[i];
                if !o.catch(illness, tick) {
                    continue;
                }
                new_cases += 1;
                o.worsen_to(0.4);
                o.think("a fever came with the cold", tick);
            }
            if new_cases == 0 {
                continue;
            }
            let name = self.name(&lineage).unwrap_or_else(|| "a tribe".into());
            let now = self.now();
            self.event(now, "outbreak", &name, "fell sick in the cold");
        }
    }
}

#[cfg(test)]
#[path = "seasons_tests.rs"]
mod tests;
