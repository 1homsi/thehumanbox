use crate::organism::organism::{generalization_key, QRow, QRowExt};
use crate::organism::skills::Skill;
use crate::sim::simulation::Simulation;
use std::collections::BTreeMap;

pub type Customs = BTreeMap<String, QRow>;

const FIRST_WORD: f32 = 0.5;
const SETTLING: f32 = 0.1;
const FORESIGHT: f32 = 0.88;
pub(crate) const MOST_SITUATIONS: usize = 2048;
pub(crate) const MOST_WAYS: usize = 96;

const TELLING: usize = 8;

pub fn leanings(customs: &Customs) -> (Option<Skill>, Option<Skill>) {
    let mut found = [(0.0f32, 0usize); Skill::ALL.len()];
    for &(action, value) in customs.values().flatten() {
        if let Some(skill) = Skill::of_action(usize::from(action)) {
            let slot = &mut found[Skill::ALL.iter().position(|&s| s == skill).unwrap_or(0)];
            slot.0 += value;
            slot.1 += 1;
        }
    }
    let known: Vec<(Skill, f32)> = Skill::ALL
        .into_iter()
        .zip(found)
        .filter(|&(_, (_, seen))| seen >= TELLING)
        .map(|(skill, (sum, seen))| (skill, sum / seen as f32))
        .collect();
    let favoured = known
        .iter()
        .copied()
        .filter(|&(_, mean)| mean > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
    let shunned = known
        .iter()
        .copied()
        .filter(|&(_, mean)| mean < 0.0)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    (favoured.map(|(skill, _)| skill), shunned.map(|(skill, _)| skill))
}

pub(crate) fn custom_for<'a>(customs: Option<&'a Customs>, perception: &str) -> Option<&'a QRow> {
    customs?.get(&generalization_key(perception)?)
}

impl Simulation {
    pub(crate) fn customs_of(&self, lineage: &str) -> Option<&Customs> {
        self.tribes.lineage_customs.get(lineage)
    }

    pub(crate) fn learn_custom(
        &mut self,
        lineage: &str,
        perception: &str,
        action: usize,
        reward: f32,
        best_next: f32,
        terminal: bool,
    ) {
        let (Some(key), Ok(action)) = (generalization_key(perception), u16::try_from(action)) else {
            return;
        };
        if !self.tribes.lineage_customs.contains_key(lineage) {
            self.tribes
                .lineage_customs
                .insert(lineage.to_string(), Customs::new());
        }
        let Some(customs) = self.tribes.lineage_customs.get_mut(lineage) else {
            return;
        };
        if !customs.contains_key(&key) && customs.len() >= MOST_SITUATIONS {
            return;
        }
        let row = customs.entry(key).or_default();
        let known = row.iter().any(|&(a, _)| a == action);
        if !known && row.len() >= MOST_WAYS {
            return;
        }
        let was = row.get_q(action);
        let found = reward + if terminal { 0.0 } else { FORESIGHT * best_next };
        let rate = if known { SETTLING } else { FIRST_WORD };
        row.set_q(action, was + rate * (found - was));
    }

    pub(crate) fn hand_down_customs(&mut self, from: &str, to: &str) {
        if let Some(customs) = self.tribes.lineage_customs.get(from).cloned() {
            self.tribes.lineage_customs.insert(to.to_string(), customs);
        }
    }

    pub(crate) fn forget_customs(&mut self, lineage: &str) {
        self.tribes.lineage_customs.remove(lineage);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUNGRY: &str = "200000000000000000000";

    #[test]
    fn a_tribe_takes_a_first_finding_to_heart_and_settles_on_what_keeps_happening() {
        let mut sim = Simulation::new(4);
        sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
        let key = generalization_key(HUNGRY).unwrap();
        let after_one = sim.customs_of("river").unwrap()[&key].get_q(8);
        assert!((after_one - 0.2).abs() < 1e-6);
        for _ in 0..80 {
            sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
        }
        let settled = sim.customs_of("river").unwrap()[&key].get_q(8);
        assert!((settled - 0.4).abs() < 0.01, "{settled}");
        sim.learn_custom("river", HUNGRY, 12, -0.3, 5.0, true);
        let ended = sim.customs_of("river").unwrap()[&key].get_q(12);
        assert!(
            (ended + 0.15).abs() < 1e-6,
            "what follows a death teaches nothing: {ended}"
        );
        assert!(sim.customs_of("hill").is_none());
    }

    #[test]
    fn people_in_like_situations_add_to_the_same_custom() {
        let mut sim = Simulation::new(4);
        let mut with_a_neighbour = HUNGRY.as_bytes().to_vec();
        with_a_neighbour[7] = b'1';
        let with_a_neighbour = String::from_utf8(with_a_neighbour).unwrap();
        sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
        sim.learn_custom("river", &with_a_neighbour, 8, 0.4, 0.0, false);
        let customs = sim.customs_of("river").unwrap();
        assert_eq!(customs.len(), 1);
        assert!(custom_for(Some(customs), &with_a_neighbour).is_some());
        assert!(custom_for(Some(customs), "100000000000000000000").is_none());
        assert!(custom_for(None, HUNGRY).is_none());
    }

    #[test]
    fn a_tribes_customs_lean_toward_the_trade_that_paid_and_away_from_the_one_that_cost() {
        let mut sim = Simulation::new(4);
        assert_eq!(leanings(&Customs::new()), (None, None));
        for state in 0..TELLING {
            let mut key = HUNGRY.as_bytes().to_vec();
            key[2] = b"XNSEWO"[state % 6];
            key[3] = b"XNSEWO"[state / 6];
            let key = String::from_utf8(key).unwrap();
            sim.learn_custom("river", &key, 34, 0.3, 0.0, false);
            sim.learn_custom("river", &key, 121, -0.2, 0.0, false);
            sim.learn_custom("river", &key, 28, 0.1, 0.0, false);
        }
        let customs = sim.customs_of("river").unwrap();
        assert_eq!(customs.len(), TELLING);
        assert_eq!(leanings(customs), (Some(Skill::Foraging), Some(Skill::Hunting)));
        sim.learn_custom("hill", HUNGRY, 34, 0.3, 0.0, false);
        assert_eq!(
            leanings(sim.customs_of("hill").unwrap()),
            (None, None),
            "too little to tell"
        );
    }

    #[test]
    fn customs_stay_within_bounds() {
        let mut sim = Simulation::new(4);
        for action in 0..MOST_WAYS + 20 {
            sim.learn_custom("river", HUNGRY, action, 0.1, 0.0, false);
        }
        let key = generalization_key(HUNGRY).unwrap();
        assert_eq!(sim.customs_of("river").unwrap()[&key].len(), MOST_WAYS);
        sim.learn_custom("river", HUNGRY, 3, 0.9, 0.0, false);
        assert!(sim.customs_of("river").unwrap()[&key].get_q(3) > 0.1);
        sim.learn_custom("river", "too short", 3, 0.9, 0.0, false);
        sim.learn_custom("river", HUNGRY, 70_000, 0.9, 0.0, false);
        assert_eq!(sim.customs_of("river").unwrap().len(), 1);
    }

    #[test]
    fn a_new_tribe_leaves_with_its_parents_customs_and_a_dead_one_takes_its_own_along() {
        let mut sim = Simulation::new(4);
        sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
        sim.hand_down_customs("river", "delta");
        sim.learn_custom("delta", HUNGRY, 9, 0.2, 0.0, false);
        let key = generalization_key(HUNGRY).unwrap();
        assert_eq!(sim.customs_of("delta").unwrap()[&key].len(), 2);
        assert_eq!(sim.customs_of("river").unwrap()[&key].len(), 1);
        sim.forget_customs("river");
        assert!(sim.customs_of("river").is_none());
        assert!(sim.customs_of("delta").is_some());
        sim.hand_down_customs("nobody", "orphans");
        assert!(sim.customs_of("orphans").is_none());
    }
}
