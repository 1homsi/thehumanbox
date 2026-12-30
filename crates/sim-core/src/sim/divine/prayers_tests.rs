use crate::sim::simulation::Simulation;

use super::*;

fn tribe_sim() -> (Simulation, String) {
    let mut sim = Simulation::new(11);
    sim.wildlife.clear_animals();
    sim.nature.drought_mut().active = false;
    let lineage = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .expect("a person")
        .lineage_id;
    sim.organisms.retain(|o| o.lineage_id == lineage);
    for o in sim.organisms.iter_mut() {
        o.energy = 1.0;
        o.hydration = 1.0;
        o.sickness.set_infection(0.0);
        o.sickness.clear();
    }
    sim.rebuild_lineage_aggregates();
    (sim, lineage.to_string())
}

fn check(sim: &mut Simulation) {
    sim.tick_count = (sim.tick_count / PRAYER_CHECK_TICKS + 1) * PRAYER_CHECK_TICKS;
    sim.tick_prayers();
}

#[test]
fn repeated_interventions_change_the_voice_of_a_real_prayer() {
    for (kind, era, word) in [
        ("harm", crate::sim::tribes::eras::Era::Stone, "warning"),
        ("gift", crate::sim::tribes::eras::Era::Stone, "prophecy"),
        ("gift", crate::sim::tribes::eras::Era::Space, "transmission"),
    ] {
        let (mut sim, lid) = tribe_sim();
        sim.tribes.enter_era(lid.clone().into(), era);
        for o in &mut sim.organisms {
            o.energy = 0.2;
            o.age = o.max_age / 2;
        }
        sim.adjust_faith(&lid, 1, kind);
        sim.adjust_faith(&lid, 1, kind);
        check(&mut sim);
        assert!(sim
            .events
            .iter()
            .any(|e| e.etype == "prayer" && e.detail.contains(word)));
    }
}

#[test]
fn a_hungry_tribe_prays_and_a_harvest_answers_it() {
    let (mut sim, lineage) = tribe_sim();
    check(&mut sim);
    assert!(
        sim.divine.prayers.active.is_empty(),
        "a content tribe does not pray"
    );
    for o in sim.organisms.iter_mut() {
        o.energy = 0.2;
    }
    check(&mut sim);
    let prayer = sim.divine.prayers.active.first().expect("a prayer").clone();
    assert_eq!(prayer.kind, PrayerKind::Hunger);
    assert_eq!(prayer.lineage, lineage);
    let cmd = format!(
        r#"{{"cmd":"harvest","x":{},"y":{},"radius":6}}"#,
        prayer.x, prayer.y
    );
    sim.apply_command_json(&cmd);
    assert!(sim.divine.prayers.active.is_empty());
    assert_eq!(sim.divine.prayers.faith.get(&lineage), Some(&1));
    assert_eq!(sim.divine.prayers.encounters[&lineage][0].1, "answered");
    assert!(sim.organisms.iter().all(|o| o.gratitude >= 0.3));
}

#[test]
fn a_far_away_power_does_not_answer_and_the_prayer_lapses() {
    let (mut sim, lineage) = tribe_sim();
    for o in sim.organisms.iter_mut() {
        o.sickness.set_infection(0.8);
    }
    check(&mut sim);
    let prayer = sim.divine.prayers.active.first().expect("a prayer").clone();
    assert_eq!(prayer.kind, PrayerKind::Sickness);
    let far = format!(
        r#"{{"cmd":"cure","x":{},"y":{},"radius":4}}"#,
        prayer.x + 120,
        prayer.y
    );
    sim.apply_command_json(&far);
    assert_eq!(sim.divine.prayers.active.len(), 1);
    sim.tick_count = prayer.expires;
    sim.tick_prayers();
    assert!(sim.divine.prayers.active.is_empty());
    assert_eq!(sim.divine.prayers.faith.get(&lineage), Some(&-1));
    assert_eq!(sim.divine.prayers.forsaken, 1);
}

#[test]
fn rain_answers_a_drought_prayer_anywhere() {
    let (mut sim, _) = tribe_sim();
    sim.nature.drought_mut().active = true;
    check(&mut sim);
    assert_eq!(
        sim.divine.prayers.active.first().map(|p| p.kind),
        Some(PrayerKind::Rain)
    );
    sim.apply_command_json(r#"{"cmd":"weather","kind":"rain"}"#);
    assert!(sim.divine.prayers.active.is_empty());
    assert_eq!(sim.divine.prayers.answered, 1);
}

#[test]
fn an_answered_prayer_blesses_and_a_forsaken_one_brings_despair() {
    let (mut sim, lineage) = tribe_sim();
    for o in sim.organisms.iter_mut() {
        o.energy = 0.2;
    }
    check(&mut sim);
    let prayer = sim.divine.prayers.active[0].clone();
    sim.answer_prayers(&[PrayerKind::Hunger], Some((prayer.x as f32, prayer.y as f32)));
    assert!(sim.divine.prayers.blessed_until.contains_key(&lineage));
    for o in sim.organisms.iter_mut() {
        o.health = 0.5;
    }
    sim.tick_count = (sim.tick_count / MOOD_TICKS + 1) * MOOD_TICKS;
    sim.tick_blessings(sim.tick_count);
    assert!(sim.organisms.iter().all(|o| o.health > 0.5));

    sim.tick_count += PRAYER_COOLDOWN;
    for o in sim.organisms.iter_mut() {
        o.energy = 0.2;
    }
    check(&mut sim);
    let expires = sim.divine.prayers.active[0].expires;
    sim.tick_count = expires;
    sim.tick_prayers();
    assert!(sim.divine.prayers.despair_until.contains_key(&lineage));
    assert!(!sim.divine.prayers.blessed_until.contains_key(&lineage));
}

#[test]
fn a_stalled_tribe_prays_for_wisdom_and_inspiration_answers() {
    let (mut sim, _) = tribe_sim();
    check(&mut sim);
    assert!(sim.divine.prayers.active.is_empty());
    sim.tick_count += STALLED_ERA_TICKS;
    // Out of winter, so a roofless tribe's call for shelter doesn't win.
    while sim.season() == "scarcity" {
        sim.tick_count += crate::sim::config::SEASON_LENGTH;
    }
    check(&mut sim);
    let prayer = sim.divine.prayers.active.first().expect("a prayer").clone();
    assert_eq!(prayer.kind, PrayerKind::Knowledge);
    let cmd = format!(
        r#"{{"cmd":"inspire","x":{},"y":{},"radius":8}}"#,
        prayer.x, prayer.y
    );
    sim.apply_command_json(&cmd);
    assert!(sim.divine.prayers.active.is_empty());
}

#[test]
fn natural_rain_settles_rain_prayers_without_faith_or_blame() {
    let (mut sim, lineage) = tribe_sim();
    sim.nature.drought_mut().active = true;
    sim.nature.weather_mut().kind = 0;
    check(&mut sim);
    assert_eq!(
        sim.divine.prayers.active.first().map(|p| p.kind),
        Some(PrayerKind::Rain)
    );
    sim.nature.weather_mut().kind = 1;
    sim.tick_count += 1;
    sim.tick_prayers();
    assert!(sim.divine.prayers.active.is_empty());
    assert_eq!(sim.divine.prayers.faith.get(&lineage), None);
    assert_eq!(sim.divine.prayers.forsaken, 0);
    // And nobody prays for rain while it is raining.
    sim.tick_count += PRAYER_COOLDOWN;
    check(&mut sim);
    assert!(sim
        .divine
        .prayers
        .active
        .iter()
        .all(|p| p.kind != PrayerKind::Rain));
}

#[test]
fn a_praying_tribe_gathers_where_the_prayer_was_raised() {
    let (mut sim, _) = tribe_sim();
    for o in sim.organisms.iter_mut() {
        o.energy = 0.2;
    }
    check(&mut sim);
    let p = sim.divine.prayers.active[0].clone();
    for (k, o) in sim.organisms.iter_mut().enumerate() {
        o.energy = 0.9;
        o.hydration = 0.9;
        o.journey = None;
        o.wander_target = None;
        o.x = (p.x + 10 + (k % 3) as i32) as f32;
        o.y = p.y as f32;
    }
    for _ in 0..10 {
        sim.gather_to_pray();
    }
    let drawn = sim
        .organisms
        .iter()
        .filter(|o| {
            o.wander_target
                .is_some_and(|(tx, ty)| (tx - p.x).abs() <= 2 && (ty - p.y).abs() <= 2)
        })
        .count();
    assert!(drawn > 0, "some of the tribe heads for the prayer");
}

#[test]
fn a_faithless_tribe_rarely_prays_and_unasked_gifts_win_it_back() {
    let (mut sim, lineage) = tribe_sim();
    sim.divine.prayers.faith.insert(lineage.clone(), LOST_FAITH - 2);
    for o in sim.organisms.iter_mut() {
        o.energy = 0.2;
    }
    let mut prayed = 0;
    for _ in 0..40 {
        check(&mut sim);
        if sim.divine.prayers.active.drain(..).next().is_some() {
            prayed += 1;
        }
        sim.divine.prayers.quiet_until.clear();
    }
    assert!(prayed < 15, "a faithless tribe prayed {prayed} times in 40");

    // A harvest nobody asked for counts, once per cooldown.
    sim.rebuild_lineage_aggregates();
    let (cx, cy) = sim.tribes.census()[lineage.as_str()].center();
    let before = sim.divine.prayers.faith[&lineage];
    let cmd = format!(r#"{{"cmd":"bless","x":{cx},"y":{cy},"radius":8}}"#);
    sim.apply_command_json(&cmd);
    sim.apply_command_json(&cmd);
    assert_eq!(sim.divine.prayers.faith[&lineage], before + 1);
}

#[test]
fn faith_stays_within_bounds() {
    let (mut sim, lineage) = tribe_sim();
    for _ in 0..50 {
        sim.adjust_faith(&lineage, -1, "forsaken");
    }
    assert_eq!(sim.divine.prayers.faith[&lineage], FAITH_RANGE.0);
}

#[test]
fn a_tribe_out_in_the_cold_prays_for_shelter_and_a_hut_answers() {
    use crate::sim::config::SEASON_LENGTH;
    let (mut sim, lineage) = tribe_sim();
    sim.settlements
        .buildings_mut()
        .retain(|b| b.owner_lineage.as_deref() != Some(&lineage));
    sim.tick_count = SEASON_LENGTH * 2;
    sim.nature.set_hard_winter(true);
    check(&mut sim);
    let p = sim.divine.prayers.active.first().expect("a prayer").clone();
    assert_eq!(p.kind, PrayerKind::Shelter);
    let cmd = format!(
        r#"{{"cmd":"paint","x":{},"y":{},"tile":"hut","radius":0}}"#,
        p.x + 1,
        p.y
    );
    sim.apply_command_json(&cmd);
    assert!(sim.divine.prayers.active.is_empty());
}

#[test]
fn a_tribe_beside_a_fire_begs_for_it_to_be_put_out() {
    let (mut sim, lineage) = tribe_sim();
    let (cx, cy) = sim.tribes.census()[lineage.as_str()].center();
    for dx in 0..4 {
        sim.grid.set(cx + 3 + dx, cy, crate::world::tiles::Tile::Fire);
    }
    check(&mut sim);
    let p = sim.divine.prayers.active.first().expect("a prayer").clone();
    assert_eq!(p.kind, PrayerKind::Fire);
    let cmd = format!(r#"{{"cmd":"douse","x":{},"y":{},"radius":8}}"#, p.x, p.y);
    sim.apply_command_json(&cmd);
    assert!(sim.divine.prayers.active.is_empty());
}

#[test]
fn prayers_survive_save_and_load() {
    let (mut sim, _) = tribe_sim();
    for o in sim.organisms.iter_mut() {
        o.hydration = 0.1;
    }
    check(&mut sim);
    assert!(!sim.divine.prayers.active.is_empty());
    let json = serde_json::to_string(&sim.to_save_state()).expect("save");
    let loaded = Simulation::from_save(11, serde_json::from_str(&json).expect("load"));
    assert_eq!(loaded.divine.prayers, sim.divine.prayers);
}

#[test]
fn a_few_answered_prayers_win_back_a_tribe_that_had_given_up_on_its_gods() {
    let (mut sim, lineage) = tribe_sim();
    sim.divine.set_faith(lineage.clone(), FAITH_RANGE.0);
    let mut answered = 0u32;
    while sim.faith_of(&lineage) < 3 {
        sim.tick_count = 1_000 * u64::from(answered + 1);
        let prayer = Prayer {
            id: answered,
            lineage: lineage.as_str().into(),
            kind: PrayerKind::Hunger,
            x: 80,
            y: 80,
            created: sim.tick_count,
            expires: sim.tick_count + 100,
        };
        sim.divine.prayers.active = vec![prayer];
        sim.answer_prayers(&[PrayerKind::Hunger], Some((80.0, 80.0)));
        answered += 1;
    }
    assert_eq!(answered, 5);
}
