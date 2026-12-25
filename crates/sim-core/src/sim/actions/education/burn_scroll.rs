use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.fire_near {
        return 0.0;
    }
    if !ctx.org().knowledge.discoveries().contains("scroll_writing") {
        return 0.0;
    }
    let Some(book) = ctx.sim.book_at_hand(ctx.idx, |_| true) else {
        return 0.0;
    };
    ctx.sim.burn_book(book);
    ctx.org_mut().comfort = (ctx.org().comfort - 0.04).max(0.0);
    ctx.think("watching knowledge turn to ash");
    ctx.event("culture", "a scroll is burned, erasing preserved knowledge");
    0.003
}
