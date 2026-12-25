//! What health needs from the rest of the world, in its own words.

use super::Sickness;

/// How far medicine and crowding have come; each step brings its own diseases and cures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Age {
    Early,
    Bronze,
    Iron,
    Classical,
    Renaissance,
    Industrial,
    Modern,
    Information,
}

/// Everyone who can fall ill, by index. An index holds for one call into health.
pub(crate) trait Patients {
    fn count(&self) -> usize;
    fn alive(&self, who: usize) -> bool;
    fn name(&self, who: usize) -> String;
    fn tribe(&self, who: usize) -> String;
    fn tribe_name(&self, tribe: &str) -> Option<String>;
    fn position(&self, who: usize) -> (f32, f32);
    /// The living within `reach` of each of `of`, nobody listed as their own contact, in index order.
    fn contacts(&self, of: &[usize], reach_squared: f32) -> Vec<Vec<usize>>;
    /// Whether something keeps new sickness away from this person.
    fn protected(&self, who: usize) -> bool;
    fn sickness(&self, who: usize) -> &Sickness;
    fn sickness_mut(&mut self, who: usize) -> &mut Sickness;
    /// Sickness wears this person's body down. Returns whether they are dying of it.
    fn harm(&mut self, who: usize, amount: f32) -> bool;
    fn dying(&self, who: usize) -> bool;
}

pub(crate) trait Healing {
    fn knows_medicine(&self, who: usize) -> bool;
    /// The age this person's tribe lives in.
    fn age_of(&self, who: usize) -> Age;
    /// The furthest age any tribe has reached.
    fn newest_age(&self) -> Age;
}

pub(crate) trait Chance {
    /// Zero up to one.
    fn roll(&mut self) -> f32;
    fn weight(&mut self, total: u32) -> u32;
    fn pick(&mut self, len: usize) -> usize;
}

pub(crate) trait News {
    fn event(&mut self, kind: &str, who: &str, what: &str);
    fn headline(&mut self, line: String);
}
