use super::ports::*;
use std::collections::BTreeMap;

pub type Customs = BTreeMap<String, Practice>;

const FIRST_WORD: f32 = 0.5;
const SETTLING: f32 = 0.1;
const FORESIGHT: f32 = 0.88;
pub(crate) const MOST_SITUATIONS: usize = 2048;
pub(crate) const MOST_WAYS: usize = 96;

const TELLING: usize = 8;

pub(crate) fn leanings<S: Copy + Ord, const N: usize>(
    customs: &Customs,
    skills: [S; N],
    of_action: impl Fn(usize) -> Option<S>,
) -> (Option<S>, Option<S>) {
    let mut found = [(0.0f32, 0usize); N];
    for &(action, value) in customs.values().flatten() {
        if let Some(skill) = of_action(usize::from(action)) {
            let slot = &mut found[skills.iter().position(|&s| s == skill).unwrap_or(0)];
            slot.0 += value;
            slot.1 += 1;
        }
    }
    let known: Vec<(S, f32)> = skills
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

pub(crate) trait Traditions: World {
    fn customs_of(&self, lineage: &str) -> Option<&Customs> {
        self.tribes().lineage_customs.get(lineage)
    }

    fn learn_custom(
        &mut self,
        lineage: &str,
        perception: &str,
        action: usize,
        reward: f32,
        best_next: f32,
        terminal: bool,
    ) {
        let (Some(key), Ok(action)) = (Self::situation(perception), u16::try_from(action)) else {
            return;
        };
        if !self.tribes().lineage_customs.contains_key(lineage) {
            self.tribes_mut()
                .lineage_customs
                .insert(lineage.to_string(), Customs::new());
        }
        let Some(customs) = self.tribes_mut().lineage_customs.get_mut(lineage) else {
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
        let was = Self::prior(row, action);
        let found = reward + if terminal { 0.0 } else { FORESIGHT * best_next };
        let rate = if known { SETTLING } else { FIRST_WORD };
        Self::teach(row, action, was + rate * (found - was));
    }

    fn hand_down_customs(&mut self, from: &str, to: &str) {
        if let Some(customs) = self.tribes().lineage_customs.get(from).cloned() {
            self.tribes_mut().lineage_customs.insert(to.to_string(), customs);
        }
    }

    fn forget_customs(&mut self, lineage: &str) {
        self.tribes_mut().lineage_customs.remove(lineage);
    }
}
impl<T: World> Traditions for T {}

#[cfg(test)]
#[path = "customs_tests.rs"]
mod tests;
