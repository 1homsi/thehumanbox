use super::super::ctx::ActionCtx;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.near.is_empty() {
        return 0.;
    }
    let radius = if ctx.is_night() { 2 } else { 5 };
    let (site, warning) = if let Some(fire) = ctx.org().nearest_visible(&ctx.sim.grid, Tile::Fire, radius) {
        (fire, "fire")
    } else {
        let hunter = ctx
            .sim
            .wildlife
            .animals()
            .iter()
            .filter(|a| a.is_hunting() && !a.away && !a.is_tame())
            .map(|a| ((a.x - ctx.sx).abs() + (a.y - ctx.sy).abs(), a))
            .filter(|(d, _)| *d <= radius as f32)
            .min_by(|(d, a), (e, b)| d.total_cmp(e).then(a.id.cmp(&b.id)));
        let Some((_, a)) = hunter else {
            return 0.;
        };
        ((a.x as i32, a.y as i32), "a hunting animal")
    };
    // Warn everyone in earshot. Repeating the same warning cannot build
    // unlimited fear, displace better knowledge, or earn another reward.
    let mut warned = 0;
    for &i in &ctx.near {
        let listener = &mut ctx.sim.organisms[i];
        let distance = (listener.x - ctx.sx).abs() + (listener.y - ctx.sy).abs();
        if !listener.alive || distance > 6. {
            continue;
        }
        let strength = if distance <= 2. { 0.75 } else { 0.5 };
        let known = listener.danger_memory.entry(site).or_default();
        if *known >= strength {
            continue;
        }
        *known = strength;
        if (listener.x - site.0 as f32).abs() + (listener.y - site.1 as f32).abs() <= 3. {
            listener.fear_level = listener.fear_level.max(0.35);
        }
        listener.think(&format!("warned about {warning}"), ctx.tick);
        warned += 1;
    }
    if warned == 0 {
        return 0.0;
    }
    ctx.think(&format!("warning neighbors about {warning}"));
    ctx.event("alarm", &format!("warned {warned} about {warning}"));
    0.007
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::sim::{actions::try_apply, simulation::Simulation, spatial::SpatialIndex};

    fn neighborhood() -> Simulation {
        let mut s = Simulation::new(81);
        s.tick_count = 200;
        s.wildlife.clear_animals();
        s.organisms.truncate(4);
        for (o, x) in s.organisms.iter_mut().zip([100., 101., 105., 107.]) {
            o.x = x;
            o.y = 100.;
            o.age = o.max_age / 2;
            o.lineage_id = "oak".into();
            o.danger_memory.clear();
            o.fear_level = 0.;
        }
        for x in 95..=105 {
            for y in 95..=105 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        s
    }
    fn call(s: &mut Simulation) -> f32 {
        let spatial = SpatialIndex::build(&s.organisms, 10);
        try_apply(s, 0, 412, 100, 100, &spatial).unwrap_or_default()
    }
    #[test]
    fn a_visitor_is_not_a_threat_and_fire_warnings_cross_lineages() {
        let mut s = neighborhood();
        s.organisms[1].lineage_id = "elm".into();
        let n = s.events.len();
        assert_eq!(call(&mut s), 0.);
        assert_eq!(s.events.len(), n);
        s.grid.set(100, 101, Tile::Fire);
        assert!(call(&mut s) > 0.);
        assert_eq!(s.organisms[1].danger_memory[&(100, 101)], 0.75);
        assert_eq!(s.organisms[1].fear_level, 0.35);
        assert_eq!(s.organisms[2].danger_memory[&(100, 101)], 0.5);
        assert_eq!(s.organisms[2].fear_level, 0.);
        assert!(s.organisms[3].danger_memory.is_empty());
        assert_eq!(call(&mut s), 0.);
        assert_eq!(s.events.len(), n + 1);
    }
    #[test]
    fn kin_can_warn_each_other_about_an_active_visible_hunter() {
        let mut s = neighborhood();
        let mut wolf = Animal::new(1, 104., 100., AnimalKind::Wolf);
        wolf.energy = 1.;
        s.wildlife.release(wolf);
        assert_eq!(call(&mut s), 0.);
        s.wildlife.animals_mut()[0].energy = 0.3;
        s.wildlife.animals_mut()[0].sleeping = true;
        assert_eq!(call(&mut s), 0.);
        s.wildlife.animals_mut()[0].sleeping = false;
        s.tick_count = 500;
        assert_eq!(call(&mut s), 0.);
        s.tick_count = 800;
        s.organisms[1].danger_memory.insert((104, 100), 0.95);
        assert!(call(&mut s) > 0.);
        assert_eq!(s.organisms[1].danger_memory[&(104, 100)], 0.95);
        assert_eq!(s.organisms[2].danger_memory[&(104, 100)], 0.5);
    }
}
