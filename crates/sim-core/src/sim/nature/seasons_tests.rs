use super::*;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;

#[test]
fn preserving_spends_food_and_leaves_two_fresh_portions() {
    let mut sim = Simulation::new(91);
    let o = &mut sim.organisms[0];
    o.belongings.set_food(5);
    for _ in 0..10 {
        preserve_meal(o);
    }
    assert_eq!(o.belongings.food(), 2);
    assert_eq!(o.belongings.tools()["winter_provisions"], 3);
    o.belongings.set_food(10);
    for _ in 0..10 {
        preserve_meal(o);
    }
    assert_eq!(o.belongings.food(), 5);
    assert_eq!(o.belongings.tools()["winter_provisions"], 8);
}

#[test]
fn neighbors_open_winter_stores_once_per_round_for_the_hungriest() {
    let mut s = Simulation::new(92);
    s.organisms.truncate(4);
    for (i, o) in s.organisms.iter_mut().enumerate() {
        o.x = 100. + i as f32;
        o.y = 100.;
        o.lineage_id = "oak".into();
        o.energy = [0.8, 0.3, 0.1, 0.02][i];
        o.belongings.set_food(0);
    }
    s.organisms[3].x = 130.;
    s.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 4);
    share_provisions(&mut s.organisms, 6000);
    assert_eq!(s.organisms[2].belongings.food(), 1);
    assert_eq!(s.organisms[1].belongings.food(), 0);
    assert_eq!(s.organisms[3].belongings.food(), 0);
    share_provisions(&mut s.organisms, 6150);
    assert_eq!(s.organisms[1].belongings.food(), 1);
    s.organisms[3].x = 100.;
    share_provisions(&mut s.organisms, 6300);
    assert_eq!(s.organisms[3].belongings.food(), 0);
    assert_eq!(s.organisms[0].belongings.tools()["winter_provisions"], 2);
}

#[test]
fn carried_food_spoils_unless_the_tribe_can_preserve_it() {
    let mut sim = Simulation::new(4);
    sim.organisms.truncate(3);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_food(10);
    }
    sim.organisms[1]
        .knowledge
        .discoveries_mut()
        .insert("pottery".into());
    sim.organisms[2]
        .knowledge
        .discoveries_mut()
        .insert("food_preservation".into());
    spoil_carried_food(&mut sim.organisms);
    assert_eq!(sim.organisms[0].belongings.food(), 8);
    assert_eq!(sim.organisms[1].belongings.food(), 9);
    assert_eq!(sim.organisms[2].belongings.food(), 10);
}

#[test]
fn winter_withers_wild_food_but_spares_the_gods_fields() {
    let mut sim = Simulation::new(4);
    let planted = WorldGrid::idx(100, 100) as u32;
    sim.grid.set(100, 100, Tile::Food);
    sim.farming.add_planting(
        planted,
        crate::sim::farming::plantings::Planting::new(crate::sim::farming::plantings::PlantKind::Crop),
    );
    let wild_before = sim.grid.tiles.iter().filter(|&&t| t == Tile::Food as i8).count();
    // Step through a whole winter.
    sim.tick_count = SEASON_LENGTH * 2;
    assert_eq!(sim.season(), "scarcity");
    for _ in 0..(SEASON_LENGTH / WILD_FOOD_STEP) {
        sim.tick_count += WILD_FOOD_STEP;
        if sim.season() != "scarcity" {
            break;
        }
        sim.tick_wild_food();
    }
    let wild_after = sim.grid.tiles.iter().filter(|&&t| t == Tile::Food as i8).count();
    assert!(
        wild_after * 2 < wild_before,
        "{wild_after} of {wild_before} wild food survived winter"
    );
    assert_eq!(sim.grid.get(100, 100), Tile::Food, "the planted crop survives");
}

#[test]
fn crowded_winter_camps_catch_fevers() {
    let mut sim = Simulation::new(4);
    sim.organisms.truncate(13);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut() {
        o.lineage_id = lineage;
        o.x = 100.;
        o.y = 100.;
        o.sickness.clear();
        o.sickness.set_infection(0.0);
        o.knowledge.discoveries_mut().remove("medicine");
    }
    sim.organisms[10].x = 150.;
    sim.tick_count = SEASON_LENGTH * 2;
    let mut fevers = 0;
    for _ in 0..40 {
        sim.winter_sickness();
        fevers = sim.organisms.iter().filter(|o| o.sickness.has_disease()).count();
        if fevers > 0 {
            break;
        }
    }
    assert!(fevers > 0);
    assert!(!sim.organisms[10].sickness.has_disease());
    assert_eq!(sim.organisms[10].sickness.infection(), 0.);
    let events = sim.events.len();
    for o in &mut sim.organisms {
        o.sickness.set_infection(0.1);
    }
    for _ in 0..40 {
        sim.winter_sickness();
    }
    assert_eq!(sim.events.len(), events);
    assert!(sim.organisms.iter().all(|o| o.sickness.infection() == 0.1));
}

#[test]
fn separate_households_and_immune_camps_do_not_report_winter_outbreaks() {
    let mut sim = Simulation::new(4);
    sim.organisms.truncate(12);
    sim.tribes
        .enter_era("oak".into(), crate::sim::tribes::eras::Era::Bronze);
    sim.tick_count = SEASON_LENGTH * 2;
    let until = sim.tick_count + SPOIL_STEP;
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.lineage_id = "oak".into();
        o.x = if i < 6 { 100. } else { 108. };
        o.y = 100.;
        o.sickness.clear();
        o.sickness.set_infection(0.);
    }
    let events = sim.events.len();
    for _ in 0..40 {
        sim.winter_sickness();
    }
    assert_eq!(sim.events.len(), events);
    for o in &mut sim.organisms {
        o.x = 100.;
        o.sickness.make_immune("flu", until);
    }
    for _ in 0..40 {
        sim.winter_sickness();
    }
    assert!(sim
        .organisms
        .iter()
        .all(|o| o.sickness.infection() == 0. && !o.sickness.has_disease()));
    assert_eq!(sim.events.len(), events);
    sim.tick_count = until;
    for _ in 0..40 {
        sim.winter_sickness();
    }
    assert_eq!(sim.events.len(), events + 1);
    assert_eq!(
        sim.organisms
            .iter()
            .filter(|o| o.sickness.infection() >= 0.4)
            .count(),
        1
    );
}

#[test]
fn some_winters_are_hard_and_end_with_spring() {
    let mut sim = Simulation::new(4);
    let mut hard = 0;
    for year in 0..40u64 {
        sim.tick_count = year * SEASON_LENGTH * 4 + SEASON_LENGTH;
        sim.tick_winter_omen();
        let foretold = sim.nature.hard_winter_ahead;
        sim.tick_count += SEASON_LENGTH;
        sim.tick_winter_omen();
        assert_eq!(sim.nature.hard_winter, foretold, "the omen comes true");
        assert!(!sim.nature.hard_winter_ahead);
        if sim.nature.hard_winter {
            hard += 1;
            assert!(sim.season_temperature_now() < season_temperature("scarcity"));
        }
        sim.tick_count += SEASON_LENGTH;
        sim.tick_winter_omen();
        assert!(!sim.nature.hard_winter, "spring ends a hard winter");
    }
    assert!((4..=24).contains(&hard), "{hard} hard winters in 40");
}

#[test]
fn a_raced_world_has_the_same_hard_winters_as_a_walked_one() {
    let years = 30;
    let winters = |start: u64, stride: u64| {
        use rand::SeedableRng;
        let mut sim = Simulation::new(4);
        sim.rng = rand_chacha::ChaCha8Rng::seed_from_u64(9);
        crate::sim::beat::set_span(stride);
        let mut hard = Vec::new();
        for call in 1..=years * 4 * SEASON_LENGTH / stride {
            sim.tick_count = start + call * stride;
            sim.tick_winter_omen();
            assert!(!sim.nature.hard_winter || sim.season() == "scarcity");
            assert!(!sim.nature.hard_winter_ahead || sim.season() == "decline");
            let year = sim.tick_count / (SEASON_LENGTH * 4);
            if sim.nature.hard_winter && hard.last() != Some(&year) {
                hard.push(year);
            }
        }
        crate::sim::beat::set_span(1);
        hard
    };
    for start in [0, 100, 2_999, 3_001] {
        let walked = winters(start, 1);
        assert!(walked.len() >= 3, "{walked:?}");
        assert_eq!(winters(start, 256), walked, "from {start}");
    }
}

#[test]
fn a_stride_over_two_seasons_takes_their_turns_in_order() {
    let mut sim = Simulation::new(4);
    crate::sim::beat::set_span(2 * SEASON_LENGTH);
    let mut hard = 0;
    for year in 0..40 {
        sim.tick_count = year * 4 * SEASON_LENGTH + 2 * SEASON_LENGTH;
        sim.tick_winter_omen();
        assert!(!sim.nature.hard_winter_ahead);
        hard += u32::from(sim.nature.hard_winter);
        sim.tick_count += 2 * SEASON_LENGTH;
        sim.tick_winter_omen();
        assert!(!sim.nature.hard_winter);
    }
    crate::sim::beat::set_span(1);
    assert!((4..=24).contains(&hard), "{hard} hard winters in 40");
}

#[test]
fn autumn_lays_food_by_and_a_foretold_hard_winter_more_so() {
    use rand::SeedableRng;
    let mut calm = Simulation::new(4);
    let mut warned = Simulation::new(4);
    for sim in [&mut calm, &mut warned] {
        sim.organisms.truncate(20);
        for o in sim.organisms.iter_mut() {
            o.belongings.set_food(9);
            o.belongings.tools_mut().remove("winter_provisions");
        }
    }
    let stored = |sim: &Simulation| -> u32 {
        sim.organisms
            .iter()
            .map(|o| {
                o.belongings
                    .tools()
                    .get("winter_provisions")
                    .copied()
                    .unwrap_or(0) as u32
            })
            .sum()
    };
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    for _ in 0..5 {
        store_for_winter::<crate::sim::tribes::hard_winters::WinterMemory>(
            &mut calm.organisms,
            false,
            &Default::default(),
            0,
            &mut rng,
        );
        store_for_winter::<crate::sim::tribes::hard_winters::WinterMemory>(
            &mut warned.organisms,
            true,
            &Default::default(),
            0,
            &mut rng,
        );
    }
    assert!(stored(&calm) > 0);
    assert!(stored(&warned) > stored(&calm));
    assert!(warned.organisms.iter().all(|o| o
        .belongings
        .tools()
        .get("winter_provisions")
        .copied()
        .unwrap_or(0)
        <= PROVISIONS_CAP));
}
