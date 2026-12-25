pub mod eat_with_hands;
pub mod eat_with_spoon;
pub mod refuse_food;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5580 => ctx.play_with_kin("crawl to a toy"),
        5581 => ctx.play_with_kin("giggle at a face"),
        5582 => ctx.play_with_kin("reach for mother"),
        5583 => ctx.play_with_kin("reach for father"),
        5584 => ctx.play_with_kin("reach for kin"),
        5585 => ctx.study(0.005, "babble a sound", "babble a sound", 0.04),
        5586 => ctx.study(0.005, "babble a word", "babble a word", 0.04),
        5587 => ctx.study(0.005, "babble own name", "babble own name", 0.04),
        5588 => ctx.study(0.005, "imitate a face", "imitate a face", 0.04),
        5589 => ctx.study(0.005, "imitate a word", "imitate a word", 0.04),
        5590 => ctx.rest(0.02, 0.02, "take a first step", "take a first step", 0.04),
        5591 => ctx.rest(0.02, 0.02, "take a second step", "take a second step", 0.04),
        5592 => ctx.rest(0.02, 0.02, "take a third step", "take a third step", 0.04),
        5593 => ctx.rest(0.02, 0.02, "climb a stair", "climb a stair", 0.04),
        5594 => ctx.rest(0.02, 0.02, "climb a chair", "climb a chair", 0.04),
        5595 => ctx.explore("hold a cup"),
        5596 => ctx.explore("hold a spoon"),
        5597 => ctx.explore("hold a brush"),
        5598 => ctx.explore("hold a pencil"),
        5599 => ctx.explore("hold a book"),
        5600 => ctx.study(0.005, "scribble", "scribble", 0.04),
        5601 => ctx.study(0.005, "scribble a circle", "scribble a circle", 0.04),
        5602 => ctx.study(0.005, "scribble a line", "scribble a line", 0.04),
        5603 => ctx.study(0.005, "scribble a shape", "scribble a shape", 0.04),
        5604 => ctx.study(0.005, "scribble own name", "scribble own name", 0.04),
        5605 => ctx.study(0.005, "point at an object", "point at an object", 0.04),
        5606 => ctx.study(0.005, "name an object", "name an object", 0.04),
        5607 => ctx.study(0.005, "point at an animal", "point at an animal", 0.04),
        5608 => ctx.study(0.005, "name an animal", "name an animal", 0.04),
        5609 => ctx.study(0.005, "name a color", "name a color", 0.04),
        5610 => ctx.pick_up("pick up a pebble"),
        5611 => ctx.pick_up("pick up a leaf"),
        5612 => ctx.pick_up("pick up a flower"),
        5613 => ctx.pick_up("pick up a seed"),
        5614 => ctx.pick_up("pick up an acorn"),
        5615 => ctx.comfort_together(
            0.02,
            0.01,
            0.04,
            0.01,
            ("share with sibling", "shared with a sibling"),
        ),
        5616 => ctx.unwind(0.03, "refuse to share", "refused to share", 0.02),
        5617 => refuse_food::apply(ctx),
        5618 => eat_with_hands::apply(ctx),
        5619 => eat_with_spoon::apply(ctx),
        5620 => ctx.unwind(0.025, "protest a bath", "protest a bath", 0.03),
        5621 => ctx.unwind(0.025, "enjoy a bath", "enjoy a bath", 0.03),
        5622 => ctx.unwind(0.025, "splash in the tub", "splash in the tub", 0.03),
        5623 => ctx.unwind(0.025, "float a toy in the tub", "float a toy in the tub", 0.03),
        5624 => ctx.unwind(0.025, "pour water in the tub", "pour water in the tub", 0.03),
        5625 => ctx.unwind(0.03, "hide in a blanket", "hide in a blanket", 0.03),
        5626 => ctx.unwind(0.03, "peek from a blanket", "peek from a blanket", 0.03),
        5627 => ctx.unwind(0.03, "hug a blanket", "hug a blanket", 0.03),
        5628 => ctx.unwind(0.03, "name a blanket", "name a blanket", 0.03),
        5629 => ctx.unwind(0.03, "dream with a blanket", "dream with a blanket", 0.03),
        _ => 0.0,
    }
}

impl ActionCtx<'_> {
    fn play_with_kin(&mut self, thought: &str) -> f32 {
        self.comfort_together(0.01, 0.02, 0.03, 0.005, (thought, thought))
    }

    fn explore(&mut self, thought: &str) -> f32 {
        self.add_literacy(0.004);
        self.add_comfort(0.01);
        self.done(thought, "chore", thought, 0.03)
    }

    fn pick_up(&mut self, thought: &str) -> f32 {
        if self.chance(0.2) {
            self.org_mut().belongings.add_food(1);
        }
        self.add_comfort(0.01);
        self.done(thought, "chore", thought, 0.03)
    }
}
