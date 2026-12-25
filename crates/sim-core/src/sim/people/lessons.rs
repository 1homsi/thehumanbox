//! Taking a lesson from a death (see `organism::lessons`). Those who saw it
//! happen learn from it, close kin most of all; kin far away who only heard of
//! it learn a little.

use crate::organism::lessons::{Lesson, FROM_KIN, FROM_NEIGHBOUR};
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;

/// How close someone has to be to have seen a death.
const SAW_IT: i32 = 12;
/// How much less a lesson weighs when only heard of from afar.
const HEARD_OF_IT: f32 = 0.75;

/// Partner, parent, child, brother or sister.
pub(crate) fn close_kin(
    w: &crate::organism::organism::Organism,
    d: &crate::organism::organism::Organism,
) -> bool {
    let real = |id: &str| !id.is_empty() && id != "genesis";
    let siblings = (real(&w.parent_id) && w.parent_id == d.parent_id)
        || w.father_id
            .as_deref()
            .is_some_and(|f| real(f) && d.father_id.as_deref() == Some(f));
    w.partner_id.as_deref() == Some(d.id.as_str())
        || w.parent_id == d.id
        || w.father_id.as_deref() == Some(d.id.as_str())
        || d.parent_id == w.id
        || d.father_id.as_deref() == Some(w.id.as_str())
        || siblings
}

/// `witness` mourns `dead`, who died at `at` in a way that teaches `lesson`.
pub(crate) fn take_lesson(
    world: &mut impl World,
    witness: usize,
    dead: usize,
    lesson: Lesson,
    at: (i32, i32),
) {
    let (w, d) = (&world.people()[witness], &world.people()[dead]);
    if w.age_stage() == AgeStage::Infant {
        return;
    }
    let saw_it = (w.x as i32 - at.0).abs() + (w.y as i32 - at.1).abs() <= SAW_IT;
    let kin = close_kin(w, d);
    let strength = match (saw_it, kin) {
        (true, true) => FROM_KIN,
        (true, false) => FROM_NEIGHBOUR,
        (false, true) => FROM_NEIGHBOUR * HEARD_OF_IT,
        (false, false) => return,
    };
    let (dead_id, dead_name) = (d.id, d.name.clone());
    if world.people_mut()[witness].lessons_mut().learn(lesson, strength) {
        let tick = world.now();
        world.people_mut()[witness].log_life_rel(
            tick,
            "lesson",
            lesson.story(&dead_name),
            Some(dead_id.to_string()),
            Some(dead_name),
        );
    }
}

#[cfg(test)]
#[path = "lessons_tests.rs"]
mod tests;
