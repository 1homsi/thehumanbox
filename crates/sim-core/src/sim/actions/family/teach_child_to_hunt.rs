use super::super::ctx::ActionCtx;
use crate::organism::{
    animal::AnimalKind,
    organism::Organism,
    skills::{Skill, HANDY},
};
use crate::sim::config::DAY_LENGTH;
use crate::sim::people::age_stage::AgeStage;
use crate::world::{grid::WorldGrid, tiles::Tile};

fn visible(grid: &WorldGrid, viewer: &Organism, x: f32, y: f32) -> bool {
    let (sx, sy) = (viewer.x as i32, viewer.y as i32);
    let (dx, dy) = (x as i32 - sx, y as i32 - sy);
    let steps = dx.abs().max(dy.abs());
    (1..=steps).all(|n| {
        let offset = |d: i32| d.signum() * ((d.abs() * n + steps / 2) / steps);
        !matches!(
            grid.get(sx + offset(dx), sy + offset(dy)),
            Tile::Hut | Tile::Rock | Tile::Mineral | Tile::Fire | Tile::Void
        )
    })
}

fn ready(o: &Organism, day: u64) -> bool {
    o.alive
        && o.energy >= 0.35
        && o.hydration >= 0.35
        && o.health >= 0.5
        && o.fear_level < 0.4
        && o.water_ticks == 0
        && o.travel.mounted_vehicle().is_none()
        && o.journey.is_none()
        && o.work.is_none()
        && !o.skills.dreads(Skill::Hunting)
        && o.hunting.tracking_lesson_day() != Some(day)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let teacher = ctx.org();
    let level = teacher.skills.level(Skill::Hunting);
    let day = ctx.tick / DAY_LENGTH;
    if teacher.age_stage() != AgeStage::Elder
        || level < HANDY
        || !ready(teacher, day)
        || ctx.is_night()
        || ctx.sim.nature.weather().kind >= 2
    {
        return 0.0;
    }
    let mut learners: Vec<_> = ctx
        .near
        .iter()
        .copied()
        .filter_map(|i| {
            let o = &ctx.sim.organisms[i];
            let child = o.parent_id == teacher.id || o.father_id.as_deref() == Some(teacher.id.as_str());
            let skill = o.skills.level(Skill::Hunting);
            (matches!(o.age_stage(), AgeStage::Child | AgeStage::Teen)
                && ready(o, day)
                && skill + 0.05 < level
                && (child || o.lineage_id == teacher.lineage_id)
                && (o.x - teacher.x).abs() + (o.y - teacher.y).abs() <= 2.)
                .then_some((!child, skill, i))
        })
        .collect();
    if learners.is_empty() {
        return 0.;
    }
    learners.sort_unstable_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.total_cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    let mut seen = None;
    for animal in ctx.sim.wildlife.animals() {
        if !animal.alive
            || animal.away
            || animal.sleeping
            || (animal.x - teacher.x).abs() + (animal.y - teacher.y).abs() > 5.
        {
            continue;
        }
        if animal.is_hunting() {
            return 0.;
        }
        if animal.is_tame()
            || !visible(&ctx.sim.grid, teacher, animal.x, animal.y)
            || !matches!(
                animal.kind,
                AnimalKind::Rabbit | AnimalKind::Bird | AnimalKind::Deer
            )
        {
            continue;
        }
        if let Some(rank) = learners.iter().position(|&(_, _, i)| {
            let o = &ctx.sim.organisms[i];
            (animal.x - o.x).abs() + (animal.y - o.y).abs() <= 5.
                && visible(&ctx.sim.grid, o, animal.x, animal.y)
        }) {
            seen = Some(rank.min(seen.unwrap_or(rank)));
        }
    }
    let Some(rank) = seen else {
        return 0.;
    };
    let learner = learners[rank].2;
    ctx.sim
        .teach_by_example(ctx.idx, Skill::Hunting, level, &[learner]);
    ctx.org_mut().hunting.tracked(Some(day));
    let o = &mut ctx.sim.organisms[learner];
    o.hunting.tracked(Some(day));
    o.boredom = (o.boredom - 0.10).max(0.);
    o.think("learning to spot wild game", ctx.tick);
    ctx.think("showing how to track game");
    ctx.discover("hunting_taught", "taught a child to track wild game");
    0.015
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::Animal;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn tracking_teaches_without_feeding_or_killing_and_waits_for_safe_daylight() {
        let mut s = Simulation::new(81);
        s.organisms.truncate(3);
        s.wildlife.clear_animals();
        let lid = s.organisms[0].lineage_id;
        for o in &mut s.organisms {
            o.lineage_id = lid;
            o.x = 100.;
            o.y = 100.;
            o.age = 1800;
            o.max_age = 10000;
            o.energy = 0.7;
            o.health = 1.;
            o.hydration = 1.;
            o.fear_level = 0.;
            o.skills.set(Skill::Hunting, 0.);
        }
        s.organisms[0].age = 8200;
        s.organisms[2].parent_id = s.organisms[0].id.to_string();
        s.organisms[2].lineage_id = "other".into();
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let teach = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        s.tick_count = DAY_LENGTH / 2;
        s.nature.weather_mut().kind = 0;
        s.wildlife.release(Animal::new(1, 103., 100., AnimalKind::Rabbit));
        assert_eq!(teach(&mut s), 0.);
        s.organisms[0].skills.set(Skill::Hunting, 0.8);
        s.wildlife.animals_mut()[0].bonded_org = Some("neighbor".into());
        assert_eq!(teach(&mut s), 0.);
        s.wildlife.animals_mut()[0].bonded_org = None;
        s.wildlife.animals_mut()[0].x = 106.;
        assert_eq!(teach(&mut s), 0.);
        s.wildlife.animals_mut()[0].x = 103.;
        for x in 100..=103 {
            s.grid.set(x, 100, Tile::Grass);
        }
        s.grid.set(101, 100, Tile::Rock);
        assert_eq!(teach(&mut s), 0.);
        s.grid.set(101, 100, Tile::Grass);
        let mut wolf = Animal::new(2, 102., 100., AnimalKind::Wolf);
        wolf.energy = 0.1;
        s.wildlife.release(wolf);
        assert_eq!(teach(&mut s), 0.);
        s.wildlife.truncate_animals(s.wildlife.animals().len() - 1);
        s.tick_count = DAY_LENGTH - 1;
        assert_eq!(teach(&mut s), 0.);
        s.tick_count += DAY_LENGTH / 2;
        let lessons = s.people.lessons_watched();
        assert!(teach(&mut s) > 0.);
        assert_eq!(teach(&mut s), 0.);
        assert_eq!(s.people.lessons_watched(), lessons + 1);
        assert_eq!(s.organisms[1].skills.level(Skill::Hunting), 0.);
        assert!(s.organisms[2].skills.level(Skill::Hunting) > 0.);
        assert_eq!(s.organisms[2].energy, 0.7);
        assert!(s.wildlife.animals()[0].alive);
        s.tick_count += DAY_LENGTH;
        s.organisms[2].age = 100;
        assert!(teach(&mut s) > 0.);
        assert!(s.organisms[1].skills.level(Skill::Hunting) > 0.);
    }
}
