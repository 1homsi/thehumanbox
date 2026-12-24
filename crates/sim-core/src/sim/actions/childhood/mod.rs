pub mod crawl_to_toy;
pub mod eat_with_hands;
pub mod eat_with_spoon;
pub mod giggle_at_face;
pub mod hold_first_book;
pub mod hold_first_brush;
pub mod hold_first_cup;
pub mod hold_first_pencil;
pub mod hold_first_spoon;
pub mod pick_up_acorn;
pub mod pick_up_flower;
pub mod pick_up_leaf;
pub mod pick_up_pebble;
pub mod pick_up_seed;
pub mod reach_for_father;
pub mod reach_for_kin;
pub mod reach_for_mother;
pub mod refuse_food;
pub mod share_with_sibling;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5580 => crawl_to_toy::apply(ctx),
        5581 => giggle_at_face::apply(ctx),
        5582 => reach_for_mother::apply(ctx),
        5583 => reach_for_father::apply(ctx),
        5584 => reach_for_kin::apply(ctx),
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
        5595 => hold_first_cup::apply(ctx),
        5596 => hold_first_spoon::apply(ctx),
        5597 => hold_first_brush::apply(ctx),
        5598 => hold_first_pencil::apply(ctx),
        5599 => hold_first_book::apply(ctx),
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
        5610 => pick_up_pebble::apply(ctx),
        5611 => pick_up_leaf::apply(ctx),
        5612 => pick_up_flower::apply(ctx),
        5613 => pick_up_seed::apply(ctx),
        5614 => pick_up_acorn::apply(ctx),
        5615 => share_with_sibling::apply(ctx),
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
