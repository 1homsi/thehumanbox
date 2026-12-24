//! Local labor markets. Take one snapshot per day, independent of frame rate.
use crate::organism::organism::Organism;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;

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

pub fn seeking(o: &Organism) -> bool {
    o.alive
        && o.age_stage() == AgeStage::Adult
        && o.specialty.is_none()
        && o.aspiration != "wanderer"
        && o.shift.is_none()
        && o.work.is_none()
        && o.health > 0.4
        && o.sickness.infection() < 0.5
}

fn support_households(sim: &mut Simulation) {
    let mut ids = crate::hashing::FxHashMap::default();
    for (i, o) in sim.organisms.iter().enumerate() {
        if o.alive && o.partner_id.is_some() && o.age_stage() == AgeStage::Adult {
            ids.insert(o.id.as_str(), i);
        }
    }
    for i in 0..sim.organisms.len() {
        let o = &sim.organisms[i];
        if !o.alive || o.wealth != 0 || o.energy >= 0.5 || o.age_stage() != AgeStage::Adult {
            continue;
        }
        let Some(&j) = o.partner_id.as_deref().and_then(|id| ids.get(id)) else {
            continue;
        };
        let p = &sim.organisms[j];
        if p.partner_id.as_deref() != Some(o.id.as_str())
            || p.wealth < 5
            || p.lineage_id != o.lineage_id
            || (o.x - p.x).abs() + (o.y - p.y).abs() > 4.
            || (o.home_x - p.home_x).abs() + (o.home_y - p.home_y).abs() > 6.
        {
            continue;
        }
        sim.organisms[j].wealth -= 2;
        sim.organisms[i].wealth += 2;
        sim.organisms[j].think("sharing savings for groceries", sim.tick_count);
    }
}

pub(crate) fn close_day(sim: &mut Simulation) {
    support_households(sim);
    let mut day = std::collections::BTreeMap::<String, Market>::new();
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.age_stage() == AgeStage::Adult)
    {
        let jobless = seeking(o);
        if !jobless && o.specialty.is_none() && o.work.is_none() && o.shift.is_none() {
            continue;
        }
        let m = day.entry(o.lineage_id.to_string()).or_default();
        m.workers += 1;
        m.seeking += u32::from(jobless);
        m.broke += u32::from(o.wealth == 0);
    }
    for (id, m) in &mut day {
        if let Some(old) = sim.economy.labor.get(id) {
            m.sales = old.sales;
            m.sales.rotate_left(1);
            m.sales[6] = old.receipts;
            m.days = old.days.saturating_add(1).min(7);
            m.cycle(old);
            if old.recession != m.recession {
                let name = sim
                    .tribes
                    .lineage_names
                    .get(id.as_str())
                    .map_or(id.as_str(), String::as_str);
                let story = if m.recession {
                    "entered a recession as local sales fell"
                } else {
                    "recovered as customers returned"
                };
                crate::sim::nature::world_events::push_event(
                    &mut sim.events,
                    sim.tick_count,
                    "economy",
                    name,
                    &format!("{name} {story}."),
                );
            }
        }
    }
    // Fund the hungriest empty pantry once per market day, after family help.
    // This is a transfer; only a subsequent purchase counts as revenue.
    for (id, market) in day.iter_mut().filter(|(_, m)| m.recession && m.broke > 0) {
        let Some(gov) = sim.tribes.governments.get_mut(id) else {
            continue;
        };
        if gov.treasury < 7 {
            continue;
        }
        let recipient = sim
            .organisms
            .iter_mut()
            .filter(|o| {
                o.alive
                    && o.lineage_id.as_str() == id.as_str()
                    && o.age_stage() == AgeStage::Adult
                    && o.inv_food == 0
                    && o.wealth == 0
            })
            .min_by(|a, b| a.energy.total_cmp(&b.energy));
        if let Some(o) = recipient {
            gov.treasury -= 2;
            o.wealth = 2;
            market.grocery_aid = 2;
            o.think("using town relief for groceries", sim.tick_count);
        }
    }
    sim.economy.labor = day;
}

#[cfg(test)]
mod tests {
    use super::*;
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
        s.economy.labor.get_mut("red").unwrap().recession = true;
        close_day(&mut s);
        assert_eq!(s.organisms[2].wealth, 2);
        assert_eq!(s.economy.labor["red"].grocery_aid, 2);
        close_day(&mut s);
        assert_eq!(s.tribes.governments["red"].treasury, 5);
        assert_eq!(s.organisms.iter().map(|o| o.wealth).sum::<u32>(), 2);
        assert_eq!(s.economy.labor["red"].sales, [0; 7]);
        assert_eq!(s.economy.labor["red"].grocery_aid, 0);
    }
    #[test]
    fn workers_exclude_children_retirees_and_voluntary_roamers() {
        let mut s = town();
        s.organisms[0].aspiration = "wanderer".into();
        s.organisms[1].age = 50;
        s.organisms[2].age = 9500;
        s.organisms[3].specialty = Some("builder".into());
        close_day(&mut s);
        assert_eq!(s.economy.labor["red"].workers, 9);
        assert_eq!(s.economy.labor["red"].seeking, 8);
    }
    #[test]
    fn daily_sales_are_not_counted_twice() {
        let mut s = town();
        close_day(&mut s);
        s.economy.labor.get_mut("red").unwrap().receipts = 12;
        close_day(&mut s);
        close_day(&mut s);
        assert_eq!(s.economy.labor["red"].sales, [0, 0, 0, 0, 0, 12, 0]);
    }
    #[test]
    fn slump_needs_stress_and_recovery_needs_two_readings() {
        let mut s = town();
        close_day(&mut s);
        for revenue in [6, 6, 6, 0, 0, 0, 6, 6, 6] {
            s.economy.labor.get_mut("red").unwrap().receipts = revenue;
            close_day(&mut s);
        }
        assert!(s.economy.labor["red"].recession);
        s.economy.labor.get_mut("red").unwrap().receipts = 6;
        close_day(&mut s);
        assert!(!s.economy.labor["red"].recession);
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
