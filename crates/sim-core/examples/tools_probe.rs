//! Rows of "seed mark figure value" for one world: who lives and dies, the game, what gear does and how
//! people in need far from home fare. `tools_probe <seed> <ticks> <stride>`; marks are four even parts.
use sim_core::organism::animal::AnimalKind;
use sim_core::organism::gear::Gear;
use sim_core::sim::simulation::Simulation;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("a number"))
        .collect();
    let [seed, ticks, stride] = args[..] else {
        panic!("tools_probe <seed> <ticks> <stride>");
    };
    assert!(
        ticks >= 4 && stride >= 1,
        "at least four ticks, a stride of at least one"
    );
    let mut sim = Simulation::new(seed);
    sim.pace.set_stride(stride);
    let started = std::time::Instant::now();
    let mut next = ticks / 4;
    // People far from home in need: when it began, and how each spell ended.
    let mut spells: BTreeMap<String, u64> = BTreeMap::new();
    let (mut eased, mut eased_after, mut died, mut away, mut away_sampled) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut last_look = 0;
    // Wood that went into the ground with whoever carried it.
    let (mut buried, mut buried_wood) = (std::collections::HashSet::new(), 0u64);
    while sim.tick_count < ticks {
        sim.tick();
        let now = sim.tick_count;
        for o in sim.organisms.iter().filter(|o| !o.alive) {
            if buried.insert(o.id.to_string()) {
                buried_wood += u64::from(o.belongings.wood());
            }
        }
        if now - last_look >= 16 {
            last_look = now;
            let mut open = BTreeMap::new();
            for o in sim.organisms.iter().filter(|o| o.alive) {
                away_sampled += 1;
                let from_home = (o.x - o.home_x).abs().max((o.y - o.home_y).abs());
                away += u64::from(from_home > 32.0);
                let id = o.id.to_string();
                let worst = o.energy.min(o.hydration);
                if let Some(since) = spells.remove(&id) {
                    if worst >= 0.6 {
                        eased += 1;
                        eased_after += now - since;
                    } else {
                        open.insert(id, since);
                    }
                } else if worst < 0.45 && from_home > 24.0 {
                    open.insert(id, now);
                }
            }
            died += spells.len() as u64;
            spells = open;
        }
        if now >= next {
            next += ticks / 4;
            let mut rows: Vec<(String, f64)> = Vec::new();
            let mut row = |name: &str, value: f64| rows.push((name.to_string(), value));
            let h = &sim.history;
            let alive = sim.organisms.iter().filter(|o| o.alive).count();
            row("tick", now as f64);
            row("alive", alive as f64);
            let packs = sim.organisms.iter().filter(|o| o.alive);
            row("pack_wood", packs.map(|o| f64::from(o.belongings.wood())).sum());
            let packs = || sim.organisms.iter().filter(|o| o.alive);
            row("pack_food", packs().map(|o| f64::from(o.belongings.food())).sum());
            row(
                "over_capacity",
                packs()
                    .filter(|o| u32::from(o.belongings.food()) > o.carry_max())
                    .count() as f64,
            );
            row("buried_wood", buried_wood as f64);
            row("buildings", sim.settlements.buildings().len() as f64);
            row("extinct", f64::from(u8::from(alive == 0)));
            for (name, n) in [
                ("births", h.births),
                ("d_starvation", h.deaths_starvation),
                ("d_thirst", h.deaths_dehydration),
                ("d_age", h.deaths_old_age),
                ("d_sickness", h.deaths_sickness),
                ("d_combat", h.deaths_combat),
                ("d_beasts", h.deaths_beasts),
                ("d_drowning", h.deaths_drowning),
                ("d_fire", h.deaths_fire),
                ("d_disaster", h.deaths_disaster),
                ("need_eased", eased),
                ("need_eased_ticks", eased_after),
                ("need_died", died),
                ("away_people", away),
                ("away_sampled", away_sampled),
            ] {
                row(name, n as f64);
            }
            for (name, kinds) in [
                (
                    "game",
                    &[
                        AnimalKind::Rabbit,
                        AnimalKind::Deer,
                        AnimalKind::Boar,
                        AnimalKind::Bird,
                    ][..],
                ),
                ("fish", &[AnimalKind::Fish][..]),
                ("wolves_bears", &[AnimalKind::Wolf, AnimalKind::Bear][..]),
            ] {
                row(
                    name,
                    sim.wildlife
                        .animals()
                        .iter()
                        .filter(|a| a.alive && kinds.contains(&a.kind))
                        .count() as f64,
                );
            }
            row(
                "json_kb",
                serde_json::to_vec(&sim.to_save_state()).expect("saves").len() as f64 / 1024.0,
            );
            row("wall_s", started.elapsed().as_secs_f64());
            let rss = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("VmHWM:"))?
                    .split_whitespace()
                    .nth(1)?
                    .parse::<f64>()
                    .ok()
            });
            row("peak_mb", rss.unwrap_or(0.0) / 1024.0);
            gear_rows(&sim, &mut row);
            for (name, value) in rows {
                println!("{seed}\t{}\t{name}\t{value}", next / (ticks / 4) - 1);
            }
        }
    }
}

/// What gear and cairns came to.
fn gear_rows(sim: &Simulation, row: &mut impl FnMut(&str, f64)) {
    let tally = sim.people.gear_tally();
    let count = |r: usize, w: usize| {
        let c = if r == 4 {
            tally.passing[w]
        } else {
            tally.work[r][w]
        };
        [c.tries, c.landed, c.units]
    };
    for (row_no, name) in ["hunt", "fish", "chop", "forage", "passing"].iter().enumerate() {
        for (with, tag) in ["without", "with"].iter().enumerate() {
            let [tries, landed, units] = count(row_no, with);
            row(&format!("{name}_{tag}_tries"), tries as f64);
            row(&format!("{name}_{tag}_landed"), landed as f64);
            row(&format!("{name}_{tag}_units"), units as f64);
        }
    }
    let w = &sim.transport.tally();
    for (name, n) in [
        ("cairn_stones", w.raised),
        ("cairns_read", w.read),
        ("cairns_guided", w.guided),
        ("outlooks", w.outlooks),
        ("scout_reports", w.reports),
        ("gear_given", tally.given),
        ("gear_passed_on", tally.passed_on),
    ] {
        row(name, n as f64);
    }
    row("cairns_standing", sim.transport.waymarks().len() as f64);
    let adults: Vec<_> = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.can_use_gear())
        .collect();
    row("adults", adults.len() as f64);
    row(
        "adults_holding",
        adults
            .iter()
            .filter(|o| Gear::ALL.iter().any(|&g| o.holds(g)))
            .count() as f64,
    );
    let spent = |cost: fn((u8, u8)) -> u8| -> f64 {
        Gear::ALL
            .iter()
            .map(|&g| tally.made[g as usize] as f64 * f64::from(cost(g.cost())))
            .sum()
    };
    row("gear_wood", spent(|c| c.0));
    row("gear_stone", spent(|c| c.1));
    for g in Gear::ALL {
        row(&format!("made_{}", g.key()), tally.made[g as usize] as f64);
        row(&format!("broken_{}", g.key()), tally.broken[g as usize] as f64);
        row(
            &format!("know_{}", g.key()),
            adults.iter().filter(|o| o.knows_gear(g)).count() as f64,
        );
        row(
            &format!("hold_{}", g.key()),
            adults.iter().filter(|o| o.holds(g)).count() as f64,
        );
    }
}
