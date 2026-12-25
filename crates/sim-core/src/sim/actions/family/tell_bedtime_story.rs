use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::config::DAY_LENGTH;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::lessons::close_kin;

pub(crate) fn can_tell(narrator: &Organism, day: u64) -> bool {
    matches!(
        narrator.age_stage(),
        AgeStage::Teen | AgeStage::Adult | AgeStage::Elder
    ) && narrator.bedtime_day != Some(day)
        && narrator.energy >= 0.35
        && narrator.hydration >= 0.35
        && narrator.water_ticks == 0
        && narrator.fear_level < 0.5
        && narrator.travel.mounted_vehicle().is_none()
        && narrator.journey.is_none()
        && narrator.work.is_none()
}

pub(crate) fn can_listen(narrator: &Organism, child: &Organism, day: u64) -> bool {
    child.alive
        && matches!(child.age_stage(), AgeStage::Child | AgeStage::Infant)
        && child.bedtime_day != Some(day)
        && child.water_ticks == 0
        && child.travel.mounted_vehicle().is_none()
        && child.journey.is_none()
        && (child.x - narrator.x).abs().max((child.y - narrator.y).abs()) <= 1.
        && close_kin(narrator, child)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let day = ctx.tick / DAY_LENGTH;
    let narrator = ctx.org();
    if !ctx.is_night() || !can_tell(narrator, day) {
        return 0.;
    }
    let mut listeners: Vec<_> = ctx
        .near
        .iter()
        .copied()
        .filter(|&i| can_listen(narrator, &ctx.sim.organisms[i], day))
        .collect();
    if listeners.is_empty() {
        return 0.;
    }
    listeners.sort_unstable();
    listeners.dedup();
    let name = narrator.name.clone();
    let id = narrator.id.to_string();
    for &ki in &listeners {
        let o = &mut ctx.sim.organisms[ki];
        o.bedtime_day = Some(day);
        o.fear_level = (o.fear_level - 0.06).max(0.0);
        o.comfort = (o.comfort + 0.04).min(1.0);
        o.loneliness = (o.loneliness - 0.05).max(0.0);
        o.log_life_rel(
            ctx.tick,
            "family",
            format!("heard a bedtime story from {name}"),
            Some(id.clone()),
            Some(name.clone()),
        );
    }
    ctx.org_mut().bedtime_day = Some(day);
    ctx.sim.organisms[ctx.idx].comfort = (ctx.sim.organisms[ctx.idx].comfort + 0.03).min(1.0);
    let bonus = 0.003 * listeners.len().min(5) as f32;
    ctx.think("telling a bedtime story");
    ctx.event("social", "told the children a bedtime story");
    bonus + 0.004
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn a_story_calms_nearby_children_once_a_night_without_replacing_sleep() {
        let mut s = Simulation::new(42);
        s.organisms.truncate(5);
        let parent = s.organisms[0].id.to_string();
        for o in &mut s.organisms {
            o.x = 100.;
            o.y = 100.;
            o.alive = true;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.max_age = 10000;
            o.age = 1800;
            o.fear_level = 0.3;
            o.sleep_debt = 0.5;
        }
        s.organisms[0].age = 4000;
        for o in &mut s.organisms[1..4] {
            o.parent_id = parent.clone();
        }
        s.organisms[1].lineage_id = "other".into();
        s.organisms[2].age = 4200;
        s.organisms[3].x = 104.;
        s.organisms[4].lineage_id = s.organisms[0].lineage_id;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let story = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        s.tick_count = DAY_LENGTH / 2;
        assert_eq!(story(&mut s), 0.);
        s.tick_count = DAY_LENGTH - 1;
        assert!(story(&mut s) > 0.);
        assert_eq!(s.organisms[1].sleep_debt, 0.5);
        assert!(s.organisms[1].fear_level < 0.3);
        for o in &s.organisms[2..] {
            assert_eq!(o.fear_level, 0.3);
        }
        assert_eq!(
            crate::sim::actions::social_play::tell_bedtime_story::apply(&mut ActionCtx::new(
                &mut s, 0, 100, 100, &spatial
            )),
            0.
        );
        s.tick_count += DAY_LENGTH;
        assert!(story(&mut s) > 0.);
    }
}
