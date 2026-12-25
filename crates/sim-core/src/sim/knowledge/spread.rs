use super::ports::*;
pub(crate) fn tick_cross_lineage_knowledge(
    organisms: &mut [impl Contact],
    spatial: &impl Neighbours,
    rng: &mut impl Chance,
    news: &mut impl News,
    tick_now: u64,
) {
    let mut nearby = Vec::with_capacity(32);
    let mut to_grant: Vec<(usize, usize, String)> = Vec::new();

    for learner_idx in 0..organisms.len() {
        let learner = &organisms[learner_idx];
        if !learner.alive() {
            continue;
        }
        let (x, y) = learner.position();
        let learner_lineage = &learner.tribe();
        let curiosity = learner.curiosity();
        let sociability = learner.sociability();

        spatial.query_into(x as i32, y as i32, 4, &mut nearby);
        let mut best_teacher: Option<(usize, f32)> = None;
        for &teacher_idx in &nearby {
            if teacher_idx == learner_idx {
                continue;
            }
            let teacher = &organisms[teacher_idx];
            if !teacher.alive() || teacher.tribe() == *learner_lineage {
                continue;
            }
            let distance = (teacher.position().0 - x).abs() + (teacher.position().1 - y).abs();
            if distance > 4.0 || teacher.learning().discoveries().is_empty() {
                continue;
            }
            if learner
                .learning()
                .discoveries()
                .knows_all_of(teacher.learning().discoveries())
            {
                continue;
            }
            if best_teacher.is_none_or(|(_, best_distance)| distance < best_distance) {
                best_teacher = Some((teacher_idx, distance));
            }
        }

        let Some((teacher_idx, distance)) = best_teacher else {
            continue;
        };
        let teacher = &organisms[teacher_idx];
        let attitude = learner.attitude(teacher.tribe());
        let trust = learner.trust(teacher.id());
        // Curious, social organisms learn more readily, especially from a
        // trusted nearby teacher. Hostility makes accidental cultural transfer
        // rare without making it impossible at a shared border.
        let clear = 0.5 + 0.5 * learner.understanding(teacher);
        let chance = clear
            * (0.025 + curiosity * 0.050 + sociability * 0.025 + trust * 0.040 + attitude.max(0.0) * 0.030)
            * (1.0 - distance / 8.0)
            * if attitude < -0.35 { 0.18 } else { 1.0 };
        if rng.roll() >= chance {
            continue;
        }

        let mut selected: Option<&str> = None;
        for (k, discovery) in teacher
            .learning()
            .discoveries()
            .unknown_to(learner.learning().discoveries())
            .into_iter()
            .enumerate()
        {
            if rng.draw(k as u32 + 1) == 0 {
                selected = Some(discovery);
            }
        }
        if let Some(discovery) = selected {
            to_grant.push((learner_idx, teacher_idx, discovery.to_string()));
        }
    }

    let mut events: Vec<(String, String)> = Vec::new();
    for (learner_idx, teacher_idx, discovery) in to_grant {
        if learner_idx == teacher_idx || !organisms[learner_idx].alive() {
            continue;
        }
        organisms[teacher_idx]
            .learning_mut()
            .discoveries_mut()
            .touch(super::discoveries::discovery_id(&discovery));
        let teacher_id = organisms[teacher_idx].id();
        let teacher_name = organisms[teacher_idx].name().to_owned();
        let teacher_lineage = organisms[teacher_idx].tribe();
        let language = organisms[teacher_idx].language();
        let learner = &mut organisms[learner_idx];
        if !learner.learning_mut().discoveries_mut().insert(discovery.clone()) {
            continue;
        }
        learner.build_trust(teacher_id, 0.015);
        learner.think(
            &format!("{} showed me {}", teacher_name, discovery.replace('_', " ")),
            tick_now,
        );
        learner.warm_to(teacher_lineage, 0.004);
        learner.practise(language, 0.02);
        events.push((learner.name().to_owned(), discovery));
    }
    for (name, disc) in events {
        news.event(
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
fn kept_by_trade(o: &impl Contact, name: &str) -> bool {
    let trade = match o.specialty() {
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
    super::tech_progress::discovery_skill(name).is_some_and(|needed| trade == Some(needed) || o.handy(needed))
}

/// One in this many of the others in a tribe knowing something makes it common
/// knowledge: talked of every day, so no one there forgets it.
const COMMON: u32 = 4;

/// How many of each tribe know each discovery, and how many people it has.
fn known_among(organisms: &[impl Contact]) -> crate::hashing::FxHashMap<crate::intern::Sym, (u32, Vec<u32>)> {
    let mut tribes: crate::hashing::FxHashMap<_, (u32, Vec<u32>)> = Default::default();
    for o in organisms.iter().filter(|o| o.alive()) {
        let (people, knowers) = tribes.entry(o.tribe()).or_default();
        *people += 1;
        for id in super::discoveries::known_ids(o.learning().discoveries().known()) {
            let id = id as usize;
            if knowers.len() <= id {
                knowers.resize(id + 1, 0);
            }
            knowers[id] += 1;
        }
    }
    tribes
}

/// Once a day, people lose some of what they have not used or taught for long
/// and few around them know. It can be learned again, from others or from a book.
pub(crate) fn tick_forgetting(
    organisms: &mut [impl Contact],
    rng: &mut impl Chance,
    library: &mut impl Library,
) {
    use super::discoveries::{discovery_name, Discoveries};

    let tribes = known_among(organisms);
    for o in organisms.iter_mut().filter(|o| o.alive()) {
        o.learning_mut().discoveries_mut().pass_days(1);
        let (people, knowers) = &tribes[&o.tribe()];
        let fade = FADE_A_DAY * (1.0 - 0.5 * o.memory());
        for id in o.learning().discoveries().unused_for(FRESH_DAYS) {
            let others_knowing = knowers[id as usize] - 1;
            if others_knowing > 0 && others_knowing * COMMON >= people - 1 {
                continue;
            }
            let name = discovery_name(id);
            if Discoveries::in_daily_use(name) || !library.is_knowledge(name) || kept_by_trade(o, name) {
                continue;
            }
            if rng.roll() < fade {
                o.learning_mut().discoveries_mut().forget(name);
                library.lost(name);
            }
        }
    }
}

#[cfg(test)]
#[path = "spread_tests.rs"]
mod tests;
