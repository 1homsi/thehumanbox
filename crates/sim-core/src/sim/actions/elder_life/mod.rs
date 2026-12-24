pub mod bless_first_grandchild;
pub mod bless_first_great_grandchild;
pub mod bless_first_kin_to_leave;
pub mod bless_first_kin_to_return;
pub mod bless_first_marriage_grandkid;
pub mod hum_old_chant;
pub mod hum_old_dance;
pub mod hum_old_lament;
pub mod hum_old_lullaby;
pub mod hum_old_song;
pub mod pass_down_blessing_2;
pub mod pass_down_grudge;
pub mod pass_down_recipe_2;
pub mod pass_down_song_2;
pub mod pass_down_story_2;
pub mod pray_at_grave;
pub mod pray_at_hearth;
pub mod pray_at_river;
pub mod pray_at_threshold;
pub mod pray_at_window;
pub mod recall_courting_to_kin;
pub mod recall_first_kin_to_kin;
pub mod recall_first_loss_to_kin;
pub mod recall_first_winter_to_kin;
pub mod recall_youth_to_kin;
pub mod sing_great_grandkid_lullaby;
pub mod teach_great_grandkid_chant;
pub mod teach_great_grandkid_chore;
pub mod teach_great_grandkid_song;
pub mod tell_great_grandkid_story;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5640 => ctx.unwind(0.03, "rock on the porch", "rock on the porch", 0.04),
        5641 => ctx.unwind(0.03, "knit on the porch", "knit on the porch", 0.04),
        5642 => ctx.unwind(0.03, "carve on the porch", "carve on the porch", 0.04),
        5643 => ctx.unwind(0.03, "read on the porch", "read on the porch", 0.04),
        5644 => ctx.unwind(0.03, "nap on the porch", "nap on the porch", 0.04),
        5645 => pass_down_recipe_2::apply(ctx),
        5646 => pass_down_story_2::apply(ctx),
        5647 => pass_down_song_2::apply(ctx),
        5648 => pass_down_blessing_2::apply(ctx),
        5649 => pass_down_grudge::apply(ctx),
        5650 => tell_great_grandkid_story::apply(ctx),
        5651 => sing_great_grandkid_lullaby::apply(ctx),
        5652 => teach_great_grandkid_song::apply(ctx),
        5653 => teach_great_grandkid_chant::apply(ctx),
        5654 => teach_great_grandkid_chore::apply(ctx),
        5655 => ctx.rest(0.01, 0.02, "walk to the well", "walked to the well", 0.03),
        5656 => ctx.rest(0.01, 0.02, "walk to the garden", "walked to the garden", 0.03),
        5657 => ctx.rest(0.01, 0.02, "walk to a grave", "walked to a grave", 0.03),
        5658 => ctx.rest(0.01, 0.02, "walk to the temple", "walked to the temple", 0.03),
        5659 => ctx.rest(0.01, 0.02, "walk to the hearth", "walked to the hearth", 0.03),
        5660 => ctx.unwind(0.03, "watch the river", "watched the river pass", 0.03),
        5661 => ctx.unwind(0.03, "watch the clouds", "watched the clouds pass", 0.03),
        5662 => ctx.unwind(0.03, "watch the birds", "watched the birds pass", 0.03),
        5663 => ctx.unwind(0.03, "watch the kids", "watched the kids pass", 0.03),
        5664 => ctx.unwind(0.03, "watch the seasons", "watched the seasons pass", 0.03),
        5665 => recall_youth_to_kin::apply(ctx),
        5666 => recall_courting_to_kin::apply(ctx),
        5667 => recall_first_kin_to_kin::apply(ctx),
        5668 => recall_first_winter_to_kin::apply(ctx),
        5669 => recall_first_loss_to_kin::apply(ctx),
        5670 => hum_old_song::apply(ctx),
        5671 => hum_old_chant::apply(ctx),
        5672 => hum_old_dance::apply(ctx),
        5673 => hum_old_lullaby::apply(ctx),
        5674 => hum_old_lament::apply(ctx),
        5675 => ctx.rest(0.04, 0.02, "nap in the afternoon", "nap in the afternoon", 0.04),
        5676 => ctx.rest(0.04, 0.02, "sleep through dawn", "sleep through dawn", 0.04),
        5677 => ctx.rest(0.04, 0.02, "sleep through dusk", "sleep through dusk", 0.04),
        5678 => ctx.rest(0.04, 0.02, "nap after a meal", "nap after a meal", 0.04),
        5679 => ctx.rest(0.04, 0.02, "sleep through grief", "sleep through grief", 0.04),
        5680 => pray_at_window::apply(ctx),
        5681 => pray_at_threshold::apply(ctx),
        5682 => pray_at_river::apply(ctx),
        5683 => pray_at_grave::apply(ctx),
        5684 => pray_at_hearth::apply(ctx),
        5685 => bless_first_grandchild::apply(ctx),
        5686 => bless_first_great_grandchild::apply(ctx),
        5687 => bless_first_marriage_grandkid::apply(ctx),
        5688 => bless_first_kin_to_leave::apply(ctx),
        5689 => bless_first_kin_to_return::apply(ctx),
        _ => 0.0,
    }
}
