//! What tribes know, lose and recover, how alike they speak, and what becomes of them.
//! `knowledge_probe SEED TICKS STRIDE EVERY` prints one JSON row each time a mark of EVERY ticks is passed.
//! Uses only state every build has, so the same file measures the base commit too.
#![recursion_limit = "512"]

use sim_core::organism::organism::{discovery_name, known_ids};
use sim_core::sim::simulation::Simulation;
use std::collections::{BTreeMap, BTreeSet};

/// Builds without the counters report none; the inherent method wins where it exists.
#[allow(dead_code)]
trait NoFigures {
    fn knowledge_figures(&self) -> Vec<(&'static str, u64)> {
        Vec::new()
    }
    fn tribes_understand(&self, _: &str, _: &str) -> Option<f32> {
        None
    }
}
impl NoFigures for Simulation {}

const EVERYDAY: [&str; 24] = [
    "food", "water", "fire", "danger", "friend", "foe", "shelter", "hunt", "night", "day", "sick", "home",
    "sun", "moon", "rain", "river", "tree", "stone", "path", "child", "mother", "father", "trust", "hunger",
];

fn labels(id: u32) -> bool {
    matches!(discovery_name(id), "rich" | "poor")
}

/// The word most of a tribe uses for each everyday thing.
fn tongues(sim: &Simulation) -> BTreeMap<String, Vec<String>> {
    let mut counts: BTreeMap<String, Vec<BTreeMap<String, u32>>> = BTreeMap::new();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        let rows = counts
            .entry(o.lineage_id.to_string())
            .or_insert_with(|| vec![BTreeMap::new(); EVERYDAY.len()]);
        for (row, concept) in rows.iter_mut().zip(EVERYDAY) {
            if let Some(word) = o.heritage.vocabulary().word(concept) {
                *row.entry(word.to_string()).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .map(|(tribe, rows)| {
            let words = rows
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .max_by_key(|(_, n)| *n)
                        .map_or(String::new(), |(w, _)| w)
                })
                .collect();
            (tribe, words)
        })
        .collect()
}

fn alike(a: &[String], b: &[String]) -> f64 {
    let same = a.iter().zip(b).filter(|(a, b)| !a.is_empty() && a == b).count();
    same as f64 / EVERYDAY.len() as f64
}

/// How far a tribe's own members agree on everyday words, and the share they have no word for.
fn own_tongue(sim: &Simulation) -> (f64, f64) {
    let mut rows: BTreeMap<(String, usize), (BTreeMap<String, u32>, u32)> = BTreeMap::new();
    let (mut none, mut asked) = (0u64, 0u64);
    for o in sim.organisms.iter().filter(|o| o.alive) {
        for (i, concept) in EVERYDAY.iter().enumerate() {
            asked += 1;
            let row = rows.entry((o.lineage_id.to_string(), i)).or_default();
            row.1 += 1;
            match o.heritage.vocabulary().word(concept) {
                Some(w) => *row.0.entry(w.to_string()).or_default() += 1,
                None => none += 1,
            }
        }
    }
    let agree: f64 = rows
        .values()
        .map(|(words, n)| f64::from(words.values().max().copied().unwrap_or(0)) / f64::from(*n))
        .sum();
    (
        agree / rows.len().max(1) as f64,
        none as f64 / asked.max(1) as f64,
    )
}

/// The tribe a tribe goes back to through every split.
fn root(parents: &BTreeMap<String, String>, tribe: &str) -> String {
    let mut at = tribe.to_string();
    for _ in 0..50 {
        match parents.get(&at) {
            Some(up) => at = up.clone(),
            None => break,
        }
    }
    at
}

fn pair(a: &str, b: &str) -> (String, String) {
    if a < b {
        (a.to_string(), b.to_string())
    } else {
        (b.to_string(), a.to_string())
    }
}

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<u64>().expect("a number"));
    let mut next = |name: &str| args.next().unwrap_or_else(|| panic!("missing {name}"));
    let (seed, ticks, stride, every) = (next("seed"), next("ticks"), next("stride"), next("every"));
    assert!(
        every >= stride,
        "EVERY must be at least STRIDE, or marks would be skipped"
    );
    let mut sim = Simulation::new(seed);
    sim.pace.set_stride(stride);
    let chunk = (64 / stride).max(1);
    let mut known_by: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut ever: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let mut held: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let (mut person_lost, mut farming_lost, mut antibiotics_lost) = (0u64, 0u64, 0u64);
    let (mut tribe_lost, mut tribe_regained, mut tribe_farming_lost) = (0u64, 0u64, 0u64);
    let mut treaties: BTreeSet<(String, String, u64)> = BTreeSet::new();
    let mut signed = [0u64; 2];
    let mut deliveries: BTreeMap<u32, u32> = BTreeMap::new();
    let mut delivered = [0u64; 2];
    let mut lost_farming_by: BTreeMap<String, u64> = BTreeMap::new();
    let mut tribe_of: BTreeMap<String, String> = BTreeMap::new();
    let mut parents: BTreeMap<String, String> = BTreeMap::new();
    let mut met: BTreeSet<(String, String)> = BTreeSet::new();
    let (mut tribes_died_out, mut tribes_absorbed) = (0u64, 0u64);
    let mut mark = every;
    let mut last_words = 0;
    let mut words = tongues(&sim);
    while sim.tick_count < ticks {
        // Stop at the next mark, so every one gets its row.
        let to_mark = (mark.min(ticks) - sim.tick_count).div_ceil(stride);
        sim.tick_n(to_mark.min(chunk) as u32);
        let mut now: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        let mut people = BTreeMap::new();
        let mut left: BTreeSet<String> = BTreeSet::new();
        for o in sim.organisms.iter().filter(|o| o.alive) {
            let id = o.id.to_string();
            let known = o.knowledge.discoveries().known().to_vec();
            if let Some(before) = known_by.get(&id) {
                for (w, &had) in before.iter().enumerate() {
                    let gone = had & !known.get(w).copied().unwrap_or(0);
                    if gone == 0 {
                        continue;
                    }
                    for bit in known_ids(&[gone]) {
                        let what = w as u32 * 64 + bit;
                        if labels(what) {
                            continue;
                        }
                        person_lost += 1;
                        if discovery_name(what) == "agriculture" {
                            *lost_farming_by.entry(id.clone()).or_default() += 1;
                        }
                        farming_lost += u64::from(discovery_name(what) == "agriculture");
                        antibiotics_lost += u64::from(discovery_name(what) == "antibiotics");
                    }
                }
            }
            now.entry(o.lineage_id.to_string())
                .or_default()
                .extend(known_ids(&known));
            let tribe = o.lineage_id.to_string();
            if let Some(was) = tribe_of.insert(id.clone(), tribe.clone()) {
                if was != tribe {
                    left.insert(was.clone());
                }
                if was != tribe && !ever.contains_key(&tribe) && !parents.contains_key(&tribe) {
                    parents.insert(tribe, was);
                }
            }
            people.insert(id, known);
        }
        known_by = people;
        for (tribe, knows) in &now {
            let ever = ever.entry(tribe.clone()).or_default();
            if let Some(before) = held.get(tribe) {
                for &gone in before.difference(knows).filter(|&&d| !labels(d)) {
                    tribe_lost += 1;
                    tribe_farming_lost += u64::from(discovery_name(gone) == "agriculture");
                }
                tribe_regained += knows
                    .difference(before)
                    .filter(|&&d| !labels(d) && ever.contains(&d))
                    .count() as u64;
            }
            ever.extend(knows);
        }
        for tribe in held.keys().filter(|t| !now.contains_key(*t)) {
            if left.contains(tribe) {
                tribes_absorbed += 1;
            } else {
                tribes_died_out += 1;
            }
        }
        held = now;
        if sim.tick_count - last_words >= 600 {
            last_words = sim.tick_count;
            words = tongues(&sim);
            let mut cells: BTreeMap<(i32, i32), BTreeSet<&str>> = BTreeMap::new();
            for o in sim.organisms.iter().filter(|o| o.alive) {
                let cell = ((o.x / 8.0) as i32, (o.y / 8.0) as i32);
                cells.entry(cell).or_default().insert(&o.lineage_id);
            }
            for here in cells.values().filter(|here| here.len() > 1) {
                for a in here {
                    met.extend(here.iter().filter(|b| *b > a).map(|b| pair(a, b)));
                }
            }
        }
        let between = |a: &str, b: &str| match (words.get(a), words.get(b)) {
            (Some(a), Some(b)) => alike(a, b),
            _ => 0.0,
        };
        for t in sim.war.treaties() {
            let key = (t.lineage_a.to_string(), t.lineage_b.to_string(), t.signed_tick);
            if treaties.insert(key) {
                met.insert(pair(&t.lineage_a, &t.lineage_b));
                signed[usize::from(between(&t.lineage_a, &t.lineage_b) >= 0.25)] += 1;
            }
        }
        for r in sim.economy.trade_routes() {
            let before = deliveries.insert(r.id, r.deliveries).unwrap_or(0);
            if r.deliveries > 0 {
                met.insert(pair(&r.lineage_a, &r.lineage_b));
            }
            delivered[usize::from(between(&r.lineage_a, &r.lineage_b) >= 0.25)] +=
                u64::from(r.deliveries.saturating_sub(before));
        }
        if sim.tick_count < mark {
            continue;
        }
        // A tribe founded since the last look has a language to compare too.
        words = tongues(&sim);
        mark = (sim.tick_count / every + 1) * every;
        let routes: BTreeSet<(&str, &str)> = sim
            .economy
            .trade_routes()
            .iter()
            .map(|r| (r.lineage_a.as_str(), r.lineage_b.as_str()))
            .collect();
        let names: Vec<&String> = words.keys().filter(|t| held.contains_key(*t)).collect();
        let (mut understood_treaty, mut understood_none) = ((0.0, 0u64), (0.0, 0u64));
        let mut shared_pairs = 0;
        let mut spread: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for (i, a) in names.iter().enumerate() {
            for b in &names[i + 1..] {
                let u = alike(&words[*a], &words[*b]);
                shared_pairs += u64::from(u >= 0.25);
                let kin = root(&parents, a) == root(&parents, b);
                let kind = format!(
                    "{}_{}",
                    if kin { "related" } else { "unrelated" },
                    if met.contains(&pair(a, b)) {
                        "met"
                    } else {
                        "never_met"
                    }
                );
                let full = sim.tribes_understand(a, b).map_or(u, f64::from);
                spread.entry(kind).or_default().push((full * 1e3).round() / 1e3);
                let partners =
                    routes.contains(&(a.as_str(), b.as_str())) || routes.contains(&(b.as_str(), a.as_str()));
                let sum = if partners {
                    &mut understood_treaty
                } else {
                    &mut understood_none
                };
                sum.0 += u;
                sum.1 += 1;
            }
        }
        let alive: Vec<_> = sim.organisms.iter().filter(|o| o.alive).collect();
        let sizes: Vec<usize> = alive.iter().map(|o| o.knowledge.discoveries().len()).collect();
        let tribes = held.len().max(1) as f64;
        let eras: Vec<f64> = held.keys().map(|t| sim.era(t) as u8 as f64).collect();
        let mean = |sum: (f64, u64)| if sum.1 == 0 { -1.0 } else { sum.0 / sum.1 as f64 };
        let h = &sim.history;
        let mut row = serde_json::json!({
            "seed": seed, "stride": stride, "mark": mark - every, "tick": sim.tick_count, "alive": alive.len(),
            "births": h.births, "old_age": h.deaths_old_age, "starvation": h.deaths_starvation,
            "thirst": h.deaths_dehydration, "sickness": h.deaths_sickness, "combat": h.deaths_combat,
            "beasts": h.deaths_beasts, "drowning": h.deaths_drowning, "fire": h.deaths_fire,
            "disaster": h.deaths_disaster, "tribes": held.len(),
            "known_per_tribe": held.values().map(BTreeSet::len).sum::<usize>() as f64 / tribes,
            "known_max": held.values().map(BTreeSet::len).max().unwrap_or(0),
            "known_per_person": sizes.iter().sum::<usize>() as f64 / alive.len().max(1) as f64,
            "person_max": sizes.iter().max().copied().unwrap_or(0),
            "era_mean": eras.iter().sum::<f64>() / tribes,
            "era_max": eras.iter().copied().fold(0.0, f64::max),
            "literacy": alive.iter().map(|o| f64::from(o.knowledge.literacy())).sum::<f64>() / alive.len().max(1) as f64,
            "readers": alive.iter().filter(|o| o.knowledge.literacy() >= 0.3).count(),
            "person_lost": person_lost, "farming_lost": farming_lost, "antibiotics_lost": antibiotics_lost,
            "tribe_lost": tribe_lost, "tribe_regained": tribe_regained, "tribe_farming_lost": tribe_farming_lost,
            "books_written": sim.culture.next_book_id() - 1, "books": sim.culture.books().len(), "shared_pairs": shared_pairs,
            "alike_partners": mean(understood_treaty), "alike_others": mean(understood_none),
            "treaties_shared": signed[1], "treaties_unshared": signed[0],
            "deliveries_shared": delivered[1], "deliveries_unshared": delivered[0],
            "routes": sim.economy.trade_routes().len(), "gifts": h.gifts_total,
        });
        let grown: Vec<_> = alive.iter().filter(|o| o.age_stage().can_teach()).collect();
        let (agree, wordless) = own_tongue(&sim);
        let has =
            |o: &sim_core::organism::organism::Organism, what: &str| o.knowledge.discoveries().contains(what);
        let buildings = |kinds: &[&str]| {
            sim.settlements
                .buildings()
                .iter()
                .filter(|b| b.is_operational() && kinds.contains(&b.kind.name()))
                .count()
        };
        let more = serde_json::json!({
            "tribes_died_out": tribes_died_out, "tribes_absorbed": tribes_absorbed,
            "worlds_extinct": u64::from(alive.is_empty()), "pairs": spread, "splits": parents.len(), "own_agreement": agree, "wordless": wordless,
            "farming_losers": lost_farming_by.len(),
            "farming_worst": lost_farming_by.values().max().copied().unwrap_or(0),
            "adults": grown.len(),
            "adults_language": grown.iter().filter(|o| has(o, "language")).count(),
            "adults_writing": grown.iter().filter(|o| has(o, "writing")).count(),
            "adults_can_write": grown.iter().filter(|o| o.knowledge.literacy() >= 0.4).count(),
            "adults_schooled": grown.iter().filter(|o| o.knowledge.schooling_ticks() > 0).count(),
            "writers_with_writing": grown.iter().filter(|o| o.knowledge.literacy() >= 0.4 && has(o, "writing")).count(),
            "literacy_of_writing": grown.iter().filter(|o| has(o, "writing")).map(|o| f64::from(o.knowledge.literacy())).sum::<f64>()
                / grown.iter().filter(|o| has(o, "writing")).count().max(1) as f64,
            "tribes_writing": held.iter().filter(|(_, k)| k.iter().any(|&d| discovery_name(d) == "writing")).count(),
            "tribes_bronze_on": held.keys().filter(|t| sim.era(t) >= sim_core::sim::tribes::eras::Era::Bronze).count(),
            "schools": buildings(&["school"]), "libraries": buildings(&["library", "scribe", "university", "book_store", "bookstore"]),
            "scholars": grown.iter().filter(|o| matches!(o.belongings.specialty(), Some("scholar" | "teacher" | "scribe" | "professor"))).count(),
        });
        for (name, value) in more.as_object().into_iter().flatten() {
            row[name.as_str()] = value.clone();
        }
        for (name, value) in sim.knowledge_figures() {
            row[name] = value.into();
        }
        println!("{row}");
        if alive.is_empty() {
            break;
        }
    }
}
