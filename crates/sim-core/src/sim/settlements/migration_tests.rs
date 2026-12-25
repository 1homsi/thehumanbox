use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::town;
use crate::sim::tribes::nations::Nation;
use crate::sim::war::relations::MemoryKind;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

fn world(tribes: &[(&str, usize, [i32; 2], u8)]) -> Simulation {
    let mut sim = Simulation::new(53);
    let total: usize = tribes.iter().map(|t| t.1).sum();
    sim.organisms.truncate(total);
    let mut i = 0;
    for &(lineage, n, [x, y], food) in tribes {
        for k in 0..n {
            let o = &mut sim.organisms[i];
            o.alive = true;
            o.age = o.max_age / 3;
            o.lineage_id = lineage.into();
            o.x = (x + (k % 3) as i32) as f32;
            o.y = (y + (k / 3) as i32 % 3) as f32;
            o.home_x = o.x;
            o.home_y = o.y;
            o.belongings.set_food(food);
            o.energy = if food == 0 { 0.3 } else { 0.9 };
            o.conflict.forget_all();
            i += 1;
        }
        sim.tribes.name_tribe(lineage.into(), format!("{lineage}folk"));
    }
    for y in 80..=160 {
        for x in 80..=200 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.road[WorldGrid::idx(x, y)] = crate::world::grid::ROAD_NONE;
        }
    }
    sim.settlements.towns.clear();
    sim.economy.clear_caravans();
    sim.war.clear_treaties();
    sim.war.clear_battles();
    sim.settlements.buildings.clear();
    sim.transport.reset_roads();
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    *sim.farming.land_mut() = Default::default();
    sim
}

fn nation(sim: &mut Simulation, members: &[&str]) {
    sim.tribes.seed_crowns().found(Nation {
        id: 1,
        name: "Ovarra".into(),
        capital: 2,
        ruler: members[0].into(),
        members: members.iter().map(|m| (*m).to_string()).collect(),
        colour: 1,
        founded_tick: 0,
        cohesion: 1.0,
        sovereign: None,
    });
    sim.index_nations();
}

fn pass(sim: &mut Simulation, n: u64) {
    sim.tick_count = MIGRATION_STEP * n + MIGRATION_PHASE;
    start_migrations(sim);
}

fn arrive(sim: &mut Simulation) {
    let to = sim.settlements.migrations[0].to;
    let members = sim.settlements.migrations[0].members.clone();
    for o in sim
        .organisms
        .iter_mut()
        .filter(|o| members.iter().any(|v| o.id == *v))
    {
        o.x = to[0] as f32;
        o.y = to[1] as f32;
    }
    sim.tick_count = sim.tick_count - sim.tick_count % MOVE_STEP + MOVE_STEP + MOVE_PHASE;
    walk_migrations(sim);
}

#[test]
fn a_starving_town_sends_a_group_down_the_road_to_a_fed_town_of_its_nation() {
    let mut sim = world(&[("hungry", 9, [100, 100], 0), ("fed", 9, [140, 100], 9)]);
    sim.settlements.towns = vec![town(1, "hungry", [100, 100]), town(2, "fed", [140, 100])];
    nation(&mut sim, &["fed", "hungry"]);
    pass(&mut sim, 2);
    assert_eq!(sim.settlements.migrations.len(), 1);
    let m = sim.settlements.migrations[0].clone();
    assert_eq!((m.cause, m.from_town, m.to_town), (MigrationCause::Famine, 1, 2));
    assert_eq!(m.members.len(), 3);
    assert_eq!(m.path.first(), Some(&[100, 100]));
    assert_eq!(m.path.last(), Some(&[140, 100]));
    for o in sim
        .organisms
        .iter()
        .filter(|o| m.members.iter().any(|v| o.id == *v))
    {
        assert_eq!((o.home_x as i32, o.home_y as i32), (140, 100));
    }
    sim.tick_count += MOVE_STEP - sim.tick_count % MOVE_STEP + MOVE_PHASE;
    walk_migrations(&mut sim);
    let walking = sim
        .organisms
        .iter()
        .filter(|o| m.members.iter().any(|v| o.id == *v) && o.journey.is_some())
        .count();
    assert_eq!(walking, 3, "the group sets out together");
    pass(&mut sim, 3);
    assert_eq!(
        sim.settlements.migrations.len(),
        1,
        "one group at a time from a town"
    );
    arrive(&mut sim);
    assert!(sim.settlements.migrations.is_empty());
    let joined = sim
        .organisms
        .iter()
        .filter(|o| m.members.iter().any(|v| o.id == *v) && o.lineage_id == "fed")
        .count();
    assert_eq!(joined, 3, "the nation takes them in");
    assert_eq!(sim.settlements.migration_stats.welcomed, 1);
    assert!(sim.war.diplomacy().relations.standing("hungry", "fed") > 0.2);
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("Famine drove 3 of the hungryfolk")));
    assert!(sim.events.iter().any(|e| e.detail.contains("took in 3 refugees")));
}

#[test]
fn a_poor_stranger_turns_refugees_away_and_they_make_camp_in_old_ruins() {
    let mut sim = world(&[("hungry", 9, [100, 100], 0), ("cold", 9, [140, 100], 4)]);
    sim.settlements.towns = vec![town(1, "hungry", [100, 100]), town(2, "cold", [140, 100])];
    sim.farming
        .land_mut()
        .ruins
        .push(crate::sim::farming::land_memory::TownRuin {
            id: 9,
            center: [130, 120],
            ..Default::default()
        });
    pass(&mut sim, 2);
    assert_eq!(
        sim.settlements.migrations.len(),
        1,
        "a stranger without a grudge is worth asking"
    );
    arrive(&mut sim);
    assert_eq!(sim.settlements.migration_stats.turned_away, 1);
    assert_eq!(sim.settlements.migration_stats.settled, 1);
    assert!(sim.war.diplomacy().relations.standing("hungry", "cold") < 0.0);
    let members = sim
        .organisms
        .iter()
        .filter(|o| o.lineage_id == "hungry" && o.home_x as i32 == 130)
        .count();
    assert_eq!(members, 3, "they made camp in the ruins");
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("turned away 3 refugees")));
}

#[test]
fn nobody_leaves_toward_enemies_or_a_town_out_of_reach() {
    let mut sim = world(&[
        ("hungry", 9, [100, 100], 0),
        ("foe", 9, [140, 100], 9),
        ("far", 9, [100, 300], 9),
    ]);
    sim.settlements.towns = vec![
        town(1, "hungry", [100, 100]),
        town(2, "foe", [140, 100]),
        town(3, "far", [100, 300]),
    ];
    sim.remember("hungry", "foe", MemoryKind::Raid, -0.5);
    pass(&mut sim, 2);
    assert!(sim.settlements.migrations.is_empty());
    assert_eq!(sim.settlements.migration_stats.refugees, 0);
}

#[test]
fn settlement_requires_arrival_before_homes_move() {
    let mut sim = world(&[("oak", 32, [110, 120], 5)]);
    sim.settlements.towns.push(town(1, "oak", [110, 120]));
    sim.tribes
        .enter_era("oak".into(), crate::sim::tribes::eras::Era::Iron);
    for o in &mut sim.organisms {
        o.age = o.max_age / 2;
    }
    pass(&mut sim, 6);
    assert_eq!(sim.settlements.migrations.len(), 1);
    let dest = sim.settlements.migrations[0].to;
    assert!(chebyshev(dest, [110, 120]) >= 34);
    assert!(sim
        .organisms
        .iter()
        .all(|o| o.home_x != dest[0] as f32 || o.home_y != dest[1] as f32));
    arrive(&mut sim);
    assert!(
        sim.organisms
            .iter()
            .filter(|o| o.home_x == dest[0] as f32 && o.home_y == dest[1] as f32)
            .count()
            >= 6
    );
    assert_eq!(sim.settlements.migration_stats.refugees, 0);
}

#[test]
fn an_open_forge_draws_a_worker_only_if_the_job_survives_the_trip() {
    use crate::sim::settlements::buildings::Building;
    use crate::sim::tribes::eras::Era;
    for closed in [false, true] {
        let mut sim = world(&[("oak", 7, [100, 100], 4), ("oak", 5, [140, 100], 5)]);
        sim.settlements.towns = vec![town(1, "oak", [100, 100]), town(2, "oak", [140, 100])];
        sim.tribes.enter_era("oak".into(), Era::Modern);
        for o in &mut sim.organisms {
            o.age = o.max_age / 2;
            o.belongings.set_specialty(None);
            o.aspiration = String::new();
            o.health = 1.;
            o.partner_id = None;
            o.office.lead(false);
        }
        let mut forge = Building::new(1, BuildingKind::Forge, 140, 100, Some("oak".into()), 0);
        forge.town = Some(2);
        forge.condition = 1.;
        sim.settlements.buildings.push(forge);
        pass(&mut sim, 3);
        assert_eq!(sim.settlements.migrations[0].cause, MigrationCause::Work);
        assert_eq!(sim.organisms[0].home_x, 100.);
        if closed {
            sim.settlements.buildings.clear();
        }
        arrive(&mut sim);
        assert_eq!(sim.organisms[0].home_x, if closed { 100. } else { 140. });
        assert_eq!(
            sim.organisms[0].belongings.specialty(),
            if closed { None } else { Some("smith") }
        );
        assert_eq!(sim.settlements.migration_stats.refugees, 0);
    }
}

#[test]
fn a_closed_kitchen_cannot_recruit_migrants() {
    use crate::sim::settlements::buildings::Building;
    use crate::sim::tribes::eras::Era;
    let mut s = world(&[("oak", 7, [100, 100], 4)]);
    s.settlements.towns.push(town(1, "oak", [100, 100]));
    s.tribes.enter_era("oak".into(), Era::Modern);
    for o in &mut s.organisms {
        o.belongings.set_specialty(None);
    }
    let mut shop = Building::new(1, BuildingKind::Restaurant, 100, 100, Some("oak".into()), 0);
    shop.town = Some(1);
    shop.condition = 1.;
    s.settlements.buildings.push(shop);
    let places = places(&s);
    assert_eq!(vacancy_in(&s, &places[0]), Some("baker"));
    s.settlements.buildings[0].unsold_suppers = 3;
    assert!(vacancy_in(&s, &places[0]).is_none());
    s.settlements.buildings[0].unsold_suppers = 0;
    assert_eq!(vacancy_in(&s, &places[0]), Some("baker"));
}

#[test]
fn a_poor_applicant_gets_the_first_vacancy_in_a_slump() {
    use crate::sim::settlements::buildings::Building;
    use crate::sim::tribes::eras::Era;
    let mut s = world(&[
        ("oak", 7, [100, 100], 4),
        ("oak", 5, [140, 100], 5),
        ("oak", 7, [170, 100], 4),
    ]);
    s.settlements.towns = vec![
        town(1, "oak", [100, 100]),
        town(2, "oak", [140, 100]),
        town(3, "oak", [170, 100]),
    ];
    s.tribes.enter_era("oak".into(), Era::Modern);
    for o in &mut s.organisms {
        o.age = o.max_age / 2;
        o.health = 1.;
        o.sickness.set_infection(0.);
        o.belongings.set_specialty(None);
        o.aspiration.clear();
        o.office.lead(false);
        o.partner_id = None;
        o.belongings.set_wealth(10);
    }
    s.organisms[5].belongings.set_wealth(0);
    let mut b = Building::new(1, BuildingKind::Forge, 140, 100, Some("oak".into()), 0);
    b.town = Some(2);
    b.condition = 1.;
    s.settlements.buildings.push(b);
    s.economy.market_mut("oak").recession = true;
    pass(&mut s, 3);
    assert_eq!(
        s.settlements.migrations[0].members,
        vec![s.organisms[5].id.to_string()]
    );
    arrive(&mut s);
    assert_eq!(s.organisms[5].belongings.specialty(), Some("smith"));
}

#[test]
fn a_near_stranger_takes_people_in_when_no_road_leads_to_those_they_understand() {
    let far = [[165, 100], [175, 100], [165, 140], [175, 140]];
    let mut tribes = vec![("hungry", 9, [100, 100], 0), ("near", 6, [120, 100], 9)];
    let names = ["far_a", "far_b", "far_c", "far_d"];
    tribes.extend(names.iter().zip(far).map(|(name, at)| (*name, 6, at, 9)));
    let mut sim = world(&tribes);
    assert_eq!(sim.organisms.len(), 39);
    sim.settlements.towns = tribes
        .iter()
        .enumerate()
        .map(|(i, &(lineage, _, at, _))| town(i as u32 + 1, lineage, at))
        .collect();
    crate::sim::culture::tongues::speak_apart(&mut sim);
    let words = sim.organisms[0].heritage.vocabulary().clone();
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id != "near") {
        o.heritage.adopt_words(words.clone());
    }
    pass(&mut sim, 2);
    assert_eq!(sim.settlements.migrations.len(), 1);
    assert_eq!(sim.settlements.migrations[0].host, "near");
}
