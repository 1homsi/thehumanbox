use super::super::ctx::ActionCtx;
use crate::sim::simulation::waymarks::way_back;

/// Turn for home by the last cairn or landmark they marked.
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org();
    let free = o.journey.is_none() && o.wander_target.is_none();
    let back = way_back(o).filter(|&place| free && !o.route.borrow().recently_blocked(place));
    let o = ctx.org_mut();
    o.fear_level = (o.fear_level - 0.04).max(0.0);
    if let Some(place) = back {
        o.wander_target = Some(place);
    }
    ctx.think("retracing my steps");
    0.002
}
