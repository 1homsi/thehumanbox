pub mod collect_eggs;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        1980 => ctx.plain_handiwork("halter horse", "halter horse"),
        1981 => ctx.plain_handiwork("lead horse", "lead horse"),
        1982 => ctx.plain_handiwork("longe horse", "longe horse"),
        1983 => ctx.plain_handiwork("train horse walk", "train horse walk"),
        1984 => ctx.plain_handiwork("train horse trot", "train horse trot"),
        1985 => ctx.plain_handiwork("train horse canter", "train horse canter"),
        1986 => ctx.plain_handiwork("saddle break horse", "saddle break horse"),
        1987 => ctx.plain_handiwork("mouth horse", "mouth horse"),
        1988 => ctx.plain_handiwork("bit horse", "bit horse"),
        1989 => ctx.plain_handiwork("jump horse", "jump horse"),
        1990 => ctx.plain_handiwork("show horse", "show horse"),
        1991 => ctx.plain_handiwork("race horse", "race horse"),
        1992 => ctx.plain_handiwork("shoe horse for shoe", "shoe horse for shoe"),
        1993 => ctx.plain_handiwork("trim hoof", "trim hoof"),
        1994 => ctx.plain_handiwork("file hoof", "file hoof"),
        1995 => ctx.plain_handiwork("worm horse", "worm horse"),
        1996 => ctx.plain_handiwork("vaccinate horse", "vaccinate horse"),
        1997 => ctx.plain_handiwork("brand cattle", "brand cattle"),
        1998 => ctx.plain_handiwork("dehorn cattle", "dehorn cattle"),
        1999 => ctx.plain_handiwork("castrate steer", "castrate steer"),
        2000 => {
            super::animal_husbandry::milk_animal::collect(ctx, Some(crate::organism::animal::AnimalKind::Cow))
        }
        2001 => super::animal_husbandry::milk_animal::collect(
            ctx,
            Some(crate::organism::animal::AnimalKind::Goat),
        ),
        2002 => ctx.plain_handiwork("milk sheep", "milk sheep"),
        2003 => ctx.plain_handiwork("milk buffalo", "milk buffalo"),
        2004 => ctx.plain_handiwork("milk camel", "milk camel"),
        2005 => super::animal_husbandry::shear_wool::apply(ctx),
        2006 => ctx.plain_handiwork("shear alpaca", "shear alpaca"),
        2007 => ctx.plain_handiwork("dock lamb tail", "dock lamb tail"),
        2008 => ctx.plain_handiwork("castrate lamb", "castrate lamb"),
        2009 => ctx.plain_handiwork("mark lamb", "mark lamb"),
        2010 => ctx.plain_handiwork("card fleece", "card fleece"),
        2011 => ctx.plain_handiwork("bag fleece", "bag fleece"),
        2012 => ctx.plain_handiwork("skirt fleece", "skirt fleece"),
        2013 => ctx.plain_handiwork("pluck chicken", "pluck chicken"),
        2014 => ctx.plain_handiwork("pluck goose", "pluck goose"),
        2015 => collect_eggs::apply(ctx),
        2016 => ctx.plain_handiwork("candle eggs", "candle eggs"),
        2017 => ctx.plain_handiwork("hatch chicks", "hatch chicks"),
        2018 => ctx.plain_handiwork("raise ducklings", "raise ducklings"),
        2019 => ctx.plain_handiwork("raise goslings", "raise goslings"),
        2020 => ctx.plain_handiwork("feed swine", "feed swine"),
        2021 => ctx.plain_handiwork("slop pigs", "slop pigs"),
        2022 => ctx.plain_handiwork("muck stable", "muck stable"),
        2023 => ctx.plain_handiwork("muck barn", "muck barn"),
        2024 => ctx.plain_handiwork("brush horse", "brush horse"),
        2025 => ctx.plain_handiwork("cool down horse", "cool down horse"),
        2026 => ctx.plain_handiwork("warm up horse", "warm up horse"),
        2027 => ctx.plain_handiwork("blanket horse", "blanket horse"),
        2028 => ctx.plain_handiwork("pick hoof", "pick hoof"),
        2029 => ctx.plain_handiwork("clean tack", "clean tack"),
        _ => 0.0,
    }
}
