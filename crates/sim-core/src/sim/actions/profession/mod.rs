pub mod bake_for_sale;
pub mod carry_water_for_pay;
pub mod mend_roof_for_pay;
pub mod roast_for_sale;
pub mod serve_table;
mod street_kitchen;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        780 => ctx.pastime("file papers"),
        781 => ctx.pastime("count inventory"),
        782 => ctx.pastime("check ledger"),
        783 => ctx.pastime("balance books"),
        784 => ctx.pastime("draft memo"),
        785 => ctx.pastime("seal letter"),
        786 => ctx.pastime("dictate letter"),
        787 => ctx.pastime("mend clothes for pay"),
        788 => ctx.pastime("shoe horse"),
        789 => ctx.pastime("forge nail"),
        790 => ctx.pastime("forge hinge"),
        791 => ctx.pastime("sharpen blade"),
        792 => ctx.pastime("temper blade"),
        793 => ctx.pastime("dye cloth"),
        794 => ctx.pastime("cut garment"),
        795 => ctx.pastime("measure customer"),
        796 => ctx.pastime("stitch seam"),
        797 => bake_for_sale::apply(ctx),
        798 => roast_for_sale::apply(ctx),
        799 => serve_table::apply(ctx),
        800 => ctx.pastime("cashier count"),
        801 => ctx.pastime("handle complaint"),
        802 => ctx.pastime("train apprentice"),
        803 => ctx.pastime("apprentice to master"),
        804 => ctx.pastime("inspect goods"),
        805 => ctx.pastime("stamp seal"),
        806 => ctx.pastime("weigh grain"),
        807 => ctx.pastime("measure cloth"),
        808 => ctx.pastime("pour drink"),
        809 => ctx.pastime("pour oil"),
        810 => ctx.pastime("sharpen tools"),
        811 => ctx.pastime("mend pot"),
        812 => ctx.pastime("mend shoe"),
        813 => mend_roof_for_pay::apply(ctx),
        814 => ctx.pastime("haul load"),
        815 => carry_water_for_pay::apply(ctx),
        816 => ctx.pastime("deliver message"),
        817 => ctx.pastime("run errand"),
        818 => ctx.pastime("wash pots for pay"),
        819 => ctx.pastime("sweep shop"),
        820 => ctx.pastime("unload cart"),
        821 => ctx.pastime("load cart"),
        822 => ctx.pastime("catalog inventory"),
        823 => ctx.pastime("price goods"),
        824 => ctx.pastime("barter for stock"),
        825 => ctx.pastime("collect debt"),
        826 => ctx.pastime("pay debt"),
        827 => ctx.pastime("patrol route"),
        828 => ctx.pastime("sound horn"),
        829 => ctx.pastime("keep watch"),
        830 => ctx.pastime("sweep floor shop"),
        _ => 0.0,
    }
}
