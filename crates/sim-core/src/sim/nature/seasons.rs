//! The year has teeth. Wild food sprouts through spring and summer, thins
//! in autumn and dies back in winter; fresh food spoils in the pouch; the
//! cold drains the unsheltered; and crowded winter camps catch sickness.
//! A tribe that stores food, builds shelter and learns medicine (or has a
//! god who answers its prayers) comes through. One that doesn't, struggles.
use crate::sim::simulation::Simulation;
use crate::world::{
    grid::{HEIGHT, WIDTH},
    tiles::Tile,
};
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

pub(crate) fn preserve_meal(o: &mut crate::organism::organism::Organism) -> bool {
    let stored = o.tools.get("winter_provisions").copied().unwrap_or(0);
    if !o.alive || o.inv_food < 3 || stored >= PROVISIONS_CAP {
        return false;
    }
    o.inv_food -= 1;
    o.tools.insert("winter_provisions".into(), stored + 1);
    true
}

/// In a lean season, open preserved stores for hungry neighbors. A donor
/// keeps two portions and helps at most one person on each round.
fn share_provisions(people: &mut [crate::organism::organism::Organism], tick: u64) {
    use crate::sim::people::lessons::close_kin;
    use crate::sim::spatial::SpatialIndex;
    let reserve =
        |o: &crate::organism::organism::Organism| o.tools.get("winter_provisions").copied().unwrap_or(0);
    let mut hungry: Vec<_> = people
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.energy < 0.4 && o.inv_food == 0 && reserve(o) == 0)
        .map(|(i, _)| i)
        .collect();
    if hungry.is_empty() || !people.iter().any(|o| o.alive && reserve(o) > 2) {
        return;
    }
    hungry.sort_by_key(|&i| {
        (
            (people[i].energy * 20.) as u32,
            people[i].age_stage().can_teach(),
            i,
        )
    });
    let spatial = SpatialIndex::build(people, 8);
    let mut given = vec![false; people.len()];
    for i in hungry {
        let kid = &people[i];
        let here = (kid.x as i32, kid.y as i32);
        let donor = spatial
            .query(here.0, here.1, 6)
            .into_iter()
            .filter_map(|j| {
                let o = &people[j];
                if given[j] || !o.alive || o.energy < 0.55 || reserve(o) <= 2 {
                    return None;
                }
                let d = (here.0 - o.x as i32).abs().max((here.1 - o.y as i32).abs());
                if d > 6 {
                    return None;
                }
                let family = close_kin(o, kid);
                if !family && kid.lineage_id != o.lineage_id && !o.friends.contains_key(kid.id.as_str()) {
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
        people[j].tools.insert("winter_provisions".into(), left);
        people[i].inv_food += 1;
        let id = people[j].id.to_string();
        let trust = people[i].org_trust.entry(id).or_default();
        *trust = (*trust + 0.05).min(1.);
        people[j].think("sharing winter provisions", tick);
    }
}

/// Autumn is for laying food by: people move spare pouch food into
/// preserved winter stores, far more eagerly when the elders have foretold
/// a hard winter. Stores never spoil.
fn store_for_winter(
    organisms: &mut [crate::organism::organism::Organism],
    eager: bool,
    memories: &crate::hashing::FxHashMap<String, crate::sim::tribes::hard_winters::WinterMemory>,
    tick: u64,
    rng: &mut impl rand::Rng,
) {
    use crate::sim::tribes::hard_winters::REMEMBERED;
    for o in organisms.iter_mut().filter(|o| o.alive && o.inv_food >= 3) {
        // A tribe that remembers a hungry winter lays food by as if warned.
        let memory = memories.get(o.lineage_id.as_str()).map_or(0.0, |m| m.strength);
        let remembering = memory >= REMEMBERED;
        let chance = if eager {
            0.8
        } else if remembering {
            0.25 + 0.55 * memory
        } else {
            0.25
        };
        let stored = o.tools.get("winter_provisions").copied().unwrap_or(0);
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
fn spoil_carried_food(organisms: &mut [crate::organism::organism::Organism]) {
    for o in organisms.iter_mut().filter(|o| o.alive && o.inv_food > 2) {
        let d = &o.discoveries;
        if d.contains("food_preservation") || d.contains("salt") || d.contains("salt_harvesting") {
            continue;
        }
        let spare = o.inv_food - 2;
        let spoiled = if d.contains("pottery") {
            spare / 8
        } else {
            spare / 4
        }
        .max(1);
        o.inv_food -= spoiled.min(spare);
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

impl Simulation {
    /// Today's temperature offset: the season, and a hard winter's bite.
    pub(crate) fn season_temperature_now(&self) -> f32 {
        season_temperature(self.season()) + f32::from(self.farming.land.warming.min(250)) / 100.
            - if self.nature.hard_winter {
                HARD_WINTER_CHILL
            } else {
                0.0
            }
    }

    /// Each winter is foretold as autumn begins, giving tribes (and their
    /// gods) a season to prepare; the hard ones arrive as winter does.
    fn tick_winter_omen(&mut self) {
        use crate::sim::config::SEASON_LENGTH;
        for at in crate::sim::beat::ticks(self.tick_count, SEASON_LENGTH, 0) {
            match at / SEASON_LENGTH % 4 {
                1 => {
                    self.nature.hard_winter_ahead = self.rng.random::<f32>() < HARD_WINTER_CHANCE;
                    if self.nature.hard_winter_ahead {
                        self.announce_winter(
                            "the elders fear a hard winter",
                            "\u{2744}\u{FE0F} The elders fear a hard winter.",
                        );
                    }
                }
                2 => {
                    self.nature.hard_winter = self.nature.hard_winter_ahead;
                    self.nature.hard_winter_ahead = false;
                    if self.nature.hard_winter {
                        self.announce_winter(
                            "a hard winter has come",
                            "\u{2744}\u{FE0F} A hard winter has come.",
                        );
                    }
                }
                3 => self.nature.hard_winter = false,
                _ => {}
            }
        }
    }

    fn announce_winter(&mut self, detail: &str, headline: &str) {
        crate::sim::nature::world_events::push_event(
            &mut self.events,
            self.tick_count,
            "weather",
            "the sky",
            detail,
        );
        self.add_headline((self.tick_count, headline.to_string()));
    }

    pub(crate) fn tick_wild_food(&mut self) {
        self.tick_winter_omen();
        if self.season() == "scarcity" && crate::sim::beat::falls(self.tick_count, 150) {
            share_provisions(&mut self.organisms, self.tick_count);
        }
        if self.tick_count > 0
            && crate::sim::beat::falls(self.tick_count, WILD_FOOD_STEP)
            && self.season() == "decline"
        {
            let eager = self.nature.hard_winter_ahead;
            let tick = self.tick_count;
            store_for_winter(
                &mut self.organisms,
                eager,
                &self.tribes.lineage_winter_memory,
                tick,
                &mut self.rng,
            );
        }
        if self.tick_count > 0 && crate::sim::beat::falls(self.tick_count, SPOIL_STEP) {
            spoil_carried_food(&mut self.organisms);
            self.winter_sickness();
        }
        let (rot_every, rot_steps) = crate::sim::beat::sparse(WILD_FOOD_STEP);
        if !crate::sim::beat::falls(self.tick_count, rot_every) || self.tick_count == 0 {
            return;
        }
        let loss = match (self.season(), self.nature.hard_winter) {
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
            if self.grid.tiles[i] != Tile::Food as i8 || self.farming.plantings.contains_key(&(i as u32)) {
                continue;
            }
            if self.rng.random::<f32>() < loss {
                self.grid.tiles[i] = Tile::Grass as i8;
            }
        }
    }

    /// Crowded camps catch sickness in the cold months. Tribes that know
    /// medicine catch it less often.
    fn winter_sickness(&mut self) {
        let chance = match self.season() {
            "scarcity" if self.nature.hard_winter => 0.35,
            "scarcity" => 0.22,
            "decline" => 0.06,
            _ => return,
        };
        let mut tribes: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
        for (i, o) in self.organisms.iter().enumerate() {
            if o.alive && !o.lineage_id.is_empty() {
                tribes.entry(o.lineage_id.to_string()).or_default().push(i);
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
            let roll = self.rng.random::<f32>();
            if roll >= chance {
                continue;
            }
            let index =
                spatial.get_or_insert_with(|| crate::sim::spatial::SpatialIndex::build(&self.organisms, 8));
            let day = (self.tick_count / SPOIL_STEP) as usize;
            // Rotate the starting resident so separate settlements get a turn.
            for offset in 0..members.len() {
                let center = &self.organisms[members[(day + offset) % members.len()]];
                index.query_into(center.x as i32, center.y as i32, 6, &mut camp);
                camp.retain(|&i| {
                    let o = &self.organisms[i];
                    o.lineage_id == center.lineage_id && (o.x - center.x).abs() + (o.y - center.y).abs() <= 6.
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
                .filter(|&&i| self.organisms[i].discoveries.contains("medicine"))
                .count() as f32
                / camp.len() as f32;
            if roll >= chance * (1.0 - healers * 0.6) {
                continue;
            }
            // The illness of the age: fever early on, flu once people
            // crowd into towns, influenza in the modern world.
            use crate::sim::tribes::eras::Era;
            let era = self.era(&lineage);
            let illness = if era >= Era::Modern {
                "influenza"
            } else if era >= Era::Bronze {
                "flu"
            } else {
                "fever"
            };
            let sick = (camp.len() / 10).clamp(1, 4);
            let tick = self.tick_count;
            let mut new_cases = 0;
            for k in 0..sick {
                let i = camp[(k * 7 + day) % camp.len()];
                let o = &mut self.organisms[i];
                let immune = o.disease_immunity.get(illness).is_some_and(|&until| until > tick);
                if immune || o.diseases.iter().any(|(d, _)| d == illness) {
                    continue;
                }
                new_cases += 1;
                o.diseases.push((illness.to_string(), tick));
                o.infection = o.infection.max(0.4);
                o.think("a fever came with the cold", tick);
            }
            if new_cases == 0 {
                continue;
            }
            let name = self
                .tribes
                .lineage_names
                .get(&lineage)
                .cloned()
                .unwrap_or_else(|| "a tribe".into());
            crate::sim::nature::world_events::push_event(
                &mut self.events,
                self.tick_count,
                "outbreak",
                &name,
                "fell sick in the cold",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::config::SEASON_LENGTH;
    use crate::world::grid::WorldGrid;

    #[test]
    fn preserving_spends_food_and_leaves_two_fresh_portions() {
        let mut sim = Simulation::new(91);
        let o = &mut sim.organisms[0];
        o.inv_food = 5;
        for _ in 0..10 {
            preserve_meal(o);
        }
        assert_eq!(o.inv_food, 2);
        assert_eq!(o.tools["winter_provisions"], 3);
        o.inv_food = 10;
        for _ in 0..10 {
            preserve_meal(o);
        }
        assert_eq!(o.inv_food, 5);
        assert_eq!(o.tools["winter_provisions"], 8);
    }

    #[test]
    fn neighbors_open_winter_stores_once_per_round_for_the_hungriest() {
        let mut s = Simulation::new(92);
        s.organisms.truncate(4);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.x = 100. + i as f32;
            o.y = 100.;
            o.lineage_id = "oak".into();
            o.energy = [0.8, 0.3, 0.1, 0.02][i];
            o.inv_food = 0;
        }
        s.organisms[3].x = 130.;
        s.organisms[0].tools.insert("winter_provisions".into(), 4);
        share_provisions(&mut s.organisms, 6000);
        assert_eq!(s.organisms[2].inv_food, 1);
        assert_eq!(s.organisms[1].inv_food, 0);
        assert_eq!(s.organisms[3].inv_food, 0);
        share_provisions(&mut s.organisms, 6150);
        assert_eq!(s.organisms[1].inv_food, 1);
        s.organisms[3].x = 100.;
        share_provisions(&mut s.organisms, 6300);
        assert_eq!(s.organisms[3].inv_food, 0);
        assert_eq!(s.organisms[0].tools["winter_provisions"], 2);
    }

    #[test]
    fn carried_food_spoils_unless_the_tribe_can_preserve_it() {
        let mut sim = Simulation::new(4);
        sim.organisms.truncate(3);
        for o in sim.organisms.iter_mut() {
            o.inv_food = 10;
        }
        sim.organisms[1].discoveries.insert("pottery".into());
        sim.organisms[2].discoveries.insert("food_preservation".into());
        spoil_carried_food(&mut sim.organisms);
        assert_eq!(sim.organisms[0].inv_food, 8);
        assert_eq!(sim.organisms[1].inv_food, 9);
        assert_eq!(sim.organisms[2].inv_food, 10);
    }

    #[test]
    fn winter_withers_wild_food_but_spares_the_gods_fields() {
        let mut sim = Simulation::new(4);
        let planted = WorldGrid::idx(100, 100) as u32;
        sim.grid.set(100, 100, Tile::Food);
        sim.farming.plantings.insert(
            planted,
            crate::sim::farming::plantings::Planting::new(crate::sim::farming::plantings::PlantKind::Crop),
        );
        let wild_before = sim.grid.tiles.iter().filter(|&&t| t == Tile::Food as i8).count();
        // Step through a whole winter.
        sim.tick_count = SEASON_LENGTH * 2;
        assert_eq!(sim.season(), "scarcity");
        for _ in 0..(SEASON_LENGTH / WILD_FOOD_STEP) {
            sim.tick_count += WILD_FOOD_STEP;
            if sim.season() != "scarcity" {
                break;
            }
            sim.tick_wild_food();
        }
        let wild_after = sim.grid.tiles.iter().filter(|&&t| t == Tile::Food as i8).count();
        assert!(
            wild_after * 2 < wild_before,
            "{wild_after} of {wild_before} wild food survived winter"
        );
        assert_eq!(sim.grid.get(100, 100), Tile::Food, "the planted crop survives");
    }

    #[test]
    fn crowded_winter_camps_catch_fevers() {
        let mut sim = Simulation::new(4);
        sim.organisms.truncate(13);
        let lineage = sim.organisms[0].lineage_id;
        for o in sim.organisms.iter_mut() {
            o.lineage_id = lineage;
            o.x = 100.;
            o.y = 100.;
            o.diseases.clear();
            o.infection = 0.0;
            o.discoveries.remove("medicine");
        }
        sim.organisms[10].x = 150.;
        sim.tick_count = SEASON_LENGTH * 2;
        let mut fevers = 0;
        for _ in 0..40 {
            sim.winter_sickness();
            fevers = sim.organisms.iter().filter(|o| !o.diseases.is_empty()).count();
            if fevers > 0 {
                break;
            }
        }
        assert!(fevers > 0);
        assert!(sim.organisms[10].diseases.is_empty());
        assert_eq!(sim.organisms[10].infection, 0.);
        let events = sim.events.len();
        for o in &mut sim.organisms {
            o.infection = 0.1;
        }
        for _ in 0..40 {
            sim.winter_sickness();
        }
        assert_eq!(sim.events.len(), events);
        assert!(sim.organisms.iter().all(|o| o.infection == 0.1));
    }

    #[test]
    fn separate_households_and_immune_camps_do_not_report_winter_outbreaks() {
        let mut sim = Simulation::new(4);
        sim.organisms.truncate(12);
        sim.tribes
            .lineage_eras
            .insert("oak".into(), crate::sim::tribes::eras::Era::Bronze);
        sim.tick_count = SEASON_LENGTH * 2;
        let until = sim.tick_count + SPOIL_STEP;
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.lineage_id = "oak".into();
            o.x = if i < 6 { 100. } else { 108. };
            o.y = 100.;
            o.diseases.clear();
            o.infection = 0.;
        }
        let events = sim.events.len();
        for _ in 0..40 {
            sim.winter_sickness();
        }
        assert_eq!(sim.events.len(), events);
        for o in &mut sim.organisms {
            o.x = 100.;
            o.disease_immunity.insert("flu".into(), until);
        }
        for _ in 0..40 {
            sim.winter_sickness();
        }
        assert!(sim
            .organisms
            .iter()
            .all(|o| o.infection == 0. && o.diseases.is_empty()));
        assert_eq!(sim.events.len(), events);
        sim.tick_count = until;
        for _ in 0..40 {
            sim.winter_sickness();
        }
        assert_eq!(sim.events.len(), events + 1);
        assert_eq!(sim.organisms.iter().filter(|o| o.infection >= 0.4).count(), 1);
    }

    #[test]
    fn some_winters_are_hard_and_end_with_spring() {
        let mut sim = Simulation::new(4);
        let mut hard = 0;
        for year in 0..40u64 {
            sim.tick_count = year * SEASON_LENGTH * 4 + SEASON_LENGTH;
            sim.tick_winter_omen();
            let foretold = sim.nature.hard_winter_ahead;
            sim.tick_count += SEASON_LENGTH;
            sim.tick_winter_omen();
            assert_eq!(sim.nature.hard_winter, foretold, "the omen comes true");
            assert!(!sim.nature.hard_winter_ahead);
            if sim.nature.hard_winter {
                hard += 1;
                assert!(sim.season_temperature_now() < season_temperature("scarcity"));
            }
            sim.tick_count += SEASON_LENGTH;
            sim.tick_winter_omen();
            assert!(!sim.nature.hard_winter, "spring ends a hard winter");
        }
        assert!((4..=24).contains(&hard), "{hard} hard winters in 40");
    }

    #[test]
    fn a_raced_world_has_the_same_hard_winters_as_a_walked_one() {
        let years = 30;
        let winters = |start: u64, stride: u64| {
            use rand::SeedableRng;
            let mut sim = Simulation::new(4);
            sim.rng = rand_chacha::ChaCha8Rng::seed_from_u64(9);
            crate::sim::beat::set_span(stride);
            let mut hard = Vec::new();
            for call in 1..=years * 4 * SEASON_LENGTH / stride {
                sim.tick_count = start + call * stride;
                sim.tick_winter_omen();
                assert!(!sim.nature.hard_winter || sim.season() == "scarcity");
                assert!(!sim.nature.hard_winter_ahead || sim.season() == "decline");
                let year = sim.tick_count / (SEASON_LENGTH * 4);
                if sim.nature.hard_winter && hard.last() != Some(&year) {
                    hard.push(year);
                }
            }
            crate::sim::beat::set_span(1);
            hard
        };
        for start in [0, 100, 2_999, 3_001] {
            let walked = winters(start, 1);
            assert!(walked.len() >= 3, "{walked:?}");
            assert_eq!(winters(start, 256), walked, "from {start}");
        }
    }

    #[test]
    fn a_stride_over_two_seasons_takes_their_turns_in_order() {
        let mut sim = Simulation::new(4);
        crate::sim::beat::set_span(2 * SEASON_LENGTH);
        let mut hard = 0;
        for year in 0..40 {
            sim.tick_count = year * 4 * SEASON_LENGTH + 2 * SEASON_LENGTH;
            sim.tick_winter_omen();
            assert!(!sim.nature.hard_winter_ahead);
            hard += u32::from(sim.nature.hard_winter);
            sim.tick_count += 2 * SEASON_LENGTH;
            sim.tick_winter_omen();
            assert!(!sim.nature.hard_winter);
        }
        crate::sim::beat::set_span(1);
        assert!((4..=24).contains(&hard), "{hard} hard winters in 40");
    }

    #[test]
    fn autumn_lays_food_by_and_a_foretold_hard_winter_more_so() {
        use rand::SeedableRng;
        let mut calm = Simulation::new(4);
        let mut warned = Simulation::new(4);
        for sim in [&mut calm, &mut warned] {
            sim.organisms.truncate(20);
            for o in sim.organisms.iter_mut() {
                o.inv_food = 9;
                o.tools.remove("winter_provisions");
            }
        }
        let stored = |sim: &Simulation| -> u32 {
            sim.organisms
                .iter()
                .map(|o| o.tools.get("winter_provisions").copied().unwrap_or(0) as u32)
                .sum()
        };
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
        for _ in 0..5 {
            store_for_winter(&mut calm.organisms, false, &Default::default(), 0, &mut rng);
            store_for_winter(&mut warned.organisms, true, &Default::default(), 0, &mut rng);
        }
        assert!(stored(&calm) > 0);
        assert!(stored(&warned) > stored(&calm));
        assert!(warned
            .organisms
            .iter()
            .all(|o| o.tools.get("winter_provisions").copied().unwrap_or(0) <= PROVISIONS_CAP));
    }
}
