pub mod barrel_age;
pub mod blend_barrels;
pub mod bottle_proof;
pub mod condense_run;
pub mod cut_hearts;
pub mod cut_tails;
pub mod dilute_to_proof;
pub mod distill_spirit;
pub mod distill_strip;
pub mod distill_wash;
pub mod drain_wort;
pub mod ferment_mash;
pub mod filter_carbon_chill;
pub mod finish_barrel;
pub mod mash_grain;
pub mod monitor_proof;
pub mod pack_case;
pub mod pitch_yeast;
pub mod rest_mash;
pub mod sparge_mash;
pub mod start_run;
pub mod taste_wort;
pub mod wax_bottle;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5880 => mash_grain::apply(ctx),
        5881 => ferment_mash::apply(ctx),
        5882 => distill_wash::apply(ctx),
        5883 => distill_strip::apply(ctx),
        5884 => distill_spirit::apply(ctx),
        5885 => ctx.study_good(
            "spirit",
            "nothing to cut",
            0.005,
            "cut heads",
            "discarded the foreshots",
            0.04,
        ),
        5886 => cut_hearts::apply(ctx),
        5887 => cut_tails::apply(ctx),
        5888 => dilute_to_proof::apply(ctx),
        5889 => barrel_age::apply(ctx),
        5890 => ctx.study_good(
            "aged_spirit",
            "no barrel to rack",
            0.005,
            "rack barrel",
            "racked a barrel",
            0.04,
        ),
        5891 => finish_barrel::apply(ctx),
        5892 => blend_barrels::apply(ctx),
        5893 => filter_carbon_chill::apply(ctx),
        5894 => bottle_proof::apply(ctx),
        5895 => ctx.study_good(
            "bottle",
            "no bottle to cork",
            0.003,
            "cork bottle",
            "corked a bottle",
            0.03,
        ),
        5896 => wax_bottle::apply(ctx),
        5897 => ctx.study_good(
            "bottle",
            "no bottle to label",
            0.004,
            "label bottle",
            "labeled a bottle",
            0.03,
        ),
        5898 => ctx.study_good(
            "bottle",
            "no bottle to stamp",
            0.003,
            "stamp bottle",
            "stamped a bottle",
            0.03,
        ),
        5899 => pack_case::apply(ctx),
        5900 => ctx.study_good(
            "mash",
            "nothing fermenting",
            0.004,
            "monitor mash temp",
            "checked mash temperature",
            0.03,
        ),
        5901 => ctx.study_good(
            "mash",
            "nothing fermenting",
            0.004,
            "monitor fermentation",
            "checked fermentation",
            0.03,
        ),
        5902 => ctx.study_good(
            "wash",
            "nothing to measure",
            0.004,
            "specific gravity",
            "took a specific gravity reading",
            0.03,
        ),
        5903 => ctx.study_good(
            "spirit",
            "not in a run",
            0.004,
            "monitor distillate temp",
            "watched distillate temperature",
            0.03,
        ),
        5904 => monitor_proof::apply(ctx),
        5905 => ctx.study(0.006, "calibrate hydrometer", "calibrated the hydrometer", 0.04),
        5906 => ctx.study(0.006, "calibrate thermometer", "calibrated the thermometer", 0.04),
        5907 => ctx.unwind(0.02, "clean still", "scrubbed the still", 0.03),
        5908 => ctx.unwind(0.02, "pickle still", "pickled the still copper", 0.03),
        5909 => ctx.unwind(0.02, "polish still", "polished the still", 0.03),
        5910 => ctx.study(0.003, "weigh grain", "weighed the grain bill", 0.02),
        5911 => ctx.study(0.003, "weigh yeast", "weighed the yeast pitch", 0.02),
        5912 => pitch_yeast::apply(ctx),
        5913 => ctx.study_good(
            "mash",
            "no wort to aerate",
            0.003,
            "aerate wort",
            "aerated the wort",
            0.03,
        ),
        5914 => ctx.study_good(
            "mash",
            "no wort to dose",
            0.003,
            "dose nutrient",
            "added yeast nutrient",
            0.03,
        ),
        5915 => ctx.study_good(
            "mash",
            "no mash to recirculate",
            0.003,
            "recirculate mash",
            "recirculated the mash",
            0.03,
        ),
        5916 => sparge_mash::apply(ctx),
        5917 => drain_wort::apply(ctx),
        5918 => ctx.study_good(
            "wash",
            "nothing to top off",
            0.003,
            "top off wash",
            "topped off the wash",
            0.03,
        ),
        5919 => rest_mash::apply(ctx),
        5920 => ctx.study_good(
            "mash",
            "nothing to rake",
            0.003,
            "rake mash",
            "raked the mash",
            0.03,
        ),
        5921 => ctx.study_good(
            "mash",
            "nothing to stir",
            0.003,
            "stir mash",
            "stirred the mash",
            0.03,
        ),
        5922 => ctx.study_good(
            "mash",
            "no mash to test",
            0.005,
            "test iodine",
            "ran an iodine test",
            0.04,
        ),
        5923 => ctx.study_good(
            "mash",
            "no mash to test",
            0.005,
            "test for starch",
            "tested for unconverted starch",
            0.04,
        ),
        5924 => taste_wort::apply(ctx),
        5925 => ctx.study(0.004, "schedule run", "scheduled the next still run", 0.03),
        5926 => start_run::apply(ctx),
        5927 => ctx.unwind(0.02, "stop run", "shut down the still", 0.03),
        5928 => ctx.unwind(0.02, "vent run", "vented the still", 0.03),
        5929 => condense_run::apply(ctx),
        _ => 0.0,
    }
}
