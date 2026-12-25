use super::*;
use crate::sim::adapters::economy::{
    dispatch_caravan, establish_route, receive_due, repair_loaded_trade, run, send_cargo, tick_market_crowds,
    tick_trade,
};
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{grass_patch, hut};

fn trade_sim() -> Simulation {
    let mut sim = Simulation::new(0x7ADE);
    // Both tribes are in the Bronze age, so their trade is paid in coin (the Stone age barters).
    sim.tribes
        .enter_era("river".into(), crate::sim::tribes::eras::Era::Bronze);
    sim.tribes
        .enter_era("hill".into(), crate::sim::tribes::eras::Era::Bronze);
    sim.organisms.truncate(4);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        let river = index < 2;
        organism.alive = true;
        organism.lineage_id = if river { "river" } else { "hill" }.into();
        organism.x = if river {
            100.0 + index as f32
        } else {
            220.0 + (index - 2) as f32
        };
        organism.y = if river { 100.0 } else { 160.0 };
        organism.home_x = organism.x;
        organism.home_y = organism.y;
        organism.belongings.set_food(0);
        organism.belongings.set_water(0);
        organism.belongings.set_wood(0);
        organism.belongings.set_stone(0);
        organism.belongings.tools_mut().clear();
        organism.belongings.set_wealth(if river { 0 } else { 20 });
    }
    sim.tribes.name_tribe("river".into(), "River Folk".into());
    sim.tribes.name_tribe("hill".into(), "Hill Folk".into());
    sim.settlements.buildings_mut().clear();
    sim.settlements.buildings_mut().push(hut(1, 100, 100, "river", 1));
    sim.settlements.buildings_mut().push(hut(2, 220, 160, "hill", 1));
    sim
}

#[test]
fn relief_goes_to_hunger_before_proximity_and_only_once() {
    let mut s = trade_sim();
    s.organisms[2].energy = 0.8;
    s.organisms[3].energy = 0.1;
    assert!(send_cargo(
        &mut s,
        "river",
        "hill",
        [100, 100],
        [220, 160],
        "food",
        1,
        CaravanKind::Relief
    ));
    s.tick_count = s.economy.caravans.last().unwrap().arrives_tick;
    assert!(receive_due(&mut s, "hill"));
    assert_eq!(s.organisms[2].belongings.food(), 0);
    assert_eq!(s.organisms[3].belongings.food(), 1);
    assert!(!receive_due(&mut s, "hill"));
    assert_eq!(s.organisms[3].belongings.food(), 1);
}

#[test]
fn route_dispatch_and_delivery_move_real_cargo_once() {
    let mut sim = trade_sim();
    sim.organisms[0].belongings.set_wood(3);

    assert!(establish_route(&mut sim, 0, 2));
    assert!(!establish_route(&mut sim, 0, 2));
    assert_eq!(sim.economy.trade_routes.len(), 1);
    assert!(dispatch_caravan(&mut sim, 0));
    assert_eq!(sim.organisms[0].belongings.wood(), 0);
    assert_eq!(sim.economy.caravans.len(), 1);

    let arrival = sim.economy.caravans[0].arrives_tick;
    sim.tick_count = arrival;
    assert!(receive_due(&mut sim, "hill"));
    assert!(sim.economy.caravans.is_empty());
    assert_eq!(
        sim.organisms
            .iter()
            .filter(|organism| organism.lineage_id == "hill")
            .map(|organism| u32::from(organism.belongings.wood()))
            .sum::<u32>(),
        3
    );
    assert_eq!(sim.economy.trade_routes[0].deliveries, 1);
    assert_eq!(sim.economy.trade_routes[0].volume, 3);
    assert_eq!(sim.economy.trades.back().map(|trade| trade.amount), Some(3));
    assert_eq!(sim.organisms[0].belongings.wealth(), 3);
}

#[test]
fn ordinary_exports_leave_personal_supplies_and_winter_stores_at_home() {
    let mut sim = trade_sim();
    let actor = &mut sim.organisms[0];
    actor.energy = 0.3;
    actor.belongings.set_food(2);
    actor.belongings.set_water(1);
    actor.belongings.tools_mut().insert("winter_provisions".into(), 6);
    assert_eq!(cargo_candidate(&sim, 0), None);
    sim.organisms[0].belongings.add_food(1);
    assert!(establish_route(&mut sim, 0, 2));
    assert!(dispatch_caravan(&mut sim, 0));
    assert_eq!(sim.economy.caravans[0].amount, 1);
    assert_eq!(sim.organisms[0].belongings.food(), 2);
    assert_eq!(sim.organisms[0].belongings.tools()["winter_provisions"], 6);
}

#[test]
fn merchant_exports_only_the_surplus_above_personal_meals() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[0].belongings.set_food(4);
    sim.organisms[1].belongings.set_food(2);
    run(&mut sim, open_merchant_routes);
    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans[0].amount, 2);
    assert_eq!(sim.organisms[0].belongings.food(), 2);
    assert_eq!(sim.organisms[1].belongings.food(), 2);
}

#[test]
fn automatic_delivery_preserves_the_manual_unload_window() {
    let mut sim = trade_sim();
    sim.organisms[0].energy = 0.8;
    sim.organisms[0].belongings.set_food(2);
    assert!(establish_route(&mut sim, 0, 2));
    assert!(dispatch_caravan(&mut sim, 0));

    let arrival = sim.economy.caravans[0].arrives_tick;
    sim.tick_count = arrival;
    tick_trade(&mut sim);
    assert_eq!(sim.economy.caravans.len(), 1);

    sim.tick_count = arrival + AUTO_UNLOAD_GRACE_TICKS;
    tick_trade(&mut sim);
    assert!(sim.economy.caravans.is_empty());
    assert_eq!(sim.economy.trade_routes[0].deliveries, 1);
}

#[test]
fn route_caravan_and_delayed_credit_state_survive_reload() {
    let mut sim = trade_sim();
    sim.organisms[0].belongings.set_wood(2);
    assert!(establish_route(&mut sim, 0, 2));
    assert!(dispatch_caravan(&mut sim, 0));
    sim.economy.caravans[0].dispatch_state = "hungry:0|water:2|foreign:1".into();
    let route_id = sim.economy.trade_routes[0].id;
    let caravan_id = sim.economy.caravans[0].id;
    let seed = sim.world_seed;

    let loaded = Simulation::from_save(seed, sim.to_save_state());

    assert_eq!(loaded.economy.trade_routes.len(), 1);
    assert_eq!(loaded.economy.trade_routes[0].id, route_id);
    assert_eq!(loaded.economy.caravans.len(), 1);
    assert_eq!(loaded.economy.caravans[0].id, caravan_id);
    assert_eq!(
        loaded.economy.caravans[0].dispatch_state,
        "hungry:0|water:2|foreign:1"
    );
    assert!(loaded.economy.next_trade_route_id > route_id);
    assert!(loaded.economy.next_caravan_id > caravan_id);
}

#[test]
fn the_tribe_that_sells_earns_the_coin_and_keeps_it_across_a_reload() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, open_merchant_routes);
    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1);
    assert!(
        sim.economy.trade_income.is_empty(),
        "nothing is earned until the goods arrive"
    );

    sim.tick_count = sim.economy.caravans[0].arrives_tick;
    assert!(receive_due(&mut sim, "hill"));
    let earned = sim.economy.trade_income.get("river").copied().unwrap_or(0);
    assert!(earned > 0, "the river tribe sold food and was paid for it");
    assert!(
        !sim.economy.trade_income.contains_key("hill"),
        "the buyer earns nothing"
    );

    let loaded = Simulation::from_save(sim.world_seed, sim.to_save_state());
    assert_eq!(loaded.economy.trade_income.get("river").copied(), Some(earned));
}

#[test]
fn overdue_full_destination_returns_cargo_and_frees_the_route() {
    let mut sim = trade_sim();
    sim.organisms[0].belongings.set_stone(3);
    assert!(establish_route(&mut sim, 0, 2));
    assert!(dispatch_caravan(&mut sim, 0));
    for organism in sim
        .organisms
        .iter_mut()
        .filter(|organism| organism.lineage_id == "hill")
    {
        organism.belongings.set_food(u8::MAX);
    }

    let overdue = sim.economy.caravans[0]
        .arrives_tick
        .saturating_add(STRANDED_CARAVAN_TICKS)
        .saturating_add(1);
    sim.tick_count = overdue.div_ceil(ROUTE_REFRESH_TICKS) * ROUTE_REFRESH_TICKS;
    tick_trade(&mut sim);

    assert!(sim.economy.caravans.is_empty());
    assert_eq!(sim.organisms[0].belongings.stone(), 3);
}

#[test]
fn load_repair_rejects_unsafe_ids_points_and_per_route_overflow() {
    let mut sim = trade_sim();
    sim.tick_count = 10;
    assert!(establish_route(&mut sim, 0, 2));
    let valid_route = sim.economy.trade_routes[0].clone();
    sim.economy.trade_routes.push(TradeRoute {
        id: u32::MAX,
        lineage_a: "bad-a".into(),
        lineage_b: "bad-b".into(),
        a_center: [i32::MIN, 0],
        b_center: [i32::MAX, 0],
        ..TradeRoute::default()
    });
    sim.economy.caravans = (1..=6)
        .map(|id| Caravan {
            id,
            route_id: valid_route.id,
            sender_lineage: "river".into(),
            receiver_lineage: "hill".into(),
            sender_org_id: sim.organisms[0].id.to_string(),
            cargo: "wood".into(),
            amount: 1,
            unit_price: 1,
            departed_tick: 10,
            arrives_tick: 20,
            from: if valid_route.lineage_a == "river" {
                valid_route.a_center
            } else {
                valid_route.b_center
            },
            to: if valid_route.lineage_a == "hill" {
                valid_route.a_center
            } else {
                valid_route.b_center
            },
            way: Vec::new(),
            dispatch_state: "state".repeat(600),
            kind: CaravanKind::Trade,
        })
        .collect();
    sim.economy.next_trade_route_id = u32::MAX;
    sim.economy.next_caravan_id = u32::MAX;

    repair_loaded_trade(&mut sim);

    assert_eq!(sim.economy.trade_routes.len(), 1);
    assert_eq!(sim.economy.caravans.len(), MAX_CARAVANS_PER_ROUTE);
    assert!(sim
        .economy
        .caravans
        .iter()
        .all(|caravan| caravan.dispatch_state.chars().count() <= 512));
    assert_eq!(sim.economy.next_trade_route_id, valid_route.id + 1);
    assert_eq!(
        sim.economy.next_caravan_id,
        sim.economy
            .caravans
            .iter()
            .map(|caravan| caravan.id)
            .max()
            .unwrap()
            + 1
    );
}

#[test]
fn load_repair_drops_future_and_unbounded_caravan_clocks() {
    let mut sim = trade_sim();
    sim.tick_count = 100;
    assert!(establish_route(&mut sim, 0, 2));
    let route = sim.economy.trade_routes[0].clone();
    let (from, to, receiver_lineage) = route_direction(&route, "river").unwrap();
    let sender_org_id = sim.organisms[0].id;
    let caravan = |id, departed_tick, arrives_tick| Caravan {
        id,
        route_id: route.id,
        sender_lineage: "river".into(),
        receiver_lineage: receiver_lineage.clone(),
        sender_org_id: sender_org_id.to_string(),
        cargo: "wood".into(),
        amount: 1,
        unit_price: 1,
        departed_tick,
        arrives_tick,
        from,
        to,
        way: Vec::new(),
        dispatch_state: String::new(),
        kind: CaravanKind::Trade,
    };
    sim.economy.caravans = vec![caravan(1, 50, 100), caravan(2, 101, 110), caravan(3, 0, u64::MAX)];

    repair_loaded_trade(&mut sim);

    assert_eq!(
        sim.economy
            .caravans
            .iter()
            .map(|caravan| caravan.id)
            .collect::<Vec<_>>(),
        vec![1]
    );
}

#[test]
fn id_allocator_wraps_around_exhausting_imported_ids() {
    let used = HashSet::from_iter([1, u32::MAX - 1]);
    let mut next = u32::MAX - 1;

    assert_eq!(allocate_available_id(&mut next, &used), Some(2));
    assert_eq!(next, 3);
}

#[test]
fn snow_holds_caravans_back_on_the_road() {
    let mut sim = Simulation::new(0x5A0E);
    sim.economy.caravans.clear();
    sim.economy.caravans.push(Caravan {
        id: 1,
        route_id: 1,
        sender_lineage: "river".into(),
        receiver_lineage: "hill".into(),
        sender_org_id: "sender".into(),
        cargo: "wood".into(),
        amount: 1,
        unit_price: 1,
        departed_tick: 100,
        arrives_tick: 200,
        from: [10, 10],
        to: [40, 10],
        way: Vec::new(),
        dispatch_state: String::new(),
        kind: CaravanKind::Trade,
    });
    sim.tick_count = 150;
    sim.nature.weather_mut().kind = 3;
    run(&mut sim, slow_caravans_in_snow);
    assert_eq!(
        sim.economy.caravans[0].arrives_tick, 201,
        "one tick of snow adds one tick of journey"
    );

    sim.nature.weather_mut().kind = 0;
    run(&mut sim, slow_caravans_in_snow);
    assert_eq!(
        sim.economy.caravans[0].arrives_tick, 201,
        "clear weather leaves the journey alone"
    );
}

/// Moves the hill tribe close enough to the river tribe for a merchant route.
fn neighbouring_trade_sim() -> Simulation {
    let mut sim = trade_sim();
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        if organism.lineage_id == "hill" {
            organism.x = 140.0 + (index % 2) as f32;
            organism.y = 110.0;
            organism.home_x = organism.x;
            organism.home_y = organism.y;
        }
    }
    sim.settlements.buildings_mut().clear();
    sim.settlements.buildings_mut().push(hut(1, 100, 100, "river", 1));
    sim.settlements.buildings_mut().push(hut(2, 140, 110, "hill", 1));
    crate::sim::culture::tongues::speak_alike(&mut sim);
    sim
}

#[test]
fn traders_without_a_common_language_wait_longer_and_get_less() {
    use crate::sim::culture::tongues::{speak_alike, speak_apart};
    let sold = |apart: bool| {
        let mut sim = neighbouring_trade_sim();
        if apart {
            speak_apart(&mut sim);
        } else {
            speak_alike(&mut sim);
        }
        sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
        run(&mut sim, open_merchant_routes);
        sim.tick_count = 1_000;
        sim.organisms[1].belongings.set_food(5);
        run(&mut sim, run_merchant_caravans);
        let price = sim.economy.caravans[0].unit_price;
        sim.economy.caravans.clear();
        sim.tick_count += CARAVAN_INTERVAL_TICKS;
        sim.organisms[1].belongings.set_food(5);
        run(&mut sim, run_merchant_caravans);
        let on_time = sim.economy.caravans.len();
        sim.tick_count += CARAVAN_INTERVAL_TICKS / 2;
        run(&mut sim, run_merchant_caravans);
        (price, on_time, sim.economy.caravans.len())
    };
    assert_eq!(sold(false), (4, 1, 1));
    assert_eq!(sold(true), (3, 0, 1), "a brake, not a wall");
}

#[test]
fn a_merchant_opens_a_route_and_loads_a_spare_good_from_their_tribe() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[1].belongings.set_food(5);

    run(&mut sim, open_merchant_routes);
    assert_eq!(
        sim.economy.trade_routes.len(),
        1,
        "a merchant opens a route to a tribe nearby"
    );

    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1);
    let caravan = &sim.economy.caravans[0];
    assert_eq!(caravan.cargo, "food");
    assert_eq!(caravan.amount, MERCHANT_LOAD);
    // The receiving tribe has no food at all, so the Iron-age price for food (2) is doubled.
    assert_eq!(caravan.unit_price, 4, "scarcity doubles the price of the good");
    assert_eq!(caravan.sender_org_id, sim.organisms[0].id);
    assert_eq!(
        sim.organisms[1].belongings.food(),
        2,
        "the donor keeps a reserve of two food"
    );
    assert_eq!(
        sim.organisms[0].belongings.food(),
        0,
        "the merchant carries it away"
    );

    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1, "a route waits between caravans");

    let arrival = sim.economy.caravans[0].arrives_tick;
    sim.tick_count = arrival;
    assert!(receive_due(&mut sim, "hill"));
    let first: Vec<_> = sim
        .events
        .iter()
        .filter(|event| event.etype == "trade_route")
        .collect();
    assert_eq!(first.len(), 1, "the first arrival on a route is chronicled once");
    assert!(first[0].news, "the first caravan is news");
    assert!(first[0]
        .detail
        .starts_with("the first caravan from River Folk reached Hill Folk"));
}

#[test]
fn no_caravan_leaves_without_a_merchant_or_a_spare_good() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, open_merchant_routes);
    assert!(sim.economy.trade_routes.is_empty(), "no merchant, no route");

    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    run(&mut sim, open_merchant_routes);
    assert_eq!(sim.economy.trade_routes.len(), 1);
    sim.organisms[1].belongings.set_food(1);
    run(&mut sim, run_merchant_caravans);
    assert!(
        sim.economy.caravans.is_empty(),
        "one unit is the donor's own food"
    );
}

#[test]
fn a_merchant_carries_a_land_good_the_other_tribe_lacks() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    // The river tribe makes clay in the marsh; the hill tribe has none.
    sim.organisms[1].add_land_good("clay", 4);
    run(&mut sim, open_merchant_routes);

    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1);
    let caravan = &sim.economy.caravans[0];
    assert_eq!(caravan.cargo, "clay", "clay is the good the tribe has to spare");
    assert_eq!(caravan.amount, MERCHANT_LOAD);
    assert!(caravan.unit_price >= 1, "clay has a price");
    assert_eq!(
        sim.organisms[1].land_good_count("clay"),
        1,
        "the donor gives clay away, keeping none back"
    );
    assert_eq!(
        sim.organisms[0].land_good_count("clay"),
        0,
        "the merchant carries it off"
    );

    sim.tick_count = sim.economy.caravans[0].arrives_tick;
    assert!(receive_due(&mut sim, "hill"));
    let received: u32 = sim
        .organisms
        .iter()
        .filter(|organism| organism.lineage_id == "hill")
        .map(|organism| u32::from(organism.land_good_count("clay")))
        .sum();
    assert_eq!(received, MERCHANT_LOAD, "the hill tribe receives the clay");
}

#[test]
fn land_goods_are_held_up_to_the_cap_per_person() {
    let mut organism = trade_sim().organisms.swap_remove(0);
    assert_eq!(organism.add_land_good("salt", 5), 5);
    assert_eq!(organism.add_land_good("salt", 9), 3, "the cap is eight per good");
    assert_eq!(organism.land_good_count("salt"), 8);
    assert!(organism.take_land_good("salt", 8));
    assert_eq!(organism.land_good_count("salt"), 0);
    assert!(!organism.take_land_good("salt", 1));
}

#[test]
fn staples_go_before_land_goods_when_both_are_spare() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    // The river tribe has food and clay to spare; the hill tribe lacks both.
    sim.organisms[1].belongings.set_food(6);
    sim.organisms[1].add_land_good("clay", 6);
    run(&mut sim, open_merchant_routes);

    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1);
    assert_eq!(
        sim.economy.caravans[0].cargo, "food",
        "a staple takes the caravan before a land good"
    );
    assert_eq!(
        sim.organisms[1].land_good_count("clay"),
        6,
        "the clay stays at home this time"
    );
}

/// A battle between two tribes that is still on.
fn ongoing_battle(a: &str, b: &str) -> crate::sim::war::warfare::Battle {
    use crate::sim::war::warfare::{Battle, BattleScale};
    Battle {
        id: "war".into(),
        attackers: vec![a.into()],
        defenders: vec![b.into()],
        attacker_orgs: Vec::new(),
        defender_orgs: Vec::new(),
        scale: BattleScale::Raid,
        location: (0, 0),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 0,
        initial_d: 0,
    }
}

#[test]
fn a_trade_agreement_halves_the_wait_between_caravans() {
    use crate::sim::war::warfare::{establish_treaty_from, TreatyKind};
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    run(&mut sim, open_merchant_routes);
    assert!(establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "river",
        "hill",
        TreatyKind::Trade,
        0,
        100_000,
    ));
    sim.tick_count = 1_000;
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, run_merchant_caravans);
    assert_eq!(sim.economy.caravans.len(), 1);
    sim.economy.caravans.clear();

    sim.tick_count += CARAVAN_INTERVAL_TICKS / 2;
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, run_merchant_caravans);
    assert_eq!(
        sim.economy.caravans.len(),
        1,
        "a tribe under a trade agreement sends again sooner"
    );
}

#[test]
fn a_war_stops_caravans_and_raids_the_ones_on_the_road() {
    let mut sim = neighbouring_trade_sim();
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, open_merchant_routes);
    sim.war.mobilize(vec![ongoing_battle("river", "hill")]);

    run(&mut sim, run_merchant_caravans);
    assert!(
        sim.economy.caravans.is_empty(),
        "no caravan leaves while the two tribes are at war"
    );

    sim.war.clear_battles();
    run(&mut sim, run_merchant_caravans);
    assert_eq!(
        sim.economy.caravans.len(),
        1,
        "the road opens again once the war is over"
    );
    let departed = sim.economy.caravans[0].departed_tick;
    sim.economy.caravans[0].arrives_tick = departed + 1_000;
    sim.war.mobilize(vec![ongoing_battle("river", "hill")]);
    for _ in 0..200 {
        sim.tick_count += MERCHANT_DISPATCH_SCAN_TICKS;
        run(&mut sim, raid_embargoed_caravans);
        if sim.economy.caravans.is_empty() {
            break;
        }
    }
    assert!(
        sim.economy.caravans.is_empty(),
        "bandits seize a caravan on a road closed by war"
    );
    assert!(sim
        .events
        .iter()
        .any(|event| event.etype == "trade" && event.detail.contains("bandits in the war")));
}

#[test]
fn a_road_stays_closed_for_a_while_after_the_last_battle_so_the_barrier_can_be_seen() {
    let mut sim = neighbouring_trade_sim();
    sim.tick_count = 5_000;
    let mut battle = ongoing_battle("river", "hill");
    battle.ended_tick = Some(4_950);
    sim.war.mobilize(vec![battle]);
    assert!(
        route_is_embargoed(&sim, "river", "hill"),
        "a battle that ended 50 ticks ago still closes the road"
    );
    assert!(!route_is_embargoed(&sim, "river", "river"));

    sim.tick_count = 4_950 + WAR_ROAD_TICKS;
    assert!(
        !route_is_embargoed(&sim, "river", "hill"),
        "the road reopens once the window after the last battle has passed"
    );
}

#[test]
fn before_money_a_tribe_is_paid_in_stone_and_no_coin_changes_hands() {
    let mut sim = neighbouring_trade_sim();
    sim.tribes
        .enter_era("river".into(), crate::sim::tribes::eras::Era::Stone);
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[1].belongings.set_food(5);
    run(&mut sim, open_merchant_routes);
    run(&mut sim, run_merchant_caravans);
    sim.tick_count = sim.economy.caravans[0].arrives_tick;
    // The buyers offer stone for food.
    for organism in sim.organisms.iter_mut().filter(|o| o.lineage_id == "hill") {
        organism.belongings.set_food(0);
        organism.belongings.set_stone(3);
        organism.belongings.set_wealth(0);
    }
    assert!(receive_due(&mut sim, "hill"));
    assert!(
        sim.economy.trade_income.is_empty(),
        "no coin is earned before money"
    );
    assert!(
        sim.economy.trade_barter.get("river").copied().unwrap_or(0) > 0,
        "the river tribe was paid in kind"
    );
    assert!(
        !sim.economy.trade_barter.contains_key("hill"),
        "the buyer earns no barter income"
    );
    assert!(sim
        .organisms
        .iter()
        .any(|o| o.lineage_id == "hill" && o.belongings.food() > 0));
    assert!(sim
        .organisms
        .iter()
        .any(|o| o.lineage_id == "river" && o.belongings.stone() > 0));
}

#[test]
fn a_split_delivery_charges_each_buyer_for_their_share() {
    let mut s = trade_sim();
    s.organisms[0].belongings.set_wood(3);
    assert!(establish_route(&mut s, 0, 2));
    assert!(dispatch_caravan(&mut s, 0));
    let full = (s.organisms[2].carry_max() - 1) as u8;
    s.organisms[2].belongings.set_wood(full);
    s.tick_count = s.economy.caravans[0].arrives_tick;
    assert!(receive_due(&mut s, "hill"));
    assert_eq!(s.organisms[2].belongings.wealth(), 19);
    assert_eq!(s.organisms[3].belongings.wealth(), 18);
    assert_eq!(s.organisms[0].belongings.wealth(), 3);
}

#[test]
fn barter_respects_full_seller_packs_and_hungry_buyers() {
    let mut s = trade_sim();
    s.organisms[0].belongings.set_wood(3);
    assert!(establish_route(&mut s, 0, 2));
    assert!(dispatch_caravan(&mut s, 0));
    s.tribes
        .enter_era("river".into(), crate::sim::tribes::eras::Era::Stone);
    s.organisms[0].belongings.set_stone(u8::MAX);
    s.organisms[2].belongings.set_stone(3);
    s.organisms[2].belongings.set_food(3);
    s.organisms[2].energy = 0.2;
    s.tick_count = s.economy.caravans[0].arrives_tick;
    assert!(receive_due(&mut s, "hill"));
    assert_eq!(s.organisms[2].belongings.food(), 2);
    assert_eq!(s.organisms[2].belongings.stone(), 3);
    assert_eq!(s.organisms[2].belongings.wood(), 3);
    assert_eq!(s.organisms[0].belongings.food(), 1);
    assert_eq!(s.economy.trade_barter["river"], 1);
}

#[test]
fn a_tribe_holding_most_of_one_land_good_becomes_known_for_it() {
    use super::specialty::{update_specialties, SPECIALTY_TICKS};
    let mut sim = trade_sim();
    sim.organisms[0].add_land_good("ore", 8);
    sim.organisms[1].add_land_good("ore", 8);
    sim.tick_count = SPECIALTY_TICKS;
    run(&mut sim, update_specialties);
    assert_eq!(sim.economy.specialty_of("river"), Some("ore"));
    assert_eq!(
        sim.economy.specialty_of("hill"),
        None,
        "a tribe with no land goods has no specialty"
    );
    assert!(
        sim.events
            .iter()
            .any(|event| event.etype == "trade" && event.detail.contains("mining town")),
        "the chronicle names the new specialty"
    );

    for index in 0..2 {
        assert!(sim.organisms[index].take_land_good("ore", 8));
        sim.organisms[index].add_land_good("salt", 8);
    }
    sim.tick_count = 2 * SPECIALTY_TICKS;
    run(&mut sim, update_specialties);
    assert_eq!(
        sim.economy.specialty_of("river"),
        Some("salt"),
        "a tribe that comes to hold mostly another good changes its specialty"
    );
}

#[test]
fn a_market_day_brings_coin_to_a_tribe_with_a_working_market() {
    use super::market::{market_days, MARKET_DAY_TICKS};
    let mut sim = Simulation::new(0x7ADE);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.lineage_id = if index < 8 { "river" } else { "hill" }.into();
    }
    let mut market = Building::new(1, BuildingKind::Market, 100, 100, Some("river".into()), 1);
    market.condition = 1.0;
    sim.settlements.buildings_mut().clear();
    sim.settlements.buildings_mut().push(market);

    sim.tick_count = MARKET_DAY_TICKS;
    run(&mut sim, market_days);
    assert_eq!(
        sim.economy.trade_income.get("river"),
        Some(&1),
        "a market day brings in coin for the tribe that holds the market"
    );
    assert!(
        !sim.economy.trade_income.contains_key("hill"),
        "a tribe without a market takes nothing on a market day"
    );

    sim.tick_count = MARKET_DAY_TICKS + 1;
    run(&mut sim, market_days);
    assert_eq!(
        sim.economy.trade_income.get("river"),
        Some(&1),
        "no market day between market days"
    );

    for index in 5..8 {
        sim.organisms[index].alive = false;
    }
    sim.tick_count = 2 * MARKET_DAY_TICKS;
    run(&mut sim, market_days);
    assert_eq!(
        sim.economy.trade_income.get("river"),
        Some(&1),
        "a tribe with too few people left takes nothing on its market day"
    );

    for index in 5..8 {
        sim.organisms[index].alive = true;
    }
    sim.tick_count = 4 * MARKET_DAY_TICKS;
    run(&mut sim, market_days);
    assert_eq!(sim.economy.trade_income.get("river"), Some(&2));
    assert!(
        sim.events
            .iter()
            .any(|event| event.etype == "trade" && event.detail.contains("market day")),
        "every fourth market day is named in the chronicle"
    );
}

/// Open grass round a market at (100, 100), and a tribe of `count` grown people who are fed, rested and free.
fn market_town(count: usize) -> Simulation {
    let mut sim = Simulation::new(0x3A6E);
    sim.organisms.truncate(count);
    grass_patch(&mut sim.grid, 80..=125, 80..=125);
    sim.tribes
        .enter_era("river".into(), crate::sim::tribes::eras::Era::Bronze);
    for organism in sim.organisms.iter_mut() {
        organism.alive = true;
        organism.lineage_id = "river".into();
        organism.age = 2000;
        organism.max_age = 4000;
        organism.energy = 0.9;
        organism.hydration = 0.9;
        organism.health = 0.9;
        organism.journey = None;
        organism.wander_target = None;
        organism.belongings.set_food(0);
        organism.belongings.set_wealth(0);
    }
    let mut market = Building::new(1, BuildingKind::Market, 100, 100, Some("river".into()), 1);
    market.condition = 1.0;
    sim.settlements.buildings_mut().clear();
    sim.settlements.buildings_mut().push(market);
    sim
}

#[test]
fn on_a_market_day_people_called_to_the_market_walk_to_it_and_the_far_stay_home() {
    use super::market::{market_square, MARKET_DAY_TICKS};
    use crate::sim::people::family_outings::chebyshev;
    let mut sim = market_town(8);
    for organism in sim.organisms.iter_mut() {
        organism.x = 105.0;
        organism.y = 100.0;
    }
    sim.organisms[0].x = 160.0;
    let square = market_square(&sim, "river").expect("the market has a centre");
    // On day five a person is called when (day + index) is a multiple of three: indexes 1, 4 and 7.
    let day = 5;
    for t in 0..60 {
        sim.tick_count = day * MARKET_DAY_TICKS + t;
        tick_market_crowds(&mut sim);
    }
    let called: Vec<usize> = (1..8)
        .filter(|&i| sim.organisms[i].wander_target.is_some())
        .collect();
    assert!(!called.is_empty(), "some of the tribe walks to market");
    for i in called {
        let target = sim.organisms[i].wander_target.unwrap();
        assert!(
            chebyshev(target, (square[0], square[1])) <= 3,
            "person {i} walks to {target:?}, not the market at {square:?}"
        );
        assert_eq!(sim.organisms[i].thought, "heading to the market");
    }
    assert!(
        sim.organisms[0].wander_target.is_none(),
        "someone too far away is not called"
    );
}

#[test]
fn a_market_crowd_that_breaks_up_trades_food_for_coin_and_logs_it() {
    use super::market::{market_days, market_square, MARKET_CROWD_TICKS, MARKET_DAY_TICKS};
    // Eight people, so the tribe is big enough to hold a market day.
    let mut sim = market_town(8);
    let square = market_square(&sim, "river").expect("a market");
    for organism in sim.organisms.iter_mut() {
        organism.x = square[0] as f32;
        organism.y = square[1] as f32;
    }
    sim.organisms[0].belongings.set_food(5);
    sim.organisms[1].belongings.set_wealth(3);
    sim.organisms[3].belongings.set_wealth(2);
    let trades_before = sim.economy.trades.len();
    let day = 7 * MARKET_DAY_TICKS;

    sim.tick_count = day + MARKET_CROWD_TICKS - 2;
    tick_market_crowds(&mut sim);
    assert_eq!(
        sim.economy.trades.len(),
        trades_before,
        "the crowd trades only as it breaks up"
    );

    sim.tick_count = day + MARKET_CROWD_TICKS - 1;
    tick_market_crowds(&mut sim);
    assert_eq!(
        sim.organisms[0].belongings.food(),
        4,
        "the seller hands one measure over"
    );
    assert_eq!(sim.organisms[0].belongings.wealth(), 1, "and is paid one coin");
    assert_eq!(sim.organisms[1].belongings.food(), 1, "the buyer takes it home");
    assert_eq!(sim.organisms[1].belongings.wealth(), 2);
    assert_eq!(
        sim.organisms[2].belongings.food(),
        0,
        "a person with no coin buys nothing"
    );
    assert_eq!(sim.economy.trades.len(), trades_before + 1);
    assert_eq!(sim.economy.trades.back().map(|t| t.good.as_str()), Some("food"));

    // The market day itself still brings the tribe its coin, as before.
    sim.tick_count = day;
    run(&mut sim, market_days);
    assert!(sim.economy.trade_income.contains_key("river"));
}

#[test]
fn a_caravan_for_a_town_with_a_market_unloads_at_the_market() {
    use super::market::market_square;
    let mut sim = trade_sim();
    sim.tribes
        .enter_era("hill".into(), crate::sim::tribes::eras::Era::Bronze);
    let mut market = Building::new(3, BuildingKind::Market, 230, 170, Some("hill".into()), 1);
    market.condition = 1.0;
    sim.settlements.buildings_mut().push(market);
    let square = market_square(&sim, "hill").expect("the hill market");
    sim.organisms[0].belongings.set_wood(3);
    assert!(establish_route(&mut sim, 0, 2));
    assert!(dispatch_caravan(&mut sim, 0));
    assert_eq!(
        sim.economy.caravans[0].to, square,
        "the caravan is bound for the market, not the town centre"
    );
}

#[test]
fn a_raced_call_holds_every_market_day_it_covers() {
    use super::market::{market_days, market_square};
    let mut sim = market_town(8);
    let square = market_square(&sim, "river").expect("a market");
    for o in sim.organisms.iter_mut() {
        (o.x, o.y) = (square[0] as f32, square[1] as f32);
    }
    sim.organisms[0].belongings.set_food(6);
    sim.organisms[1].belongings.set_wealth(3);
    sim.organisms[2].belongings.set_wealth(3);
    crate::sim::beat::set_span(256);
    // Ticks 769 to 1024 hold the ends of two market days, at 779 and 1019.
    sim.tick_count = 1024;
    tick_market_crowds(&mut sim);
    // Ticks 952 to 1207 hold the start of two, at 960 and 1200.
    sim.tick_count = 1207;
    run(&mut sim, market_days);
    crate::sim::beat::set_span(1);
    assert_eq!(
        (
            sim.organisms[1].belongings.food(),
            sim.organisms[2].belongings.food()
        ),
        (1, 1)
    );
    let sold: Vec<u64> = sim.economy.trades.iter().map(|t| t.tick).collect();
    assert_eq!(sold, [779, 1019]);
    assert_eq!(sim.economy.trade_income["river"], 2);
}
