//! Crafts travel with trade. When a caravan arrives from a tribe known for a
//! craft, the buyer and a few of their people around them pick up something of
//! it from the trader: how the river tribe sets its nets, how the hill tribe
//! splits stone. Half what watching their own kin would teach, and never past
//! what the trader's tribe knows. So the skills of one people spread along the
//! roads they trade on.

use crate::organism::skills::{self, Skill};
use crate::sim::economy::tribe_crafts::KNOWN_FOR;
use crate::sim::simulation::Simulation;

/// How many of the buyer's people, besides the buyer, gather round the trader.
const ONLOOKERS: usize = 3;
/// How close they must be to the buyer to see the trader's ways.
const ONLOOKER_REACH: i32 = 6;

fn ready(o: &crate::organism::organism::Organism, skill: Skill) -> bool {
    o.alive
        && o.age_stage() != crate::sim::people::age_stage::AgeStage::Infant
        && o.health >= 0.4
        && o.fear_level < 0.6
        && o.energy >= 0.25
        && o.hydration >= 0.25
        && !o.skills.dreads(skill)
}

impl Simulation {
    /// A caravan from `sender_lineage` was received by `buyer`; `trader` is the
    /// sender's person who made the trade, if they are still about.
    pub(crate) fn share_craft_by_trade(&mut self, sender_lineage: &str, buyer: usize, trader: Option<usize>) {
        let Some(skill) = self.tribe_craft(sender_lineage) else {
            return;
        };
        let customer = &self.organisms[buyer];
        if !customer.alive || customer.lineage_id == sender_lineage {
            return;
        }
        let at = (customer.x as i32, customer.y as i32);
        let distance =
            |o: &crate::organism::organism::Organism| (o.x as i32 - at.0).abs() + (o.y as i32 - at.1).abs();
        // A shipment carries examples of the regional craft. Demonstrating
        // advanced techniques requires the actual artisan at the market.
        let present = trader.filter(|&i| {
            self.organisms.get(i).is_some_and(|o| {
                o.lineage_id == sender_lineage && ready(o, skill) && distance(o) <= ONLOOKER_REACH
            })
        });
        let shown = present
            .map(|t| self.organisms[t].skills.level(skill))
            .unwrap_or(0.0)
            .max(KNOWN_FOR);
        let tribe_name = self.tribe_name(sender_lineage);
        let buyer_lineage = self.organisms[buyer].lineage_id;
        let mut nearby: Vec<_> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|&(i, o)| {
                i != buyer
                    && o.lineage_id == buyer_lineage
                    && distance(o) <= ONLOOKER_REACH
                    && ready(o, skill)
                    && o.journey.is_none()
                    && o.skills.level(skill) + 0.05 < shown
            })
            .map(|(i, o)| {
                let score =
                    o.traits.curiosity + o.skills.feeling(skill) + 0.5 * (shown - o.skills.level(skill));
                (i, score, distance(o))
            })
            .collect();
        nearby.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
        let mut learners: Vec<_> = nearby.into_iter().take(ONLOOKERS).map(|(i, _, _)| i).collect();
        if ready(customer, skill) {
            learners.push(buyer);
        }
        if let Some(t) = present {
            if let Some(local) = self.tribe_craft(buyer_lineage.as_str()).filter(|&s| s != skill) {
                if ready(customer, local) && ready(&self.organisms[t], local) {
                    let before = self.organisms[t].skills.level(local);
                    let gain = skills::watching_gain(before, customer.skills.level(local), 1.) * 0.5;
                    if gain > 0. {
                        self.organisms[t].skills.set(local, before + gain);
                        self.people.lessons_watched += 1;
                    }
                }
            }
        }
        let tick = self.tick_count;
        for i in learners {
            let (before, after) = {
                let o = &mut self.organisms[i];
                let aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
                let before = o.skills.level(skill);
                o.skills.set(
                    skill,
                    before + skills::watching_gain(before, shown, aptitude) * 0.5,
                );
                (before, o.skills.level(skill))
            };
            if after > before {
                self.people.lessons_watched += 1;
                if let Some(t) = present {
                    let id = self.organisms[t].id.to_string();
                    let bond = self.organisms[i].org_trust.entry(id).or_default();
                    *bond = (*bond + 0.01).min(1.);
                }
            }
            if before < 0.01 && after >= 0.01 {
                self.organisms[i].log_life(tick, "learned", way_of(&tribe_name, skill));
            }
        }
    }
}

/// "learned the Ash way of fishing from a trader"
fn way_of(tribe: &str, skill: Skill) -> String {
    format!("learned the {tribe} way of {} from a trader", skill.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_tribes() -> Simulation {
        let mut sim = Simulation::new(17);
        sim.organisms.truncate(6);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.age = o.max_age / 3;
            o.skills = Default::default();
            o.lineage_id = if i < 3 { "river".into() } else { "hill".into() };
            o.x = if i < 3 { 20.0 } else { 50.0 + i as f32 };
            o.y = 50.0;
        }
        sim.tribes.lineage_names.insert("river".into(), "Ash".into());
        sim
    }

    #[test]
    fn a_buyer_and_those_around_learn_the_traders_craft() {
        let mut sim = two_tribes();
        sim.economy.lineage_crafts.insert("river".into(), Skill::Fishing);
        sim.organisms[0].skills.set(Skill::Fishing, 0.8);
        sim.organisms[0].x = 52.;
        for _ in 0..30 {
            sim.share_craft_by_trade("river", 3, Some(0));
        }
        for i in 3..6 {
            let level = sim.organisms[i].skills.level(Skill::Fishing);
            assert!(level > 0.05 && level < 0.8, "person {i}: {level}");
        }
        assert!(sim.organisms[3]
            .life_log
            .iter()
            .any(|e| e.text == "learned the Ash way of fishing from a trader"));
        assert_eq!(
            sim.organisms[1].skills.level(Skill::Fishing),
            0.0,
            "the trader's own tribe at home learns nothing"
        );
    }

    #[test]
    fn visiting_artisans_can_learn_in_return_but_absent_sellers_cannot() {
        let mut s = two_tribes();
        s.economy.lineage_crafts.insert("river".into(), Skill::Fishing);
        s.economy.lineage_crafts.insert("hill".into(), Skill::Building);
        s.organisms[3].skills.set(Skill::Building, 0.9);
        s.organisms[0].skills.set(Skill::Fishing, 0.9);
        s.share_craft_by_trade("river", 3, Some(0));
        let remote = s.organisms[3].skills.level(Skill::Fishing);
        assert_eq!(s.organisms[0].skills.level(Skill::Building), 0.);
        s.organisms[0].x = 52.;
        s.share_craft_by_trade("river", 3, Some(0));
        assert!(s.organisms[0].skills.level(Skill::Building) > 0.);
        assert!(s.organisms[3].skills.level(Skill::Fishing) > 2. * remote);
        assert!(s.organisms[3].org_trust[s.organisms[0].id.as_str()] > 0.);
    }

    #[test]
    fn frightened_or_reluctant_onlookers_do_not_learn() {
        let mut s = two_tribes();
        s.economy.lineage_crafts.insert("river".into(), Skill::Fishing);
        s.organisms[4].fear_level = 0.8;
        s.organisms[5].skills.set_feeling(Skill::Fishing, -1.);
        s.share_craft_by_trade("river", 3, None);
        assert!(s.organisms[3].skills.level(Skill::Fishing) > 0.);
        assert_eq!(s.organisms[4].skills.level(Skill::Fishing), 0.);
        assert_eq!(s.organisms[5].skills.level(Skill::Fishing), 0.);
    }

    #[test]
    fn a_tribe_known_for_nothing_passes_nothing_on() {
        let mut sim = two_tribes();
        sim.organisms[0].skills.set(Skill::Fishing, 0.8);
        sim.share_craft_by_trade("river", 3, Some(0));
        assert_eq!(sim.organisms[3].skills.level(Skill::Fishing), 0.0);
    }
}
