use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use rand::RngExt;

pub(crate) fn tick_cross_lineage_knowledge(sim: &mut Simulation, spatial: &SpatialIndex) {
    let mut nearby = Vec::with_capacity(32);
    let mut to_grant: Vec<(usize, usize, String)> = Vec::new();

    for learner_idx in 0..sim.organisms.len() {
        let learner = &sim.organisms[learner_idx];
        if !learner.alive {
            continue;
        }
        let (x, y) = (learner.x, learner.y);
        let learner_lineage = &learner.lineage_id;
        let curiosity = learner.traits.curiosity;
        let sociability = learner.traits.social_tendency;

        spatial.query_into(x as i32, y as i32, 4, &mut nearby);
        let mut best_teacher: Option<(usize, f32)> = None;
        for &teacher_idx in &nearby {
            if teacher_idx == learner_idx {
                continue;
            }
            let teacher = &sim.organisms[teacher_idx];
            if !teacher.alive || teacher.lineage_id == *learner_lineage {
                continue;
            }
            let distance = (teacher.x - x).abs() + (teacher.y - y).abs();
            if distance > 4.0 || teacher.discoveries.is_empty() {
                continue;
            }
            if learner.discoveries.knows_all_of(&teacher.discoveries) {
                continue;
            }
            if best_teacher.is_none_or(|(_, best_distance)| distance < best_distance) {
                best_teacher = Some((teacher_idx, distance));
            }
        }

        let Some((teacher_idx, distance)) = best_teacher else {
            continue;
        };
        let teacher = &sim.organisms[teacher_idx];
        let attitude = learner.attitude_toward(&teacher.lineage_id);
        let trust = learner.org_trust.get(teacher.id.as_str()).copied().unwrap_or(0.0);
        // Curious, social organisms learn more readily, especially from a
        // trusted nearby teacher. Hostility makes accidental cultural transfer
        // rare without making it impossible at a shared border.
        let clear = 0.5 + 0.5 * crate::sim::culture::tongues::between(learner, teacher);
        let chance = clear
            * (0.025 + curiosity * 0.050 + sociability * 0.025 + trust * 0.040 + attitude.max(0.0) * 0.030)
            * (1.0 - distance / 8.0)
            * if attitude < -0.35 { 0.18 } else { 1.0 };
        if sim.rng.random::<f32>() >= chance {
            continue;
        }

        let mut selected: Option<&str> = None;
        for (k, discovery) in teacher
            .discoveries
            .unknown_to(&learner.discoveries)
            .into_iter()
            .enumerate()
        {
            if sim.rng.random_range(0..k as u32 + 1) == 0 {
                selected = Some(discovery);
            }
        }
        if let Some(discovery) = selected {
            to_grant.push((learner_idx, teacher_idx, discovery.to_string()));
        }
    }

    let tick_now = sim.tick_count;
    let mut events: Vec<(String, String)> = Vec::new();
    for (learner_idx, teacher_idx, discovery) in to_grant {
        if learner_idx == teacher_idx || !sim.organisms[learner_idx].alive {
            continue;
        }
        sim.organisms[teacher_idx]
            .discoveries
            .touch(crate::organism::organism::discovery_id(&discovery));
        let teacher_id = sim.organisms[teacher_idx].id;
        let teacher_name = sim.organisms[teacher_idx].name.clone();
        let teacher_lineage = sim.organisms[teacher_idx].lineage_id;
        let language = crate::sim::culture::tongues::spoken(&sim.organisms[teacher_idx]);
        let learner = &mut sim.organisms[learner_idx];
        if !learner.discoveries.insert(discovery.clone()) {
            continue;
        }
        *learner.org_trust.entry(teacher_id.to_string()).or_insert(0.0) += 0.015;
        learner.think(
            &format!("{} showed me {}", teacher_name, discovery.replace('_', " ")),
            tick_now,
        );
        learner.update_attitude(&teacher_lineage, 0.004);
        crate::sim::culture::tongues::practise(learner, language, 0.02);
        events.push((learner.name.clone(), discovery));
    }
    for (name, disc) in events {
        push_event(
            &mut sim.events,
            tick_now,
            "build",
            &name,
            &format!("learned {} through a nearby encounter", disc.replace('_', " ")),
        );
    }
}

/// Days a person keeps something they neither use nor teach before it starts
/// to fade: half a year.
const FRESH_DAYS: u8 = 10;
/// Chance per day after that of losing it, for someone with no memory at all.
const FADE_A_DAY: f32 = 0.08;

/// What belongs to a person's work stays with them however long since they
/// last thought about it.
fn kept_by_trade(o: &crate::organism::organism::Organism, name: &str) -> bool {
    use crate::organism::skills::{Skill, HANDY};
    let trade = match o.specialty.as_deref() {
        // Holding on to what is known is their trade.
        Some("scholar" | "teacher" | "scribe") => return true,
        Some("farmer") => Some(Skill::Farming),
        Some("hunter") => Some(Skill::Hunting),
        Some("healer" | "doctor") => Some(Skill::Healing),
        Some("builder" | "mason" | "engineer") => Some(Skill::Building),
        Some("smith" | "miner") => Some(Skill::Quarrying),
        Some("weaver" | "carpenter" | "artist") => Some(Skill::Crafting),
        Some("sailor") => Some(Skill::Fishing),
        _ => None,
    };
    crate::sim::knowledge::tech_progress::discovery_skill(name)
        .is_some_and(|needed| trade == Some(needed) || o.skills.level(needed) >= HANDY)
}

/// One in this many of the others in a tribe knowing something makes it common
/// knowledge: talked of every day, so no one there forgets it.
const COMMON: u32 = 4;

/// How many of each tribe know each discovery, and how many people it has.
fn known_among(
    organisms: &[crate::organism::organism::Organism],
) -> crate::hashing::FxHashMap<crate::intern::Sym, (u32, Vec<u32>)> {
    let mut tribes: crate::hashing::FxHashMap<_, (u32, Vec<u32>)> = Default::default();
    for o in organisms.iter().filter(|o| o.alive) {
        let (people, knowers) = tribes.entry(o.lineage_id).or_default();
        *people += 1;
        for id in crate::organism::organism::known_ids(o.discoveries.known()) {
            let id = id as usize;
            if knowers.len() <= id {
                knowers.resize(id + 1, 0);
            }
            knowers[id] += 1;
        }
    }
    tribes
}

/// What a day does to what people know and speak.
pub(crate) fn pass_day(sim: &mut Simulation) {
    tick_forgetting(sim);
    sim.tick_tongues();
}

/// Once a day, people lose some of what they have not used or taught for long
/// and few around them know. It can be learned again, from others or from a book.
pub(crate) fn tick_forgetting(sim: &mut Simulation) {
    use crate::organism::organism::{discovery_name, Discoveries};
    use crate::sim::culture::library::is_knowledge;
    let tribes = known_among(&sim.organisms);
    for o in sim.organisms.iter_mut().filter(|o| o.alive) {
        o.discoveries.pass_days(1);
        let (people, knowers) = &tribes[&o.lineage_id];
        let fade = FADE_A_DAY * (1.0 - 0.5 * o.traits.memory_strength);
        for id in o.discoveries.unused_for(FRESH_DAYS) {
            let others_knowing = knowers[id as usize] - 1;
            if others_knowing > 0 && others_knowing * COMMON >= people - 1 {
                continue;
            }
            let name = discovery_name(id);
            if Discoveries::in_daily_use(name) || !is_knowledge(name) || kept_by_trade(o, name) {
                continue;
            }
            if sim.rng.random::<f32>() < fade {
                o.discoveries.forget(name);
                sim.culture.library_tally.forgotten += 1;
                sim.culture.library_tally.forgotten_farming += u64::from(name == "agriculture");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::civ_tick::tick_civ;

    fn scholar_of_many_things() -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(1);
        let o = &mut sim.organisms[0];
        o.alive = true;
        o.specialty = None;
        o.skills = Default::default();
        o.discoveries.clear();
        o.discover("agriculture");
        o.discover("philosophy");
        for i in 0..64 {
            o.discover(&format!("test_lore_{i}"));
        }
        sim
    }

    #[test]
    fn learning_one_more_thing_never_costs_a_farmer_farming() {
        let mut sim = scholar_of_many_things();
        let o = &mut sim.organisms[0];
        o.discover("zymurgy");
        assert!(o.discoveries.contains("agriculture"));
        assert_eq!(o.discoveries.len(), 67);
    }

    #[test]
    fn unused_knowledge_fades_and_the_trade_stays() {
        let mut sim = scholar_of_many_things();
        sim.organisms[0].specialty = Some("farmer".into());
        sim.organisms[0].discover("medicine");
        for _ in 0..FRESH_DAYS - 1 {
            tick_forgetting(&mut sim);
        }
        assert_eq!(sim.organisms[0].discoveries.len(), 67, "fresh for half a year");
        for _ in 0..400 {
            sim.organisms[0].discover("test_lore_1");
            tick_forgetting(&mut sim);
        }
        let known = &sim.organisms[0].discoveries;
        assert!(known.contains("agriculture"), "a farmer's trade");
        assert!(known.contains("medicine"), "in daily use");
        assert!(known.contains("test_lore_1"), "used all along");
        assert!(!known.contains("philosophy"));
        assert_eq!(known.len(), 3);
        assert_eq!(sim.culture.library_tally.forgotten, 64);
    }

    #[test]
    fn what_a_tribe_widely_knows_is_not_forgotten() {
        for (knowing, kept) in [(2, true), (1, false)] {
            let mut sim = Simulation::new(94);
            sim.organisms.truncate(9);
            for (i, o) in sim.organisms.iter_mut().enumerate() {
                o.alive = true;
                o.lineage_id = "clan".into();
                o.specialty = None;
                o.skills = Default::default();
                o.discoveries.clear();
                if i <= knowing {
                    o.discover("philosophy");
                }
            }
            for _ in 0..400 {
                tick_forgetting(&mut sim);
            }
            let left = sim
                .organisms
                .iter()
                .filter(|o| o.discoveries.contains("philosophy"))
                .count();
            assert_eq!(left == knowing + 1, kept, "{left} of {} still know", knowing + 1);
        }
    }

    #[test]
    fn a_long_stride_counts_every_day_it_covers() {
        use crate::sim::culture::tongues::{join_people, speak_apart};
        let mut sim = scholar_of_many_things();
        let mut native = Simulation::new(94).organisms.pop().unwrap();
        native.lineage_id = "hill".into();
        sim.organisms.push(native);
        sim.organisms[0].lineage_id = "river".into();
        speak_apart(&mut sim);
        join_people(&mut sim.organisms[0], "hill".into());
        let days = 5;
        sim.tick_count = days * crate::sim::cosmos::DAY_LENGTH;
        crate::sim::beat::set_span(sim.tick_count);
        tick_civ(&mut sim, None);
        crate::sim::beat::set_span(1);
        assert!(sim.organisms[0].discoveries.unused_for(days as u8).len() > 40);
        let fluency = sim.organisms[0].tongues["hill"];
        assert!((fluency - 0.03 * days as f32).abs() < 0.001, "{fluency}");
    }

    #[test]
    fn relearning_brings_no_second_joy() {
        let mut sim = scholar_of_many_things();
        let o = &mut sim.organisms[0];
        o.joy_ticks = 0;
        o.discoveries.forget("philosophy");
        assert!(o.discover("philosophy"));
        assert_eq!(o.joy_ticks, 0);
        o.discover("a_first");
        assert_eq!(o.joy_ticks, 220);
    }

    #[test]
    fn days_unused_and_forgotten_things_survive_a_save() {
        let mut sim = scholar_of_many_things();
        let o = &mut sim.organisms[0];
        o.discoveries.pass_days(7);
        o.discover("agriculture");
        o.discoveries.forget("philosophy");
        o.tongues.insert("hill".into(), 0.5);
        let loaded = Simulation::from_save(94, sim.to_save_state());
        let (was, is) = (&sim.organisms[0], &loaded.organisms[0]);
        assert_eq!(is.discoveries.days_unused(), was.discoveries.days_unused());
        assert_eq!(is.discoveries.unused_for(7).len(), 64);
        assert!(is.discoveries.once_knew("philosophy"));
        assert_eq!(is.tongues, was.tongues);
    }
}
