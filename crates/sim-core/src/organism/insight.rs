//! What a person has worked out about living: that fishing pays when they are hungry, that fighting does not
//! when they are sick. The Q rows remember single situations in detail, and a situation in full detail seldom
//! comes twice, so by themselves they teach slowly and nobody can say what was learned. An idea here joins every
//! time a need pressed and a kind of thing was done about it. It counts how often that was seen, so a lucky first
//! try is not yet a belief.
//!
//! An idea that has proved itself is *known*: it leans the person's choices, stops them trying what they know goes
//! badly, can be shown to others, and is told on their card. Experience that turns against it takes it away again.

use crate::organism::organism::ACTION_ID_SPACE;
use crate::organism::skills::Skill;
use crate::sim::tribes::customs_summary::action_kind;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::OnceLock;

/// When something was done: the need that pressed most, or the hour, weather and season someone worked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Calm,
    Hungry,
    Thirsty,
    Sick,
    Danger,
    // The rest are circumstances of work rather than needs (see `sim::knowledge::world_ways`).
    Morning,
    Afternoon,
    Rain,
    Abundance,
    Decline,
    Scarcity,
    Recovery,
}

impl When {
    const COUNT: usize = 12;

    pub fn of_work(self) -> bool {
        self > When::Danger
    }

    /// Read from the 21-character perception key. `None` for keys that are not one.
    pub fn of(perception: &str) -> Option<When> {
        let b = perception.as_bytes();
        if b.len() != 21 {
            return None;
        }
        let (hunger, thirst) = (b[0], b[1]);
        Some(if b[13] == b'D' || b[19] == b'A' {
            When::Danger
        } else if thirst > b'0' && thirst >= hunger {
            When::Thirsty
        } else if hunger > b'0' {
            When::Hungry
        } else if b[12] > b'0' {
            When::Sick
        } else {
            When::Calm
        })
    }

    /// The tag the client words it by, shared with a tribe's customs.
    pub fn tag(self) -> &'static str {
        match self {
            When::Calm => "calm",
            When::Hungry => "hungry",
            When::Thirsty => "thirsty",
            When::Sick => "sick",
            When::Danger => "danger",
            When::Morning => "morning",
            When::Afternoon => "afternoon",
            When::Rain => "rain",
            When::Abundance => "abundance",
            When::Decline => "decline",
            When::Scarcity => "scarcity",
            When::Recovery => "recovery",
        }
    }

    fn words(self) -> &'static str {
        match self {
            When::Calm => "at ease",
            When::Danger => "in danger",
            When::Morning => "in the morning",
            When::Afternoon => "in the afternoon",
            When::Rain => "in the rain",
            When::Abundance => "in summer",
            When::Decline => "in autumn",
            When::Scarcity => "in winter",
            When::Recovery => "in spring",
            other => other.tag(),
        }
    }
}

/// A kind of thing people do (`action_kind`), as a small number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Doing(u8);

struct Doings {
    names: Vec<&'static str>,
    by_action: Vec<u8>,
}

fn doings() -> &'static Doings {
    static ALL: OnceLock<Doings> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut names: Vec<&'static str> = Vec::new();
        let by_action = (0..ACTION_ID_SPACE)
            .map(|action| {
                let kind = action_kind(action);
                let at = names.iter().position(|&n| n == kind).unwrap_or_else(|| {
                    names.push(kind);
                    names.len() - 1
                });
                at as u8
            })
            .collect();
        // Work is known by its skill, whichever action does it.
        names.extend(Skill::ALL.iter().map(|s| s.name()));
        Doings { names, by_action }
    })
}

impl Doing {
    /// The kind of thing `action` is. `None` for a plain step, since which way someone walks teaches nothing by
    /// itself, and for eating, drinking and resting, which nobody has to work out.
    pub fn of(action: usize) -> Option<Doing> {
        if matches!(action, 0..=9 | 17) {
            return None;
        }
        doings().by_action.get(action).map(|&d| Doing(d))
    }

    /// Whether doing this could have anything to do with `need`. Chopping wood pays as it always does while someone is
    /// sick, and that is no cure.
    pub fn bears_on(self, need: When) -> bool {
        let kind = self.tag();
        match need {
            When::Hungry => matches!(
                kind,
                "call_to_food"
                    | "gather"
                    | "dig"
                    | "forage"
                    | "store_food"
                    | "scout"
                    | "explore"
                    | "fish"
                    | "cook"
                    | "dig_roots"
                    | "pick_berries"
                    | "harvest"
                    | "plant_crops"
                    | "farm"
                    | "trade"
                    | "family"
            ),
            When::Thirsty => matches!(
                kind,
                "collect_water"
                    | "irrigate"
                    | "dig"
                    | "scout"
                    | "explore"
                    | "pick_berries"
                    | "gather"
                    | "trade"
                    | "family"
            ),
            When::Sick => matches!(
                kind,
                "care"
                    | "rites"
                    | "home"
                    | "family"
                    | "social"
                    | "tend_fire"
                    | "reflect"
                    | "collect_water"
                    | "explore"
            ),
            When::Danger => matches!(
                kind,
                "raise_alarm"
                    | "challenge"
                    | "scout"
                    | "explore"
                    | "fight"
                    | "home"
                    | "family"
                    | "social"
                    | "build"
                    | "tend_fire"
                    | "mark_territory"
                    | "gather"
            ),
            _ => true,
        }
    }

    /// The work that practises `skill`.
    pub fn work(skill: Skill) -> Doing {
        let first = doings().names.len() - Skill::ALL.len();
        Doing((first + skill as usize) as u8)
    }

    pub fn tag(self) -> &'static str {
        doings().names[usize::from(self.0)]
    }

    fn words(self) -> String {
        match self.tag() {
            "social" => "keep company".into(),
            "family" => "look after family".into(),
            "govern" => "lead and judge".into(),
            "care" => "tend to health".into(),
            "rites" => "keep rites".into(),
            "art" => "make art and play".into(),
            "home" => "keep house".into(),
            "farm" => "farm and herd".into(),
            "work" => "work at a trade".into(),
            "craft" => "make things by hand".into(),
            "learn" => "study".into(),
            tag => tag.replace('_', " "),
        }
    }
}

// Saved by name: the numbers follow the action table and move when it grows.
impl Serialize for Doing {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.tag())
    }
}

impl<'de> Deserialize<'de> for Doing {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        let names = &doings().names;
        let at = names
            .iter()
            .position(|&n| n == name)
            .or_else(|| names.iter().position(|&n| n == "work"));
        Ok(Doing(at.unwrap_or(0) as u8))
    }
}

/// How someone came to know something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// By doing it themselves.
    #[default]
    Tried,
    /// By seeing how it went for someone else.
    Watched,
    /// Someone showed them.
    Taught,
    /// It came to them overnight.
    Slept,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Idea {
    pub when: When,
    pub doing: Doing,
    /// How much better (or worse) than their usual lot this has gone.
    pub worth: f32,
    /// How much they have seen of it; watching counts for less than doing.
    pub seen: f32,
    /// When it became something they know. Absent while it is only a hunch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    #[serde(default)]
    pub how: How,
    /// Whoever they watched or were taught by.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
}

impl Idea {
    pub fn good(&self) -> bool {
        self.worth > 0.0
    }

    /// The worth they can count on: little seen, little believed.
    fn strength(&self) -> f32 {
        let doubt = if self.when.of_work() { WORK_DOUBT } else { DOUBT };
        self.worth * self.seen / (self.seen + doubt)
    }

    /// Whether they have seen enough to call it something they know. Work succeeds or fails by the throw of a die,
    /// so it takes many tries to tell luck from a pattern, and now and then luck looks like one.
    fn convinces(&self) -> bool {
        if self.when.of_work() {
            self.seen >= 12.0 && self.worth.abs() * self.seen.sqrt() >= 1.0
        } else {
            // Writing something off takes more proof than taking to it: they stop trying it, and would not find out.
            let proof = if self.good() { 1.0 } else { 3.0 };
            self.seen >= ENOUGH * proof && self.strength().abs() >= KNOWN * proof
        }
    }

    fn no_longer_convinces(&self) -> bool {
        if self.when.of_work() {
            self.worth.abs() * self.seen.sqrt() < 0.4
        } else {
            self.strength().abs() < NO_LONGER
        }
    }

    /// In plain English, for the life log.
    pub fn told(&self) -> String {
        if self.when.of_work() {
            let goes = if self.good() { "goes well" } else { "goes badly" };
            let (work, when) = (self.doing.tag(), self.when.words());
            return match self.how {
                How::Tried | How::Slept => format!("worked out that {work} {goes} {when}"),
                How::Watched => format!("saw from {} that {work} {goes} {when}", self.from),
                How::Taught => format!("was told by {} that {work} {goes} {when}", self.from),
            };
        }
        let helps = if self.good() {
            "what helps"
        } else {
            "what to avoid"
        };
        let (need, doing) = (self.when.words(), self.doing.words());
        match self.how {
            How::Tried => format!("worked out {helps} when {need}: {doing}"),
            How::Slept => format!("woke up knowing {helps} when {need}: {doing}"),
            How::Watched => format!("saw from {} {helps} when {need}: {doing}", self.from),
            How::Taught => format!("was shown by {} {helps} when {need}: {doing}", self.from),
        }
    }
}

/// A moment of the day that went unlike what they expected, kept until they have slept on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moment {
    pub perception: String,
    pub action: u16,
    /// What it came to, with what it led to.
    pub outcome: f32,
    pub advantage: f32,
    pub surprise: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Insights {
    /// How things usually go for them under each need, to tell good from merely ordinary.
    usual: [f32; When::COUNT],
    /// How many times they have been under each need, up to where that stops mattering.
    times: [u8; When::COUNT],
    ideas: Vec<Idea>,
    day: Vec<Moment>,
}

/// Seen this often, an idea is half believed.
const DOUBT: f32 = 4.0;
const WORK_DOUBT: f32 = 10.0;
/// The believed worth that makes a hunch something they know, and the one below which they no longer do.
const KNOWN: f32 = 0.02;
const NO_LONGER: f32 = 0.006;
/// The least they must have seen of it.
const ENOUGH: f32 = 3.0;
/// More than this and old experience stops outweighing new: the world changes, and so can they.
const LONG_AGO: f32 = 25.0;
const LONG_AGO_AT_WORK: f32 = 150.0;
/// Under a need this many times, they know how it usually goes.
const USUAL_AFTER: u8 = 5;
const MOST_IDEAS: usize = 40;
const MOST_MOMENTS: usize = 4;
/// The most an idea leans a choice either way.
const LEAN: f32 = 0.06;
/// How much of what they expect to gain goes into choosing the day's work.
const WORK_PULL: f32 = 4.0;
const MOST_PULL: f32 = 0.8;

impl Insights {
    pub fn is_empty(&self) -> bool {
        self.ideas.is_empty() && self.day.is_empty()
    }

    /// How much better than usual `reward` is under `need`, moving what is usual a little towards it.
    pub fn advantage(&mut self, when: When, reward: f32) -> f32 {
        let (usual, times) = (&mut self.usual[when as usize], &mut self.times[when as usize]);
        let advantage = reward - *usual;
        *times = times.saturating_add(1);
        *usual += (1.0 / f32::from(*times)).max(0.05) * advantage;
        // Danger hurts whatever they do about it. Until they know how it usually goes they cannot tell what helped.
        if *times <= USUAL_AFTER {
            return 0.0;
        }
        // Work that pays later is dull, not bad: only what hurt counts against a thing.
        if reward >= 0.0 {
            advantage.max(0.0)
        } else {
            advantage.max(reward)
        }
        .clamp(-1.0, 1.0)
    }

    /// Something was done about a need and went `advantage` better than usual. `weight` is 1 for doing it oneself.
    /// Returns the idea when this made it known, or turned it round.
    pub fn feel(
        &mut self,
        when: When,
        doing: Doing,
        advantage: f32,
        weight: f32,
        tick: u64,
        how: How,
        from: &str,
    ) -> Option<&Idea> {
        let at = match self.ideas.iter().position(|i| i.when == when && i.doing == doing) {
            Some(at) => at,
            None => {
                self.make_room();
                self.ideas.push(Idea {
                    when,
                    doing,
                    worth: 0.0,
                    seen: 0.0,
                    since: None,
                    how,
                    from: String::new(),
                });
                self.ideas.len() - 1
            }
        };
        let idea = &mut self.ideas[at];
        let long_ago = if when.of_work() {
            LONG_AGO_AT_WORK
        } else {
            LONG_AGO
        };
        idea.seen = (idea.seen + weight).min(long_ago);
        idea.worth += weight / idea.seen.max(weight) * (advantage - idea.worth);
        if idea.since.is_some() {
            if idea.no_longer_convinces() {
                idea.since = None;
            }
            return None;
        }
        if !idea.convinces() {
            return None;
        }
        idea.since = Some(tick);
        idea.how = how;
        idea.from = from.to_string();
        Some(&self.ideas[at])
    }

    /// A try at `skill` in these circumstances went `advantage` better than a hand like theirs should expect. Each
    /// circumstance is credited only with what the others do not already explain: a bad morning is no proof against
    /// the whole season. Returns what this made known.
    pub fn feel_work(
        &mut self,
        skill: Skill,
        now: &[When],
        advantage: f32,
        weight: f32,
        tick: u64,
        how: How,
        from: &str,
    ) -> Vec<Idea> {
        let doing = Doing::work(skill);
        let explained: Vec<f32> = now
            .iter()
            .map(|&when| {
                let idea = self.ideas.iter().find(|i| i.when == when && i.doing == doing);
                idea.map_or(0.0, Idea::strength)
            })
            .collect();
        let all: f32 = explained.iter().sum();
        now.iter()
            .zip(explained)
            .filter_map(|(&when, own)| {
                self.feel(when, doing, advantage - (all - own), weight, tick, how, from)
                    .cloned()
            })
            .collect()
    }

    /// Takes over what `teacher` knows. They believe it, but a few bad tries of their own can still undo it.
    pub fn be_shown(&mut self, idea: &Idea, teacher: &str, tick: u64) -> &Idea {
        self.ideas
            .retain(|i| i.when != idea.when || i.doing != idea.doing);
        self.make_room();
        self.ideas.push(Idea {
            seen: if idea.when.of_work() {
                idea.seen.min(40.0)
            } else {
                idea.seen.clamp(ENOUGH, 9.0)
            },
            since: Some(tick),
            how: How::Taught,
            from: teacher.to_string(),
            ..idea.clone()
        });
        self.ideas.last().expect("just pushed")
    }

    fn make_room(&mut self) {
        if self.ideas.len() < MOST_IDEAS {
            return;
        }
        // The faintest hunch goes first, and a known idea only when there is nothing else.
        let faintest = (0..self.ideas.len()).min_by(|&a, &b| {
            let rank = |i: &Idea| (i.since.is_some(), i.strength().abs());
            let ((ka, sa), (kb, sb)) = (rank(&self.ideas[a]), rank(&self.ideas[b]));
            ka.cmp(&kb).then(sa.total_cmp(&sb)).then(a.cmp(&b))
        });
        if let Some(at) = faintest {
            self.ideas.remove(at);
        }
    }

    /// What they know, surest first.
    pub fn known(&self) -> Vec<&Idea> {
        let mut known: Vec<&Idea> = self.ideas.iter().filter(|i| i.since.is_some()).collect();
        known.sort_by(|a, b| {
            let by_strength = b.strength().abs().total_cmp(&a.strength().abs());
            by_strength.then((a.when, a.doing).cmp(&(b.when, b.doing)))
        });
        known
    }

    pub fn knows(&self, when: When, doing: Doing) -> bool {
        self.ideas
            .iter()
            .any(|i| i.since.is_some() && i.when == when && i.doing == doing)
    }

    /// Whether they know anything about when `skill` goes well or badly.
    pub fn knows_the_ways_of(&self, skill: Skill) -> bool {
        let doing = Doing::work(skill);
        self.ideas
            .iter()
            .any(|i| i.since.is_some() && i.doing == doing && i.when.of_work())
    }

    /// Whether they know something that helps under `need`, and so have less reason to try things at random.
    pub fn knows_what_helps(&self, when: When) -> bool {
        self.ideas
            .iter()
            .any(|i| i.since.is_some() && i.when == when && i.good())
    }

    /// The best thing they know that `other` does not. What works, and the ways of work, come before warnings.
    pub fn to_show(&self, other: &Insights) -> Option<&Idea> {
        let new = |i: &&Idea| !other.knows(i.when, i.doing);
        let known = self.known();
        let useful = known
            .iter()
            .copied()
            .filter(|i| i.good() || i.when.of_work())
            .find(new);
        useful.or_else(|| known.iter().copied().find(new))
    }

    /// How far each kind of thing leans their choice under `need`, for looking up action by action.
    pub(crate) fn leanings(&self, when: When) -> Leanings {
        let mut by_doing = [0.0; 256];
        let mut any = false;
        for i in self.ideas.iter().filter(|i| i.since.is_some() && i.when == when) {
            by_doing[usize::from(i.doing.0)] = i.strength().clamp(-LEAN, LEAN);
            any = true;
        }
        Leanings { by_doing, any }
    }

    /// How much what they know of work in these circumstances draws them to `skill` now, or puts them off it.
    pub fn work_pull(&self, skill: Skill, now: &[When]) -> f32 {
        let doing = Doing::work(skill);
        self.ideas
            .iter()
            .filter(|i| i.since.is_some() && i.doing == doing && now.contains(&i.when))
            .map(|i| i.strength() * WORK_PULL)
            .sum::<f32>()
            .clamp(-MOST_PULL, MOST_PULL)
    }

    /// `work_pull` for every skill at once.
    pub fn work_pulls(&self, now: &[When]) -> [f32; Skill::ALL.len()] {
        let mut pulls = [0.0; Skill::ALL.len()];
        let first = usize::from(Doing::work(Skill::ALL[0]).0);
        for i in &self.ideas {
            if i.since.is_some() && i.when.of_work() && now.contains(&i.when) {
                pulls[usize::from(i.doing.0) - first] += i.strength() * WORK_PULL;
            }
        }
        pulls.map(|p| p.clamp(-MOST_PULL, MOST_PULL))
    }

    /// Keeps a moment for the night if it was among the day's most surprising.
    pub fn keep_moment(&mut self, surprise: f32, moment: impl FnOnce() -> Moment) {
        if self.day.len() < MOST_MOMENTS {
            self.day.push(moment());
            return;
        }
        let dullest = (0..self.day.len()).min_by(|&a, &b| {
            let by_surprise = self.day[a].surprise.abs().total_cmp(&self.day[b].surprise.abs());
            by_surprise.then(a.cmp(&b))
        });
        if let Some(at) = dullest.filter(|&at| self.day[at].surprise.abs() < surprise.abs()) {
            self.day[at] = moment();
        }
    }

    pub fn take_day(&mut self) -> Vec<Moment> {
        std::mem::take(&mut self.day)
    }

    pub fn forget_all(&mut self) {
        *self = Insights::default();
    }
}

pub(crate) struct Leanings {
    by_doing: [f32; 256],
    any: bool,
}

impl Leanings {
    pub(crate) fn none() -> Self {
        Leanings {
            by_doing: [0.0; 256],
            any: false,
        }
    }

    pub(crate) fn of(&self, action: usize) -> f32 {
        if !self.any {
            return 0.0;
        }
        Doing::of(action).map_or(0.0, |d| self.by_doing[usize::from(d.0)])
    }
}

#[cfg(test)]
#[path = "insight_tests.rs"]
mod tests;
