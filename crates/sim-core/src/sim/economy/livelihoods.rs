//! Local labor markets. Take one snapshot per day, independent of frame rate.
use super::ports::{News, Treasury, Worker, Workforce};
use super::Economy;
use std::collections::BTreeMap;

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Market {
    pub recession: bool,
    pub rebound: u8,
    pub normal_sales: u64,
    reference_sales: u64,
    reference_workers: u32,
    previous_workers: u32,
    pub receipts: u64,
    pub sales: [u64; 7],
    pub days: u8,
    pub workers: u32,
    pub seeking: u32,
    pub broke: u32,
    pub grocery_aid: u32,
}

impl Market {
    fn cycle(&mut self, old: &Self) {
        let before = self.sales[1..4].iter().sum::<u64>();
        let recent = self.sales[4..].iter().sum::<u64>();
        if old.recession {
            // Old saves only have normal_sales. Start tracking size at load.
            self.reference_sales = old.reference_sales.max(old.normal_sales);
            self.reference_workers = if old.reference_workers == 0 {
                old.workers.max(1)
            } else {
                old.reference_workers
            };
            self.previous_workers = old.workers;
            // A brief dip in available workers must not unlock recovery.
            let peak = self.workers.max(old.workers).max(old.previous_workers);
            self.normal_sales = self
                .reference_sales
                .saturating_mul(u64::from(peak.min(self.reference_workers)))
                .div_ceil(u64::from(self.reference_workers))
                .max(6);
            if recent * 4 >= self.normal_sales * 3 && self.workers > 0 {
                self.rebound = old.rebound.saturating_add(1);
            }
            self.recession = self.rebound < 2;
        } else if self.days >= 6
            && self.workers >= 8
            && before >= 6
            && recent * 2 <= before
            && (self.seeking * 5 >= self.workers || self.broke * 4 >= self.workers)
        {
            self.recession = true;
            self.normal_sales = before;
            self.reference_sales = before;
            self.reference_workers = self.workers;
            self.previous_workers = self.workers;
        }
    }
}

impl Worker {
    pub(crate) fn seeks_work(&self) -> bool {
        !self.has_trade
            && !self.roams
            && !self.on_shift
            && !self.has_work
            && self.health > 0.4
            && self.infection < 0.5
    }
}

fn support_households(world: &mut impl Workforce) {
    for c in world.couples() {
        if world.coins(c.who) != 0
            || world.energy(c.who) >= 0.5
            || world.coins(c.partner) < 5
            || c.apart > 4.
            || c.homes_apart > 6.
        {
            continue;
        }
        world.take_coins(c.partner, 2);
        world.give_coins(c.who, 2);
        world.think(c.partner, "sharing savings for groceries");
    }
}

impl Economy {
    /// Sales in the tribe's market today.
    pub(crate) fn earn(&mut self, tribe: &str, coins: u64) {
        if let Some(market) = self.labor.get_mut(tribe) {
            market.receipts += coins;
        } else {
            self.labor.entry(tribe.to_string()).or_default().receipts += coins;
        }
    }

    pub(crate) fn in_recession(&self, tribe: &str) -> bool {
        self.labor.get(tribe).is_some_and(|m| m.recession)
    }

    pub(crate) fn markets(&self) -> &BTreeMap<String, Market> {
        &self.labor
    }

    #[cfg(test)]
    pub(crate) fn market_mut(&mut self, tribe: &str) -> &mut Market {
        self.labor.entry(tribe.to_string()).or_default()
    }

    pub(crate) fn close_day(&mut self, world: &mut (impl Workforce + Treasury + News)) {
        support_households(world);
        let mut day = BTreeMap::<String, Market>::new();
        for who in 0..world.count() {
            let Some(worker) = world.worker(who) else {
                continue;
            };
            let jobless = worker.seeks_work();
            if !jobless && !worker.has_trade && !worker.has_work && !worker.on_shift {
                continue;
            }
            let m = day.entry(worker.tribe.to_string()).or_default();
            m.workers += 1;
            m.seeking += u32::from(jobless);
            m.broke += u32::from(world.coins(who) == 0);
        }
        for (tribe, m) in &mut day {
            let Some(old) = self.labor.get(tribe) else {
                continue;
            };
            m.sales = old.sales;
            m.sales.rotate_left(1);
            m.sales[6] = old.receipts;
            m.days = old.days.saturating_add(1).min(7);
            m.cycle(old);
            if old.recession != m.recession {
                let name = world.tribe_name(tribe);
                let story = if m.recession {
                    "entered a recession as local sales fell"
                } else {
                    "recovered as customers returned"
                };
                world.event("economy", &name, &format!("{name} {story}."));
            }
        }
        // Fund the hungriest empty pantry once per market day, after family help.
        // This is a transfer; only a subsequent purchase counts as revenue.
        for (tribe, market) in day.iter_mut().filter(|(_, m)| m.recession && m.broke > 0) {
            if world.treasury(tribe).is_none_or(|coins| coins < 7) {
                continue;
            }
            let neediest = (0..world.count())
                .filter(|&who| {
                    world.food(who) == 0
                        && world.coins(who) == 0
                        && world.worker(who).is_some_and(|w| w.tribe.as_str() == tribe)
                })
                .min_by(|&a, &b| world.energy(a).total_cmp(&world.energy(b)));
            if let Some(who) = neediest {
                world.spend_treasury(tribe, 2);
                world.give_coins(who, 2);
                market.grocery_aid = 2;
                world.think(who, "using town relief for groceries");
            }
        }
        self.labor = day;
    }
}

#[cfg(test)]
mod tests {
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
            o.specialty = None;
            o.lineage_id = "red".into();
            o.wealth = 0;
        }
        s
    }
    #[test]
    fn grocery_relief_targets_one_empty_pantry_and_preserves_reserves() {
        use crate::sim::tribes::government::{Government, GovernmentKind};
        let mut s = town();
        for o in &mut s.organisms {
            o.energy = 0.9;
            o.inv_food = 0;
        }
        s.organisms[2].energy = 0.7;
        s.organisms[3].energy = 0.1;
        s.organisms[3].inv_food = 1;
        let mut gov = Government::new("red".into(), GovernmentKind::Republic, 1);
        gov.treasury = 7;
        s.tribes.governments.insert("red".into(), gov);
        close_day(&mut s);
        assert_eq!(s.tribes.governments["red"].treasury, 7);
        s.economy.market_mut("red").recession = true;
        close_day(&mut s);
        assert_eq!(s.organisms[2].wealth, 2);
        assert_eq!(s.economy.markets()["red"].grocery_aid, 2);
        close_day(&mut s);
        assert_eq!(s.tribes.governments["red"].treasury, 5);
        assert_eq!(s.organisms.iter().map(|o| o.wealth).sum::<u32>(), 2);
        assert_eq!(s.economy.markets()["red"].sales, [0; 7]);
        assert_eq!(s.economy.markets()["red"].grocery_aid, 0);
    }
    #[test]
    fn workers_exclude_children_retirees_and_voluntary_roamers() {
        let mut s = town();
        s.organisms[0].aspiration = "wanderer".into();
        s.organisms[1].age = 50;
        s.organisms[2].age = 9500;
        s.organisms[3].specialty = Some("builder".into());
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
        s.organisms[1].wealth = 5;
        s.organisms[1].x = 70.;
        close_day(&mut s);
        assert_eq!(s.organisms[0].wealth, 0);
        s.organisms[1].x = 50.;
        close_day(&mut s);
        close_day(&mut s);
        assert_eq!((s.organisms[0].wealth, s.organisms[1].wealth), (2, 3));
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
}
