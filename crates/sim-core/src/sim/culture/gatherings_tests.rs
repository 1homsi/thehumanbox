use crate::sim::settlements::buildings::BuildingKind as BK;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;

use super::*;
use crate::world::tiles::Tile;

/// A tribe of the first four people, living at (100, 100) on open grass with a campfire at (106, 100).
fn tribe() -> Simulation {
    tribe_of(4)
}
fn tribe_of(size: usize) -> Simulation {
    let mut sim = Simulation::new(81);
    sim.organisms.truncate(size);
    grass_patch(&mut sim.grid, 85..=120, 85..=115);
    sim.grid.set(106, 100, Tile::Campfire);
    sim.tribes.settle("clan".into(), [100, 100, 0]);
    for o in sim.organisms.iter_mut() {
        o.alive = true;
        o.lineage_id = "clan".into();
        o.energy = 0.9;
        o.hydration = 0.9;
        o.health = 0.9;
        o.age = 2000;
        o.max_age = 4000;
        o.journey = None;
        o.wander_target = None;
    }
    sim
}

/// The first tick of an evening, on day three.
fn dusk_tick() -> u64 {
    3 * DAY_LENGTH + DAY_LENGTH * 7 / 10
}

#[test]
fn winter_guests_need_a_packed_meal_and_time_to_arrive() {
    let mut s = tribe();
    s.settlements.buildings_mut().clear();
    s.tick_count = 10 * DAY_LENGTH + DAY_LENGTH * 7 / 10;
    assert_eq!(s.season(), "scarcity");
    for o in &mut s.organisms {
        o.x = 96.;
        o.y = 100.;
        o.belongings.set_food(0);
        o.belongings.tools_mut().clear();
        o.traits.social_tendency = 1.;
        o.loneliness = 1.;
        o.intent = None;
        o.sickness.set_infection(0.);
        o.fear_level = 0.;
    }
    s.organisms[1].belongings.set_food(1);
    s.organisms[2]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    s.organisms[3].belongings.set_food(1);
    s.organisms[3].nursing_until = s.tick_count + 100;
    s.tick_evening_gatherings();
    assert!(s.organisms[0].wander_target.is_none());
    assert!(s.organisms[1].wander_target.is_some());
    assert!(s.organisms[2].wander_target.is_some());
    assert!(s.organisms[3].wander_target.is_none());
    s.organisms[1].wander_target = None;
    s.tick_count += EVENING_TICKS - 1;
    s.tick_evening_gatherings();
    assert!(s.organisms[1].wander_target.is_none());
}

#[test]
fn supper_requires_service_and_bread_then_match_night_moves_the_crowd() {
    use crate::sim::settlements::buildings::Building;
    let mut sim = tribe();
    sim.settlements.buildings_mut().clear();
    for (i, kind) in [BK::Restaurant, BK::Bakery, BK::Stadium].into_iter().enumerate() {
        let mut b = Building::new(
            i as u32 + 1,
            kind,
            100 + i as i32 * 4,
            100,
            Some("clan".into()),
            0,
        );
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    sim.settlements.buildings_mut()[1].stock = 3;
    for o in &mut sim.organisms {
        o.x = 100.;
        o.y = 100.;
        o.belongings.set_wealth(2);
        o.energy = 0.6;
    }
    sim.organisms[0].belongings.set_specialty(Some("baker".into()));
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    assert_eq!(sim.settlements.buildings()[1].stock, 3);
    sim.tick_count += EVENING_TICKS / 2;
    sim.tick_evening_gatherings();
    assert_eq!(sim.settlements.buildings()[1].stock, 2);
    assert_eq!(sim.organisms[0].belongings.wealth(), 4);
    assert_eq!(sim.organisms[1].belongings.wealth(), 0);
    assert!(sim.organisms[1].energy > 0.7);
    sim.tick_count = dusk_tick() + DAY_LENGTH;
    sim.tick_evening_gatherings();
    assert_eq!(sim.culture.evening_places["clan"], (108, 100));
    sim.settlements.buildings_mut()[2].damage = 0.8;
    assert_eq!(
        sim.evening_place("clan", (100, 100), sim.tick_count),
        Some((100, 100))
    );
}

#[test]
fn neighborhood_supper_closes_and_recovers_without_spending_emergency_bread() {
    use crate::sim::settlements::buildings::Building;
    let mut sim = tribe();
    sim.settlements.buildings_mut().clear();
    for (id, kind) in [BK::Cafe, BK::Bakery, BK::Restaurant].into_iter().enumerate() {
        let mut b = Building::new(
            id as u32 + 1,
            kind,
            100 + id as i32 * 12,
            100,
            Some("clan".into()),
            0,
        );
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.x = if i < 2 { 100. } else { 124. };
        o.y = 100.;
        o.belongings
            .set_specialty(if i % 2 == 0 { Some("baker".into()) } else { None });
        o.energy = 0.6;
        o.belongings.set_wealth(2);
    }
    sim.settlements.buildings_mut()[1].stock = 2;
    for day in 0..3 {
        sim.tick_count = dusk_tick() + day * DAY_LENGTH + EVENING_TICKS / 2;
        sim.tick_evening_gatherings();
    }
    assert_eq!(sim.settlements.buildings()[1].stock, 2);
    assert_eq!(
        sim.evening_place("clan", (100, 100), sim.tick_count),
        Some((106, 100))
    );
    assert_eq!(sim.settlements.buildings()[2].unsold_suppers, CLOSE_AFTER);
    assert_eq!(sim.state_json()["buildings"][2]["supper_closed"], true);
    sim.settlements.buildings_mut()[1].stock = 4;
    sim.organisms[1].belongings.set_wealth(0);
    sim.tick_count += DAY_LENGTH;
    sim.tick_evening_gatherings();
    assert_eq!(sim.settlements.buildings()[0].unsold_suppers, CLOSE_AFTER);
    assert_eq!(sim.settlements.buildings()[2].unsold_suppers, 0);
    assert!(sim.state_json()["buildings"][2].get("supper_closed").is_none());
    assert_eq!(sim.organisms[2].belongings.wealth(), 3);
    assert_eq!(sim.organisms[3].belongings.wealth(), 1);
    assert_eq!(sim.settlements.buildings()[1].stock, 3);
}

#[test]
fn the_evening_place_is_the_campfire_when_there_is_no_tavern() {
    let sim = tribe();
    assert_eq!(
        sim.evening_place("clan", (100, 100), sim.tick_count),
        Some((106, 100))
    );
    assert_eq!(sim.evening_place("clan", (60, 100), sim.tick_count), None);
}

#[test]
fn lonely_and_sociable_people_seek_company_while_the_sick_rest() {
    let mut sim = tribe();
    for o in sim.organisms.iter_mut() {
        o.x = 94.0;
        o.y = 100.0;
    }
    for o in sim.organisms.iter_mut() {
        o.traits.social_tendency = 0.;
        o.loneliness = 0.;
    }
    for i in [0, 1] {
        sim.organisms[i].traits.social_tendency = 1.;
        sim.organisms[i].loneliness = 1.;
    }
    sim.organisms[1].sickness.set_infection(0.6);
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    let walking = sim.organisms.iter().filter(|o| o.wander_target.is_some()).count();
    assert_eq!(walking, 1);
    assert!(sim.organisms[0].wander_target.is_some());
    for o in sim.organisms.iter().filter(|o| o.wander_target.is_some()) {
        let t = o.wander_target.unwrap();
        assert!(chebyshev(t, (106, 100)) <= 3, "target {t:?} is not at the fire");
    }
}

#[test]
fn the_crowd_at_the_fire_feels_the_company() {
    let mut sim = tribe();
    sim.organisms[1].x = 107.;
    sim.organisms[1].y = 100.;
    sim.organisms[0].x = 106.0;
    sim.organisms[0].y = 100.0;
    sim.organisms[0].loneliness = 0.5;
    let joy_before = sim.organisms[0].joy_ticks;
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    assert!(sim.organisms[0].joy_ticks > joy_before);
    assert!(sim.organisms[0].loneliness < 0.5);
}

#[test]
fn solitude_and_rivalry_cannot_be_mistaken_for_company() {
    let mut sim = tribe_of(2);
    sim.organisms[0].x = 106.;
    sim.organisms[0].y = 100.;
    sim.organisms[0].loneliness = 0.7;
    sim.organisms[1].x = 115.;
    sim.organisms[1].y = 100.;
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    assert_eq!(sim.organisms[0].loneliness, 0.7);
    sim.organisms[1].x = 106.;
    let id = sim.organisms[0].id.to_string();
    sim.organisms[1].org_trust.insert(id, -0.9);
    sim.tick_count += 15;
    sim.tick_evening_gatherings();
    assert_eq!(sim.organisms[0].loneliness, 0.7);
}

#[test]
fn regulars_form_friendships_and_comfort_one_another() {
    let mut sim = tribe_of(2);
    for o in sim.organisms.iter_mut() {
        o.x = 106.;
        o.y = 100.;
    }
    let id = sim.organisms[1].id.to_string();
    sim.organisms[0].org_trust.insert(id.clone(), 0.51);
    sim.organisms[1].grief_ticks = 60;
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    assert!(!sim.organisms[0].friends.contains_key(&id));
    sim.tick_count += EVENING_TICKS / 2;
    sim.tick_evening_gatherings();
    assert!(sim.organisms[0].friends.contains_key(&id));
    assert!(sim.organisms[1].grief_ticks < 60);
}

#[test]
fn company_requires_a_present_neighbor_and_ends_when_they_leave() {
    let mut sim = tribe();
    for o in &mut sim.organisms {
        o.x = 106.;
        o.y = 100.;
        o.loneliness = 0.5;
        o.joy_ticks = 0;
        o.comfort = 0.;
    }
    sim.organisms[1].alive = false;
    sim.organisms[2].x = 112.;
    sim.organisms[3].water_ticks = 3;
    sim.tick_count = dusk_tick();
    sim.tick_evening_gatherings();
    assert_eq!(sim.organisms[0].loneliness, 0.5);
    assert_eq!(sim.organisms[0].joy_ticks, 0);
    sim.organisms[2].x = 108.;
    sim.tick_count += 1;
    sim.tick_evening_gatherings();
    // Company adds comfort each tick. Joy requires a conversation
    // on the separate 15-tick schedule.
    assert_eq!(sim.organisms[0].comfort, 0.001);
    assert_eq!(sim.organisms[2].comfort, 0.001);
    assert_eq!(sim.organisms[3].comfort, 0.);
    assert_eq!(sim.organisms[0].joy_ticks, 0);
    sim.organisms[2].x = 115.;
    sim.tick_count += 1;
    sim.tick_evening_gatherings();
    assert_eq!(sim.organisms[0].comfort, 0.001);
    // Another family can join at the very same spot. More people do
    // not multiply the per-tick benefit.
    sim.organisms[2].lineage_id = "visitors".into();
    sim.culture.evening_places.insert("visitors".into(), (106, 100));
    sim.organisms[2].x = 106.;
    sim.organisms[3].water_ticks = 0;
    sim.tick_count += 1;
    sim.tick_evening_gatherings();
    assert_eq!(sim.organisms[0].comfort, 0.002);
    assert_eq!(sim.organisms[2].comfort, 0.002);
    assert_eq!(sim.organisms[3].comfort, 0.001);
}

#[test]
fn nothing_happens_during_the_day() {
    let mut sim = tribe();
    for o in sim.organisms.iter_mut() {
        o.x = 100.0;
        o.y = 100.0;
    }
    sim.tick_count = 3 * DAY_LENGTH + 10;
    sim.tick_evening_gatherings();
    assert!(sim.organisms.iter().all(|o| o.wander_target.is_none()));
}
fn cafe() -> Simulation {
    use crate::sim::settlements::buildings::Building;
    let mut s = tribe();
    s.settlements.buildings_mut().clear();
    for (i, k) in [BK::Cafe, BK::Bakery].into_iter().enumerate() {
        let mut b = Building::new(i as u32 + 1, k, 100 + i as i32 * 6, 100, Some("clan".into()), 0);
        b.condition = 1.;
        s.settlements.buildings_mut().push(b);
    }
    s.settlements.buildings_mut()[1].stock = 6;
    for o in &mut s.organisms {
        o.x = 100.;
        o.y = 100.;
        o.belongings.set_wealth(0);
        o.belongings.set_specialty(None);
        o.partner_id = None;
    }
    s.organisms[0].belongings.set_specialty(Some("baker".into()));
    s
}
#[test]
fn family_pays_from_surplus() {
    let mut s = cafe();
    s.organisms[1].belongings.set_wealth(2);
    for i in 2..4 {
        s.organisms[i].age = 800;
        s.organisms[i].parent_id = s.organisms[1].id.to_string();
        s.organisms[i].energy = 0.5;
    }
    s.supper();
    assert_eq!(s.organisms[1].belongings.wealth(), 1);
    assert_eq!(s.organisms[0].belongings.wealth(), 1);
    assert_eq!(s.settlements.buildings()[1].stock, 5);
    assert!(s.organisms[2].energy > 0.6);
    assert_eq!(s.organisms[3].energy, 0.5);
}
#[test]
fn closer_staffed_counter_wins_once() {
    let mut s = cafe();
    let mut shop = s.settlements.buildings()[0].clone();
    shop.x = 104;
    shop.id = 3;
    s.settlements.buildings_mut().push(shop);
    s.organisms[1].belongings.set_specialty(Some("baker".into()));
    s.organisms[1].x = 104.;
    s.organisms[2].belongings.set_wealth(2);
    s.organisms[2].energy = 0.5;
    s.organisms[2].x = 103.;
    s.supper();
    assert_eq!(s.organisms[0].belongings.wealth(), 0);
    assert_eq!(s.organisms[1].belongings.wealth(), 1);
    assert_eq!(s.organisms[2].belongings.wealth(), 1);
    assert_eq!(s.settlements.buildings()[1].stock, 5);
}
#[test]
fn unsold_meals_prompt_price_cuts() {
    let mut s = cafe();
    s.settlements.buildings_mut()[0].kind = BK::Restaurant;
    for i in 1..3 {
        s.organisms[i].energy = 0.5;
        s.organisms[i].belongings.set_wealth(1);
    }
    s.supper();
    assert_eq!(s.settlements.buildings()[1].stock, 6);
    s.supper();
    assert_eq!(s.settlements.buildings()[1].stock, 4);
    assert_eq!(s.organisms[0].belongings.wealth(), 2);
    assert_eq!(s.economy.markets()["clan"].receipts, 2);
}
#[test]
fn public_supper_uses_one_budgeted_coin_only_after_a_sale() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    let mut s = cafe();
    let mut g = Government::new("clan".into(), GovernmentKind::Republic, 1);
    g.laws.push(Law {
        kind: LawKind::SafetyNet,
        enacted_tick: 1,
    });
    g.treasury = 6;
    s.tribes.establish("clan".into(), g);
    s.economy.market_mut("clan").recession = true;
    for i in 1..3 {
        s.organisms[i].energy = 0.3;
    }
    s.settlements.buildings_mut()[1].stock = 2;
    s.supper();
    assert_eq!(s.tribes.governments()["clan"].treasury, 6);
    s.settlements.buildings_mut()[1].stock = 5;
    s.supper();
    assert_eq!(s.tribes.governments()["clan"].treasury, 5);
    assert_eq!(s.organisms[0].belongings.wealth(), 1);
    assert_eq!(s.settlements.buildings()[1].stock, 4);
}
#[test]
fn providers_open_stands_and_restart_closed_kitchens_with_real_stock() {
    for kind in [BK::MarketStall, BK::Restaurant] {
        let mut s = cafe();
        s.settlements.buildings_mut()[0].kind = kind;
        if kind == BK::Restaurant {
            s.settlements.buildings_mut()[0].unsold_suppers = CLOSE_AFTER;
        }
        s.settlements.buildings_mut()[1].stock = 0;
        for o in &mut s.organisms {
            o.belongings.set_specialty(None);
            o.belongings.set_food(3);
            o.fear_level = 0.;
            o.sickness.set_infection(0.);
            o.aspiration.clear();
        }
        s.organisms[2].aspiration = "provider".into();
        s.organisms[3].energy = 0.4;
        s.organisms[3].belongings.set_food(0);
        s.supper();
        assert_eq!(s.organisms[2].belongings.specialty(), None);
        s.organisms[3].belongings.set_wealth(1);
        s.supper();
        assert_eq!(s.organisms[2].belongings.wealth(), 1);
        let job = if kind == BK::Restaurant {
            "baker"
        } else {
            "merchant"
        };
        assert_eq!(s.organisms[2].belongings.specialty(), Some(job));
        assert_eq!(s.organisms[2].belongings.food(), 2);
        assert_eq!(s.organisms[3].belongings.wealth(), 0);
        assert_eq!(s.economy.markets()["clan"].receipts, 1);
        assert_eq!(s.settlements.buildings()[0].unsold_suppers, 0);
    }
}

#[test]
fn paid_trial_needs_a_real_sale() {
    let mut s = cafe();
    let o = &mut s.organisms[0];
    o.belongings.set_specialty(None);
    o.aspiration.clear();
    o.sickness.set_infection(0.);
    o.fear_level = 0.;
    s.organisms[1].energy = 0.5;
    s.organisms[1].belongings.set_wealth(1);
    s.settlements.buildings_mut()[1].stock = 2;
    s.supper();
    assert_eq!(s.organisms[0].belongings.specialty(), None);
    s.settlements.buildings_mut()[1].stock = 3;
    s.supper();
    assert_eq!(s.organisms[0].belongings.specialty(), Some("baker"));
    assert_eq!(s.organisms[0].belongings.wealth(), 1);
}
#[test]
fn displaced_server_can_find_work_again() {
    for local in [false, true] {
        let mut s = cafe();
        s.organisms[0].aspiration.clear();
        s.organisms[0].sickness.set_infection(0.);
        s.organisms[0].fear_level = 0.;
        if !local {
            s.settlements.buildings_mut()[1].x = 130;
        }
        for _ in 0..3 {
            s.supper();
        }
        assert_eq!(s.organisms[0].belongings.specialty().is_some(), local);
        s.organisms[1].energy = 0.5;
        s.organisms[1].belongings.set_wealth(1);
        s.supper();
        assert_eq!(s.organisms[0].belongings.specialty(), Some("baker"));
        assert_eq!(s.settlements.buildings()[0].unsold_suppers, 0);
    }
}
#[test]
fn travel_is_not_a_paid_shift() {
    let mut s = cafe();
    s.tick_count = dusk_tick();
    for o in &mut s.organisms {
        o.aspiration = "wanderer".into();
    }
    let o = &mut s.organisms[0];
    o.belongings.set_specialty(None);
    o.x = 91.;
    o.aspiration.clear();
    o.sickness.set_infection(0.);
    o.fear_level = 0.;
    o.intent = None;
    s.tick_evening_gatherings();
    assert_eq!(s.organisms[0].wander_target, Some((100, 101)));
    assert_eq!(s.organisms[0].belongings.specialty(), None);
    assert_eq!(s.organisms[0].belongings.wealth(), 0);
}

#[test]
fn demand_shock_and_recovery_survive_a_reload() {
    use crate::sim::adapters::economy::close_day;
    let mut sim = tribe_of(12);
    *sim.settlements.buildings_mut() = std::mem::take(cafe().settlements.buildings_mut());
    sim.settlements.buildings_mut()[1].x = 130;
    for o in &mut sim.organisms {
        o.x = 100.;
        o.y = 100.;
        o.belongings.set_wealth(8);
        o.belongings.set_specialty(None);
        o.partner_id = None;
        o.aspiration.clear();
        o.sickness.set_infection(0.);
        o.fear_level = 0.;
        o.shift = None;
        o.work = None;
    }
    sim.organisms[0].belongings.set_specialty(Some("baker".into()));
    let savings = |s: &Simulation| s.organisms.iter().map(|o| o.belongings.wealth()).sum::<u32>();
    let initial = savings(&sim);
    let evening = |s: &mut Simulation, customers: bool| {
        s.tick_count += DAY_LENGTH;
        s.settlements.buildings_mut()[1].stock = 6;
        for o in &mut s.organisms[1..3] {
            o.energy = if customers { 0.5 } else { 0.9 };
        }
        s.supper();
        close_day(s);
    };
    close_day(&mut sim);
    for _ in 0..3 {
        evening(&mut sim, true);
    }
    assert_eq!(sim.organisms[0].belongings.wealth(), 14);
    for _ in 0..3 {
        evening(&mut sim, false);
    }
    assert!(sim.economy.markets()["clan"].recession);
    assert_eq!(sim.economy.markets()["clan"].sales, [0, 2, 2, 2, 0, 0, 0]);
    assert!(sim.organisms[0].belongings.specialty().is_none());
    let mut sim = Simulation::from_save(81, sim.to_save_state());
    assert!(sim.economy.markets()["clan"].recession);
    assert_eq!(sim.settlements.buildings()[0].unsold_suppers, CLOSE_AFTER);
    for _ in 0..3 {
        evening(&mut sim, true);
    }
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("baker"));
    assert_eq!(sim.economy.markets()["clan"].rebound, 1);
    assert!(sim.economy.markets()["clan"].recession);
    evening(&mut sim, true);
    assert!(!sim.economy.markets()["clan"].recession);
    assert_eq!(savings(&sim), initial);
}

/// An evening at `stride` for a guest `away` tiles from the cafe: rounds of talk, introductions and suppers.
fn evening_of(stride: u64, start: u64, away: f32) -> (u32, u32, u32) {
    use crate::sim::settlements::buildings::Building;
    let mut sim = tribe();
    sim.settlements.buildings_mut().clear();
    for (i, kind) in [BK::Cafe, BK::Bakery].into_iter().enumerate() {
        let mut b = Building::new(
            i as u32 + 1,
            kind,
            100 + i as i32 * 4,
            100,
            Some("clan".into()),
            0,
        );
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    sim.settlements.buildings_mut()[1].stock = 12;
    for o in &mut sim.organisms {
        (o.x, o.y) = (100., 100.);
        o.joy_ticks = 0;
        o.belongings.set_wealth(9);
    }
    // The cook lives a short walk away and has to be called.
    sim.organisms[0].belongings.set_specialty(Some("baker".into()));
    sim.organisms[0].x = if stride == 1 { 100. } else { 110. };
    // Neighbours at the other tables, so the guest has company wherever they sit down.
    sim.organisms.truncate(5);
    for (o, (x, y)) in sim.organisms[2..]
        .iter_mut()
        .zip([(98., 98.), (101., 98.), (98., 101.)])
    {
        (o.x, o.y) = (x, y);
    }
    sim.organisms[1].energy = if away > 0. { 0.7 } else { 0.6 };
    sim.organisms[1].x -= away;
    sim.organisms[1].traits.social_tendency = 1.;
    crate::sim::beat::set_span(stride);
    sim.tick_count = start;
    for _ in 0..DAY_LENGTH / stride {
        sim.tick_count += stride;
        sim.tick_evening_gatherings();
        if let Some(target) = sim.organisms[1].wander_target.filter(|_| stride == 1) {
            sim.walk_within_call(1, target, 1);
        }
    }
    crate::sim::beat::set_span(1);
    let trust = sim.organisms[1].org_trust.values().sum::<f32>();
    (
        sim.organisms[1].joy_ticks / 45,
        (trust / 0.06).round() as u32,
        12 - sim.settlements.buildings()[1].stock,
    )
}

#[test]
fn an_evening_seats_introduces_and_feeds_people_at_any_stride() {
    let day = 3 * DAY_LENGTH;
    // Someone who has to walk over misses the first round, and is there for supper.
    for (away, evening) in [(0., (6, 1, 1)), (10., (5, 1, 1))] {
        assert_eq!(evening_of(1, day, away), evening, "{away} away");
        // Starts whose calls take in the whole evening at once, and split it before and after supper.
        for start in [day + 260, day + 200, day + 220, day + 170, day + 164, day] {
            assert_eq!(evening_of(256, start, away), evening, "from {start}, {away} away");
        }
    }
}

#[test]
fn a_raced_call_that_runs_into_the_next_day_keeps_match_night_at_the_stadium() {
    use crate::sim::settlements::buildings::Building;
    let mut sim = tribe();
    sim.settlements.buildings_mut().clear();
    for (i, kind) in [BK::Restaurant, BK::Stadium].into_iter().enumerate() {
        let mut b = Building::new(
            i as u32 + 1,
            kind,
            100 + i as i32 * 8,
            100,
            Some("clan".into()),
            0,
        );
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    // Dusk falls at 2820, on the fifth day; the call ends on the sixth.
    sim.tick_count = 3072;
    crate::sim::beat::set_span(256);
    sim.tick_evening_gatherings();
    crate::sim::beat::set_span(1);
    assert_eq!(sim.culture.evening_places["clan"], (108, 100));
}

#[test]
fn a_teen_barred_from_work_does_not_serve_supper() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    for banned in [false, true] {
        let mut s = cafe();
        s.organisms[0].age = 1200;
        s.organisms[1].belongings.set_wealth(2);
        s.organisms[1].energy = 0.5;
        for o in &mut s.organisms[1..] {
            o.belongings.set_specialty(Some("smith".into()));
        }
        let mut g = Government::new("clan".into(), GovernmentKind::Republic, 1);
        if banned {
            g.laws.push(Law {
                kind: LawKind::ChildLabour,
                enacted_tick: 1,
            });
        }
        s.tribes.establish("clan".into(), g);
        s.supper();
        assert_eq!(s.organisms[0].belongings.wealth(), u32::from(!banned));
    }
}
