use crate::sim::simulation::Simulation;

use crate::organism::organism::{Harm, Organism};
use crate::world::tiles::Tile;

fn victim(sim: &mut Simulation, harm: Harm) -> usize {
    for x in 95..=105 {
        for y in 95..=105 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    let mut o = Organism::new(
        "v",
        "v".into(),
        100.0,
        100.0,
        0,
        String::new(),
        "clan",
        20_000,
        Default::default(),
    );
    o.alive = true;
    o.age = 9_000;
    // Below zero hands the death to the person's own tick.
    o.health = -1.0;
    o.mark_harm(harm, sim.tick_count);
    sim.organisms.push(o);
    sim.organisms.len() - 1
}

#[test]
fn a_death_is_counted_by_what_dealt_it() {
    for (harm, column) in [
        (Harm::Beast, "beasts"),
        (Harm::Drowning, "drowning"),
        (Harm::Fire, "fire"),
        (Harm::Disaster, "disaster"),
        (Harm::War, "combat"),
    ] {
        let mut sim = Simulation::new(31);
        sim.organisms.clear();
        let idx = victim(&mut sim, harm);
        let before = sim.history.clone();
        sim.tick();
        assert!(!sim.organisms[idx].alive);
        let h = &sim.history;
        let grew = |a: u64, b: u64| a == b + 1;
        let counted = match column {
            "beasts" => grew(h.deaths_beasts, before.deaths_beasts),
            "drowning" => grew(h.deaths_drowning, before.deaths_drowning),
            "fire" => grew(h.deaths_fire, before.deaths_fire),
            "disaster" => grew(h.deaths_disaster, before.deaths_disaster),
            _ => grew(h.deaths_combat, before.deaths_combat),
        };
        assert!(counted, "{harm:?} was not counted as {column}");
        if column != "combat" {
            assert_eq!(
                h.deaths_combat, before.deaths_combat,
                "{harm:?} still counted as combat"
            );
        }
    }
}

#[test]
fn an_old_wound_does_not_decide_a_later_death() {
    let mut sim = Simulation::new(32);
    sim.organisms.clear();
    let idx = victim(&mut sim, Harm::Beast);
    sim.organisms[idx].last_harm = Some((Harm::Beast, 0));
    sim.tick_count = crate::organism::organism::HARM_MEMORY * 3;
    let beasts = sim.history.deaths_beasts;
    for _ in 0..20 {
        if !sim.organisms[idx].alive {
            break;
        }
        sim.organisms[idx].health = -1.0;
        sim.tick();
    }
    assert!(!sim.organisms[idx].alive);
    assert_eq!(
        sim.history.deaths_beasts, beasts,
        "a wound from long ago decided the death"
    );
}

#[test]
fn the_player_can_see_what_a_tribe_has_lost_lately() {
    let mut sim = Simulation::new(34);
    sim.tick_count = 5_000;
    sim.note_death("clan", "war");
    sim.note_death("clan", "war");
    sim.note_death("clan", "old_age");
    let payload = sim.state_json();
    let losses = &payload["tribe_losses"]["clan"];
    assert_eq!(losses["war"], 2);
    assert_eq!(losses["old_age"], 1);
}
