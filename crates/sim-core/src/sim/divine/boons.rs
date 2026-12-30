//! The gods' gifts to a people. When a tribe enters a new age the player is offered three gifts, may give one,
//! and the other two are gone for good. A gift shapes how the tribe lives from then on: what work its people
//! turn to, how they raise children, how the neighbours see them. Every gift asks for something in return, so
//! none is right for every tribe.
//!
//! A tribe is offered gifts at its first [`CHOICES`] new ages, always one from each of the three groups. When
//! the player lets a year pass the elders choose for themselves.

use super::ports::*;
use crate::sim::cosmos::YEAR_LENGTH_TICKS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many ages bring a choice: four gifts in each group, one of each group per choice.
pub const CHOICES: usize = 4;
/// How long the gods may think about it.
pub const OFFER_TICKS: u64 = YEAR_LENGTH_TICKS;
/// Ticks between looks at who entered an age, and at who was born into a gifted tribe.
pub const BOON_STEP: u64 = 60;
/// People a tribe needs before the gods are asked.
const MIN_TRIBE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boon {
    // How they live.
    Healers,
    BigFamilies,
    Hardy,
    LoreKeepers,
    // What they live from.
    Seafarers,
    Farmers,
    Hunters,
    Builders,
    // How they stand with their neighbours.
    Feared,
    Peacemakers,
    Traders,
    Devout,
}

pub const GROUPS: [[Boon; CHOICES]; 3] = [
    [Boon::Healers, Boon::BigFamilies, Boon::Hardy, Boon::LoreKeepers],
    [Boon::Seafarers, Boon::Farmers, Boon::Hunters, Boon::Builders],
    [Boon::Feared, Boon::Peacemakers, Boon::Traders, Boon::Devout],
];

impl Boon {
    pub fn name(self) -> &'static str {
        match self {
            Boon::Healers => "healers",
            Boon::BigFamilies => "big_families",
            Boon::Hardy => "hardy",
            Boon::LoreKeepers => "lore_keepers",
            Boon::Seafarers => "seafarers",
            Boon::Farmers => "farmers",
            Boon::Hunters => "hunters",
            Boon::Builders => "builders",
            Boon::Feared => "feared",
            Boon::Peacemakers => "peacemakers",
            Boon::Traders => "traders",
            Boon::Devout => "devout",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        GROUPS.iter().flatten().copied().find(|b| b.name() == name)
    }

    /// How the event log says the tribe is from now on.
    fn became(self) -> &'static str {
        match self {
            Boon::Healers => "became a people of healers",
            Boon::BigFamilies => "became a people of big families",
            Boon::Hardy => "became a hardy people who need little",
            Boon::LoreKeepers => "became keepers of lore",
            Boon::Seafarers => "became a people of the water",
            Boon::Farmers => "became a people of the fields",
            Boon::Hunters => "became a people of the hunt",
            Boon::Builders => "became a people of builders",
            Boon::Feared => "became fierce, and their neighbours fear them",
            Boon::Peacemakers => "became makers of peace",
            Boon::Traders => "became a people of traders",
            Boon::Devout => "became devout, and hold the gods to their word",
        }
    }
}

/// The gifts one tribe holds, as its people carry them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boons(u16);

impl Boons {
    pub fn of(held: &[Boon]) -> Self {
        Self(held.iter().fold(0, |all, &b| all | 1 << b as u16))
    }

    pub fn has(self, boon: Boon) -> bool {
        self.0 & (1 << boon as u16) != 0
    }

    fn pick(self, shares: &[(Boon, f32)]) -> f32 {
        shares
            .iter()
            .filter(|(b, _)| self.has(*b))
            .map(|(_, share)| share)
            .product()
    }

    /// Multiplies what a day costs in food.
    pub fn hunger(self) -> f32 {
        self.pick(&[(Boon::Hardy, 0.88), (Boon::BigFamilies, 1.08)])
    }

    /// Multiplies the wait between two children.
    pub fn birth_wait(self) -> f32 {
        self.pick(&[
            (Boon::BigFamilies, 0.7),
            (Boon::Hardy, 1.2),
            (Boon::LoreKeepers, 1.15),
        ])
    }

    /// Multiplies what is left of a sickness each tick.
    pub fn mending(self) -> f32 {
        self.pick(&[(Boon::Healers, 0.994)])
    }

    /// Multiplies what practice and study teach.
    pub fn learning(self) -> f32 {
        self.pick(&[(Boon::LoreKeepers, 1.3)])
    }

    /// Multiplies the harm done in a fight.
    pub fn might(self) -> f32 {
        self.pick(&[
            (Boon::Feared, 1.25),
            (Boon::Hunters, 1.08),
            (Boon::Healers, 0.88),
            (Boon::Peacemakers, 0.85),
            (Boon::Traders, 0.92),
        ])
    }

    /// Multiplies the odds of a try at a kind of work, by the skill's name.
    pub fn work(self, skill: &str) -> f32 {
        if self.0 == 0 {
            return 1.0;
        }
        match skill {
            "fishing" => self.pick(&[(Boon::Seafarers, 1.35), (Boon::Builders, 0.9)]),
            "farming" => self.pick(&[
                (Boon::Farmers, 1.3),
                (Boon::Seafarers, 0.85),
                (Boon::Hunters, 0.85),
            ]),
            "hunting" => self.pick(&[(Boon::Hunters, 1.35), (Boon::Farmers, 0.8), (Boon::Builders, 0.9)]),
            "foraging" => self.pick(&[(Boon::LoreKeepers, 0.9)]),
            "building" | "quarrying" | "woodcutting" => self.pick(&[(Boon::Builders, 1.3)]),
            "crafting" => self.pick(&[(Boon::Traders, 1.25)]),
            "healing" => self.pick(&[(Boon::Healers, 1.4)]),
            _ => 1.0,
        }
    }

    /// How well even the tribe's untaught swim: who lives from the water has to be at home in it.
    pub fn swim(self) -> f32 {
        if self.has(Boon::Seafarers) {
            0.6
        } else {
            0.0
        }
    }

    /// How much a tribe's people lean toward a kind of work when they choose their day.
    pub fn calling(self, skill: &str) -> f32 {
        let called = match skill {
            "fishing" => self.has(Boon::Seafarers),
            "farming" => self.has(Boon::Farmers),
            "hunting" => self.has(Boon::Hunters),
            "quarrying" | "woodcutting" => self.has(Boon::Builders),
            _ => false,
        };
        if called {
            0.2
        } else {
            0.0
        }
    }

    /// What a neighbour thinks of the tribe a little more each day.
    pub fn standing(self) -> f32 {
        f32::from(i8::from(self.has(Boon::Peacemakers)) - i8::from(self.has(Boon::Feared))) * 0.02
    }

    /// Multiplies the land goods the tribe brings home to trade.
    pub fn wares(self) -> f32 {
        self.pick(&[(Boon::Traders, 1.35)])
    }

    /// What one prayer, answered or forsaken, does to the tribe's faith.
    pub fn prayer_weight(self) -> i32 {
        1 + i32::from(self.has(Boon::Devout))
    }
}

/// Three gifts waiting for the player's choice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoonOffer {
    pub lineage: String,
    /// The age the tribe entered, by name.
    pub age: String,
    pub options: Vec<Boon>,
    pub made: u64,
    pub expires: u64,
}

/// The gifts given and refused, saved with the world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoonBook {
    pub offers: Vec<BoonOffer>,
    pub held: BTreeMap<String, Vec<Boon>>,
    /// Gifts a tribe was offered and did not get.
    pub refused: BTreeMap<String, Vec<Boon>>,
    /// The furthest age each tribe was seen in. A tribe that falls back and climbs again is not asked twice.
    pub ages: BTreeMap<String, u8>,
}

impl BoonBook {
    pub fn of(&self, lineage: &str) -> Boons {
        self.held.get(lineage).map_or(Boons::default(), |h| Boons::of(h))
    }

    /// What a tribe may still be offered in each group.
    fn open(&self, lineage: &str) -> [Vec<Boon>; 3] {
        let gone =
            |map: &BTreeMap<String, Vec<Boon>>, b: &Boon| map.get(lineage).is_some_and(|v| v.contains(b));
        GROUPS.map(|group| {
            group
                .into_iter()
                .filter(|b| !gone(&self.held, b) && !gone(&self.refused, b))
                .collect()
        })
    }
}

pub(crate) trait BoonRules: World {
    fn tick_boons(&mut self) {
        let now = self.now();
        if !crate::sim::beat::falls(now, BOON_STEP) {
            return;
        }
        self.watch_ages(now);
        self.elders_choose(now);
        self.carry_boons();
    }

    /// Offers three gifts to every tribe that has entered an age it never knew.
    fn watch_ages(&mut self, now: u64) {
        let mut living: Vec<(String, usize)> = self
            .camps()
            .filter(|(id, camp)| camp.population > 0 && !id.is_empty())
            .map(|(id, camp)| (id.to_string(), camp.population))
            .collect();
        living.sort();
        for (lineage, population) in &living {
            let age = self.age_code(lineage);
            let Some(&known) = self.divine().boons.ages.get(lineage) else {
                // A tribe that arrives, or a world saved before there were gifts: its age is no news.
                self.divine_mut().boons.ages.insert(lineage.clone(), age);
                continue;
            };
            if age <= known || *population < MIN_TRIBE {
                continue;
            }
            self.divine_mut().boons.ages.insert(lineage.clone(), age);
            self.offer_boons(lineage, now);
        }
        let alive = |lineage: &str| {
            living
                .binary_search_by(|(id, _)| id.as_str().cmp(lineage))
                .is_ok()
        };
        let book = &mut self.divine_mut().boons;
        book.offers.retain(|o| alive(&o.lineage));
        book.held.retain(|l, _| alive(l));
        book.refused.retain(|l, _| alive(l));
        book.ages.retain(|l, _| alive(l));
    }

    fn offer_boons(&mut self, lineage: &str, now: u64) {
        // A choice still open when the next age comes is made by the elders first.
        if let Some(i) = self
            .divine()
            .boons
            .offers
            .iter()
            .position(|o| o.lineage == lineage)
        {
            self.elders_take(i);
        }
        let open = self.divine().boons.open(lineage);
        if open.iter().any(Vec::is_empty) {
            return;
        }
        let options: Vec<Boon> = open
            .iter()
            .map(|group| group[((self.roll() * group.len() as f32) as usize).min(group.len() - 1)])
            .collect();
        let age = self.age_name(lineage);
        self.divine_mut().boons.offers.push(BoonOffer {
            lineage: lineage.to_string(),
            age,
            options,
            made: now,
            expires: now + OFFER_TICKS,
        });
    }

    fn elders_choose(&mut self, now: u64) {
        while let Some(i) = self.divine().boons.offers.iter().position(|o| now >= o.expires) {
            self.elders_take(i);
        }
    }

    fn elders_take(&mut self, offer: usize) {
        let options = self.divine().boons.offers[offer].options.len();
        let pick = ((self.roll() * options as f32) as usize).min(options - 1);
        let boon = self.divine().boons.offers[offer].options[pick];
        self.settle_boon(offer, boon, false);
    }

    /// Gives a waiting tribe one of the gifts it was offered. False when it is not waiting, or not for this.
    fn choose_boon(&mut self, lineage: &str, boon: &str) -> bool {
        let Some(boon) = Boon::parse(boon) else {
            return false;
        };
        let Some(offer) = self
            .divine()
            .boons
            .offers
            .iter()
            .position(|o| o.lineage == lineage && o.options.contains(&boon))
        else {
            return false;
        };
        self.settle_boon(offer, boon, true);
        self.carry_boons();
        true
    }

    fn settle_boon(&mut self, offer: usize, boon: Boon, by_player: bool) {
        let offer = self.divine_mut().boons.offers.remove(offer);
        let now = self.now();
        let book = &mut self.divine_mut().boons;
        book.held.entry(offer.lineage.clone()).or_default().push(boon);
        book.refused
            .entry(offer.lineage.clone())
            .or_default()
            .extend(offer.options.into_iter().filter(|&b| b != boon));
        let name = self
            .name_of(&offer.lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        let thought = if by_player {
            "the gods have given us a gift"
        } else {
            "the elders have chosen our way"
        };
        for o in self
            .people_mut()
            .iter_mut()
            .filter(|o| o.alive() && o.lineage_id() == offer.lineage)
        {
            o.set_hope((o.hope() + 0.15).min(1.0));
            if by_player {
                o.set_awe((o.awe() + 0.15).min(1.0));
            }
            o.think(thought, now);
        }
        let detail = if by_player {
            format!("{} by the gift of the gods", boon.became())
        } else {
            format!("{} by the choice of their elders", boon.became())
        };
        self.event("milestone", &name, &detail);
    }

    /// Everyone carries the gifts of the tribe they belong to: the newborn, the married-in and the taken-in too.
    fn carry_boons(&mut self) {
        let (divine, people) = self.blessings();
        for o in people.iter_mut().filter(|o| o.alive()) {
            o.set_boons(if divine.boons.held.is_empty() {
                Boons::default()
            } else {
                divine.boons.of(o.lineage_id().as_str())
            });
        }
    }
}

#[cfg(test)]
#[path = "boons_tests.rs"]
mod tests;
