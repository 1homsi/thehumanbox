pub mod milk_animal;
pub mod shear_wool;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        356 => ctx.handiwork("pen animal", "pen animal"),
        357 => ctx.handiwork("breed animals", "breed animals"),
        358 => milk_animal::apply(ctx),
        359 => shear_wool::apply(ctx),
        360 => ctx.handiwork("slaughter animal", "slaughter animal"),
        361 => ctx.handiwork("train animal", "train animal"),
        362 => ctx.handiwork("ride animal", "ride animal"),
        363 => ctx.handiwork("build stable", "build stable"),
        364 => ctx.handiwork("feed livestock", "feed livestock"),
        365 => ctx.handiwork("guard flock", "guard flock"),
        366 => ctx.handiwork("brand livestock", "brand livestock"),
        367 => ctx.handiwork("transport herd", "transport herd"),
        368 => ctx.handiwork("release animal", "release animal"),
        369 => ctx.handiwork("observe animal patterns", "observe animal patterns"),
        370 => ctx.handiwork("build corral", "build corral"),
        _ => 0.0,
    }
}
