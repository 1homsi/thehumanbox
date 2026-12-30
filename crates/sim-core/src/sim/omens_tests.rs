use super::*;
use crate::sim::nature::omens::Omen;

fn world() -> Simulation {
    let mut sim = Simulation::new(66);
    crate::sim::command::tests::grass_world(&mut sim, None);
    sim.organisms.truncate(1);
    (sim.organisms[0].x, sim.organisms[0].y) = (100.0, 100.0);
    sim.wildlife.clear_animals();
    sim.nature.weather_mut().kind = 0;
    sim.nature.weather_mut().duration = 0;
    sim.events.clear();
    sim
}

fn told(sim: &Simulation, etype: &str) -> usize {
    sim.events.iter().filter(|e| e.etype == etype).count()
}

/// Steps the omens alone to the moment the one waiting strikes.
fn until_it_strikes(sim: &mut Simulation) {
    let Some(at) = sim.nature.omens().first().map(|o| o.at) else {
        return;
    };
    while sim.tick_count < at {
        sim.tick_count += 1;
        sim.tick_omens();
    }
}

#[test]
fn a_disaster_shows_its_sign_before_it_strikes() {
    for (kind, struck) in [
        (OmenKind::Drought, "drought"),
        (OmenKind::Sickness, "outbreak"),
        (OmenKind::Earthquake, "earthquake"),
        (OmenKind::Meteor, "meteor"),
    ] {
        let mut sim = world();
        let radius = if kind == OmenKind::Drought { 0 } else { 5 };
        sim.foretell(kind, 100, 100, radius);
        assert_eq!((told(&sim, "omen"), told(&sim, struck)), (1, 0), "{kind:?}");
        // Whoever stands there stays, so that a sickness finds someone.
        let at = sim.nature.omens()[0].at;
        sim.tick_count = at - 1;
        sim.tick_omens();
        assert_eq!(told(&sim, struck), 0, "{kind:?} came early");
        sim.tick_count = at;
        sim.tick_omens();
        assert!(told(&sim, struck) >= 1, "{kind:?} never came");
        assert!(sim.nature.omens().iter().all(|o| o.kind != kind));
    }
}

#[test]
fn a_ward_turns_aside_what_was_coming_for_the_ground_it_covers() {
    for kind in [OmenKind::Sickness, OmenKind::Earthquake, OmenKind::Meteor] {
        let mut sim = world();
        sim.foretell(kind, 100, 100, 5);
        assert!(sim.apply_command_json(r#"{"cmd":"ward","x":100.0,"y":100.0,"radius":8.0}"#));
        let health = sim.organisms[0].health;
        until_it_strikes(&mut sim);
        assert_eq!(sim.organisms[0].health, health, "{kind:?}");
        assert_eq!(sim.organisms[0].sickness.infection(), 0.0);
        assert_eq!(told(&sim, "answered"), 1, "{kind:?}: the ward is thanked");
    }
}

#[test]
fn rain_in_time_keeps_a_drought_from_coming() {
    let mut sim = world();
    sim.foretell(OmenKind::Drought, 0, 0, 0);
    assert!(sim.apply_command_json(r#"{"cmd":"weather","kind":"rain"}"#));
    for _ in 0..=SAVING_RAIN {
        sim.tick_count += 1;
        sim.tick_omens();
    }
    assert!(sim.nature.omens().is_empty());
    assert!(!sim.nature.drought().active);
}

#[test]
fn healing_the_marked_ground_cleans_it() {
    let mut sim = world();
    sim.foretell(OmenKind::Sickness, 100, 100, 10);
    sim.organisms[0].sickness.set_infection(0.2);
    assert!(sim.apply_command_json(r#"{"cmd":"cure","x":100.0,"y":100.0,"radius":4.0}"#));
    assert!(sim.nature.omens().is_empty());
}

#[test]
fn people_under_a_red_star_walk_clear_of_it() {
    let mut saved = 0;
    let runs = 24;
    for seed in 0..runs {
        let mut sim = Simulation::new(300 + seed);
        sim.tick_count = 1;
        let i = sim
            .organisms
            .iter()
            .position(|o| o.alive && o.age > 2_000)
            .unwrap();
        let (x, y) = (sim.organisms[i].x as i32, sim.organisms[i].y as i32);
        sim.foretell(OmenKind::Meteor, x, y, METEOR_RADIUS);
        let at = sim.nature.omens()[0].at;
        while sim.tick_count < at - 1 {
            sim.tick();
        }
        let o = &sim.organisms[i];
        let omen = Omen {
            kind: OmenKind::Meteor,
            x,
            y,
            radius: METEOR_RADIUS,
            since: 0,
            at: 0,
            rain: 0,
        };
        saved += u32::from(!omen.covers(o.x, o.y, 0.0));
    }
    assert!(saved * 3 > runs as u32 * 2, "only {saved} of {runs} got clear");
}

#[test]
fn birds_and_beasts_leave_ground_that_is_about_to_shake() {
    let mut sim = world();
    assert!(sim.apply_command_json(
        r#"{"cmd":"spawn_animal","x":100.0,"y":100.0,"kind":"deer","count":3,"radius":2.0}"#
    ));
    sim.foretell(OmenKind::Earthquake, 100, 100, QUAKE_RADIUS);
    for a in sim.wildlife.animals() {
        let (x, y) = a.range.unwrap();
        assert!((x - 100).abs().max((y - 100).abs()) > QUAKE_RADIUS, "{x},{y}");
    }
}

#[test]
fn what_is_coming_survives_a_save() {
    let mut sim = world();
    sim.foretell(OmenKind::Meteor, 100, 100, 3);
    let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
    let loaded = Simulation::from_save(66, serde_json::from_str(&saved).unwrap());
    assert_eq!(loaded.nature.omens(), sim.nature.omens());
}
