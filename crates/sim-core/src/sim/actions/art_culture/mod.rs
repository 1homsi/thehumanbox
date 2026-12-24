use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        316 => ctx.handiwork("compose song", "compose song"),
        317 => ctx.handiwork("perform music", "perform music"),
        318 => ctx.handiwork("paint mural", "paint mural"),
        319 => ctx.handiwork("write poem", "write poem"),
        320 => ctx.handiwork("recite poem", "recite poem"),
        321 => ctx.handiwork("dance performance", "dance performance"),
        322 => ctx.handiwork("theater play", "theater play"),
        323 => ctx.handiwork("create mask", "create mask"),
        324 => ctx.handiwork("weave tapestry", "weave tapestry"),
        325 => ctx.handiwork("create jewelry", "create jewelry"),
        326 => ctx.handiwork("decorate home", "decorate home"),
        327 => ctx.handiwork("carve relief", "carve relief"),
        328 => ctx.handiwork("build monument", "build monument"),
        329 => ctx.handiwork("establish tradition", "establish tradition"),
        330 => ctx.handiwork("record cultural history", "record cultural history"),
        331 => ctx.handiwork("create calendar", "create calendar"),
        332 => ctx.handiwork("name festival", "name festival"),
        333 => ctx.handiwork("compose anthem", "compose anthem"),
        334 => ctx.handiwork("street performance", "street performance"),
        335 => ctx.handiwork("storytelling circle", "storytelling circle"),
        _ => 0.0,
    }
}
