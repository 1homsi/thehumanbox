use super::*;
use crate::sim::adapters::economy::close_day;
use crate::sim::simulation::Simulation;
pub(crate) fn town() -> Simulation {
    let mut s = Simulation::new(42);
    s.organisms.truncate(12);
    for o in &mut s.organisms {
        o.alive = true;
        o.age = 5000;
        o.max_age = 10000;
        o.health = 1.;
        o.sickness.set_infection(0.);
        o.aspiration = "".into();
        o.belongings.set_specialty(None);
        o.lineage_id = "red".into();
        o.belongings.set_wealth(0);
    }
    s
}
#[test]
fn grocery_relief_targets_one_empty_pantry_and_preserves_reserves() {
    use crate::sim::tribes::government::{Government, GovernmentKind};
    let mut s = town();
    for o in &mut s.organisms {
        o.energy = 0.9;
        o.belongings.set_food(0);
    }
    s.organisms[2].energy = 0.7;
    s.organisms[3].energy = 0.1;
    s.organisms[3].belongings.set_food(1);
    let mut gov = Government::new("red".into(), GovernmentKind::Republic, 1);
    gov.treasury = 7;
    s.tribes.establish("red".into(), gov);
    close_day(&mut s);
    assert_eq!(s.tribes.governments()["red"].treasury, 7);
    s.economy.market_mut("red").recession = true;
    close_day(&mut s);
    assert_eq!(s.organisms[2].belongings.wealth(), 2);
    assert_eq!(s.economy.markets()["red"].grocery_aid, 2);
    close_day(&mut s);
    assert_eq!(s.tribes.governments()["red"].treasury, 5);
    assert_eq!(s.organisms.iter().map(|o| o.belongings.wealth()).sum::<u32>(), 2);
    assert_eq!(s.economy.markets()["red"].sales, [0; 7]);
    assert_eq!(s.economy.markets()["red"].grocery_aid, 0);
}
#[test]
fn workers_exclude_children_retirees_and_voluntary_roamers() {
    let mut s = town();
    s.organisms[0].aspiration = "wanderer".into();
    s.organisms[1].age = 50;
    s.organisms[2].age = 9500;
    s.organisms[3].belongings.set_specialty(Some("builder".into()));
    close_day(&mut s);
    assert_eq!(s.economy.markets()["red"].workers, 9);
    assert_eq!(s.economy.markets()["red"].seeking, 8);
}
#[test]
fn daily_sales_are_not_counted_twice() {
    let mut s = town();
    close_day(&mut s);
    s.economy.market_mut("red").receipts = 12;
    close_day(&mut s);
    close_day(&mut s);
    assert_eq!(s.economy.markets()["red"].sales, [0, 0, 0, 0, 0, 12, 0]);
}
#[test]
fn slump_needs_stress_and_recovery_needs_two_readings() {
    let mut s = town();
    close_day(&mut s);
    for revenue in [6, 6, 6, 0, 0, 0, 6, 6, 6] {
        s.economy.market_mut("red").receipts = revenue;
        close_day(&mut s);
    }
    assert!(s.economy.markets()["red"].recession);
    s.economy.market_mut("red").receipts = 6;
    close_day(&mut s);
    assert!(!s.economy.markets()["red"].recession);
}
#[test]
fn household_support_requires_reciprocal_partners_at_home() {
    let mut s = town();
    for i in 0..2 {
        s.organisms[i].partner_id = Some(s.organisms[1 - i].id.to_string());
        let o = &mut s.organisms[i];
        o.home_x = 50.;
        o.home_y = 50.;
        o.y = 50.;
        o.x = 50.;
        o.energy = 0.4;
    }
    s.organisms[1].belongings.set_wealth(5);
    s.organisms[1].x = 70.;
    close_day(&mut s);
    assert_eq!(s.organisms[0].belongings.wealth(), 0);
    s.organisms[1].x = 50.;
    close_day(&mut s);
    close_day(&mut s);
    assert_eq!(
        (
            s.organisms[0].belongings.wealth(),
            s.organisms[1].belongings.wealth()
        ),
        (2, 3)
    );
}

#[test]
fn smaller_towns_still_need_sustained_trade() {
    let mut market: Market =
        serde_json::from_str(r#"{"workers":8,"normal_sales":41,"recession":true}"#).unwrap();
    let next = |old: &Market, workers, sales| {
        let mut day = Market {
            workers,
            sales,
            ..Market::default()
        };
        day.cycle(old);
        day
    };
    let sales = [0, 0, 0, 0, 3, 7, 6];
    for _ in 0..2 {
        market = next(&market, 3, sales);
        assert_eq!(market.normal_sales, 41);
    }
    market = next(&market, 3, [0; 7]);
    assert_eq!(market.normal_sales, 16);
    assert_eq!(market.rebound, 0);
    market = next(&market, 3, sales);
    assert_eq!(market.rebound, 1);
    assert!(market.recession);
    let restored = next(&market, 8, sales);
    assert_eq!(restored.normal_sales, 41);
    assert_eq!(restored.rebound, 0);
    assert!(!next(&market, 3, sales).recession);
}
