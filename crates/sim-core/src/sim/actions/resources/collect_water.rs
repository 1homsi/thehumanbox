use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let room = ctx.org().room_for(crate::organism::organism::Carried::Water);
    if ctx.water_near && room > 0 {
        let o = ctx.org_mut();
        o.inv_water += room.min(2) as u8;
        ctx.think("filling a canteen");
        0.008
    } else {
        ctx.think("seeking water to carry");
        0.0
    }
}
