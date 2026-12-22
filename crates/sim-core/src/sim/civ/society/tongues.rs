//! How well two peoples understand each other. Every tribe has its own words
//! for everyday things; the more two tribes share, the easier they trust,
//! trade and agree. Someone who speaks both languages closes part of the gap.
//! Caravans, marriages and lessons carry words across, and a tribe left to
//! itself slowly coins new ones.

use std::collections::BTreeMap;

use rand::RngExt;

use crate::intern::Sym;
use crate::math::DetMath;
use crate::organism::organism::Organism;
use crate::organism::vocabulary::{Vocabulary, EVERYDAY};
use crate::sim::simulation::Simulation;

/// People asked for a tribe's word for something; most of them decide.
const ASKED: usize = 9;
/// Share of the remaining gap interpreters close when there are plenty of them.
const INTERPRETED: f32 = 0.7;
/// One fluent speaker to this many people of the two tribes closes half of that.
const SERVED: f32 = 10.0;
/// What a day with a partner or parent of another people adds to speaking their language.
const HOME_LESSON: f32 = 0.03;
/// Languages one person keeps besides their own.
const MOST_TONGUES: usize = 3;
/// Chance per day that a tribe coins a new word for an everyday thing: a few in five years.
const COINED_A_DAY: f64 = 0.04;
/// Chance that a caravan's visit leaves a word behind.
const LOANED_BY_CARAVAN: f32 = 0.25;

type Voice<'a> = [Option<&'a str>; EVERYDAY.len()];

/// The word most of a tribe uses for each everyday thing.
fn voice<'a>(sim: &'a Simulation, lineage: &str) -> Option<Voice<'a>> {
    let lineage = Sym::existing(lineage)?;
    let members: Vec<&Organism> = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
        .collect();
    if members.is_empty() {
        return None;
    }
    let asked: Vec<&Organism> = (0..ASKED.min(members.len()))
        .map(|i| members[i * members.len() / ASKED.min(members.len())])
        .collect();
    Some(std::array::from_fn(|slot| {
        let words: Vec<&str> = asked
            .iter()
            .filter_map(|o| o.vocabulary.everyday_word(slot))
            .collect();
        words
            .iter()
            .copied()
            .max_by_key(|w| (words.iter().filter(|x| *x == w).count(), std::cmp::Reverse(*w)))
    }))
}

/// 1 for the same word, a half for one that differs in a single letter.
fn resemblance(a: &str, b: &str) -> f32 {
    if a == b {
        return 1.0;
    }
    let near =
        a.len() > 2 && a.len() == b.len() && a.bytes().zip(b.bytes()).filter(|(x, y)| x != y).count() == 1;
    if near {
        0.5
    } else {
        0.0
    }
}

fn likeness(a: &Voice, b: &Voice) -> f32 {
    let alike: f32 = a
        .iter()
        .zip(b)
        .filter_map(|(a, b)| Some(resemblance((*a)?, (*b)?)))
        .sum();
    alike / EVERYDAY.len() as f32
}

/// How much two tribes understand of each other, 0 to 1, with whoever among
/// them speaks both languages helping.
pub(crate) fn understanding(sim: &Simulation, a: &str, b: &str) -> f32 {
    if a == b {
        return 1.0;
    }
    let (Some(ours), Some(theirs)) = (voice(sim, a), voice(sim, b)) else {
        return 0.0;
    };
    let shared = likeness(&ours, &theirs);
    let people = sim
        .organisms
        .iter()
        .filter(|o| o.alive && (o.lineage_id == a || o.lineage_id == b))
        .count()
        .max(1) as f32;
    let interpreters: f32 = sim
        .organisms
        .iter()
        .filter(|o| o.alive && !o.tongues.is_empty())
        .filter_map(|o| {
            if o.lineage_id == a {
                o.tongues.get(b)
            } else if o.lineage_id == b {
                o.tongues.get(a)
            } else {
                None
            }
        })
        .sum();
    shared + (1.0 - shared) * INTERPRETED * (1.0 - 0.5f32.det_powf(interpreters * SERVED / people))
}

/// How much two people understand of each other.
pub(crate) fn between(a: &Organism, b: &Organism) -> f32 {
    if a.lineage_id == b.lineage_id {
        return 1.0;
    }
    let shared = (0..EVERYDAY.len())
        .filter_map(|i| {
            Some(resemblance(
                a.vocabulary.everyday_word(i)?,
                b.vocabulary.everyday_word(i)?,
            ))
        })
        .sum::<f32>()
        / EVERYDAY.len() as f32;
    let speaks = |x: &Organism, y: &Organism| x.tongues.get(&y.lineage_id).copied().unwrap_or(0.0);
    shared.max(speaks(a, b)).max(speaks(b, a))
}

/// A person gets better at another people's language, keeping the few they speak best.
pub(crate) fn practise(o: &mut Organism, language: Sym, by: f32) {
    if o.lineage_id == language || language.is_empty() {
        return;
    }
    let fluency = o.tongues.entry(language).or_insert(0.0);
    *fluency = (*fluency + by).min(1.0);
    while o.tongues.len() > MOST_TONGUES {
        let weakest = o
            .tongues
            .iter()
            .filter(|(l, _)| **l != language)
            .min_by(|a, b| a.1.total_cmp(b.1).then(a.0.cmp(b.0)))
            .map(|(l, _)| *l);
        match weakest {
            Some(l) => o.tongues.remove(&l),
            None => break,
        };
    }
}

/// Someone joins another people and goes on speaking the language they grew up with.
pub(crate) fn join_people(o: &mut Organism, to: Sym) {
    let from = o.lineage_id;
    if from == to {
        return;
    }
    o.lineage_id = to;
    o.tongues.remove(&to);
    practise(o, from, 1.0);
}

/// People who set out together speak one language: the newcomers of each tribe
/// take the words of the first of them. Tribes that split off later carry it along.
pub(crate) fn speak_as_one(newcomers: &mut [Organism]) {
    let mut first: BTreeMap<Sym, Vocabulary> = BTreeMap::new();
    for o in newcomers {
        match first.get(&o.lineage_id) {
            Some(words) => o.vocabulary = words.clone(),
            None => {
                first.insert(o.lineage_id, o.vocabulary.clone());
            }
        }
    }
}

impl Simulation {
    /// [`understanding`], for measurement.
    pub fn tribes_understand(&self, a: &str, b: &str) -> Option<f32> {
        Some(understanding(self, a, b))
    }

    /// The `to` tribe takes up the `from` tribe's word for one everyday thing.
    pub(crate) fn loan_word(&mut self, from: &str, to: &str) -> bool {
        let (Some(lent), Some(own)) = (voice(self, from), voice(self, to)) else {
            return false;
        };
        let differing: Vec<(usize, String)> = lent
            .iter()
            .zip(&own)
            .enumerate()
            .filter_map(|(i, (lent, own))| lent.filter(|w| *own != Some(*w)).map(|w| (i, w.to_string())))
            .collect();
        if differing.is_empty() {
            return false;
        }
        let (slot, word) = differing[self.rng.random_range(0..differing.len())].clone();
        self.take_up_word(to, slot, &word);
        true
    }

    fn take_up_word(&mut self, lineage: &str, slot: usize, word: &str) {
        let tick = self.tick_count;
        for o in self
            .organisms
            .iter_mut()
            .filter(|o| o.alive && o.lineage_id == lineage)
        {
            o.vocabulary.take_up(slot, word, tick);
        }
    }

    /// A caravan came in: those who dealt with each other pick up some of the
    /// other's speech, and now and then a word stays.
    pub(crate) fn talk_over_trade(&mut self, buyer: usize, seller: usize) {
        let (at, from) = (
            self.organisms[buyer].lineage_id,
            self.organisms[seller].lineage_id,
        );
        if at == from {
            return;
        }
        practise(&mut self.organisms[buyer], from, 0.05);
        practise(&mut self.organisms[seller], at, 0.05);
        if self.rng.random::<f32>() < LOANED_BY_CARAVAN {
            self.loan_word(&from, &at);
        }
    }

    /// Couples of two peoples, and their children, learn each other's language
    /// from living together: about a year and a half to speak it well.
    fn learn_at_home(&mut self) {
        let speech: crate::hashing::FxHashMap<Sym, Sym> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| (o.id, o.lineage_id))
            .collect();
        let of = |id: &str| Sym::existing(id).and_then(|id| speech.get(&id)).copied();
        for o in self.organisms.iter_mut().filter(|o| o.alive) {
            let growing = !o.age_stage().can_teach();
            let home = [
                o.partner_id.as_deref().and_then(of),
                o.father_id.as_deref().filter(|_| growing).and_then(of),
                growing.then_some(o.parent_id.as_str()).and_then(of),
            ];
            for language in home.into_iter().flatten() {
                practise(o, language, HOME_LESSON);
            }
        }
    }

    pub(crate) fn tick_tongues(&mut self) {
        self.learn_at_home();
        let mut tribes: Vec<Sym> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| o.lineage_id)
            .collect();
        tribes.sort_unstable();
        tribes.dedup();
        for tribe in tribes {
            if self.rng.random::<f64>() >= COINED_A_DAY {
                continue;
            }
            let slot = self.rng.random_range(0..EVERYDAY.len());
            let word = crate::organism::vocabulary::gen_phoneme_word(&mut self.rng);
            self.take_up_word(&tribe, slot, &word);
        }
    }
}

/// Everyone alive speaks one language.
#[cfg(test)]
pub(crate) fn speak_alike(sim: &mut Simulation) {
    for o in &mut sim.organisms {
        for slot in 0..EVERYDAY.len() {
            o.vocabulary.take_up(slot, "bababa", 1);
        }
    }
}

/// Every tribe has words no other tribe knows.
#[cfg(test)]
pub(crate) fn speak_apart(sim: &mut Simulation) {
    for o in &mut sim.organisms {
        o.tongues.clear();
        let own = o.lineage_id;
        for slot in 0..EVERYDAY.len() {
            o.vocabulary.take_up(slot, own.as_str(), 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four people each of the river and the hill, with no word in common.
    fn strangers() -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(8);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
            o.tongues.clear();
            for slot in 0..EVERYDAY.len() {
                let word = if i < 4 { "bababa" } else { "zuzuzu" };
                o.vocabulary.take_up(slot, word, 1);
            }
        }
        sim
    }

    #[test]
    fn peoples_with_the_same_words_understand_each_other_and_strangers_do_not() {
        let mut sim = strangers();
        assert_eq!(understanding(&sim, "river", "hill"), 0.0);
        assert_eq!(understanding(&sim, "river", "river"), 1.0);
        for slot in 0..EVERYDAY.len() {
            sim.take_up_word("hill", slot, "bababa");
        }
        assert_eq!(understanding(&sim, "river", "hill"), 1.0);
    }

    #[test]
    fn a_new_world_has_one_language_a_tribe_and_a_daughter_tribe_keeps_it() {
        let mut sim = Simulation::new(94);
        let tribe = sim.organisms[0].lineage_id;
        let stranger = sim.organisms.iter().find(|o| o.lineage_id != tribe).unwrap();
        let stranger = stranger.lineage_id;
        let words = sim.organisms[0].vocabulary.words();
        for o in sim.organisms.iter().filter(|o| o.lineage_id == tribe) {
            assert_eq!(o.vocabulary.words(), words);
        }
        assert!(understanding(&sim, &tribe, &stranger) < 0.2);
        sim.fork_new_tribe(0, 200, 150);
        let daughter = sim.organisms[0].lineage_id;
        assert_ne!(daughter, tribe);
        assert_eq!(understanding(&sim, &tribe, &daughter), 1.0);
    }

    #[test]
    fn an_interpreter_closes_part_of_the_gap() {
        let mut sim = strangers();
        practise(&mut sim.organisms[0], "hill".into(), 1.0);
        let helped = understanding(&sim, "river", "hill");
        assert!(helped > 0.2 && helped < INTERPRETED, "{helped}");
        assert_eq!(helped, understanding(&sim, "hill", "river"));
        practise(&mut sim.organisms[1], "hill".into(), 1.0);
        let more = understanding(&sim, "river", "hill");
        assert!(more > helped && more < INTERPRETED, "{more}");
    }

    #[test]
    fn one_interpreter_does_less_for_a_large_tribe() {
        let helped = |hill: usize| {
            let mut sim = Simulation::new(94);
            sim.organisms.truncate(4 + hill);
            for (i, o) in sim.organisms.iter_mut().enumerate() {
                o.alive = true;
                o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
            }
            speak_apart(&mut sim);
            practise(&mut sim.organisms[0], "hill".into(), 1.0);
            understanding(&sim, "river", "hill")
        };
        assert!(helped(4) > 0.2);
        assert!(helped(44) < helped(4) / 2.0);
    }

    #[test]
    fn a_couple_of_two_peoples_learn_each_others_language_over_time() {
        let mut sim = strangers();
        let (a, b) = (sim.organisms[0].id, sim.organisms[4].id);
        sim.organisms[0].partner_id = Some(b.to_string());
        sim.organisms[4].partner_id = Some(a.to_string());
        let fluency = |sim: &Simulation| sim.organisms[0].tongues.get("hill").copied().unwrap_or(0.0);
        sim.tick_tongues();
        assert!(fluency(&sim) < 0.05);
        for _ in 0..40 {
            sim.tick_tongues();
        }
        assert_eq!(fluency(&sim), 1.0);
        assert!(sim.organisms[1].tongues.is_empty());
    }

    #[test]
    fn loaned_words_bring_two_languages_together() {
        let mut sim = strangers();
        for _ in 0..12 {
            assert!(sim.loan_word("river", "hill"));
        }
        assert_eq!(understanding(&sim, "river", "hill"), 0.5);
        for _ in 0..12 {
            sim.loan_word("river", "hill");
        }
        assert!(!sim.loan_word("river", "hill"), "nothing left to lend");
    }

    #[test]
    fn tribes_left_to_themselves_drift_apart() {
        let mut sim = strangers();
        for slot in 0..EVERYDAY.len() {
            sim.take_up_word("hill", slot, "bababa");
        }
        for _ in 0..200 {
            sim.tick_tongues();
        }
        assert!(understanding(&sim, "river", "hill") < 0.8);
    }

    #[test]
    fn a_newcomer_keeps_the_language_they_grew_up_with() {
        let mut sim = strangers();
        join_people(&mut sim.organisms[0], "hill".into());
        assert_eq!(sim.organisms[0].tongues.get("river"), Some(&1.0));
        assert!(understanding(&sim, "river", "hill") > 0.3);
        for people in ["a", "b", "c", "d"] {
            practise(&mut sim.organisms[0], people.into(), 0.1);
        }
        assert_eq!(sim.organisms[0].tongues.len(), MOST_TONGUES);
        assert!(sim.organisms[0].tongues.contains_key("river"));
    }
}
