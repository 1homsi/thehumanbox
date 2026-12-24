pub mod axe;
pub mod basket;
pub mod bow;
pub mod clothing;
pub mod cook_food;
pub mod craft_canoe;
pub mod craft_medicine;
pub mod fishing_hook;
pub mod fishing_line;
mod gear;
pub mod light_torch;
pub mod loom;
pub mod net;
pub mod raft;
pub mod sharpen_blade;
pub mod smoke_meat;
pub mod spear;
pub mod toolmaking;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        51 => spear::apply(ctx),
        52 => basket::apply(ctx),
        53 => net::apply(ctx),
        54 => raft::apply(ctx),
        55 => toolmaking::apply(ctx),
        56 => clothing::apply(ctx),
        57 => ctx.craft_thinking("leatherwork", 0.010, "tanning a hide"),
        58 => ctx.craft_thinking("drum", 0.008, "building a drum"),
        59 => craft_medicine::apply(ctx),
        60 => cook_food::apply(ctx),
        61 => smoke_meat::apply(ctx),
        62 => light_torch::apply(ctx),
        63 => ctx.craft_thinking("pottery", 0.010, "shaping clay"),
        64 => ctx.craft_thinking("rope", 0.008, "twisting rope"),
        65 => bow::apply(ctx),
        151 => ctx.craft_thinking("flute", 0.008, "carving a flute"),
        152 => ctx.craft_thinking("carved-bone", 0.008, "carving bone"),
        153 => fishing_hook::apply(ctx),
        154 => fishing_line::apply(ctx),
        155 => ctx.craft_thinking("knife", 0.012, "knapping a knife"),
        156 => axe::apply(ctx),
        157 => sharpen_blade::apply(ctx),
        158 => ctx.craft_thinking("torch-pitch", 0.006, "dipping a torch"),
        159 => ctx.craft_thinking("lantern", 0.010, "crafting a lantern"),
        160 => craft_canoe::apply(ctx),
        161 => ctx.craft_thinking("paddle", 0.006, "carving a paddle"),
        162 => ctx.craft_thinking("sled", 0.010, "lashing a sled"),
        163 => ctx.craft_thinking("wheel", 0.020, "rounding a wheel"),
        164 => loom::apply(ctx),
        165 => ctx.craft_thinking("mortar", 0.008, "shaping a mortar"),
        _ => 0.0,
    }
}
