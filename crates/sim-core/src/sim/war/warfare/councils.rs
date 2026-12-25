//! Once a day a tribe's ruler looks at its quarrels and its wars. One whose people are on bad terms with a
//! neighbour may take them to war, the bolder the likelier; one whose people are losing a war or have buried
//! several of their own may sue for peace. Both go through `parley.rs`, like the same acts done face to face.

use super::*;
use crate::intern::Sym;
use crate::sim::cosmos::DAY_LENGTH;
use rand::RngExt;

/// A ruler thinks of peace once their people are this weary, even when they are not losing.
const TIRED: f32 = 0.2;
/// The chance in a day that a ruler who wants peace sends for it, before weariness adds to it.
const SUES: f32 = 0.25;

pub(crate) trait Councils: World {
    fn tick_councils(&mut self) {
        if !crate::sim::beat::lands(self.now(), DAY_LENGTH, DAY_LENGTH / 5) {
            return;
        }
        self.sue_for_peace();
        self.weigh_war();
    }

    fn ruler_of(&self, lineage: &str) -> Option<usize> {
        let leader = self.leader(lineage);
        let ours = |o: &Self::Fighter| o.alive() && o.lineage_id() == lineage;
        self.fighters()
            .iter()
            .position(|o| ours(o) && Some(o.id().as_str()) == leader)
            .or_else(|| self.fighters().iter().position(|o| ours(o) && o.is_leader()))
    }

    fn sue_for_peace(&mut self) {
        let sides: Vec<(String, String, i32)> = self
            .campaigns()
            .diplomacy()
            .wars
            .iter()
            .filter(|w| w.active() && w.fought > 0)
            .flat_map(|w| {
                [
                    (w.attacker.clone(), w.defender.clone(), w.score),
                    (w.defender.clone(), w.attacker.clone(), -w.score),
                ]
            })
            .collect();
        for (us, them, score) in sides {
            let weary = self.war_weariness(&us);
            if score >= 0 && weary < TIRED {
                continue;
            }
            let Some(ruler) = self.ruler_of(&us) else {
                continue;
            };
            // The other side may have ended it a moment ago.
            if !self
                .campaigns()
                .diplomacy()
                .wars
                .iter()
                .any(|w| w.active() && w.between(&us, &them))
                || self.draws().random::<f32>() >= SUES + weary
            {
                continue;
            }
            let name = self.fighters()[ruler].name().to_string();
            if self.conclude_peace(ruler, &them).is_ok() {
                let line = format!("sued the {} for peace", self.tribe_name(&them));
                self.event(self.now(), "treaty", &name, &line);
            }
        }
    }

    fn weigh_war(&mut self) {
        let at_war = self.lineages_at_war();
        let mut tribes: std::collections::BTreeMap<Sym, Vec<usize>> = Default::default();
        for (i, o) in self.fighters().iter().enumerate().filter(|(_, o)| o.alive()) {
            tribes.entry(o.lineage_id()).or_default().push(i);
        }
        tribes.retain(|l, m| m.len() >= BORDER_WAR_MIN_POP && !at_war.contains(l.as_str()));
        for (us, members) in &tribes {
            let mood = tribe_mood(self.fighters(), members);
            let mut foes: Vec<(f32, Sym)> = tribes
                .keys()
                .filter(|them| *them != us)
                .map(|them| {
                    let mood = mood.get(them).copied().unwrap_or(0.0);
                    (self.opinion_with_mood(us, them, mood), *them)
                })
                .filter(|(opinion, _)| *opinion <= BORDER_WAR_ATTITUDE_THRESHOLD)
                .collect();
            if foes.is_empty() {
                continue;
            }
            foes.sort_by(|x, y| x.0.total_cmp(&y.0).then_with(|| x.1.cmp(&y.1)));
            let Some(ruler) = self.ruler_of(us) else {
                continue;
            };
            let boldness = self.fighters()[ruler].aggression();
            if self.draws().random::<f32>() >= boldness * -foes[0].0 {
                continue;
            }
            let name = self.fighters()[ruler].name().to_string();
            for (_, them) in foes {
                if self.proclaim_war(ruler, &them).is_ok() {
                    let line = format!("called their people to war with the {}", self.tribe_name(&them));
                    self.event(self.now(), "warfare", &name, &line);
                    break;
                }
            }
        }
    }
}
impl<T: World> Councils for T {}

#[cfg(test)]
#[path = "councils_tests.rs"]
mod tests;
