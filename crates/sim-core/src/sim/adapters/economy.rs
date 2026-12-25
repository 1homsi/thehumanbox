use crate::intern::Sym;
use crate::organism::organism::{Carried, Organism};
use crate::sim::beat;
use crate::sim::culture::tongues;
use crate::sim::economy::goods::is_land_good;
use crate::sim::economy::ports::*;
use crate::sim::economy::trade_routes;
#[cfg(test)]
use crate::sim::economy::trade_routes::CaravanKind;
use crate::sim::economy::{barter, inequality, pay, relief, store_thefts, supply, Economy};
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::family_outings::spread;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::snapshots;
use crate::sim::settlements::town::main_town;
use crate::sim::settlements::village_stores;
use crate::sim::simulation::Simulation;
use crate::sim::transport::road_net;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::{LawKind, FISCAL_CYCLE};
use crate::sim::war::relations::MemoryKind;
use crate::sim::war::warfare::{self, TreatyKind};
use crate::sim::war::Exchange;
use crate::world::grid::{TrailKind, WorldGrid};
use rand::RngExt;
use std::collections::BTreeMap;

pub(crate) fn age(era: Era) -> Age {
    match era {
        Era::PreStone => Age::PreStone,
        Era::Stone => Age::Stone,
        Era::Bronze => Age::Bronze,
        Era::Iron => Age::Iron,
        Era::Classical => Age::Classical,
        Era::Medieval => Age::Medieval,
        Era::Renaissance => Age::Renaissance,
        Era::Industrial => Age::Industrial,
        Era::Modern => Age::Modern,
        Era::Information => Age::Information,
        Era::Atomic | Era::Space => Age::Atomic,
        Era::Digital | Era::Quantum => Age::Digital,
        Era::Solar | Era::Fusion => Age::Solar,
        Era::Genetic | Era::Orbital | Era::Lunar | Era::Martian => Age::Genetic,
        Era::Cyber | Era::Neural | Era::Posthuman => Age::Cyber,
        Era::Interstellar | Era::Singularity | Era::Galactic => Age::Interstellar,
        _ => Age::Beyond,
    }
}

fn worker(o: &Organism) -> Option<Worker> {
    (o.alive && o.age_stage() == AgeStage::Adult).then(|| Worker {
        tribe: o.lineage_id,
        has_trade: o.specialty.is_some(),
        roams: o.aspiration == "wanderer",
        on_shift: o.shift.is_some(),
        has_work: o.work.is_some(),
        health: o.health,
        infection: o.sickness.infection(),
    })
}

impl Workforce for Simulation {
    fn count(&self) -> usize {
        self.organisms.len()
    }

    fn worker(&self, who: usize) -> Option<Worker> {
        worker(&self.organisms[who])
    }

    fn couples(&self) -> Vec<Couple> {
        let adult = |o: &Organism| o.alive && o.age_stage() == AgeStage::Adult;
        let mut ids = crate::hashing::FxHashMap::default();
        for (i, o) in self.organisms.iter().enumerate() {
            if o.partner_id.is_some() && adult(o) {
                ids.insert(o.id.as_str(), i);
            }
        }
        self.organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.partner_id.is_some() && adult(o))
            .filter_map(|(who, o)| {
                let partner = *ids.get(o.partner_id.as_deref()?)?;
                let p = &self.organisms[partner];
                (p.partner_id.as_deref() == Some(o.id.as_str()) && p.lineage_id == o.lineage_id).then(|| {
                    Couple {
                        who,
                        partner,
                        apart: (o.x - p.x).abs() + (o.y - p.y).abs(),
                        homes_apart: (o.home_x - p.home_x).abs() + (o.home_y - p.home_y).abs(),
                    }
                })
            })
            .collect()
    }

    fn coins(&self, who: usize) -> u32 {
        self.organisms[who].wealth
    }

    fn give_coins(&mut self, who: usize, coins: u32) {
        let wealth = &mut self.organisms[who].wealth;
        *wealth = wealth.saturating_add(coins);
    }

    fn take_coins(&mut self, who: usize, coins: u32) {
        self.organisms[who].wealth -= coins;
    }

    fn energy(&self, who: usize) -> f32 {
        self.organisms[who].energy
    }

    fn food(&self, who: usize) -> u8 {
        self.organisms[who].inv_food
    }

    fn think(&mut self, who: usize, thought: &str) {
        self.organisms[who].think(thought, self.tick_count);
    }
}

impl Trader for Simulation {
    fn alive(&self, who: usize) -> bool {
        self.organisms.get(who).is_some_and(|o| o.alive)
    }

    fn id(&self, who: usize) -> Sym {
        self.organisms[who].id
    }

    fn name(&self, who: usize) -> String {
        self.organisms[who].name.clone()
    }

    fn tribe(&self, who: usize) -> Sym {
        self.organisms[who].lineage_id
    }

    fn spot(&self, who: usize) -> [i32; 2] {
        [self.organisms[who].x as i32, self.organisms[who].y as i32]
    }

    fn is_merchant(&self, who: usize) -> bool {
        self.organisms[who].specialty.as_deref() == Some("merchant")
    }

    fn market_goer(&self, who: usize) -> Option<MarketGoer> {
        let o = &self.organisms[who];
        let grown = !matches!(
            AgeStage::from_age(o.age, o.max_age),
            AgeStage::Infant | AgeStage::Child
        );
        grown.then(|| MarketGoer {
            energy: o.energy,
            water: o.hydration,
            health: o.health,
            free: o.journey.is_none() && o.wander_target.is_none(),
        })
    }

    fn send_near(&mut self, who: usize, place: [i32; 2], range: i32) -> bool {
        let tick = self.tick_count;
        let target = (
            place[0] + spread(who, tick, 5, range),
            place[1] + spread(who, tick, 6, range),
        );
        self.set_outing_target(who, target)
    }

    fn speak_alike(&self, a: usize, b: usize) -> f32 {
        tongues::between(&self.organisms[a], &self.organisms[b])
    }

    fn warm_to(&mut self, who: usize, tribe: &str, amount: f32) {
        self.organisms[who].update_attitude(tribe, amount);
    }

    fn met_in_trade(&mut self, seller_tribe: &str, buyer: usize, seller: Option<usize>) {
        if let Some(seller) = seller {
            self.talk_over_trade(buyer, seller);
        }
        self.share_craft_by_trade(seller_tribe, buyer, seller);
    }

    fn credit_dispatch(&mut self, sender: &str, memory: &str, reward: f32) {
        if let Some(sender) = self.organisms.iter_mut().find(|o| o.alive && o.id == sender) {
            sender.learn(memory, 288, reward, memory);
        }
    }
}

impl Carrier for Simulation {
    fn stock(&self, who: usize, good: &str) -> u32 {
        let o = &self.organisms[who];
        u32::from(match good {
            "food" => o.inv_food,
            "water" => o.inv_water,
            "wood" => o.inv_wood,
            "stone" => o.inv_stone,
            land if is_land_good(land) => o.land_good_count(land),
            tool => o.tools.get(tool).copied().unwrap_or(0),
        })
    }

    fn room(&self, who: usize, good: &str) -> u32 {
        let o = &self.organisms[who];
        match good {
            "food" => o.room_for(Carried::Food),
            "water" => o.room_for(Carried::Water),
            "wood" => o.room_for(Carried::Wood),
            "stone" => o.room_for(Carried::Stone),
            land if is_land_good(land) => o.land_good_room(land),
            tool => u32::from(u8::MAX - o.tools.get(tool).copied().unwrap_or(0)),
        }
    }

    fn add(&mut self, who: usize, good: &str, amount: u32) -> u32 {
        let accepted = amount.min(self.room(who, good)).min(u32::from(u8::MAX)) as u8;
        if accepted == 0 {
            return 0;
        }
        let o = &mut self.organisms[who];
        let slot = match good {
            "food" => &mut o.inv_food,
            "water" => &mut o.inv_water,
            "wood" => &mut o.inv_wood,
            "stone" => &mut o.inv_stone,
            land if is_land_good(land) => return u32::from(o.add_land_good(land, accepted)),
            tool => o.tools.entry(tool.to_string()).or_insert(0),
        };
        *slot = slot.saturating_add(accepted);
        u32::from(accepted)
    }

    fn take(&mut self, who: usize, good: &str, amount: u32) -> bool {
        let Some(o) = self.organisms.get_mut(who) else {
            return false;
        };
        let amount = u8::try_from(amount).unwrap_or(u8::MAX);
        let slot = match good {
            "food" => &mut o.inv_food,
            "water" => &mut o.inv_water,
            "wood" => &mut o.inv_wood,
            "stone" => &mut o.inv_stone,
            land if is_land_good(land) => return o.take_land_good(land, amount),
            tool => match o.tools.get_mut(tool) {
                Some(slot) => slot,
                None => return false,
            },
        };
        if *slot < amount {
            return false;
        }
        *slot -= amount;
        if o.tools.get(good) == Some(&0) {
            o.tools.remove(good);
        }
        true
    }

    fn land_goods(&self, who: usize) -> Vec<(String, u32)> {
        let goods = self.organisms[who].goods.iter();
        goods.map(|(good, &n)| (good.clone(), u32::from(n))).collect()
    }

    fn spare_tools(&self, who: usize) -> Vec<(String, u32)> {
        self.organisms[who]
            .tools
            .iter()
            .filter(|(tool, _)| tool.as_str() != "winter_provisions")
            .map(|(tool, &n)| {
                // The gear they work with stays with them.
                let worn = crate::organism::gear::Gear::from_key(tool).is_some();
                (tool.clone(), u32::from(n).saturating_sub(u32::from(worn)))
            })
            .collect()
    }

    fn sell_meal(&mut self, seller: usize, buyer: usize, price: u32) {
        let o = &mut self.organisms[seller];
        o.inv_food -= 1;
        o.wealth = o.wealth.saturating_add(price);
        let o = &mut self.organisms[buyer];
        o.inv_food += 1;
        o.wealth = o.wealth.saturating_sub(price);
    }
}

impl Roads for Simulation {
    fn way(&self, from: [i32; 2], to: [i32; 2]) -> Option<Way> {
        road_net::caravan_way(self, from, to).map(|way| Way {
            legs: way.legs,
            walk: way.walk,
            length: way.length,
            grade: way.grade,
        })
    }

    fn road_share(&self, from: [i32; 2], to: [i32; 2]) -> f32 {
        self.grid.road_share(from, to)
    }

    fn point_along(&self, legs: &[(u32, bool)], progress: f64) -> Option<[i32; 2]> {
        road_net::point_along(self, legs, progress)
    }

    fn wear_path(&mut self, x: i32, y: i32, amount: f32) {
        if self.grid.get(x, y).walkable() {
            self.grid.leave_trail(x, y, TrailKind::Path, amount);
        }
    }

    fn travel(&mut self, way: &Way) {
        let edges = self.transport.road_net.edges.iter_mut();
        for edge in edges.filter(|e| way.legs.iter().any(|&(id, _)| id == e.id)) {
            edge.traffic = edge.traffic.saturating_add(road_net::CARAVAN_TRAFFIC);
            edge.last_used = self.tick_count;
        }
    }

    fn caravan_left(&mut self, way: Option<&Way>, straight: f64) {
        let stats = &mut self.transport.road_net.stats;
        let Some(way) = way else {
            stats.caravans_off_roads += 1;
            return;
        };
        stats.caravans_on_roads += 1;
        stats.caravan_path += way.length;
        stats.caravan_straight += straight;
        self.travel(way);
    }

    fn snowing(&self) -> bool {
        self.nature.weather().kind == 3
    }
}

impl Relations for Simulation {
    fn trade_treaty(&self, a: &str, b: &str) -> bool {
        self.treaty_between(a, b, |kind| {
            matches!(kind, TreatyKind::Trade | TreatyKind::Alliance)
        })
    }

    fn fought_within(&self, a: &str, b: &str, ticks: u64) -> bool {
        self.war.battles().iter().any(|battle| {
            let on = |side: &[String], tribe: &str| side.iter().any(|l| l == tribe);
            let between = (on(&battle.attackers, a) && on(&battle.defenders, b))
                || (on(&battle.attackers, b) && on(&battle.defenders, a));
            between
                && battle
                    .ended_tick
                    .is_none_or(|ended| self.tick_count < ended.saturating_add(ticks))
        })
    }

    fn understanding(&self, a: &str, b: &str) -> f32 {
        tongues::understanding(self, a, b)
    }

    fn traded(&mut self, tribe: &str) {
        self.record_strategy_progress(tribe, "trade");
    }
}

fn on_map([x, y]: [i32; 2]) -> bool {
    WorldGrid::in_bounds(x, y)
}

impl Town for Simulation {
    fn on_map(&self, at: [i32; 2]) -> bool {
        on_map(at)
    }

    fn settlements(&self, at_main_town: bool) -> BTreeMap<String, [i32; 2]> {
        let mut census = snapshots::snapshots(self);
        if at_main_town {
            census = snapshots::at_town_centres(self, census);
        }
        let settled = census.into_iter().filter(|s| s.tier >= 1);
        settled.map(|s| (s.lineage_id, s.center)).collect()
    }

    fn town_centres(&self, tribes: &[&str], fresh: bool) -> Vec<Option<[i32; 2]>> {
        let census = if fresh {
            std::sync::Arc::new(snapshots::snapshots(self))
        } else {
            snapshots::snapshots_this_tick(self)
        };
        tribes
            .iter()
            .map(|&tribe| {
                let settled = census.iter().find(|s| s.lineage_id == tribe && s.tier >= 1)?;
                let centre = main_town(self, tribe).map_or(settled.center, |town| town.center);
                Some(centre).filter(|&at| on_map(at))
            })
            .collect()
    }

    fn working_markets(&self) -> Vec<(Sym, [i32; 2])> {
        self.settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Market && b.is_operational())
            .filter_map(|b| {
                let (width, height) = b.footprint();
                let middle = [b.x + i32::from(width) / 2, b.y + i32::from(height) / 2];
                Some((b.owner_lineage?, middle))
            })
            .collect()
    }

    fn age(&self, tribe: &str) -> Option<Age> {
        self.tribes.lineage_eras.get(tribe).copied().map(age)
    }
}

impl Treasury for Simulation {
    fn treasury(&self, tribe: &str) -> Option<u64> {
        self.tribes.governments.get(tribe).map(|g| g.treasury)
    }

    fn spend_treasury(&mut self, tribe: &str, coins: u64) {
        if let Some(government) = self.tribes.governments.get_mut(tribe) {
            government.treasury = government.treasury.saturating_sub(coins);
        }
    }
}

impl News for Simulation {
    fn now(&self) -> u64 {
        self.tick_count
    }

    fn roll(&mut self) -> f32 {
        self.rng.random()
    }

    fn named(&self, tribe: &str, unnamed: &str) -> String {
        let name = self.tribes.lineage_names.get(tribe);
        name.map_or(unnamed, String::as_str).to_string()
    }

    fn headline(&mut self, line: String) {
        self.add_headline((self.tick_count, line));
    }

    fn event_at(&mut self, tick: u64, kind: &str, who: &str, what: &str) {
        push_event(&mut self.events, tick, kind, who, what);
    }
}

fn stage(o: &Organism) -> Stage {
    match o.age_stage() {
        AgeStage::Infant | AgeStage::Child => Stage::Child,
        AgeStage::Teen => Stage::Teen,
        AgeStage::Adult => Stage::Adult,
        AgeStage::Elder => Stage::Elder,
    }
}

fn without_food(o: &Organism) -> bool {
    o.inv_food == 0 && o.tools.get("winter_provisions").is_none_or(|&n| n == 0)
}

impl Payroll for Simulation {
    fn policies(&self) -> Vec<(String, Policy)> {
        let governments = self.tribes.governments.iter();
        governments
            .map(|(tribe, g)| {
                let policy = Policy {
                    tax_rate: g.effective_tax_rate(),
                    education: g.has_law(LawKind::Education),
                    healthcare: g.has_law(LawKind::Healthcare),
                    safety_net: g.has_law(LawKind::SafetyNet),
                    military_service: g.has_law(LawKind::MilitaryService),
                    child_labour_ban: g.has_law(LawKind::ChildLabour),
                    age: Town::age(self, tribe).unwrap_or(Age::PreStone),
                };
                (tribe.clone(), policy)
            })
            .collect()
    }

    fn remit_all_taxes(&mut self) {
        for government in self.tribes.governments.values_mut() {
            government.remit_taxes();
        }
    }

    fn withhold_taxes(&mut self, tribe: &str, coins: u64) {
        if let Some(g) = self.tribes.governments.get_mut(tribe) {
            g.tax_receipts_pending = g.tax_receipts_pending.saturating_add(coins);
        }
    }

    fn keep_army(&mut self, tribe: &str, keep: bool) {
        if let Some(government) = self.tribes.governments.get_mut(tribe) {
            government.conscription = keep;
        }
    }

    fn workplaces(&self) -> Vec<Workplace> {
        let working = self.settlements.buildings.iter().filter(|b| b.is_operational());
        working
            .filter_map(|b| {
                let kind = match b.kind {
                    BuildingKind::Forge => "forge",
                    BuildingKind::Workshop => "workshop",
                    BuildingKind::Bakery => "bakery",
                    BuildingKind::Mill | BuildingKind::Windmill | BuildingKind::Watermill => "mill",
                    BuildingKind::Inn => "inn",
                    BuildingKind::Bank => "bank",
                    _ => return None,
                };
                Some(Workplace {
                    at: (b.x as f32 + 0.5, b.y as f32 + 0.5),
                    kind,
                    tribe: b.owner_lineage,
                })
            })
            .collect()
    }

    fn earner(&self, who: usize) -> Option<Earner> {
        let o = &self.organisms[who];
        o.alive.then(|| Earner {
            tribe: o.lineage_id,
            stage: stage(o),
            trade: o.specialty.clone(),
            at: (o.x, o.y),
        })
    }

    fn ticks_lived(&self, who: usize) -> u32 {
        self.organisms[who].age
    }

    fn tire(&mut self, who: usize, energy: f32) {
        let o = &mut self.organisms[who];
        o.energy = (o.energy - energy).max(0.0);
    }

    fn issue(&mut self, who: usize, weapon: &str) -> bool {
        let o = &mut self.organisms[who];
        let without = !o.has_tool(weapon);
        if without {
            o.tools.insert(weapon.to_string(), 1);
        }
        without
    }

    fn schooled(&mut self, who: usize, literacy: f32) {
        let o = &mut self.organisms[who];
        o.knowledge.practise_reading(literacy, 1.0);
    }

    fn treated(&mut self, who: usize, health: f32, illness: f32) {
        let o = &mut self.organisms[who];
        o.health = (o.health + health).min(1.0);
        o.sickness.ease(illness);
    }
}

impl Bazaar for Simulation {
    fn packs(&self, older_than: u32) -> Vec<Pack> {
        (0..self.organisms.len())
            .filter(|&who| self.organisms[who].alive && self.organisms[who].age > older_than)
            .map(|who| self.pack(who))
            .collect()
    }

    fn pack(&self, who: usize) -> Pack {
        let o = &self.organisms[who];
        Pack {
            who,
            tribe: o.lineage_id,
            x: o.x,
            y: o.y,
            food: o.inv_food,
            water: o.inv_water,
            wood: o.inv_wood,
            stone: o.inv_stone,
            tools: o.tools.clone(),
            coins: o.wealth,
            barters: o.knowledge.discoveries().contains("barter"),
            plans_ahead: o.aspiration == "provider",
        }
    }

    fn hand_over(&mut self, from: usize, to: usize, good: &str) {
        fn staple<'a>(o: &'a mut Organism, good: &str) -> Option<&'a mut u8> {
            match good {
                "food" => Some(&mut o.inv_food),
                "water" => Some(&mut o.inv_water),
                "wood" => Some(&mut o.inv_wood),
                "stone" => Some(&mut o.inv_stone),
                _ => None,
            }
        }
        let giver = &mut self.organisms[from];
        if let Some(held) = staple(giver, good) {
            *held = held.saturating_sub(1);
        } else if let Some(held) = giver.tools.get_mut(good) {
            *held = held.saturating_sub(1);
            if *held == 0 {
                giver.tools.remove(good);
            }
        }
        let taker = &mut self.organisms[to];
        if let Some(held) = staple(taker, good) {
            *held = held.saturating_add(1);
        } else {
            let held = taker.tools.entry(good.to_string()).or_default();
            *held = held.saturating_add(1).min(8);
        }
    }

    fn first_barter(&mut self, a: usize, b: usize) -> bool {
        let first = self.organisms[a].put_to_use("barter");
        self.organisms[b].put_to_use("barter") || first
    }

    fn first_coin(&mut self, seller: usize, buyer: usize) -> bool {
        let first = self.organisms[seller].put_to_use("currency");
        let first = self.organisms[buyer].put_to_use("currency") || first;
        let barter = crate::organism::organism::discovery_id("barter");
        self.organisms[seller].knowledge.discoveries_mut().touch(barter);
        first
    }

    fn set_standing(&mut self, who: usize, standing: Standing) {
        let known = self.organisms[who].knowledge.discoveries_mut();
        known.remove("rich");
        known.remove("poor");
        match standing {
            Standing::Poor => known.insert("poor".to_string()),
            Standing::Rich => known.insert("rich".to_string()),
            Standing::Middling => return,
        };
    }
}

impl Stores for Simulation {
    const SHELF: u32 = village_stores::BAKERY_CAP;
    const BATCH: u32 = village_stores::BAKE_GRAIN;

    fn stores(&self) -> Vec<Store> {
        let buildings = self.settlements.buildings.iter().enumerate();
        buildings
            .filter(|(_, b)| b.is_operational())
            .filter_map(|(index, b)| {
                let kind = match b.kind {
                    BuildingKind::Granary => StoreKind::Granary,
                    BuildingKind::Warehouse => StoreKind::Warehouse,
                    BuildingKind::Bakery => StoreKind::Bakery,
                    BuildingKind::Windmill | BuildingKind::Watermill => StoreKind::Mill,
                    _ => return None,
                };
                Some(Store {
                    index,
                    id: b.id,
                    kind,
                    at: [b.x, b.y],
                    tribe: b.owner_lineage,
                    town: b.town,
                    stock: b.stock,
                })
            })
            .collect()
    }

    fn stock_in(&self, store: usize) -> u32 {
        self.settlements.buildings[store].stock
    }

    fn draw(&mut self, store: usize, amount: u32) {
        self.settlements.buildings[store].stock -= amount;
    }

    fn put(&mut self, store: usize, amount: u32) {
        self.settlements.buildings[store].stock += amount;
    }
}

impl Security for Simulation {
    fn population(&self, tribe: Sym) -> usize {
        let people = self.organisms.iter();
        people.filter(|o| o.alive && o.lineage_id == tribe).count()
    }

    fn residents(&self, tribe: Sym) -> Vec<Resident> {
        let people = self.organisms.iter().enumerate();
        people
            .filter(|(_, o)| o.alive && o.lineage_id == tribe)
            .map(|(who, o)| Resident {
                who,
                at: [o.x as i32, o.y as i32],
                stage: stage(o),
                energy: o.energy,
                health: o.health,
                infection: o.sickness.infection(),
                fear: o.fear_level,
                without_food: without_food(o),
                idle: o.journey.is_none()
                    && o.work.is_none()
                    && o.intent.is_none()
                    && o.mounted_vehicle.is_none()
                    && o.water_ticks == 0,
                strolling: o.wander_target.is_some(),
                patrols: matches!(o.specialty.as_deref(), Some("officer" | "guard" | "soldier")),
            })
            .collect()
    }

    fn law(&self, tribe: &str, law: Law) -> bool {
        self.has_law(
            tribe,
            match law {
                Law::FeedsTheHungry => LawKind::SafetyNet,
                Law::ForbidsTheft => LawKind::NoTheft,
            },
        )
    }

    fn carry_max(&self, who: usize) -> u32 {
        self.organisms[who].carry_max()
    }

    fn serve(&mut self, who: usize, food: u8) {
        self.organisms[who].inv_food = food;
    }

    fn frighten(&mut self, who: usize, fear: f32) {
        let level = &mut self.organisms[who].fear_level;
        *level = (*level + fear).min(1.0);
    }

    fn open_ground(&self, at: [i32; 2]) -> bool {
        self.is_good_land_target(at[0], at[1])
    }

    fn set_out(&mut self, who: usize, to: [i32; 2], thought: &str, tick: u64) {
        self.organisms[who].begin_journey((to[0], to[1]), thought, tick);
    }

    fn think_at(&mut self, who: usize, thought: &str, tick: u64) {
        self.organisms[who].think(thought, tick);
    }
}

impl Households for Simulation {
    const TOWN_REACH: i32 = crate::sim::settlements::town::PARENT_REACH;

    fn households(&self) -> Vec<Household> {
        let people = self.organisms.iter().enumerate();
        people
            .filter(|(_, o)| o.alive)
            .map(|(who, o)| Household {
                who,
                tribe: o.lineage_id,
                at: (o.x, o.y),
                home: [o.home_x as i32, o.home_y as i32],
                energy: o.energy,
                health: o.health,
                held: [o.inv_food, o.inv_wood, o.inv_stone],
                without_food: without_food(o),
                fetches_stone: o.fetch_stone_until > self.tick_count,
            })
            .collect()
    }

    fn towns(&self) -> Vec<Settlement> {
        let towns = self.settlements.towns.iter();
        towns
            .map(|t| Settlement {
                id: t.id,
                tribe: t.lineage,
                centre: t.center,
                role: t.role.name(),
            })
            .collect()
    }

    fn mark_supply(&mut self, town: u32, short: u8, spare: u8) {
        if let Some(town) = self.settlements.towns.iter_mut().find(|t| t.id == town) {
            town.short = short;
            town.spare = spare;
        }
    }

    fn scarce_season(&self) -> bool {
        self.season() == "scarcity"
    }

    fn give_back(&mut self, who: usize, good: &str, amount: u32) {
        let o = &mut self.organisms[who];
        let held = match good {
            "food" => &mut o.inv_food,
            "wood" => &mut o.inv_wood,
            _ => &mut o.inv_stone,
        };
        *held = held.saturating_add(amount.min(u32::from(u8::MAX)) as u8);
    }
}

fn memory(what: Memory) -> MemoryKind {
    match what {
        Memory::Trade => MemoryKind::Trade,
        Memory::Relief => MemoryKind::Relief,
        Memory::Gift => MemoryKind::Gift,
        Memory::Tribute => MemoryKind::Tribute,
    }
}

impl Diplomacy for Simulation {
    fn same_side(&self, a: &str, b: &str) -> bool {
        Simulation::same_side(self, a, b)
    }

    fn pledged_help(&self, a: &str, b: &str) -> bool {
        use TreatyKind::{Alliance, Defensive, Trade};
        self.treaty_between(a, b, |kind| matches!(kind, Alliance | Defensive | Trade))
    }

    fn opinion(&self, holder: &str, other: &str, mood: f32) -> f32 {
        self.opinion_with_mood(holder, other, mood)
    }

    fn moods(&self) -> BTreeMap<String, BTreeMap<Sym, f32>> {
        let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (who, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            members.entry(o.lineage_id.to_string()).or_default().push(who);
        }
        let tribes = members.into_iter();
        tribes
            .map(|(tribe, people)| (tribe, warfare::tribe_mood(&self.organisms, &people)))
            .collect()
    }

    fn vassals(&self) -> Vec<(String, String)> {
        let tick = self.tick_count;
        let treaties = self.war.treaties().iter();
        treaties
            .filter(|t| t.kind == TreatyKind::Vassalage && t.signed_tick <= tick && t.expires_tick > tick)
            .map(|t| (t.lineage_a.to_string(), t.lineage_b.to_string()))
            .collect()
    }

    fn remember(&mut self, holder: &str, other: &str, what: Memory, change: f32) {
        Simulation::remember(self, holder, other, memory(what), change);
    }

    fn remember_both(&mut self, a: &str, b: &str, what: Memory, change: f32) {
        Simulation::remember_both(self, a, b, memory(what), change);
    }

    fn tally(&mut self, shipment: Tally) {
        self.war.record(match shipment {
            Tally::Relief { food } => Exchange::Relief(food),
            Tally::Tribute => Exchange::TributeShipments,
            Tally::Supply {
                good,
                amount,
                on_road,
                within,
            } => Exchange::Supply {
                good,
                amount,
                on_road,
                within,
            },
            Tally::SupplyArrived => Exchange::SupplyDelivered,
        });
    }
}

impl Simulation {
    fn treaty_between(&self, a: &str, b: &str, wanted: impl Fn(TreatyKind) -> bool) -> bool {
        let tick = self.tick_count;
        self.war.treaties().iter().any(|t| {
            t.signed_tick <= tick
                && t.expires_tick > tick
                && wanted(t.kind)
                && ((t.lineage_a == a && t.lineage_b == b) || (t.lineage_a == b && t.lineage_b == a))
        })
    }

    pub(crate) fn tick_relief(&mut self) {
        run(self, relief::tick_relief);
    }

    pub(crate) fn tick_supply(&mut self) {
        run(self, supply::tick_supply);
    }
}

/// The money side of a tick, in order: caravans, pay and taxes, the day's end, then trade between neighbours.
pub(crate) fn tick_economy(sim: &mut Simulation, tick: u64) {
    // Persistent caravans move and unload independently of the slower barter
    // and fiscal cadences. Keeping this in the economy tick also gives local
    // WASM worlds deterministic delivery timing without a background service.
    tick_trade(sim);
    if tick == 0 {
        return;
    }
    for at in beat::ticks(tick, FISCAL_CYCLE, 0) {
        run(sim, |economy, world| pay::run_fiscal_cycle(economy, world, at));
        for government in sim.tribes.governments.values_mut() {
            government.ease_tax_rate(1);
        }
    }
    if beat::falls(tick, crate::sim::cosmos::DAY_LENGTH) {
        close_day(sim);
        crate::sim::tribes::unrest::tick_unrest(sim, tick);
        crate::sim::tribes::crime::tick_crime(sim, tick);
        store_thefts::tick_store_thefts(sim, tick);
    }
    if beat::falls(tick, 180) {
        barter::run_barter(sim, tick);
    }
    if beat::falls(tick, 220) {
        run(sim, |economy, world| {
            barter::run_currency_trade(economy, world, tick)
        });
    }
    if beat::falls(tick, 1200) {
        barter::update_wealth_labels(sim);
    }
}

pub(crate) fn remit_pending_income_taxes(sim: &mut Simulation, tribe: &str) -> u64 {
    let government = sim.tribes.governments.get_mut(tribe);
    government.map_or(0, |g| g.remit_taxes())
}

/// Runs part of the economy on the rest of the world. Nothing the ports reach reads `sim.economy`, which is
/// empty meanwhile.
pub(crate) fn run<R>(sim: &mut Simulation, act: impl FnOnce(&mut Economy, &mut Simulation) -> R) -> R {
    let mut economy = std::mem::take(&mut sim.economy);
    let result = act(&mut economy, sim);
    sim.economy = economy;
    result
}

pub(crate) fn close_day(sim: &mut Simulation) {
    run(sim, |economy, world| economy.close_day(world));
}

/// Puts right what a damaged or edited save could hold.
pub(crate) fn repair_loaded_trade(sim: &mut Simulation) {
    trade_routes::repair_loaded_state(&mut sim.economy, sim.tick_count, on_map);
}

pub(crate) fn tick_trade(sim: &mut Simulation) {
    run(sim, trade_routes::tick_routes);
}

pub(crate) fn tick_market_crowds(sim: &mut Simulation) {
    run(sim, trade_routes::market_crowds);
}

pub(crate) fn establish_route(sim: &mut Simulation, who: usize, partner: usize) -> bool {
    if !sim.alive(who) || !sim.alive(partner) {
        return false;
    }
    let partner = sim.tribe(partner);
    run(sim, |economy, world| {
        trade_routes::open_route(economy, world, who, &partner)
    })
}

fn can_open_route(sim: &Simulation, who: usize, nearby: &[usize]) -> bool {
    trade_routes::can_open_route(&sim.economy, sim, who, nearby)
}

pub(crate) fn dispatch_caravan(sim: &mut Simulation, who: usize) -> bool {
    run(sim, |economy, world| {
        trade_routes::dispatch_caravan_on_route(economy, world, who)
    })
}

fn can_dispatch_caravan(sim: &Simulation, who: usize) -> bool {
    trade_routes::can_dispatch_caravan(&sim.economy, sim, who)
}

pub(crate) fn receive_due(sim: &mut Simulation, tribe: &str) -> bool {
    run(sim, |economy, world| {
        trade_routes::receive_due_for_lineage(economy, world, tribe)
    })
}

fn can_receive_due(sim: &Simulation, who: usize) -> bool {
    sim.alive(who) && trade_routes::can_receive_due_for_lineage(&sim.economy, sim, &sim.tribe(who))
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn send_cargo(
    sim: &mut Simulation,
    sender: &str,
    receiver: &str,
    from: [i32; 2],
    to: [i32; 2],
    cargo: &str,
    amount: u32,
    kind: CaravanKind,
) -> bool {
    run(sim, |economy, world| {
        trade_routes::send_cargo(economy, world, sender, receiver, from, to, cargo, amount, kind)
    })
}

pub(crate) fn action_is_possible(sim: &Simulation, who: usize, action: usize, nearby: &[usize]) -> bool {
    match action {
        287 => can_open_route(sim, who, nearby),
        288 | 2704 => can_dispatch_caravan(sim, who),
        289 => can_receive_due(sim, who),
        _ => sim.alive(who),
    }
}

/// Whether a war keeps caravans and envoys off the road between two tribes.
pub(crate) fn road_closed_by_war(sim: &Simulation, a: &str, b: &str) -> bool {
    trade_routes::route_is_embargoed(sim, a, b)
}

pub(crate) fn trade_agreement(sim: &Simulation, a: &str, b: &str) -> bool {
    sim.trade_treaty(a, b)
}

pub(crate) fn seeks_work(o: &Organism) -> bool {
    worker(o).is_some_and(|w| w.seeks_work())
}

pub(crate) fn wealth_gaps(people: &[Organism]) -> Vec<(String, f32, usize)> {
    let owners = people.iter().filter(|o| o.alive && !o.lineage_id.is_empty());
    inequality::wealth_gaps(owners.map(|o| (o.lineage_id.as_str(), o.wealth)))
}
