use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::config::DAY_LENGTH;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::lessons::close_kin;
use crate::sim::people::relations::RIVAL_TRUST;

const BREAK: u64 = DAY_LENGTH / 8;

fn ready(o: &Organism, tick: u64) -> bool {
    o.alive
        && o.energy > 0.35
        && o.hydration > 0.35
        && o.health > 0.5
        && o.fear_level < 0.5
        && o.water_ticks == 0
        && o.travel.mounted_vehicle().is_none()
        && o.work.is_none()
        && o.journey.is_none()
        && o.last_family_game
            .is_none_or(|last| tick.saturating_sub(last) >= BREAK)
}

/// Shared by the planner and the action, which rechecks after movement.
pub(crate) fn playmate(me: &Organism, child: &Organism, tick: u64) -> Option<bool> {
    if me.id == child.id
        || (me.x - child.x).abs().max((me.y - child.y).abs()) > 1.
        || child.age_stage() != AgeStage::Child
        || me.age_stage() == AgeStage::Infant
        || !ready(me, tick)
        || !ready(child, tick)
        || me
            .org_trust
            .get(child.id.as_str())
            .is_some_and(|&v| v <= RIVAL_TRUST)
        || child
            .org_trust
            .get(me.id.as_str())
            .is_some_and(|&v| v <= RIVAL_TRUST)
    {
        return None;
    }
    let family = close_kin(me, child);
    (family || me.lineage_id == child.lineage_id).then_some(family)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let me = ctx.org();
    let partner = ctx
        .near
        .iter()
        .copied()
        .filter_map(|k| {
            let child = &ctx.sim.organisms[k];
            let family = playmate(me, child, ctx.tick)?;
            Some((family, child.loneliness + child.boredom, k))
        })
        .max_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| b.2.cmp(&a.2))
        });
    let Some((_, _, kid)) = partner else {
        return 0.;
    };
    for i in [ctx.idx, kid] {
        let o = &mut ctx.sim.organisms[i];
        o.last_family_game = Some(ctx.tick);
        o.comfort = (o.comfort + if i == kid { 0.06 } else { 0.03 }).min(1.0);
        o.boredom = (o.boredom - 0.10).max(0.0);
        o.loneliness = (o.loneliness - 0.08).max(0.);
        o.think(
            if i == kid {
                "playing a game"
            } else {
                "playing with the kids"
            },
            ctx.tick,
        );
    }
    0.004
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn family_games_respect_childhood_distance_and_both_players_needs() {
        let mut s = Simulation::new(42);
        s.organisms.truncate(4);
        let family = s.organisms[0].lineage_id;
        for o in &mut s.organisms {
            o.lineage_id = family;
            o.max_age = 10000;
            o.age = 1800;
            o.x = 100.;
            o.y = 100.;
            o.alive = true;
            o.fear_level = 0.;
            o.health = 1.;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.loneliness = 0.8;
            o.boredom = 0.5;
        }
        s.organisms[0].age = 4500;
        s.organisms[1].age = 200;
        s.organisms[2].parent_id = s.organisms[0].id.to_string();
        s.organisms[2].lineage_id = "another-town".into();
        s.organisms[2].loneliness = 0.3;
        s.organisms[2].x = 103.;
        s.organisms[3].hydration = 0.1;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let play = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        assert_eq!(play(&mut s), 0.);
        s.organisms[2].x = 101.;
        s.organisms[3].hydration = 0.9;
        assert!(play(&mut s) > 0.);
        assert!(s.organisms[2].loneliness < 0.3);
        assert_eq!(s.organisms[1].loneliness, 0.8);
        assert_eq!(s.organisms[3].loneliness, 0.8);
        s.tick_count += BREAK - 1;
        assert_eq!(play(&mut s), 0.);
        s.tick_count += 1;
        s.organisms[2].fear_level = 0.9;
        assert!(play(&mut s) > 0.);
        assert!(s.organisms[3].loneliness < 0.8);
    }
}
