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
        sim.people.lessons_watched()
    );
    println!(
        "Insights: {} gained, {} lessons from how it went for others",
        sim.people.insights(),
        sim.people.onlookers()
    );
    let [unknowing, knowing] = sim.people.timing();
    println!("  Work done when it goes well: {unknowing:+.3} by those who know nothing of it, {knowing:+.3} by those who do");
    print_insights(&alive, sim.world_seed);
    let remembering: Vec<String> = sim
        .tribes
        .winters()
        .iter()
        .filter(|(_, m)| m.strength >= crate::sim::tribes::hard_winters::REMEMBERED)
        .map(|(l, m)| {
            format!(
                "{} (year {}, {:.2})",
                sim.tribes
                    .names()
                    .get(l)
                    .map_or(sim_core::text::prefix_chars(l, 6), |n| n.as_str()),
                m.year + 1,
                m.strength
            )
        })
        .collect();
    let situations: usize = sim.tribes.customs().values().map(|c| c.len()).sum();
    let ways: usize = sim
        .tribes
        .customs()
        .values()
        .flat_map(|c| c.values())
        .map(|row| row.len())
        .sum();
    println!(
        "Tribe customs: {} tribes hold {} situations and {} ways of meeting them",
        sim.tribes.customs().len(),
        situations,
        ways
    );
    if let Some((lineage, customs)) = sim
        .tribes
        .customs()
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
            .names()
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
    for customs in sim.tribes.customs().values() {
        let (favoured, shunned) = sim_core::sim::leanings(customs);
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
                    .names()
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

/// What the living know, how they came to know it, and whether later generations know more.
fn print_insights(alive: &[&crate::organism::organism::Organism], seed: u64) {
    let mut by_generation: BTreeMap<u32, (usize, usize)> = BTreeMap::new();
    let mut ideas: BTreeMap<String, usize> = BTreeMap::new();
    let mut ways: BTreeMap<String, usize> = BTreeMap::new();
    let mut truths: BTreeMap<u32, (usize, usize)> = BTreeMap::new();
    for o in alive {
        let known = o.insights.known();
        let entry = by_generation.entry(o.generation).or_default();
        entry.0 += known.len();
        entry.1 += 1;
        for idea in known {
            let sign = if idea.good() { "+" } else { "-" };
            *ideas
                .entry(format!("{}{sign}{}", idea.when.tag(), idea.doing.tag()))
                .or_default() += 1;
            if idea.when.of_work() {
                let truth = crate::organism::skills::Skill::from_name(idea.doing.tag()).map_or(0.0, |s| {
                    crate::sim::knowledge::world_ways::way_of(seed, s, idea.when)
                });
                let entry = truths.entry(o.generation).or_default();
                entry.0 += usize::from(truth != 0.0 && (truth > 0.0) == idea.good());
                entry.1 += 1;
            }
            *ways.entry(format!("{:?}", idea.how)).or_default() += 1;
        }
    }
    print!("  Known per person by generation:");
    for (generation, (known, n)) in &by_generation {
        print!("  g{generation}={:.1}", *known as f32 / *n as f32);
    }
    print!("\n  Beliefs about work that are true, by generation:");
    for (generation, (right, n)) in &truths {
        print!("  g{generation}={right}/{n}");
    }
    println!("\n  How they know it: {ways:?}");
    let mut held: Vec<(String, usize)> = ideas.into_iter().collect();
    held.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    held.truncate(24);
    println!("  Most held: {held:?}");
}
