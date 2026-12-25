use super::super::ctx::ActionCtx;

/// A leader, council member or envoy signs a peace with the people of a stranger near, before anyone else one they
/// are at war with (warfare/parley.rs).
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let lid = ctx.lid.clone();
    let foreign = |&k: &usize| ctx.sim.organisms[k].lineage_id != lid;
    let wars = &ctx.sim.war.diplomacy().wars;
    let enemy = |&k: &usize| {
        let them = ctx.sim.organisms[k].lineage_id;
        wars.iter().any(|w| w.active() && w.opposes(&lid, &them))
    };
    let near = || ctx.near.iter().copied();
    let pick = near().find(enemy).or_else(|| near().find(foreign));
    let Some(ki) = pick else {
        ctx.think("no one to sign a treaty with");
        return 0.0;
    };
    let their = ctx.sim.organisms[ki].lineage_id;
    if let Err(why) = ctx.sim.conclude_peace(ctx.idx, &their) {
        ctx.think(why);
        return 0.0;
    }
    ctx.think("signing a treaty");
    ctx.discover("treaty", "signed a formal peace treaty with a foreign lineage");
    let them = ctx.sim.tribe_name(&their);
    ctx.event("treaty", &format!("signed a peace with the {them}"));
    0.040
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;
    use crate::sim::war::warfare::{Battle, BattleScale};

    #[test]
    fn active_battle_blocks_action_signed_treaty() {
        let mut sim = Simulation::new(0x60_0308);
        sim.organisms.truncate(2);
        for (index, organism) in sim.organisms.iter_mut().enumerate() {
            organism.alive = true;
            organism.lineage_id = if index == 0 { "river".into() } else { "hill".into() };
            organism.x = 100.0 + index as f32;
            organism.y = 100.0;
        }
        sim.organisms[0].office.lead(true);
        sim.war.mobilize(vec![Battle {
            id: "battle-river-hill".into(),
            attackers: vec!["river".into()],
            defenders: vec!["hill".into()],
            attacker_orgs: vec![sim.organisms[0].id.to_string()],
            defender_orgs: vec![sim.organisms[1].id.to_string()],
            scale: BattleScale::Skirmish,
            location: (100, 100),
            started_tick: 1,
            ended_tick: None,
            casualties_a: 0,
            casualties_d: 0,
            outcome: None,
            initial_a: 1,
            initial_d: 1,
        }]);

        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);

        assert_eq!(apply(&mut ctx), 0.0);
        assert!(ctx.sim.war.treaties().is_empty());
        assert!(ctx.org().thought.contains("still fighting"));
    }
}
