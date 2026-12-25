//! How well two peoples understand each other. Every tribe has its own words
//! for everyday things; the more two tribes share, the easier they trust,
//! trade and agree. Someone who speaks both languages closes part of the gap.
//! Caravans, marriages and lessons carry words across, and a tribe left to
//! itself slowly coins new ones.

use super::ports::*;
use std::collections::{BTreeMap, BTreeSet};

use rand::RngExt;

use super::vocabulary::{Vocabulary, EVERYDAY};
use crate::intern::Sym;
use crate::math::DetMath;

/// People asked for a tribe's word for something; most of them decide.
const ASKED: usize = 9;
/// Share of the remaining gap interpreters close when there are plenty of them.
const INTERPRETED: f32 = 0.7;
/// One fluent speaker to this many people of the two tribes closes half of that.
const SERVED: f32 = 10.0;
/// What a day living with people of another language, at home or in their tribe, adds to speaking it.
const HOME_LESSON: f32 = 0.03;
/// Languages one person keeps besides their own.
const MOST_TONGUES: usize = 3;
/// Chance per day that a tribe coins a new word for an everyday thing: a few in five years.
const COINED_A_DAY: f64 = 0.04;
/// Chance that a caravan's visit leaves a word behind.
const LOANED_BY_CARAVAN: f32 = 0.25;

type Voice<'a> = [Option<&'a str>; EVERYDAY.len()];

/// Whether someone speaks their tribe's language as their own. A newcomer has
/// an entry for it in `tongues` until they do; everyone else has none.
fn settled(o: &impl Guest) -> bool {
    !o.heritage().tongues().contains_key(&o.lineage_id())
}

/// How well a person speaks a tribe's language, 0 to 1.
fn speaks(o: &impl Guest, language: &str) -> f32 {
    let learned = o.heritage().tongues().get(language).copied();
    learned.unwrap_or(if o.lineage_id() == language { 1.0 } else { 0.0 })
}

/// The language a person speaks best: their tribe's, or for a newcomer the one they came with.
pub(crate) fn spoken(o: &impl Guest) -> Sym {
    if settled(o) {
        return o.lineage_id();
    }
    o.heritage()
        .tongues()
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)))
        .map_or(o.lineage_id(), |(l, _)| *l)
}

fn words_of(o: &impl Guest) -> Voice<'_> {
    std::array::from_fn(|slot| o.heritage().vocabulary().everyday_word(slot))
}

/// The word most of a tribe uses for each everyday thing. Newcomers still
/// learning the language are only asked when no one speaks it.
fn voice<'a>(organisms: &'a [impl Guest], lineage: &str) -> Option<Voice<'a>> {
    let lineage = Sym::existing(lineage)?;
    let mut members: Vec<_> = organisms
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == lineage)
        .collect();
    if members.iter().any(|o| settled(*o)) {
        members.retain(|o| settled(*o));
    }
    if members.is_empty() {
        return None;
    }
    let asked: Vec<_> = (0..ASKED.min(members.len()))
        .map(|i| members[i * members.len() / ASKED.min(members.len())])
        .collect();
    Some(std::array::from_fn(|slot| {
        let words: Vec<&str> = asked
            .iter()
            .filter_map(|o| o.heritage().vocabulary().everyday_word(slot))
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
pub(crate) fn understanding(sim: &impl World, a: &str, b: &str) -> f32 {
    if a == b {
        return 1.0;
    }
    let (Some(ours), Some(theirs)) = (voice(sim.guests(), a), voice(sim.guests(), b)) else {
        return 0.0;
    };
    let shared = likeness(&ours, &theirs);
    let people = sim
        .guests()
        .iter()
        .filter(|o| o.alive() && (o.lineage_id() == a || o.lineage_id() == b))
        .count()
        .max(1) as f32;
    let interpreters: f32 = sim.guests().iter().filter(|o| o.alive() && !o.heritage().tongues().is_empty() && (o.lineage_id() == a || o.lineage_id() == b))
        // Someone carries across no more than they manage in the language they speak worse.
.map(|o| speaks(o, a).min(speaks(o, b))).sum();
    shared + (1.0 - shared) * INTERPRETED * (1.0 - 0.5f32.det_powf(interpreters * SERVED / people))
}

/// How much two people understand of each other.
pub(crate) fn between(a: &impl Guest, b: &impl Guest) -> f32 {
    [a.lineage_id(), b.lineage_id()]
        .iter()
        .chain(a.heritage().tongues().keys())
        .map(|language| speaks(a, language).min(speaks(b, language)))
        .fold(likeness(&words_of(a), &words_of(b)), f32::max)
}

/// A person gets better at a language that is not their own, keeping the few they speak best.
pub(crate) fn practise(o: &mut impl Guest, language: Sym, by: f32) {
    if (o.lineage_id() == language && settled(o)) || language.is_empty() {
        return;
    }
    let fluency = o.heritage_mut().languages().entry(language).or_insert(0.0);
    *fluency = (*fluency + by).min(1.0);
    let own = o.lineage_id();
    while o.heritage().tongues().keys().filter(|l| **l != own).count() > MOST_TONGUES {
        let weakest = o
            .heritage()
            .tongues()
            .iter()
            .filter(|(l, _)| **l != language && **l != own)
            .min_by(|a, b| a.1.total_cmp(b.1).then(a.0.cmp(b.0)))
            .map(|(l, _)| *l);
        match weakest {
            Some(l) => o.heritage_mut().languages().remove(&l),
            None => break,
        };
    }
}

/// Someone joins another people. They go on speaking the language they came
/// with, and have the new one still to learn (see `settle_newcomers`).
pub(crate) fn join_people(o: &mut impl Guest, to: Sym) {
    let from = o.lineage_id();
    if from == to {
        return;
    }
    let spoke = speaks(o, &from);
    o.heritage_mut().languages().remove(&from);
    o.join(to);
    o.heritage_mut().languages().entry(to).or_insert(0.0);
    practise(o, from, spoke);
}

/// Someone sets out with others to found a tribe. It speaks the language of the
/// one they leave, so whoever was still learning that is still learning this.
pub(crate) fn found_people(o: &mut impl Guest, new: Sym) {
    let previous = o.lineage_id();
    if let Some(fluency) = o.heritage_mut().languages().remove(&previous) {
        o.heritage_mut().languages().insert(new, fluency);
    }
    o.join(new);
}

/// A child grows up with the language of the tribe they are born into, also
/// when their mother is still learning it.
pub(crate) fn raise_among(child: &mut impl Guest, mother: &impl Guest, organisms: &[impl Guest], tick: u64) {
    if settled(mother) {
        return;
    }
    for (slot, word) in voice(organisms, &child.lineage_id())
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(word) = word {
            child.heritage_mut().speech().take_up(slot, word, tick);
        }
    }
}

/// People who set out together speak one language: the newcomers of each tribe
/// take the words of the first of them. Tribes that split off later carry it along.
pub(crate) fn speak_as_one(newcomers: &mut [impl Guest]) {
    let mut first: BTreeMap<Sym, Vocabulary> = BTreeMap::new();
    for o in newcomers {
        match first.get(&o.lineage_id()) {
            Some(words) => o.heritage_mut().adopt_words(words.clone()),
            None => {
                first.insert(o.lineage_id(), o.heritage().vocabulary().clone());
            }
        }
    }
}

pub(crate) trait Speech: World {
    /// [`understanding`], for measurement.
    fn tribes_understand(&self, a: &str, b: &str) -> Option<f32> {
        Some(understanding(self, a, b))
    }

    /// The `to` tribe takes up the `from` tribe's word for one everyday thing.
    fn loan_word(&mut self, from: &str, to: &str) -> bool {
        let (Some(lent), Some(own)) = (voice(self.guests(), from), voice(self.guests(), to)) else {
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
        let (slot, word) = differing[self.draws().random_range(0..differing.len())].clone();
        self.take_up_word(to, slot, &word);
        true
    }

    fn take_up_word(&mut self, lineage: &str, slot: usize, word: &str) {
        let tick = self.now();
        for o in self
            .guests_mut()
            .iter_mut()
            .filter(|o| o.alive() && o.lineage_id() == lineage && settled(*o))
        {
            o.heritage_mut().speech().take_up(slot, word, tick);
        }
    }

    /// A caravan came in: those who dealt with each other pick up some of the
    /// other's speech, and now and then a word stays.
    fn talk_over_trade(&mut self, buyer: usize, seller: usize) {
        let (at, from) = (
            self.guests()[buyer].lineage_id(),
            self.guests()[seller].lineage_id(),
        );
        if at == from {
            return;
        }
        let (buyers, sellers) = (spoken(&self.guests()[buyer]), spoken(&self.guests()[seller]));
        practise(&mut self.guests_mut()[buyer], sellers, 0.05);
        practise(&mut self.guests_mut()[seller], buyers, 0.05);
        if self.draws().random::<f32>() < LOANED_BY_CARAVAN {
            self.loan_word(&from, &at);
        }
    }

    /// Couples of two peoples, and their children, learn each other's language
    /// from living together: about a year and a half to speak it well.
    fn learn_at_home(&mut self) {
        let speech: crate::hashing::FxHashMap<Sym, Sym> = self
            .guests()
            .iter()
            .filter(|o| o.alive())
            .map(|o| (o.id(), spoken(o)))
            .collect();
        let of = |id: &str| Sym::existing(id).and_then(|id| speech.get(&id)).copied();
        for o in self.guests_mut().iter_mut().filter(|o| o.alive()) {
            let growing = !o.can_teach();
            let home = [
                o.partner_id().and_then(of),
                o.father_id().filter(|_| growing).and_then(of),
                growing.then_some(o.parent_id()).and_then(of),
            ];
            let tribe = o.lineage_id();
            for language in home.into_iter().flatten().filter(|l| *l != tribe) {
                practise(o, language, HOME_LESSON);
            }
        }
    }

    /// Newcomers learn their tribe's language from living in it, faster the
    /// closer it is to their own. Once they speak it, its words are theirs and
    /// the language they came with is their second.
    fn settle_newcomers(&mut self) {
        let tick = self.now();
        let tribes: BTreeSet<Sym> = self
            .guests()
            .iter()
            .filter(|o| o.alive() && !settled(*o))
            .map(|o| o.lineage_id())
            .collect();
        for tribe in tribes {
            let members: Vec<usize> = (0..self.guests().len())
                .filter(|&i| self.guests()[i].alive() && self.guests()[i].lineage_id() == tribe)
                .collect();
            if !members.iter().any(|&i| settled(&self.guests()[i])) {
                // No one is left to learn it from: what most of them speak is the tribe's language now.
                let mut speakers: BTreeMap<Sym, usize> = BTreeMap::new();
                for &i in &members {
                    *speakers.entry(spoken(&self.guests()[i])).or_default() += 1;
                }
                let most = speakers
                    .iter()
                    .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                    .map(|(l, _)| *l);
                for &i in &members {
                    let o = &mut self.guests_mut()[i];
                    if Some(spoken(o)) == most {
                        o.heritage_mut().languages().remove(&tribe);
                    }
                }
            }
            let Some(words) = voice(self.guests(), &tribe).map(|v| v.map(|w| w.map(str::to_string))) else {
                continue;
            };
            let theirs: Voice = std::array::from_fn(|slot| words[slot].as_deref());
            for i in members {
                let o = &mut self.guests_mut()[i];
                let Some(&fluency) = o.heritage().tongues().get(&tribe) else {
                    continue;
                };
                let fluency = fluency.max(likeness(&words_of(o), &theirs)) + HOME_LESSON;
                if fluency < 1.0 {
                    o.heritage_mut().languages().insert(tribe, fluency);
                    continue;
                }
                o.heritage_mut().languages().remove(&tribe);
                for (slot, word) in theirs.iter().enumerate() {
                    if let Some(word) = word {
                        o.heritage_mut().speech().take_up(slot, word, tick);
                    }
                }
            }
        }
    }

    /// One day of talk.
    fn tick_tongues(&mut self) {
        self.learn_at_home();
        self.settle_newcomers();
        let mut tribes: Vec<Sym> = self
            .guests()
            .iter()
            .filter(|o| o.alive())
            .map(|o| o.lineage_id())
            .collect();
        tribes.sort_unstable();
        tribes.dedup();
        for tribe in tribes {
            if self.draws().random::<f64>() >= COINED_A_DAY {
                continue;
            }
            let slot = self.draws().random_range(0..EVERYDAY.len());
            let word = super::vocabulary::gen_phoneme_word(self.draws());
            self.take_up_word(&tribe, slot, &word);
        }
    }
}
impl<T: World> Speech for T {}

/// Everyone alive speaks one language.
#[cfg(test)]
pub(crate) fn speak_alike(sim: &mut impl World) {
    for o in sim.guests_mut() {
        for slot in 0..EVERYDAY.len() {
            o.heritage_mut().speech().take_up(slot, "bababa", 1);
        }
    }
}

/// Every tribe has words no other tribe knows.
#[cfg(test)]
pub(crate) fn speak_apart(sim: &mut impl World) {
    for o in sim.guests_mut() {
        o.heritage_mut().languages().clear();
        let own = o.lineage_id();
        for slot in 0..EVERYDAY.len() {
            o.heritage_mut().speech().take_up(slot, own.as_str(), 1);
        }
    }
}

#[cfg(test)]
#[path = "tongues_tests.rs"]
mod tests;
