use crate::intern::Sym;
use std::collections::BTreeMap;

/// A person's grudges and friendships, and the last hand to wound them.
#[derive(Clone, Debug, Default)]
pub struct Conflict {
    last_blow: Option<Sym>,
    last_challenged: u64,
    lineage_attitudes: BTreeMap<Sym, f32>,
}
impl Conflict {
    pub(crate) fn from_saved(last_challenged: u64, lineage_attitudes: BTreeMap<Sym, f32>) -> Self {
        Self {
            last_challenged,
            lineage_attitudes,
            last_blow: None,
        }
    }
    pub(crate) fn last_blow(&self) -> Option<Sym> {
        self.last_blow
    }
    pub(crate) fn struck_by(&mut self, by: Option<Sym>) {
        self.last_blow = by;
    }
    pub(crate) fn challenged(&mut self, tick: u64) {
        self.last_challenged = tick;
    }
    pub fn last_challenged(&self) -> u64 {
        self.last_challenged
    }
    pub fn attitudes(&self) -> &BTreeMap<Sym, f32> {
        &self.lineage_attitudes
    }
    pub fn feel(&mut self, other: Sym, value: f32) {
        self.lineage_attitudes.insert(other, value);
    }
    pub(crate) fn forget(&mut self, other: &str) {
        self.lineage_attitudes.remove(other);
    }
    pub fn forget_all(&mut self) {
        self.lineage_attitudes.clear();
    }
    pub(crate) fn shift(&mut self, other: &str, delta: f32) {
        let v = match self.lineage_attitudes.get_mut(other) {
            Some(v) => v,
            None => self.lineage_attitudes.entry(other.into()).or_default(),
        };
        *v = (*v + delta).clamp(-1.0, 1.0);
    }
    pub(crate) fn resent(&mut self, other: Sym, amount: f32) {
        let v = self.lineage_attitudes.entry(other).or_default();
        *v = (*v - amount).max(-1.0);
    }
    pub(crate) fn warm_to(&mut self, other: Sym, amount: f32) {
        let v = self.lineage_attitudes.entry(other).or_default();
        *v = (*v + amount).min(1.0);
    }
    pub(crate) fn fade(&mut self, decay: f32) {
        self.lineage_attitudes.retain(|_, v| {
            *v *= decay;
            v.abs() >= 0.01
        });
    }
    pub(crate) fn keep_strongest(&mut self) {
        const MAX_ATTITUDES: usize = 24;
        const ATT_KEEP: usize = 18;
        if self.lineage_attitudes.len() > MAX_ATTITUDES {
            let mut v: Vec<(crate::intern::Sym, f32)> =
                std::mem::take(&mut self.lineage_attitudes).into_iter().collect();
            v.sort_by(|a, b| {
                b.1.abs()
                    .partial_cmp(&a.1.abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            v.truncate(ATT_KEEP);
            self.lineage_attitudes = v.into_iter().collect();
        }
    }
}
