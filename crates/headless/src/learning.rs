//! How much the people know: skills by generation, masters, and how much of
//! it was learned by watching someone else.

use crate::organism::skills::{Skill, HANDY, MASTER};
use crate::sim::simulation::Simulation;
use std::collections::BTreeMap;

pub(super) fn print_learning(sim: &Simulation) {
    let alive: Vec<_> = sim.organisms.iter().filter(|o| o.alive).collect();
    println!("\n=== LEARNING ===");
    println!(
        "Lessons learned by watching kin or friends work: {}",
        sim.people.lessons_watched
    );
    let remembering: Vec<String> = sim
        .tribes
        .lineage_winter_memory
        .iter()
        .filter(|(_, m)| m.strength >= crate::sim::tribes::hard_winters::REMEMBERED)
        .map(|(l, m)| {
            format!(
                "{} (year {}, {:.2})",
                sim.tribes
                    .lineage_names
                    .get(l)
                    .map_or(sim_core::text::prefix_chars(l, 6), |n| n.as_str()),
                m.year + 1,
                m.strength
            )
        })
        .collect();
    let situations: usize = sim.tribes.lineage_customs.values().map(|c| c.len()).sum();
    let ways: usize = sim
        .tribes
        .lineage_customs
        .values()
        .flat_map(|c| c.values())
        .map(|row| row.len())
        .sum();
    println!(
        "Tribe customs: {} tribes hold {} situations and {} ways of meeting them",
        sim.tribes.lineage_customs.len(),
        situations,
        ways
    );
    if let Some((lineage, customs)) = sim
        .tribes
        .lineage_customs
        .iter()
        .max_by_key(|(lineage, customs)| (customs.len(), std::cmp::Reverse(lineage.as_str())))
    {
        let mut held: Vec<(&str, u16, f32)> = customs
            .iter()
            .flat_map(|(situation, row)| {
                row.iter()
                    .map(move |&(action, value)| (situation.as_str(), action, value))
            })
            .collect();
        held.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(b.0)).then(a.1.cmp(&b.1)));
        let show = |entries: &[(&str, u16, f32)]| {
            entries
                .iter()
                .map(|(situation, action, value)| format!("{situation} action {action} {value:+.3}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let name = sim
            .tribes
            .lineage_names
            .get(lineage.as_str())
            .map_or(sim_core::text::prefix_chars(lineage, 6), |n| n.as_str());
        println!(
            "  {} holds the most ({} situations). Most valued: {}",
            name,
            customs.len(),
            show(&held[..held.len().min(3)])
        );
        println!("  Least valued: {}", show(&held[held.len().saturating_sub(3)..]));
    }
    let mut leaning: BTreeMap<String, usize> = BTreeMap::new();
    for customs in sim.tribes.lineage_customs.values() {
        let (favoured, shunned) = sim_core::sim::tribes::customs::leanings(customs);
        if let Some(skill) = favoured {
            *leaning.entry(format!("favour {}", skill.name())).or_default() += 1;
        }
        if let Some(skill) = shunned {
            *leaning.entry(format!("shun {}", skill.name())).or_default() += 1;
        }
    }
    println!("  Tribes by what their customs lean to: {leaning:?}");
    println!(
        "Tribes remembering a hungry winter: {} {:?}",
        remembering.len(),
        remembering
    );
    let weary: Vec<String> = sim
        .war
        .weariness()
        .iter()
        .filter(|(_, w)| w.weariness >= crate::sim::war::war_weariness::WEARY)
        .map(|(l, w)| {
            format!(
                "{} ({} fallen, {:.2})",
                sim.tribes
                    .lineage_names
                    .get(l)
                    .map_or(sim_core::text::prefix_chars(l, 6), |n| n.as_str()),
                w.fallen,
                w.weariness
            )
        })
        .collect();
    println!("Tribes weary of war: {} {:?}", weary.len(), weary);
    if alive.is_empty() {
        println!("  nobody alive");
        return;
    }
    // What deaths they saw taught the living.
    let heeding: Vec<String> = crate::organism::lessons::Lesson::ALL
        .into_iter()
        .map(|l| {
            let n = alive
                .iter()
                .filter(|o| o.knowledge.lessons().heeds(l) > 0.0)
                .count();
            format!("{} {}", l.name(), n)
        })
        .collect();
    println!("People heeding a lesson from a death: {}", heeding.join(", "));
    // Best skill by generation: later generations should start ahead.
    let mut by_generation: BTreeMap<u32, (f32, usize)> = BTreeMap::new();
    for o in &alive {
        let best = o.skills.best().map_or(0.0, |(_, level)| level);
        let entry = by_generation.entry(o.generation).or_default();
        entry.0 += best;
        entry.1 += 1;
    }
    print!("Best skill by generation:");
    for (generation, (sum, n)) in &by_generation {
        print!("  g{generation}={:.2} (n={n})", sum / *n as f32);
    }
    println!();
    for skill in Skill::ALL {
        let levels: Vec<f32> = alive
            .iter()
            .map(|o| o.skills.level(skill))
            .filter(|&l| l > 0.0)
            .collect();
        if levels.is_empty() {
            continue;
        }
        let handy = levels.iter().filter(|&&l| l >= HANDY).count();
        let masters = levels.iter().filter(|&&l| l >= MASTER).count();
        let mean = levels.iter().sum::<f32>() / levels.len() as f32;
        println!(
            "  {:<12} learners={:>4} mean={:.2} handy+={:>4} masters={:>3}",
            skill.name(),
            levels.len(),
            mean,
            handy,
            masters
        );
    }
}
