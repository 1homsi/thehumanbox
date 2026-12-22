//! Which of two neighbours starts a border war: the one with the stronger reason and the worse opinion. The other
//! may be content.

use super::*;

/// One side of a border: the tribe, its people's mood toward the other side, and how many they are.
pub(super) struct Neighbour<'a> {
    pub lineage: &'a str,
    pub mood: f32,
    pub pop: usize,
}

/// The tribe that would attack, and why. Nobody attacks a tribe it is not on bad terms with, or without a reason.
/// A dead heat goes to the larger tribe, then to the lower id, so a seed always gives the same war.
pub(super) fn aggressor<'a>(
    minds: &WarMinds<'_>,
    x: &Neighbour<'a>,
    y: &Neighbour<'a>,
) -> Option<(&'a str, CasusBelli)> {
    let urge = |me: &Neighbour<'a>, them: &Neighbour<'a>| {
        let opinion = minds.opinion(me.lineage, them.lineage, me.mood);
        if opinion > BORDER_WAR_ATTITUDE_THRESHOLD {
            return None;
        }
        let (strength, why) = minds.case(me.lineage, them.lineage, true)?;
        Some((strength - opinion, me.pop, me.lineage, why))
    };
    [urge(x, y), urge(y, x)]
        .into_iter()
        .flatten()
        .max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then_with(|| b.2.cmp(a.2)))
        .map(|(_, _, who, why)| (who, why))
}
