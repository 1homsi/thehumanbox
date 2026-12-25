use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::government::{GovernmentKind, Law};
use crate::sim::{
    settlements::buildings::{Building, BuildingKind},
    tribes::{
        eras::Era,
        government::{Government, LawKind},
    },
};
use rand::SeedableRng;

fn treaty(a: &str, b: &str, kind: TreatyKind, signed_tick: u64, expires_tick: u64) -> Treaty {
    Treaty {
        lineage_a: a.to_string().into(),
        lineage_b: b.to_string().into(),
        kind,
        signed_tick,
        expires_tick,
    }
}

#[test]
fn same_kind_renewal_extends_without_stacking_goodwill() {
    let mut sim = Simulation::new(85);
    sim.organisms.truncate(4);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.lineage_id = if index < 2 { "river".into() } else { "hill".into() };
    }

    assert!(establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "river",
        "hill",
        TreatyKind::NonAggression,
        10,
        100,
    ));
    let attitudes_after_signing: Vec<f32> = sim
        .organisms
        .iter()
        .map(|organism| {
            let other = if organism.lineage_id == "river" {
                "hill"
            } else {
                "river"
            };
            organism.attitude_toward(other)
        })
        .collect();

    assert!(establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "hill",
        "river",
        TreatyKind::NonAggression,
        20,
        200,
    ));

    assert_eq!(sim.war.treaties().len(), 1);
    assert_eq!(sim.war.treaties()[0].signed_tick, 20);
    assert_eq!(sim.war.treaties()[0].expires_tick, 200);
    let attitudes_after_renewal: Vec<f32> = sim
        .organisms
        .iter()
        .map(|organism| {
            let other = if organism.lineage_id == "river" {
                "hill"
            } else {
                "river"
            };
            organism.attitude_toward(other)
        })
        .collect();
    assert_eq!(attitudes_after_renewal, attitudes_after_signing);

    assert!(establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "river",
        "hill",
        TreatyKind::NonAggression,
        201,
        300,
    ));
    assert!(sim.organisms[0].attitude_toward("hill") > attitudes_after_renewal[0]);
}

#[test]
fn consolidation_deterministically_removes_expired_invalid_and_duplicate_records() {
    let records = vec![
        treaty("a", "b", TreatyKind::NonAggression, 1, 10),
        treaty("b", "a", TreatyKind::NonAggression, 20, 100),
        treaty("a", "b", TreatyKind::Trade, 30, 90),
        treaty("same", "same", TreatyKind::Alliance, 10, 100),
        treaty("future", "other", TreatyKind::Trade, 100, 200),
        treaty("vassal", "ruler", TreatyKind::Vassalage, 40, 140),
    ];
    let mut forward = records.clone();
    let mut reverse = records;
    reverse.reverse();

    assert_eq!(consolidate_treaties(&mut forward, 50), 4);
    assert_eq!(consolidate_treaties(&mut reverse, 50), 4);

    assert_eq!(forward, reverse, "input order must not change consolidation");
    assert_eq!(forward.len(), 2);
    let pair = forward
        .iter()
        .find(|record| treaty_matches_lineages(record, "a", "b"))
        .unwrap();
    assert_eq!(pair.kind, TreatyKind::Trade);
    assert_eq!(pair.signed_tick, 30);
    let vassalage = forward
        .iter()
        .find(|record| record.kind == TreatyKind::Vassalage)
        .unwrap();
    assert_eq!(vassalage.lineage_a, "vassal", "direction must be preserved");
    assert_eq!(vassalage.lineage_b, "ruler");
}

#[test]
fn opposing_lineages_in_an_unfinished_battle_cannot_negotiate() {
    let mut battle = Battle {
        id: "active-conflict".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: Vec::new(),
        defender_orgs: Vec::new(),
        scale: BattleScale::Skirmish,
        location: (20, 20),
        started_tick: 1,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 1,
        initial_d: 1,
    };

    assert!(has_active_battle_between(
        std::slice::from_ref(&battle),
        "river",
        "hill"
    ));
    assert!(has_active_battle_between(
        std::slice::from_ref(&battle),
        "hill",
        "river"
    ));
    battle.ended_tick = Some(20);
    assert!(!has_active_battle_between(&[battle], "river", "hill"));
}

#[test]
fn combatant_selection_uses_normalized_age_stages() {
    let mut sim = Simulation::new(84);
    let ages = [
        ("infant", 50),
        ("child", 200),
        ("teen", 300),
        ("adult", 500),
        ("elder", 800),
    ];
    let indices: Vec<_> = sim
        .organisms
        .iter()
        .enumerate()
        .filter_map(|(index, org)| org.alive.then_some(index))
        .take(ages.len())
        .collect();
    assert_eq!(indices.len(), ages.len());
    for (position, (index, (id, age))) in indices.iter().copied().zip(ages).enumerate() {
        let org = &mut sim.organisms[index];
        org.id = id.into();
        org.lineage_id = "guard".into();
        org.age = age;
        org.max_age = 1_000;
        org.x = position as f32;
        org.y = 0.0;
    }
    let populations = HashMap::from_iter([("guard".to_string(), indices)]);
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(84);

    let selected = pick_combatants(
        &sim.organisms,
        &populations,
        "guard",
        ages.len(),
        (0, 0),
        &mut rng,
    );

    assert_eq!(selected.len(), 3);
    assert!(!selected.iter().any(|id| id == "infant" || id == "child"));
    assert!(selected.iter().any(|id| id == "teen"));
    assert!(selected.iter().any(|id| id == "adult"));
    assert!(selected.iter().any(|id| id == "elder"));
}

#[test]
fn training_and_equipment_create_real_combat_advantage() {
    let mut sim = Simulation::new(81);
    let index = sim.organisms.iter().position(|org| org.alive).unwrap();
    let civilian_bonus = soldier_bonus(&sim.organisms[index]);
    let recruit = &mut sim.organisms[index];
    recruit.belongings.set_specialty(Some("soldier".into()));
    recruit.belongings.tools_mut().insert("spear".into(), 1);
    assert!(soldier_bonus(recruit) > civilian_bonus + 0.2);
    recruit.belongings.tools_mut().insert("rifle".into(), 1);
    assert!(soldier_bonus(recruit) > 0.5);
}

#[test]
fn a_crafted_bow_changes_how_someone_fights_and_a_spear_must_be_held() {
    let mut sim = Simulation::new(81);
    let o = &mut sim.organisms[0];
    o.belongings.tools_mut().clear();
    let bare = soldier_bonus(o);
    o.discover("spear");
    o.discover("bow");
    let knows = soldier_bonus(o);
    assert_eq!(combat_style_for(o, Era::Stone.modern()), CombatStyle::Brawl);
    o.receive_gear(crate::organism::gear::Gear::Spear, 0);
    let spear = soldier_bonus(o);
    o.receive_gear(crate::organism::gear::Gear::Bow, 0);
    assert_eq!(combat_style_for(o, Era::Stone.modern()), CombatStyle::Sword);
    let bow = soldier_bonus(o);
    assert!(
        bare < knows && knows < spear && spear < bow,
        "{bare} {knows} {spear} {bow}"
    );
}

#[test]
fn firearm_style_applies_only_to_the_equipped_combatant() {
    let mut sim = Simulation::new(82);
    let mut indices = sim
        .organisms
        .iter()
        .enumerate()
        .filter_map(|(index, org)| org.alive.then_some(index));
    let armed = indices.next().unwrap();
    let unarmed = indices.next().unwrap();
    sim.organisms[armed]
        .belongings
        .tools_mut()
        .insert("rifle".into(), 1);

    assert_eq!(
        combat_style_for(&sim.organisms[armed], Era::Modern.modern()),
        CombatStyle::Modern
    );
    assert_eq!(
        combat_style_for(&sim.organisms[unarmed], Era::Modern.modern()),
        CombatStyle::Brawl,
        "one rifle must not upgrade the rest of the force"
    );
}

#[test]
fn military_law_and_funding_improve_coordination() {
    let mut government = Government::new("guard".into(), GovernmentKind::Republic, 1);
    assert_eq!(military_policy_bonus(Some(&government)), 0.0);
    government.laws.push(Law {
        kind: LawKind::MilitaryService,
        enacted_tick: 2,
    });
    let unfunded = military_policy_bonus(Some(&government));
    government.treasury = 500;
    assert!(military_policy_bonus(Some(&government)) > unfunded);
}

#[test]
fn defense_bonus_requires_completed_defender_owned_fortifications() {
    let defenders = vec!["guard".to_string()];
    let mut wall = Building::new(1, BuildingKind::Wall, 20, 20, Some("guard".into()), 1);
    assert!(!nearby_operational_defense(&[wall.clone()], &defenders, (20, 20)));

    wall.condition = 1.0;
    assert!(nearby_operational_defense(&[wall.clone()], &defenders, (23, 20)));

    wall.kind = BuildingKind::Temple;
    assert!(!nearby_operational_defense(&[wall.clone()], &defenders, (20, 20)));

    wall.kind = BuildingKind::Watchtower;
    wall.owner_lineage = Some("attacker".into());
    assert!(!nearby_operational_defense(&[wall], &defenders, (20, 20)));

    let field_position = FieldFortification {
        x: 22,
        y: 20,
        lineage_id: "guard".into(),
    };
    let mut sim = Simulation::new(83);
    *sim.grid.structure_at_mut(22, 20) = 0.12;
    assert!(nearby_field_fortification(
        std::slice::from_ref(&field_position),
        &defenders,
        (20, 20),
        &sim.grid,
    ));
    assert!(!nearby_field_fortification(
        &[FieldFortification {
            lineage_id: "attacker".into(),
            ..field_position
        }],
        &defenders,
        (20, 20),
        &sim.grid,
    ));
    *sim.grid.structure_at_mut(22, 20) = 0.0;
    assert!(!nearby_field_fortification(
        &[FieldFortification {
            x: 22,
            y: 20,
            lineage_id: "guard".into(),
        }],
        &defenders,
        (20, 20),
        &sim.grid,
    ));
}

#[test]
fn battle_deaths_are_counted_in_their_year_and_written_into_the_life_story() {
    let mut sim = Simulation::new(91);
    sim.organisms.truncate(4);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.health = 0.01;
        organism.lineage_id = if index < 2 { "river".into() } else { "hill".into() };
        organism.x = 50.0;
        organism.y = 50.0;
    }
    let ids: Vec<String> = sim.organisms.iter().map(|o| o.id.to_string()).collect();
    let mut battles = vec![Battle {
        id: "river-hill".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: ids[..2].to_vec(),
        defender_orgs: ids[2..].to_vec(),
        scale: BattleScale::Skirmish,
        location: (50, 50),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 2,
        initial_d: 2,
    }];
    let lineage_eras: HashMap<_, Era> = HashMap::default();
    let governments: HashMap<_, Government> = HashMap::default();
    let mut treaties = Vec::new();
    let mut events = std::collections::VecDeque::new();
    let mut rng = <rand_chacha::ChaCha8Rng as SeedableRng>::seed_from_u64(7);
    let tick = 3 * crate::sim::cosmos::YEAR_LENGTH_TICKS + 40;
    tick_battles(
        tick,
        &mut rng,
        &mut battles,
        &mut treaties,
        &mut sim.organisms,
        &mut events,
        &mut sim.history,
        BattleInstitutions {
            lineage_eras: &lineage_eras,
            governments: &governments,
            buildings: &[] as &[Building],
            grid: &sim.grid,
            in_war: &HashSet::default(),
        },
        &[],
    );

    assert!(sim.organisms.iter().all(|o| !o.alive));
    assert_eq!(sim.history.deaths_combat, 4);
    let yearly: u64 = sim.history.deaths_by_year.iter().map(|&n| u64::from(n)).sum();
    assert_eq!(yearly, 4);
    assert_eq!(sim.history.deaths_by_year.get(3).copied(), Some(4));
    for organism in &sim.organisms {
        assert_eq!(organism.death_cause, "war");
        assert!(organism
            .life_log
            .iter()
            .any(|e| e.category == "death" && e.text.starts_with("fell in battle")));
    }
}

/// Two tribes of ten; `grudges` members of the river tribe resent the hill tribe deeply.
fn tribes_with_grudges(grudges: usize) -> Simulation {
    let mut sim = Simulation::new(93);
    sim.organisms.truncate(20);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.conflict.forget_all();
        organism.lineage_id = if index < 10 { "river".into() } else { "hill".into() };
        organism.x = if index < 10 { 40.0 } else { 60.0 };
        organism.y = 50.0;
        if index < grudges {
            organism.conflict.feel("hill".into(), -1.0);
        }
    }
    sim
}

fn raids_over_a_while(sim: &Simulation) -> usize {
    let mut events = std::collections::VecDeque::new();
    let facts = sim.tribe_facts();
    let at_war = Default::default();
    let minds = WarMinds {
        relations: &sim.war.diplomacy().relations,
        facts: &facts,
        sides: &NO_SIDES,
        at_war: &at_war,
    };
    (1..=40u64)
        .map(|n| {
            let mut rng = <rand_chacha::ChaCha8Rng as SeedableRng>::seed_from_u64(n);
            let mut reasons = Vec::new();
            let raids = try_spawn_raids(
                n * RAID_CHECK_INTERVAL,
                &mut rng,
                &sim.organisms,
                &HashMap::default(),
                &[],
                &[],
                &mut events,
                &minds,
                &mut reasons,
            );
            assert_eq!(reasons.len(), raids.len(), "every raid has its reason");
            raids.len()
        })
        .sum()
}

fn quarrelling(mut sim: Simulation) -> Simulation {
    sim.war.scenario().relations.remember(
        "river",
        "hill",
        crate::sim::war::relations::MemoryKind::Border,
        -0.2,
        0,
    );
    sim
}

#[test]
fn one_persons_grudge_does_not_send_the_tribe_raiding() {
    let sim = quarrelling(tribes_with_grudges(1));
    assert_eq!(raids_over_a_while(&sim), 0);
    let mood = tribe_mood(&sim.organisms, &(0..10).collect::<Vec<_>>());
    assert!((mood["hill"] + 0.1).abs() < 1e-6, "{:?}", mood);
}

#[test]
fn a_tribe_that_resents_another_as_a_whole_raids_it() {
    let sim = quarrelling(tribes_with_grudges(7));
    assert!(raids_over_a_while(&sim) > 0);
}

#[test]
fn a_tribe_with_no_reason_to_fight_does_not_raid_however_its_people_feel() {
    let sim = tribes_with_grudges(10);
    assert_eq!(raids_over_a_while(&sim), 0);
}

#[test]
fn the_badly_wounded_leave_the_battle_alive_and_go_home() {
    let mut sim = Simulation::new(95);
    sim.organisms.truncate(4);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.health = 1.0;
        organism.traits.fear = 0.0;
        organism.lineage_id = if index < 2 { "river".into() } else { "hill".into() };
        organism.home_x = 10.0;
        organism.home_y = 10.0;
        organism.wander_target = None;
        organism.x = 50.0;
        organism.y = 50.0;
    }
    // One river fighter is a blow from a bad wound, and fearful: the blow lands
    // in this exchange, and they weigh leaving.
    sim.organisms[0].health = 0.26;
    sim.organisms[0].traits.fear = 1.0;
    let ids: Vec<String> = sim.organisms.iter().map(|o| o.id.to_string()).collect();
    let mut battles = vec![Battle {
        id: "river-hill".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: ids[..2].to_vec(),
        defender_orgs: ids[2..].to_vec(),
        scale: BattleScale::Skirmish,
        location: (50, 50),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 2,
        initial_d: 2,
    }];
    let lineage_eras: HashMap<_, Era> = HashMap::default();
    let governments: HashMap<_, Government> = HashMap::default();
    let mut treaties = Vec::new();
    let mut events = std::collections::VecDeque::new();
    let mut rng = <rand_chacha::ChaCha8Rng as SeedableRng>::seed_from_u64(7);
    tick_battles(
        10,
        &mut rng,
        &mut battles,
        &mut treaties,
        &mut sim.organisms,
        &mut events,
        &mut sim.history,
        BattleInstitutions {
            lineage_eras: &lineage_eras,
            governments: &governments,
            buildings: &[] as &[Building],
            grid: &sim.grid,
            in_war: &HashSet::default(),
        },
        &[],
    );
    let hurt = &sim.organisms[0];
    assert!(hurt.alive, "the wounded fighter lived");
    assert!(
        !battles[0].attacker_orgs.iter().any(|v| hurt.id == *v),
        "and left the fight"
    );
    assert_eq!(hurt.wander_target, Some((10, 10)), "for home");
    assert!(hurt
        .life_log
        .iter()
        .any(|e| e.text == "came away wounded from a battle"));
    assert!(battles[0].defender_orgs.len() == 2, "the unhurt fight on");
}

#[test]
fn a_fighter_who_is_not_at_the_battle_is_not_hurt_by_it() {
    let mut sim = Simulation::new(97);
    sim.organisms.truncate(4);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.health = 0.03;
        organism.traits.fear = 0.0;
        organism.lineage_id = if index < 2 { "river".into() } else { "hill".into() };
        organism.x = 50.0;
        organism.y = 50.0;
    }
    // One river fighter is still at home, far from the field.
    sim.organisms[1].x = 200.0;
    sim.organisms[1].y = 200.0;
    let ids: Vec<String> = sim.organisms.iter().map(|o| o.id.to_string()).collect();
    let mut battles = vec![Battle {
        id: "river-hill".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: ids[..2].to_vec(),
        defender_orgs: ids[2..].to_vec(),
        scale: BattleScale::Skirmish,
        location: (50, 50),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 2,
        initial_d: 2,
    }];
    let lineage_eras: HashMap<_, Era> = HashMap::default();
    let governments: HashMap<_, Government> = HashMap::default();
    let mut treaties = Vec::new();
    let mut events = std::collections::VecDeque::new();
    let mut rng = <rand_chacha::ChaCha8Rng as SeedableRng>::seed_from_u64(7);
    tick_battles(
        10,
        &mut rng,
        &mut battles,
        &mut treaties,
        &mut sim.organisms,
        &mut events,
        &mut sim.history,
        BattleInstitutions {
            lineage_eras: &lineage_eras,
            governments: &governments,
            buildings: &[] as &[Building],
            grid: &sim.grid,
            in_war: &HashSet::default(),
        },
        &[],
    );
    assert!(sim.organisms[1].alive, "the one at home lived");
    assert_eq!(sim.organisms[1].health, 0.03, "and took no wound");
    assert!(!sim.organisms[0].alive, "the one on the field fell");
}

/// Border wars started over a while between two neighbours of twenty, each a square of land side by side, where
/// `sore` hold a grudge against the other. Gives the attacker of each.
fn border_wars_started_by(sore: &[(&str, &str, f32)]) -> std::collections::BTreeSet<String> {
    let mut sim = wars_tests::world(&[("hill", 20, (40.0, 50.0)), ("river", 20, (60.0, 50.0))]);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    wars_tests::claim(&mut sim, "hill", (40, 50), 10);
    wars_tests::claim(&mut sim, "river", (61, 50), 10);
    for &(who, against, how_much) in sore {
        sim.remember(
            who,
            against,
            crate::sim::war::relations::MemoryKind::Raid,
            -how_much,
        );
    }
    let facts = sim.tribe_facts();
    let at_war = Default::default();
    let minds = WarMinds {
        relations: &sim.war.diplomacy().relations,
        facts: &facts,
        sides: &NO_SIDES,
        at_war: &at_war,
    };
    let mut events = std::collections::VecDeque::new();
    (1..=20u64)
        .flat_map(|n| {
            let mut rng = <rand_chacha::ChaCha8Rng as SeedableRng>::seed_from_u64(n);
            try_spawn_border_wars(
                n * BORDER_WAR_CHECK_INTERVAL,
                &mut rng,
                &sim.organisms,
                sim.settlements.territory(),
                &[],
                &[],
                &mut events,
                &minds,
                &mut Vec::new(),
            )
        })
        .map(|b| b.attackers[0].clone())
        .collect()
}

#[test]
fn the_tribe_with_the_grievance_starts_the_border_war_whatever_its_id() {
    let only = |who: &str| std::collections::BTreeSet::from([who.to_string()]);
    assert_eq!(border_wars_started_by(&[("river", "hill", 0.4)]), only("river"));
    assert_eq!(border_wars_started_by(&[("hill", "river", 0.4)]), only("hill"));
    let both = [("river", "hill", 0.6), ("hill", "river", 0.3)];
    assert_eq!(
        border_wars_started_by(&both),
        only("river"),
        "the sorer of the two"
    );
    assert!(border_wars_started_by(&[]).is_empty());
}
