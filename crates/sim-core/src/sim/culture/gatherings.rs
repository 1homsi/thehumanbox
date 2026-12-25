//! Evening gatherings. As the light goes, about half of the fed and free
//! people of each settled tribe walk to the tribe's gathering place: its
//! tavern, inn, café or place of worship near home, or else its campfire.
//! There they stand together for the evening, and the company lifts their
//! spirits and eases loneliness. Festivals (see `festivals.rs`) remain the
//! big occasions; these gatherings happen every night.

use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::family_outings::{chebyshev, spread};
use crate::sim::settlements::buildings::BuildingKind as BK;
use crate::sim::simulation::Simulation;
use crate::world::tiles::Tile;
use std::collections::BTreeMap;

/// The evening gathering lasts this many ticks from dusk.
pub(crate) const EVENING_TICKS: u64 = 90;
/// Ticks between rounds of conversation.
const SEATING_TICKS: u64 = 15;
/// Supper is served this many ticks into the evening, at one of the rounds of conversation.
const SUPPER_AFTER: u64 = EVENING_TICKS / 2;
const _: () = assert!((DAY_LENGTH * 7 / 10 + SUPPER_AFTER).is_multiple_of(SEATING_TICKS));
/// Guests sit down within this many tiles of the gathering place.
const SEATS: i32 = 3;
/// A gathering place must be this close to the tribe's home (in tiles).
const PLACE_REACH: i32 = 20;
/// A campfire the tribe gathers at must be this close to home.
const FIRE_REACH: i32 = 12;
/// People this close to the gathering place are in the crowd.
const CROWD: i32 = 6;
/// People can hear a conversation within two tiles of their seat.
const CONVERSATION: i32 = 2;
pub(crate) const CLOSE_AFTER: u8 = 3;
/// People farther than this from the gathering place do not walk to it.
const CALL_REACH: i32 = 14;

/// Buildings where a tribe gathers in the evening.
fn is_gathering_place(kind: BK) -> bool {
    matches!(
        kind,
        BK::Tavern
            | BK::Inn
            | BK::Cafe
            | BK::Restaurant
            | BK::Temple
            | BK::Cathedral
            | BK::Shrine
            | BK::Mosque
            | BK::Synagogue
            | BK::Pagoda
    )
}

impl Simulation {
    /// Where a tribe gathers in the evening of tick `at`: the nearest of its gathering buildings near home, else the nearest campfire near home.
    fn evening_place(&self, lineage: &str, home: (i32, i32), at: u64) -> Option<(i32, i32)> {
        let match_day = (at / DAY_LENGTH + 1).is_multiple_of(5);
        let building = self
            .settlements
            .buildings
            .iter()
            .filter(|b| b.owner_lineage.as_deref() == Some(lineage) && b.damage < 0.5)
            .filter(|b| {
                b.unsold_suppers < CLOSE_AFTER
                    && b.is_operational()
                    && (is_gathering_place(b.kind) || (match_day && b.kind == BK::Stadium))
            })
            .filter(|b| chebyshev((b.x, b.y), home) <= PLACE_REACH)
            .min_by_key(|b| (b.kind != BK::Stadium, chebyshev((b.x, b.y), home), b.id))
            .map(|b| (b.x, b.y));
        if building.is_some() {
            return building;
        }
        let mut best: Option<((i32, i32), i32)> = None;
        for dx in -FIRE_REACH..=FIRE_REACH {
            for dy in -FIRE_REACH..=FIRE_REACH {
                let p = (home.0 + dx, home.1 + dy);
                if self.grid.get(p.0, p.1) != Tile::Campfire {
                    continue;
                }
                let d = chebyshev(p, home);
                if best.is_none_or(|(bp, bd)| (d, p) < (bd, bp)) {
                    best = Some((p, d));
                }
            }
        }
        best.map(|(p, _)| p)
    }

    fn supper_payer(
        &self,
        diner: usize,
        server: usize,
        price: u32,
        near: &impl Fn(&crate::organism::organism::Organism) -> bool,
    ) -> Option<usize> {
        let o = &self.organisms[diner];
        if o.wealth >= price {
            return Some(diner);
        }
        let child = matches!(o.age_stage(), AgeStage::Child | AgeStage::Teen);
        self.organisms.iter().enumerate().find_map(|(i, p)| {
            let id = p.id.as_str();
            (i != server
                && i != diner
                && p.wealth > price
                && near(p)
                && ((child && (o.parent_id == id || o.father_id.as_deref() == Some(id)))
                    || (o.partner_id.as_deref() == Some(id)
                        && p.partner_id.as_deref() == Some(o.id.as_str()))))
            .then_some(i)
        })
    }

    /// One supper sitting. A baker can sell freshly baked bread in a
    /// nearby cafe, leaving the last two loaves for emergency rations.
    fn supper(&mut self) {
        // Each neighborhood trades independently, even on stadium nights.
        let mut working = std::collections::BTreeSet::new();
        let mut served = std::collections::BTreeSet::new();
        let mut counters = Vec::new();
        let mut offers = Vec::new();
        for site in 0..self.settlements.buildings.len() {
            let shop = &self.settlements.buildings[site];
            if !matches!(shop.kind, BK::Cafe | BK::Restaurant) || !shop.is_operational() || shop.damage >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage else { continue };

            let center = (shop.x, shop.y);

            let nearby = |o: &crate::organism::organism::Organism| {
                o.alive
                    && o.lineage_id == owner
                    && chebyshev((o.x as i32, o.y as i32), center) <= 3
                    && o.mounted_vehicle.is_none()
            };
            let regular = self.organisms.iter().enumerate().find_map(|(i, o)| {
                (nearby(o)
                    && o.specialty.as_deref() == Some("baker")
                    && !working.contains(&i)
                    && !self.barred_from_work(o))
                .then_some(i)
            });
            let Some(server) = regular.or_else(|| {
                self.organisms.iter().enumerate().find_map(|(i, o)| {
                    (nearby(o)
                        && !working.contains(&i)
                        && crate::sim::economy::livelihoods::seeking(o)
                        && o.energy > 0.6
                        && o.hydration > 0.5
                        && o.fear_level < 0.4
                        && o.journey.is_none()
                        && !o.skills.dreads(crate::organism::skills::Skill::Crafting))
                    .then_some(i)
                })
            }) else {
                continue;
            };
            working.insert(server);
            let counter = counters.len();
            counters.push((site, server, owner, 0u8));
            let start = offers.len();
            for (i, o) in self.organisms.iter().enumerate() {
                if i != server && nearby(o) && o.energy < 0.8 && o.age_stage() != AgeStage::Infant {
                    offers.push((
                        1u32,
                        chebyshev((o.x as i32, o.y as i32), center),
                        shop.id,
                        i,
                        counter,
                    ));
                }
            }
            if shop.kind == BK::Restaurant && shop.unsold_suppers == 0 && offers.len() - start >= 2 {
                for offer in &mut offers[start..] {
                    offer.0 = 2;
                }
            }
        }
        offers.sort_unstable();
        for (price, _, _, i, counter) in offers {
            let (site, server, owner, count) = counters[counter];
            if served.contains(&i) || count >= 6 || self.organisms[server].wealth > u32::MAX - price {
                continue;
            }
            let lineage = owner.as_str();
            let center = (
                self.settlements.buildings[site].x,
                self.settlements.buildings[site].y,
            );
            let nearby = |o: &crate::organism::organism::Organism| {
                o.alive
                    && o.lineage_id == owner
                    && chebyshev((o.x as i32, o.y as i32), center) <= 3
                    && o.mounted_vehicle.is_none()
            };
            if crate::sim::economy::village_stores::bread_of(self, lineage) <= 2 {
                continue;
            }
            let payer = self.supper_payer(i, server, price, &nearby);
            if payer.is_none()
                && !(price == 1
                    && self.organisms[i].energy < 0.45
                    && self.economy.labor.get(lineage).is_some_and(|m| m.recession)
                    && self.tribes.governments.get(lineage).is_some_and(|g| {
                        g.treasury > 5 && g.has_law(crate::sim::tribes::government::LawKind::SafetyNet)
                    }))
            {
                continue;
            };
            if !crate::sim::economy::village_stores::take_loaf(self, lineage) {
                continue;
            }
            counters[counter].3 += 1;
            served.insert(i);
            self.economy
                .labor
                .entry(lineage.to_string())
                .or_default()
                .receipts += u64::from(price);

            if self.organisms[server].specialty.is_none() {
                let worker = &mut self.organisms[server];
                worker.specialty = Some("baker".into());
                crate::sim::nature::world_events::push_event(
                    &mut self.events,
                    self.tick_count,
                    "specialty",
                    &worker.name,
                    "found work serving supper",
                );
            }
            self.organisms[server].wealth += price;
            self.organisms[server].think("serving fresh bread", self.tick_count);
            if let Some(payer) = payer {
                self.organisms[payer].wealth -= price;
                if payer != i {
                    self.organisms[payer].think("paying for family supper", self.tick_count);
                }
            } else {
                self.tribes.governments.get_mut(lineage).unwrap().treasury -= 1;
            }
            let diner = &mut self.organisms[i];

            diner.energy = (diner.energy + 0.2).min(1.);
            diner.think("sharing supper", self.tick_count);
        }
        // After ordinary service, try a produce stand where demand went unmet.
        // Closed kitchens can pivot to produce even when the ovens are empty.
        for site in 0..self.settlements.buildings.len() {
            let shop = &self.settlements.buildings[site];
            let reopening =
                matches!(shop.kind, BK::Cafe | BK::Restaurant) && shop.unsold_suppers >= CLOSE_AFTER;
            if !(reopening || matches!(shop.kind, BK::Market | BK::MarketStall))
                || !shop.is_operational()
                || shop.damage >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage else { continue };
            let center = (shop.x, shop.y);
            let local = |o: &crate::organism::organism::Organism| {
                o.alive
                    && o.lineage_id == owner
                    && o.mounted_vehicle.is_none()
                    && chebyshev((o.x as i32, o.y as i32), center) <= 3
            };
            let Some((buyer, _)) = self
                .organisms
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    local(o)
                        && !served.contains(i)
                        && o.energy < 0.6
                        && o.inv_food == 0
                        && o.wealth > 0
                        && o.age_stage() == AgeStage::Adult
                })
                .min_by(|(_, a), (_, b)| a.energy.total_cmp(&b.energy))
            else {
                continue;
            };
            let existing = counters.iter().position(|c| c.0 == site);
            if existing.is_some_and(|k| counters[k].3 > 0) {
                continue;
            }
            let Some((seller, _)) = self
                .organisms
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    local(o)
                        && o.inv_food >= 3
                        && o.energy > 0.6
                        && o.wealth < u32::MAX
                        && o.journey.is_none()
                        && o.fear_level < 0.4
                        && (!working.contains(i) || existing.is_some_and(|k| counters[k].1 == *i))
                        && (crate::sim::economy::livelihoods::seeking(o)
                            || (o.age_stage() == AgeStage::Adult
                                && matches!(o.specialty.as_deref(), Some("baker" | "merchant"))
                                && o.shift.is_none()
                                && o.work.is_none()))
                })
                .min_by_key(|(_, o)| {
                    (
                        !matches!(o.aspiration.as_str(), "provider" | "connector"),
                        o.wealth,
                    )
                })
            else {
                continue;
            };
            working.insert(seller);
            served.insert(buyer);
            self.organisms[buyer].wealth -= 1;
            self.organisms[buyer].energy += 0.2;
            self.organisms[buyer].think("buying fresh produce", self.tick_count);
            let vendor = &mut self.organisms[seller];
            vendor.inv_food -= 1;
            vendor.wealth += 1;
            if vendor.specialty.is_none() {
                vendor.specialty = Some(if reopening { "baker" } else { "merchant" }.into());
                crate::sim::nature::world_events::push_event(
                    &mut self.events,
                    self.tick_count,
                    "economy",
                    &vendor.name,
                    "opened a fresh food counter",
                );
            }
            vendor.think("selling fresh produce", self.tick_count);
            self.economy.labor.entry(owner.to_string()).or_default().receipts += 1;
            if reopening {
                if let Some(k) = existing {
                    counters[k].3 = 1;
                } else {
                    counters.push((site, seller, owner, 1));
                }
            }
        }
        for (site, server, owner, count) in counters {
            let lineage = owner.as_str();
            let shop = &self.settlements.buildings[site];
            let kind = shop.kind.name();
            let center = (shop.x, shop.y);
            let misses = shop.unsold_suppers;
            let sold = count > 0;
            // A closed dining room drops out of evening gatherings. Walk-in
            // demand can reopen it only after a real sale with stock and staff.
            let next = if sold {
                0
            } else {
                misses.saturating_add(1).min(CLOSE_AFTER)
            };
            self.settlements.buildings[site].unsold_suppers = next;
            if (misses >= CLOSE_AFTER) != (next >= CLOSE_AFTER) {
                self.settlements.building_state_revision =
                    self.settlements.building_state_revision.wrapping_add(1);
                if !sold
                    && self.organisms[server].age_stage() == AgeStage::Adult
                    && self.organisms[server].specialty.as_deref() == Some("baker")
                    && !self.settlements.buildings.iter().enumerate().any(|(j, b)| {
                        j != site
                            && b.owner_lineage == Some(owner)
                            && matches!(b.kind, BK::Bakery | BK::Restaurant | BK::Cafe)
                            && b.is_operational()
                            && b.unsold_suppers < CLOSE_AFTER
                            && b.damage < 0.5
                            && chebyshev((b.x, b.y), center) <= 12
                    })
                {
                    let o = &mut self.organisms[server];
                    o.specialty = None;
                    o.think("looking for another kitchen", self.tick_count);
                    crate::sim::nature::world_events::push_event(
                        &mut self.events,
                        self.tick_count,
                        "economy",
                        &o.name,
                        "lost a job when the kitchen closed",
                    );
                }
                let action = if sold { "reopened" } else { "closed" };
                crate::sim::nature::world_events::push_event(
                    &mut self.events,
                    self.tick_count,
                    "economy",
                    lineage,
                    &format!("The {kind} at {}, {} {action} for supper.", center.0, center.1),
                );
            }
        }
    }

    fn call_servers(&mut self) {
        let mut called = std::collections::BTreeSet::new();
        for site in 0..self.settlements.buildings.len() {
            let shop = &self.settlements.buildings[site];
            if !matches!(shop.kind, BK::Cafe | BK::Restaurant) || !shop.is_operational() || shop.damage >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage else { continue };
            if crate::sim::economy::village_stores::bread_of(self, owner.as_str()) <= 2 {
                continue;
            }
            let center = (shop.x, shop.y);
            let candidate = self
                .organisms
                .iter()
                .enumerate()
                .filter_map(|(i, o)| {
                    if !o.alive
                        || o.lineage_id != owner
                        || called.contains(&i)
                        || o.journey.is_some()
                        || o.mounted_vehicle.is_some()
                        || o.fear_level > 0.35
                        || o.energy <= 0.6
                        || o.hydration <= 0.5
                        || o.intent.is_some()
                        || o.wander_target.is_some()
                        || o.work.is_some()
                        || o.shift.is_some()
                        || o.age_stage() != AgeStage::Adult
                    {
                        return None;
                    }
                    let professional = o.specialty.as_deref() == Some("baker");
                    let d = chebyshev((o.x as i32, o.y as i32), center);
                    (d <= CALL_REACH
                        && (professional
                            || (crate::sim::economy::livelihoods::seeking(o)
                                && !o.skills.dreads(crate::organism::skills::Skill::Crafting))))
                    .then_some((!professional, d, i))
                })
                .min();
            if let Some((_, d, i)) = candidate {
                if d <= 3 {
                    called.insert(i);
                    continue;
                }
                if self.set_outing_target(i, (center.0, center.1 + 1)) {
                    called.insert(i);
                    self.organisms[i].think("walking to the kitchen", self.tick_count);
                    if crate::sim::beat::racing() {
                        self.walk_within_call(i, (center.0, center.1 + 1), SUPPER_AFTER);
                    }
                }
            }
        }
    }

    /// Seat people in small groups. Local buckets bound the search in a
    /// crowded capital, and the same guest cannot join two conversations.
    fn evening_conversations(
        &mut self,
        places: &BTreeMap<String, (i32, i32)>,
        tick: u64,
        introductions: bool,
    ) {
        use crate::sim::people::relations::RIVAL_TRUST;
        let mut tables = BTreeMap::new();
        for (i, o) in self.organisms.iter().enumerate() {
            if !o.alive
                || o.sickness.infection() >= 0.4
                || o.fear_level > 0.55
                || o.water_ticks > 0
                || o.shift.is_some()
                || o.work.is_some()
                || o.energy < 0.3
                || o.hydration < 0.3
                || o.journey.is_some()
                || o.age_stage() == AgeStage::Infant
            {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id.as_str()) else {
                continue;
            };
            let at = (o.x as i32, o.y as i32);
            if chebyshev(center, at) > CROWD {
                continue;
            }
            let place = (o.lineage_id, at.0 / 4, at.1 / 4);
            tables.entry(place).or_insert_with(Vec::new).push(i);
        }
        for guests in tables.values_mut() {
            // Start with mourners, then isolated guests. Rotate ties as the
            // evening goes on so a lone guest at an odd table gets a turn.
            guests.sort_by_key(|&i| {
                let o = &self.organisms[i];
                (
                    o.grief_ticks == 0,
                    o.loneliness < 0.6,
                    (i as u64 + tick / 15) % 13,
                    i,
                )
            });
            guests.reverse();
            while guests.len() >= 2 {
                let i = guests.pop().unwrap();
                let me = &self.organisms[i];
                let partner = guests
                    .iter()
                    .rev()
                    .take(12)
                    .enumerate()
                    .filter_map(|(slot, &j)| {
                        let other = &self.organisms[j];
                        if me
                            .org_trust
                            .get(other.id.as_str())
                            .is_some_and(|&v| v <= RIVAL_TRUST)
                            || other
                                .org_trust
                                .get(me.id.as_str())
                                .is_some_and(|&v| v <= RIVAL_TRUST)
                        {
                            return None;
                        }
                        let familiar = me.partner_id.as_deref() == Some(other.id.as_str())
                            || me.friends.contains_key(other.id.as_str())
                            || other.friends.contains_key(me.id.as_str());
                        let d = chebyshev((me.x as i32, me.y as i32), (other.x as i32, other.y as i32));
                        Some((!familiar, d, slot))
                    })
                    .min();
                let Some((strangers, _, slot)) = partner else {
                    continue;
                };
                let j = guests.swap_remove(guests.len() - 1 - slot);
                for (who, peer) in [(i, j), (j, i)] {
                    let friend = &self.organisms[peer];
                    let id = friend.id;
                    let mourning = friend.grief_ticks > 0;
                    let name = introductions.then(|| friend.name.clone());
                    let guest = &mut self.organisms[who];
                    guest.joy_ticks = guest.joy_ticks.saturating_add(45).min(1200);
                    guest.loneliness = (guest.loneliness - if strangers { 0.03 } else { 0.05 }).max(0.);
                    guest.grief_ticks = guest.grief_ticks.saturating_sub(if strangers { 2 } else { 6 });
                    if let Some(name) = name {
                        let trust = guest.org_trust.entry(id.to_string()).or_default();
                        *trust = (*trust + 0.06).min(1.);
                        if *trust >= 0.55 {
                            guest.add_friend(id.as_str(), &name, tick);
                        }
                        if guest.intent.is_none() && guest.shift.is_none() {
                            guest.think(
                                if mourning {
                                    "keeping a mourner company"
                                } else if strangers {
                                    "getting to know a neighbor"
                                } else {
                                    "catching up with a friend"
                                },
                                tick,
                            );
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn tick_evening_gatherings(&mut self) {
        let tick = self.tick_count;
        let dusk = DAY_LENGTH * 7 / 10;
        let hours = dusk..dusk + EVENING_TICKS;
        let first = (tick + 1).saturating_sub(crate::sim::beat::span());
        let mut covered = (first..=tick).filter(|t| hours.contains(&(t % DAY_LENGTH)));
        // A raced call can end long after the evening it covers, on the next day even.
        let Some(start) = covered.next() else {
            return;
        };
        let evening = 1 + covered.count() as u64;
        let falling = crate::sim::beat::lands(tick, DAY_LENGTH, dusk);
        // Each tribe's place is worked out once, at dusk (or on the first evening tick after a load).
        if falling || self.culture.evening_places.is_empty() {
            let homes: Vec<(String, (i32, i32))> = {
                let mut v: Vec<(String, (i32, i32))> = self
                    .tribes
                    .lineage_homes
                    .iter()
                    .map(|(l, h)| (l.clone(), (h[0], h[1])))
                    .collect();
                v.sort();
                v
            };
            let mut places: BTreeMap<String, (i32, i32)> = BTreeMap::new();
            for (lineage, home) in homes {
                if let Some(place) = self.evening_place(&lineage, home, start) {
                    places.insert(lineage, place);
                }
            }
            self.culture.evening_places = places;
        }
        if falling {
            self.call_servers();
        }
        let places = std::mem::take(&mut self.culture.evening_places);
        let left = hours.end - start % DAY_LENGTH;
        let racing = crate::sim::beat::racing();
        let guests = if racing {
            self.join_the_evening(&places, start, evening, left)
        } else {
            Vec::new()
        };
        // In a raced call the guests walk between the rounds, so nobody is seated or served before they
        // could have come.
        let mut clock = start;
        for at in crate::sim::beat::ticks(tick, SEATING_TICKS, 0) {
            let phase = at % DAY_LENGTH;
            if !hours.contains(&phase) {
                continue;
            }
            self.walk_guests(&guests, at - clock);
            clock = at;
            let supper = phase == dusk + SUPPER_AFTER;
            if supper {
                self.supper();
            }
            self.evening_conversations(&places, at, supper);
        }
        if racing {
            self.walk_guests(&guests, (start + evening - 1).saturating_sub(clock));
        } else {
            self.join_the_evening(&places, start, evening, left);
        }
        self.culture.evening_places = places;
    }

    fn walk_guests(&mut self, guests: &[(usize, (i32, i32))], steps: u64) {
        for &(idx, target) in guests {
            self.walk_within_call(idx, target, steps);
        }
    }

    /// Company comforts those already there, and people nearby set out at `tick` to join them. While racing,
    /// returns those on their way, for the call to walk them: a call can end before they arrive.
    fn join_the_evening(
        &mut self,
        places: &BTreeMap<String, (i32, i32)>,
        tick: u64,
        evening: u64,
        remaining: u64,
    ) -> Vec<(usize, (i32, i32))> {
        let racing = crate::sim::beat::racing();
        let mut guests = Vec::new();
        // Index occupied seats once. Families sharing a venue can mingle,
        // and a large crowd still gives each person just one social benefit.
        let mut seats = crate::hashing::FxHashMap::default();
        for o in &self.organisms {
            if !o.alive || o.water_ticks > 0 || o.mounted_vehicle.is_some() {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id.as_str()) else {
                continue;
            };
            let here = (o.x as i32, o.y as i32);
            if chebyshev(here, center) <= CROWD && self.grid.get(here.0, here.1) != Tile::Fire {
                *seats.entry((center, here)).or_insert(0usize) += 1;
            }
        }
        let day = tick / DAY_LENGTH;
        let scarce = self.season() == "scarcity";
        for idx in 0..self.organisms.len() {
            let o = &self.organisms[idx];
            if !o.alive || o.water_ticks > 0 || o.mounted_vehicle.is_some() {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id.as_str()) else {
                continue;
            };
            let here = (o.x as i32, o.y as i32);
            // A call that ended on their way in can leave them in the crowd, short of a seat.
            let on_the_way = o
                .wander_target
                .filter(|&t| racing && o.journey.is_none() && chebyshev(t, center) <= SEATS);
            guests.extend(on_the_way.map(|target| (idx, target)));
            if chebyshev(here, center) <= CROWD {
                if self.grid.get(here.0, here.1) == Tile::Fire {
                    continue;
                }
                let company = (-CONVERSATION..=CONVERSATION).any(|dx| {
                    (-CONVERSATION..=CONVERSATION).any(|dy| {
                        let seat = (here.0 + dx, here.1 + dy);
                        seats
                            .get(&(center, seat))
                            .is_some_and(|&n| n > usize::from(seat == here))
                    })
                });
                if !company {
                    continue;
                }
                let o = &mut self.organisms[idx];
                o.comfort = (o.comfort + 0.001 * evening as f32).min(1.0);
                continue;
            }
            if on_the_way.is_some() {
                continue;
            }
            let fit = o.energy > 0.6 && o.hydration > 0.5 && o.health > 0.5;
            let free = o.journey.is_none()
                && o.wander_target.is_none()
                && o.work.is_none()
                && o.shift.is_none()
                && o.water_ticks == 0
                && o.mounted_vehicle.is_none()
                && o.nursing_until <= tick;
            let grown = AgeStage::from_age(o.age, o.max_age) != AgeStage::Infant
                && AgeStage::from_age(o.age, o.max_age) != AgeStage::Child;
            if !fit || !free || !grown || chebyshev(here, center) > CALL_REACH {
                continue;
            }
            if o.intent.is_some() || o.sickness.infection() >= 0.4 || o.fear_level > 0.55 {
                continue;
            }
            if scarce && o.inv_food == 0 && !o.tools.get("winter_provisions").is_some_and(|&n| n > 0) {
                continue;
            }
            let interest = o.traits.social_tendency * 0.55
                + o.loneliness * 0.45
                + if o.grief_ticks > 0 { 0.25 } else { 0. };
            let draw =
                o.id.as_str()
                    .bytes()
                    .fold(day, |v, c| v.wrapping_mul(131).wrapping_add(u64::from(c)));
            if (draw % 1000) as f32 >= interest * 1000. {
                continue;
            }
            let target = (
                center.0 + spread(idx, tick, 3, SEATS),
                center.1 + spread(idx, tick, 4, SEATS),
            );
            // Budget a tick per tile and leave time for one conversation.
            if remaining >= chebyshev(here, target) as u64 + 15 && self.set_outing_target(idx, target) {
                self.organisms[idx].think("heading to the gathering", tick);
                if racing {
                    guests.push((idx, target));
                }
            }
        }
        guests
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    /// A tribe of the first four people, living at (100, 100) on open grass with a campfire at (106, 100).
    fn tribe() -> Simulation {
        tribe_of(4)
    }
    fn tribe_of(size: usize) -> Simulation {
        let mut sim = Simulation::new(81);
        sim.organisms.truncate(size);
        for x in 85..=120 {
            for y in 85..=115 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.grid.set(106, 100, Tile::Campfire);
        sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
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
        s.settlements.buildings.clear();
        s.tick_count = 10 * DAY_LENGTH + DAY_LENGTH * 7 / 10;
        assert_eq!(s.season(), "scarcity");
        for o in &mut s.organisms {
            o.x = 96.;
            o.y = 100.;
            o.inv_food = 0;
            o.tools.clear();
            o.traits.social_tendency = 1.;
            o.loneliness = 1.;
            o.intent = None;
            o.sickness.set_infection(0.);
            o.fear_level = 0.;
        }
        s.organisms[1].inv_food = 1;
        s.organisms[2].tools.insert("winter_provisions".into(), 1);
        s.organisms[3].inv_food = 1;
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
        sim.settlements.buildings.clear();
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
            sim.settlements.buildings.push(b);
        }
        sim.settlements.buildings[1].stock = 3;
        for o in &mut sim.organisms {
            o.x = 100.;
            o.y = 100.;
            o.wealth = 2;
            o.energy = 0.6;
        }
        sim.organisms[0].specialty = Some("baker".into());
        sim.tick_count = dusk_tick();
        sim.tick_evening_gatherings();
        assert_eq!(sim.settlements.buildings[1].stock, 3);
        sim.tick_count += EVENING_TICKS / 2;
        sim.tick_evening_gatherings();
        assert_eq!(sim.settlements.buildings[1].stock, 2);
        assert_eq!(sim.organisms[0].wealth, 4);
        assert_eq!(sim.organisms[1].wealth, 0);
        assert!(sim.organisms[1].energy > 0.7);
        sim.tick_count = dusk_tick() + DAY_LENGTH;
        sim.tick_evening_gatherings();
        assert_eq!(sim.culture.evening_places["clan"], (108, 100));
        sim.settlements.buildings[2].damage = 0.8;
        assert_eq!(
            sim.evening_place("clan", (100, 100), sim.tick_count),
            Some((100, 100))
        );
    }

    #[test]
    fn neighborhood_supper_closes_and_recovers_without_spending_emergency_bread() {
        use crate::sim::settlements::buildings::Building;
        let mut sim = tribe();
        sim.settlements.buildings.clear();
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
            sim.settlements.buildings.push(b);
        }
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.x = if i < 2 { 100. } else { 124. };
            o.y = 100.;
            o.specialty = if i % 2 == 0 { Some("baker".into()) } else { None };
            o.energy = 0.6;
            o.wealth = 2;
        }
        sim.settlements.buildings[1].stock = 2;
        for day in 0..3 {
            sim.tick_count = dusk_tick() + day * DAY_LENGTH + EVENING_TICKS / 2;
            sim.tick_evening_gatherings();
        }
        assert_eq!(sim.settlements.buildings[1].stock, 2);
        assert_eq!(
            sim.evening_place("clan", (100, 100), sim.tick_count),
            Some((106, 100))
        );
        assert_eq!(sim.settlements.buildings[2].unsold_suppers, CLOSE_AFTER);
        assert_eq!(sim.state_json()["buildings"][2]["supper_closed"], true);
        sim.settlements.buildings[1].stock = 4;
        sim.organisms[1].wealth = 0;
        sim.tick_count += DAY_LENGTH;
        sim.tick_evening_gatherings();
        assert_eq!(sim.settlements.buildings[0].unsold_suppers, CLOSE_AFTER);
        assert_eq!(sim.settlements.buildings[2].unsold_suppers, 0);
        assert!(sim.state_json()["buildings"][2].get("supper_closed").is_none());
        assert_eq!(sim.organisms[2].wealth, 3);
        assert_eq!(sim.organisms[3].wealth, 1);
        assert_eq!(sim.settlements.buildings[1].stock, 3);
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
        s.settlements.buildings.clear();
        for (i, k) in [BK::Cafe, BK::Bakery].into_iter().enumerate() {
            let mut b = Building::new(i as u32 + 1, k, 100 + i as i32 * 6, 100, Some("clan".into()), 0);
            b.condition = 1.;
            s.settlements.buildings.push(b);
        }
        s.settlements.buildings[1].stock = 6;
        for o in &mut s.organisms {
            o.x = 100.;
            o.y = 100.;
            o.wealth = 0;
            o.specialty = None;
            o.partner_id = None;
        }
        s.organisms[0].specialty = Some("baker".into());
        s
    }
    #[test]
    fn family_pays_from_surplus() {
        let mut s = cafe();
        s.organisms[1].wealth = 2;
        for i in 2..4 {
            s.organisms[i].age = 800;
            s.organisms[i].parent_id = s.organisms[1].id.to_string();
            s.organisms[i].energy = 0.5;
        }
        s.supper();
        assert_eq!(s.organisms[1].wealth, 1);
        assert_eq!(s.organisms[0].wealth, 1);
        assert_eq!(s.settlements.buildings[1].stock, 5);
        assert!(s.organisms[2].energy > 0.6);
        assert_eq!(s.organisms[3].energy, 0.5);
    }
    #[test]
    fn closer_staffed_counter_wins_once() {
        let mut s = cafe();
        let mut shop = s.settlements.buildings[0].clone();
        shop.x = 104;
        shop.id = 3;
        s.settlements.buildings.push(shop);
        s.organisms[1].specialty = Some("baker".into());
        s.organisms[1].x = 104.;
        s.organisms[2].wealth = 2;
        s.organisms[2].energy = 0.5;
        s.organisms[2].x = 103.;
        s.supper();
        assert_eq!(s.organisms[0].wealth, 0);
        assert_eq!(s.organisms[1].wealth, 1);
        assert_eq!(s.organisms[2].wealth, 1);
        assert_eq!(s.settlements.buildings[1].stock, 5);
    }
    #[test]
    fn unsold_meals_prompt_price_cuts() {
        let mut s = cafe();
        s.settlements.buildings[0].kind = BK::Restaurant;
        for i in 1..3 {
            s.organisms[i].energy = 0.5;
            s.organisms[i].wealth = 1;
        }
        s.supper();
        assert_eq!(s.settlements.buildings[1].stock, 6);
        s.supper();
        assert_eq!(s.settlements.buildings[1].stock, 4);
        assert_eq!(s.organisms[0].wealth, 2);
        assert_eq!(s.economy.labor["clan"].receipts, 2);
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
        s.tribes.governments.insert("clan".into(), g);
        s.economy.labor.entry("clan".into()).or_default().recession = true;
        for i in 1..3 {
            s.organisms[i].energy = 0.3;
        }
        s.settlements.buildings[1].stock = 2;
        s.supper();
        assert_eq!(s.tribes.governments["clan"].treasury, 6);
        s.settlements.buildings[1].stock = 5;
        s.supper();
        assert_eq!(s.tribes.governments["clan"].treasury, 5);
        assert_eq!(s.organisms[0].wealth, 1);
        assert_eq!(s.settlements.buildings[1].stock, 4);
    }
    #[test]
    fn providers_open_stands_and_restart_closed_kitchens_with_real_stock() {
        for kind in [BK::MarketStall, BK::Restaurant] {
            let mut s = cafe();
            s.settlements.buildings[0].kind = kind;
            if kind == BK::Restaurant {
                s.settlements.buildings[0].unsold_suppers = CLOSE_AFTER;
            }
            s.settlements.buildings[1].stock = 0;
            for o in &mut s.organisms {
                o.specialty = None;
                o.inv_food = 3;
                o.fear_level = 0.;
                o.sickness.set_infection(0.);
                o.aspiration.clear();
            }
            s.organisms[2].aspiration = "provider".into();
            s.organisms[3].energy = 0.4;
            s.organisms[3].inv_food = 0;
            s.supper();
            assert_eq!(s.organisms[2].specialty, None);
            s.organisms[3].wealth = 1;
            s.supper();
            assert_eq!(s.organisms[2].wealth, 1);
            let job = if kind == BK::Restaurant {
                "baker"
            } else {
                "merchant"
            };
            assert_eq!(s.organisms[2].specialty.as_deref(), Some(job));
            assert_eq!(s.organisms[2].inv_food, 2);
            assert_eq!(s.organisms[3].wealth, 0);
            assert_eq!(s.economy.labor["clan"].receipts, 1);
            assert_eq!(s.settlements.buildings[0].unsold_suppers, 0);
        }
    }

    #[test]
    fn paid_trial_needs_a_real_sale() {
        let mut s = cafe();
        let o = &mut s.organisms[0];
        o.specialty = None;
        o.aspiration.clear();
        o.sickness.set_infection(0.);
        o.fear_level = 0.;
        s.organisms[1].energy = 0.5;
        s.organisms[1].wealth = 1;
        s.settlements.buildings[1].stock = 2;
        s.supper();
        assert_eq!(s.organisms[0].specialty, None);
        s.settlements.buildings[1].stock = 3;
        s.supper();
        assert_eq!(s.organisms[0].specialty.as_deref(), Some("baker"));
        assert_eq!(s.organisms[0].wealth, 1);
    }
    #[test]
    fn displaced_server_can_find_work_again() {
        for local in [false, true] {
            let mut s = cafe();
            s.organisms[0].aspiration.clear();
            s.organisms[0].sickness.set_infection(0.);
            s.organisms[0].fear_level = 0.;
            if !local {
                s.settlements.buildings[1].x = 130;
            }
            for _ in 0..3 {
                s.supper();
            }
            assert_eq!(s.organisms[0].specialty.is_some(), local);
            s.organisms[1].energy = 0.5;
            s.organisms[1].wealth = 1;
            s.supper();
            assert_eq!(s.organisms[0].specialty.as_deref(), Some("baker"));
            assert_eq!(s.settlements.buildings[0].unsold_suppers, 0);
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
        o.specialty = None;
        o.x = 91.;
        o.aspiration.clear();
        o.sickness.set_infection(0.);
        o.fear_level = 0.;
        o.intent = None;
        s.tick_evening_gatherings();
        assert_eq!(s.organisms[0].wander_target, Some((100, 101)));
        assert_eq!(s.organisms[0].specialty, None);
        assert_eq!(s.organisms[0].wealth, 0);
    }

    #[test]
    fn demand_shock_and_recovery_survive_a_reload() {
        use crate::sim::economy::livelihoods::close_day;
        let mut sim = tribe_of(12);
        sim.settlements.buildings = cafe().settlements.buildings;
        sim.settlements.buildings[1].x = 130;
        for o in &mut sim.organisms {
            o.x = 100.;
            o.y = 100.;
            o.wealth = 8;
            o.specialty = None;
            o.partner_id = None;
            o.aspiration.clear();
            o.sickness.set_infection(0.);
            o.fear_level = 0.;
            o.shift = None;
            o.work = None;
        }
        sim.organisms[0].specialty = Some("baker".into());
        let savings = |s: &Simulation| s.organisms.iter().map(|o| o.wealth).sum::<u32>();
        let initial = savings(&sim);
        let evening = |s: &mut Simulation, customers: bool| {
            s.tick_count += DAY_LENGTH;
            s.settlements.buildings[1].stock = 6;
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
        assert_eq!(sim.organisms[0].wealth, 14);
        for _ in 0..3 {
            evening(&mut sim, false);
        }
        assert!(sim.economy.labor["clan"].recession);
        assert_eq!(sim.economy.labor["clan"].sales, [0, 2, 2, 2, 0, 0, 0]);
        assert!(sim.organisms[0].specialty.is_none());
        let mut sim = Simulation::from_save(81, sim.to_save_state());
        assert!(sim.economy.labor["clan"].recession);
        assert_eq!(sim.settlements.buildings[0].unsold_suppers, CLOSE_AFTER);
        for _ in 0..3 {
            evening(&mut sim, true);
        }
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("baker"));
        assert_eq!(sim.economy.labor["clan"].rebound, 1);
        assert!(sim.economy.labor["clan"].recession);
        evening(&mut sim, true);
        assert!(!sim.economy.labor["clan"].recession);
        assert_eq!(savings(&sim), initial);
    }

    /// An evening at `stride` for a guest `away` tiles from the cafe: rounds of talk, introductions and suppers.
    fn evening_of(stride: u64, start: u64, away: f32) -> (u32, u32, u32) {
        use crate::sim::settlements::buildings::Building;
        let mut sim = tribe();
        sim.settlements.buildings.clear();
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
            sim.settlements.buildings.push(b);
        }
        sim.settlements.buildings[1].stock = 12;
        for o in &mut sim.organisms {
            (o.x, o.y) = (100., 100.);
            (o.wealth, o.joy_ticks) = (9, 0);
        }
        // The cook lives a short walk away and has to be called.
        sim.organisms[0].specialty = Some("baker".into());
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
            12 - sim.settlements.buildings[1].stock,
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
        sim.settlements.buildings.clear();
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
            sim.settlements.buildings.push(b);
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
            s.organisms[1].wealth = 2;
            s.organisms[1].energy = 0.5;
            for o in &mut s.organisms[1..] {
                o.specialty = Some("smith".into());
            }
            let mut g = Government::new("clan".into(), GovernmentKind::Republic, 1);
            if banned {
                g.laws.push(Law {
                    kind: LawKind::ChildLabour,
                    enacted_tick: 1,
                });
            }
            s.tribes.governments.insert("clan".into(), g);
            s.supper();
            assert_eq!(s.organisms[0].wealth, u32::from(!banned));
        }
    }
}
