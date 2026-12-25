use super::*;
use crate::sim::adapters::economy::run;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

#[test]
fn local_shortage_and_restock_change_prices_without_duplicate_purchases() {
    let mut sim = Simulation::new(72);
    sim.organisms.truncate(5);
    assert_eq!(sim.organisms.len(), 5);
    sim.tribes.enter_era("shop".into(), Era::Bronze);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.age = 1000;
        o.lineage_id = "shop".into();
        o.knowledge.discoveries_mut().insert("barter".to_string());
        o.x = 10.;
        o.y = 10.;
        o.belongings.set_wealth(10);
        o.belongings.set_food(if i == 0 { 4 } else { 0 });
        o.belongings.set_water(0);
        o.belongings.set_wood(0);
        o.belongings.set_stone(0);
        o.belongings.tools_mut().clear();
    }
    run(&mut sim, |e, w| run_currency_trade(e, w, 100));
    assert_eq!(sim.economy.trades.back().unwrap().price, 3);
    assert_eq!(sim.organisms[1].belongings.wealth(), 7);
    for o in sim.organisms.iter_mut().skip(2) {
        o.belongings.set_food(3);
    }
    run(&mut sim, |e, w| run_currency_trade(e, w, 200));
    assert_eq!(sim.economy.trades.len(), 2);
    assert_eq!(sim.economy.trades.back().unwrap().price, 1);
    assert_eq!(sim.organisms[1].belongings.food(), 2);
    assert_eq!(
        sim.organisms.iter().map(|o| o.belongings.wealth()).sum::<u32>(),
        50
    );
    assert_eq!(sim.organisms.iter().map(|o| o.belongings.food()).sum::<u8>(), 13);
}

#[test]
fn trade_cells_hold_everyone_within_reach_once_and_in_order() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 4000) as f32 / 37.0 - 20.0
    };
    let mut spots: Vec<(f32, f32)> = (0..400).map(|_| (next(), next())).collect();
    spots[5] = (f32::NAN, 3.0);
    spots[9] = (2.0, f32::INFINITY);
    let cells = TradeCells::of(spots.iter().copied());
    let mut near = Vec::new();
    for (i, &(x, y)) in spots.iter().enumerate() {
        cells.near(x, y, &mut near);
        assert!(near.windows(2).all(|w| w[0] < w[1]), "{i} sorted and unique");
        for (j, &(bx, by)) in spots.iter().enumerate() {
            let d = (x - bx).abs() + (y - by).abs();
            if d <= BARTER_RADIUS || d.is_nan() {
                assert!(near.contains(&j), "{i} reaches {j}");
            }
        }
    }
}
fn street_market() -> Simulation {
    let mut sim = Simulation::new(72);
    sim.organisms.truncate(3);
    sim.tribes.enter_era("shop".into(), Era::Bronze);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.age = 1500;
        o.max_age = 3000;
        o.lineage_id = "shop".into();
        o.knowledge.discoveries_mut().insert("barter".to_string());
        o.x = 10. + i as f32;
        o.y = 10.;
        o.belongings.set_wealth(10);
        o.belongings.set_food(if i < 2 { 4 } else { 0 });
        o.belongings.set_water(0);
        o.belongings.set_stone(0);
        o.belongings.set_wood(0);
        o.belongings.tools_mut().clear();
    }
    sim
}
#[test]
fn same_price_goes_to_the_closer_seller() {
    let mut s = street_market();
    run(&mut s, |e, w| run_currency_trade(e, w, 220));
    assert_eq!(s.economy.trades.len(), 1);
    assert_eq!(s.organisms[0].belongings.food(), 4);
    assert_eq!(s.organisms[1].belongings.food(), 3);
    assert_eq!(s.organisms[2].belongings.food(), 1);
    assert_eq!(s.organisms.iter().map(|o| o.belongings.wealth()).sum::<u32>(), 30);
}
#[test]
fn providers_save_for_tomorrow_before_buying_materials() {
    let mut s = street_market();
    for o in &mut s.organisms {
        o.belongings.set_food(2);
        o.belongings.set_water(2);
        o.belongings.set_wood(3);
    }
    let prices = PriceTable::for_age(Age::Bronze);
    s.organisms[2].aspiration = "provider".into();
    s.organisms[2].belongings.set_wood(0);
    s.organisms[2].belongings.set_wealth(prices.wood);
    run(&mut s, |e, w| run_currency_trade(e, w, 220));
    assert!(s.economy.trades.is_empty());
    s.organisms[2].belongings.set_food(3);
    s.organisms[2].belongings.set_water(3);
    run(&mut s, |e, w| run_currency_trade(e, w, 440));
    assert_eq!(s.organisms[2].belongings.wood(), 1);
}
#[test]
fn empty_pantry_protects_the_last_coins() {
    let mut s = street_market();
    for o in &mut s.organisms {
        o.belongings.set_food(0);
        o.belongings.set_wood(3);
    }
    s.organisms[2].belongings.set_wood(0);
    s.organisms[2]
        .belongings
        .set_wealth(PriceTable::for_age(Age::Bronze).wood);
    run(&mut s, |e, w| run_currency_trade(e, w, 220));
    assert!(s.economy.trades.is_empty());
    s.organisms[2].belongings.set_food(2);
    s.organisms[2].belongings.set_water(2);
    run(&mut s, |e, w| run_currency_trade(e, w, 440));
    assert_eq!(s.organisms[2].belongings.wood(), 1);
}
#[test]
fn water_finds_a_buyer_when_everyone_has_food() {
    let mut s = street_market();
    s.organisms[2].belongings.set_food(2);
    s.organisms[1].belongings.set_water(2);
    s.organisms[0].belongings.set_water(4);
    run(&mut s, |e, w| run_currency_trade(e, w, 220));
    assert_eq!(s.organisms[2].belongings.water(), 1);
    assert_eq!(s.organisms[0].belongings.water(), 3);
    assert_eq!(s.organisms[0].belongings.food(), 4);
    assert_eq!(s.economy.trades.len(), 1);
}
