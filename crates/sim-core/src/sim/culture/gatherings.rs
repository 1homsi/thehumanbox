//! Evening gatherings. As the light goes, about half of the fed and free
//! people of each settled tribe walk to the tribe's gathering place: its
//! tavern, inn, café or place of worship near home, or else its campfire.
//! There they stand together for the evening, and the company lifts their
//! spirits and eases loneliness. Festivals (see `festivals.rs`) remain the
//! big occasions; these gatherings happen every night.

use super::ports::*;
use crate::sim::cosmos::DAY_LENGTH;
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
fn is_gathering_place(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Tavern
            | BuildingKind::Inn
            | BuildingKind::Cafe
            | BuildingKind::Restaurant
            | BuildingKind::Temple
            | BuildingKind::Cathedral
            | BuildingKind::Shrine
            | BuildingKind::Mosque
            | BuildingKind::Synagogue
            | BuildingKind::Pagoda
    )
}

pub(crate) trait Gatherings: World {
    /// Where a tribe gathers in the evening of tick `at`: the nearest of its gathering buildings near home, else the nearest campfire near home.
    fn evening_place(&self, lineage: &str, home: (i32, i32), at: u64) -> Option<(i32, i32)> {
        let match_day = (at / DAY_LENGTH + 1).is_multiple_of(5);
        let building = self
            .venues()
            .iter()
            .filter(|b| b.owner_lineage().as_deref() == Some(lineage) && b.damage() < 0.5)
            .filter(|b| {
                b.unsold_suppers() < CLOSE_AFTER
                    && b.is_operational()
                    && (is_gathering_place(b.kind()) || (match_day && b.kind() == BuildingKind::Stadium))
            })
            .filter(|b| chebyshev((b.x(), b.y()), home) <= PLACE_REACH)
            .min_by_key(|b| {
                (
                    b.kind() != BuildingKind::Stadium,
                    chebyshev((b.x(), b.y()), home),
                    b.id(),
                )
            })
            .map(|b| (b.x(), b.y()));
        if building.is_some() {
            return building;
        }
        let mut best: Option<((i32, i32), i32)> = None;
        for dx in -FIRE_REACH..=FIRE_REACH {
            for dy in -FIRE_REACH..=FIRE_REACH {
                let p = (home.0 + dx, home.1 + dy);
                if self.tile(p.0, p.1) != Tile::Campfire {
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
        near: &impl Fn(&Self::Person) -> bool,
    ) -> Option<usize> {
        let o = &self.guests()[diner];
        if o.wealth() >= price {
            return Some(diner);
        }
        let child = matches!(o.age_stage(), AgeStage::Child | AgeStage::Teen);
        self.guests().iter().enumerate().find_map(|(i, p)| {
            let id = p.id().as_str();
            (i != server
                && i != diner
                && p.wealth() > price
                && near(p)
                && ((child && (o.parent_id() == id || o.father_id() == Some(id)))
                    || (o.partner_id() == Some(id) && p.partner_id() == Some(o.id().as_str()))))
            .then_some(i)
        })
    }

    /// One supper sitting. A baker can sell freshly baked bread in a
    /// nearby cafe, leaving the last two loaves for emergency rations.
    fn supper(&mut self) {
        let now = self.now();
        // Each neighborhood trades independently, even on stadium nights.
        let mut working = std::collections::BTreeSet::new();
        let mut served = std::collections::BTreeSet::new();
        let mut counters = Vec::new();
        let mut offers = Vec::new();
        for site in 0..self.venues().len() {
            let shop = &self.venues()[site];
            if !matches!(shop.kind(), BuildingKind::Cafe | BuildingKind::Restaurant)
                || !shop.is_operational()
                || shop.damage() >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage() else {
                continue;
            };

            let center = (shop.x(), shop.y());

            let nearby = |o: &Self::Person| {
                o.alive()
                    && o.lineage_id() == owner
                    && chebyshev((o.x() as i32, o.y() as i32), center) <= 3
                    && !o.has_mounted_vehicle()
            };
            let regular = self.guests().iter().enumerate().find_map(|(i, o)| {
                (nearby(o)
                    && o.specialty() == Some("baker")
                    && !working.contains(&i)
                    && !self.barred_from_work(o))
                .then_some(i)
            });
            let Some(server) = regular.or_else(|| {
                self.guests().iter().enumerate().find_map(|(i, o)| {
                    (nearby(o)
                        && !working.contains(&i)
                        && o.seeking()
                        && o.energy() > 0.6
                        && o.hydration() > 0.5
                        && o.fear_level() < 0.4
                        && !o.has_journey()
                        && !o.dreads_crafting())
                    .then_some(i)
                })
            }) else {
                continue;
            };
            working.insert(server);
            let counter = counters.len();
            counters.push((site, server, owner, 0u8));
            let start = offers.len();
            for (i, o) in self.guests().iter().enumerate() {
                if i != server && nearby(o) && o.energy() < 0.8 && o.age_stage() != AgeStage::Infant {
                    offers.push((
                        1u32,
                        chebyshev((o.x() as i32, o.y() as i32), center),
                        shop.id(),
                        i,
                        counter,
                    ));
                }
            }
            if shop.kind() == BuildingKind::Restaurant
                && shop.unsold_suppers() == 0
                && offers.len() - start >= 2
            {
                for offer in &mut offers[start..] {
                    offer.0 = 2;
                }
            }
        }
        offers.sort_unstable();
        for (price, _, _, i, counter) in offers {
            let (site, server, owner, count) = counters[counter];
            if served.contains(&i) || count >= 6 || self.guests()[server].wealth() > u32::MAX - price {
                continue;
            }
            let lineage = owner.as_str();
            let center = (self.venues()[site].x(), self.venues()[site].y());
            let nearby = |o: &Self::Person| {
                o.alive()
                    && o.lineage_id() == owner
                    && chebyshev((o.x() as i32, o.y() as i32), center) <= 3
                    && !o.has_mounted_vehicle()
            };
            if self.bread(lineage) <= 2 {
                continue;
            }
            let payer = self.supper_payer(i, server, price, &nearby);
            if payer.is_none()
                && !(price == 1
                    && self.guests()[i].energy() < 0.45
                    && self.recession(lineage)
                    && self.safety_net(lineage).is_some_and(|n| n > 5))
            {
                continue;
            };
            if !self.take_loaf(lineage) {
                continue;
            }
            counters[counter].3 += 1;
            served.insert(i);
            self.sale(lineage, price);

            if self.guests()[server].specialty().is_none() {
                let worker = &mut self.guests_mut()[server];
                worker.work_as(Some("baker".into()));
                self.event(now, "specialty", Who::Person(server), "found work serving supper");
            }
            let person = &mut self.guests_mut()[server];
            person.set_wealth(person.wealth() + price);
            self.guests_mut()[server].think("serving fresh bread", now);
            if let Some(payer) = payer {
                let person = &mut self.guests_mut()[payer];
                person.set_wealth(person.wealth() - price);
                if payer != i {
                    self.guests_mut()[payer].think("paying for family supper", now);
                }
            } else {
                self.subsidize(lineage);
            }
            let diner = &mut self.guests_mut()[i];

            diner.set_energy((diner.energy() + 0.2).min(1.));
            diner.think("sharing supper", now);
        }
        // After ordinary service, try a produce stand where demand went unmet.
        // Closed kitchens can pivot to produce even when the ovens are empty.
        for site in 0..self.venues().len() {
            let shop = &self.venues()[site];
            let reopening = matches!(shop.kind(), BuildingKind::Cafe | BuildingKind::Restaurant)
                && shop.unsold_suppers() >= CLOSE_AFTER;
            if !(reopening || matches!(shop.kind(), BuildingKind::Market | BuildingKind::MarketStall))
                || !shop.is_operational()
                || shop.damage() >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage() else {
                continue;
            };
            let center = (shop.x(), shop.y());
            let local = |o: &Self::Person| {
                o.alive()
                    && o.lineage_id() == owner
                    && !o.has_mounted_vehicle()
                    && chebyshev((o.x() as i32, o.y() as i32), center) <= 3
            };
            let Some((buyer, _)) = self
                .guests()
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    local(o)
                        && !served.contains(i)
                        && o.energy() < 0.6
                        && o.inv_food() == 0
                        && o.wealth() > 0
                        && o.age_stage() == AgeStage::Adult
                })
                .min_by(|(_, a), (_, b)| a.energy().total_cmp(&b.energy()))
            else {
                continue;
            };
            let existing = counters.iter().position(|c| c.0 == site);
            if existing.is_some_and(|k| counters[k].3 > 0) {
                continue;
            }
            let Some((seller, _)) = self
                .guests()
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    local(o)
                        && o.inv_food() >= 3
                        && o.energy() > 0.6
                        && o.wealth() < u32::MAX
                        && !o.has_journey()
                        && o.fear_level() < 0.4
                        && (!working.contains(i) || existing.is_some_and(|k| counters[k].1 == *i))
                        && (o.seeking()
                            || (o.age_stage() == AgeStage::Adult
                                && matches!(o.specialty(), Some("baker" | "merchant"))
                                && !o.has_shift()
                                && !o.has_work()))
                })
                .min_by_key(|(_, o)| (!matches!(o.aspiration(), "provider" | "connector"), o.wealth()))
            else {
                continue;
            };
            working.insert(seller);
            served.insert(buyer);
            let person = &mut self.guests_mut()[buyer];
            person.set_wealth(person.wealth() - 1);
            let person = &mut self.guests_mut()[buyer];
            person.set_energy(person.energy() + 0.2);
            self.guests_mut()[buyer].think("buying fresh produce", now);
            let vendor = &mut self.guests_mut()[seller];
            vendor.set_inv_food(vendor.inv_food() - 1);
            vendor.set_wealth(vendor.wealth() + 1);
            if vendor.specialty().is_none() {
                vendor.work_as(Some(if reopening { "baker" } else { "merchant" }.into()));
                self.event(now, "economy", Who::Person(seller), "opened a fresh food counter");
            }
            self.guests_mut()[seller].think("selling fresh produce", now);
            self.sale(&owner, 1);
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
            let shop = &self.venues()[site];
            let kind = shop.kind_name();
            let center = (shop.x(), shop.y());
            let misses = shop.unsold_suppers();
            let sold = count > 0;
            // A closed dining room drops out of evening gatherings. Walk-in
            // demand can reopen it only after a real sale with stock and staff.
            let next = if sold {
                0
            } else {
                misses.saturating_add(1).min(CLOSE_AFTER)
            };
            self.venues_mut()[site].leftovers(next);
            if (misses >= CLOSE_AFTER) != (next >= CLOSE_AFTER) {
                self.changed();
                if !sold
                    && self.guests()[server].age_stage() == AgeStage::Adult
                    && self.guests()[server].specialty() == Some("baker")
                    && !self.venues().iter().enumerate().any(|(j, b)| {
                        j != site
                            && b.owner_lineage() == Some(owner)
                            && matches!(
                                b.kind(),
                                BuildingKind::Bakery | BuildingKind::Restaurant | BuildingKind::Cafe
                            )
                            && b.is_operational()
                            && b.unsold_suppers() < CLOSE_AFTER
                            && b.damage() < 0.5
                            && chebyshev((b.x(), b.y()), center) <= 12
                    })
                {
                    let o = &mut self.guests_mut()[server];
                    o.work_as(None);
                    o.think("looking for another kitchen", now);
                    self.event(
                        now,
                        "economy",
                        Who::Person(server),
                        "lost a job when the kitchen closed",
                    );
                }
                let action = if sold { "reopened" } else { "closed" };
                self.event(
                    now,
                    "economy",
                    Who::Named(lineage),
                    &format!("The {kind} at {}, {} {action} for supper.", center.0, center.1),
                );
            }
        }
    }

    fn call_servers(&mut self) {
        let now = self.now();
        let mut called = std::collections::BTreeSet::new();
        for site in 0..self.venues().len() {
            let shop = &self.venues()[site];
            if !matches!(shop.kind(), BuildingKind::Cafe | BuildingKind::Restaurant)
                || !shop.is_operational()
                || shop.damage() >= 0.5
            {
                continue;
            }
            let Some(owner) = shop.owner_lineage() else {
                continue;
            };
            if self.bread(owner.as_str()) <= 2 {
                continue;
            }
            let center = (shop.x(), shop.y());
            let candidate =
                self.guests()
                    .iter()
                    .enumerate()
                    .filter_map(|(i, o)| {
                        if !o.alive()
                            || o.lineage_id() != owner
                            || called.contains(&i)
                            || o.has_journey()
                            || o.has_mounted_vehicle()
                            || o.fear_level() > 0.35
                            || o.energy() <= 0.6
                            || o.hydration() <= 0.5
                            || o.has_intent()
                            || o.wander_target().is_some()
                            || o.has_work()
                            || o.has_shift()
                            || o.age_stage() != AgeStage::Adult
                        {
                            return None;
                        }
                        let professional = o.specialty() == Some("baker");
                        let d = chebyshev((o.x() as i32, o.y() as i32), center);
                        (d <= CALL_REACH && (professional || (o.seeking() && !o.dreads_crafting())))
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
                    self.guests_mut()[i].think("walking to the kitchen", now);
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
        let mut tables = BTreeMap::new();
        for (i, o) in self.guests().iter().enumerate() {
            if !o.alive()
                || o.infection() >= 0.4
                || o.fear_level() > 0.55
                || o.water_ticks() > 0
                || o.has_shift()
                || o.has_work()
                || o.energy() < 0.3
                || o.hydration() < 0.3
                || o.has_journey()
                || o.age_stage() == AgeStage::Infant
            {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id().as_str()) else {
                continue;
            };
            let at = (o.x() as i32, o.y() as i32);
            if chebyshev(center, at) > CROWD {
                continue;
            }
            let place = (o.lineage_id(), at.0 / 4, at.1 / 4);
            tables.entry(place).or_insert_with(Vec::new).push(i);
        }
        for guests in tables.values_mut() {
            // Start with mourners, then isolated guests. Rotate ties as the
            // evening goes on so a lone guest at an odd table gets a turn.
            guests.sort_by_key(|&i| {
                let o = &self.guests()[i];
                (
                    o.grief_ticks() == 0,
                    o.loneliness() < 0.6,
                    (i as u64 + tick / 15) % 13,
                    i,
                )
            });
            guests.reverse();
            while guests.len() >= 2 {
                let i = guests.pop().unwrap();
                let me = &self.guests()[i];
                let partner = guests
                    .iter()
                    .rev()
                    .take(12)
                    .enumerate()
                    .filter_map(|(slot, &j)| {
                        let other = &self.guests()[j];
                        if me
                            .trust()
                            .get(other.id().as_str())
                            .is_some_and(|&v| v <= Self::rival_trust())
                            || other
                                .trust()
                                .get(me.id().as_str())
                                .is_some_and(|&v| v <= Self::rival_trust())
                        {
                            return None;
                        }
                        let familiar = me.partner_id() == Some(other.id().as_str())
                            || me.friend(other.id().as_str())
                            || other.friend(me.id().as_str());
                        let d = chebyshev(
                            (me.x() as i32, me.y() as i32),
                            (other.x() as i32, other.y() as i32),
                        );
                        Some((!familiar, d, slot))
                    })
                    .min();
                let Some((strangers, _, slot)) = partner else {
                    continue;
                };
                let j = guests.swap_remove(guests.len() - 1 - slot);
                for (who, peer) in [(i, j), (j, i)] {
                    let friend = &self.guests()[peer];
                    let id = friend.id();
                    let mourning = friend.grief_ticks() > 0;
                    let name = introductions.then(|| friend.name().to_string());
                    let guest = &mut self.guests_mut()[who];
                    guest.set_joy_ticks(guest.joy_ticks().saturating_add(45).min(1200));
                    guest.set_loneliness((guest.loneliness() - if strangers { 0.03 } else { 0.05 }).max(0.));
                    guest.set_grief_ticks(guest.grief_ticks().saturating_sub(if strangers { 2 } else { 6 }));
                    if let Some(name) = name {
                        let trust = guest.trust_mut(id.to_string());
                        *trust = (*trust + 0.06).min(1.);
                        if *trust >= 0.55 {
                            guest.add_friend(id.as_str(), &name, tick);
                        }
                        if !guest.has_intent() && !guest.has_shift() {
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

    fn tick_evening_gatherings(&mut self) {
        let tick = self.now();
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
        if falling || self.culture().evening_places.is_empty() {
            let homes: Vec<(String, (i32, i32))> = {
                let mut v: Vec<(String, (i32, i32))> = self
                    .homes()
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
            self.culture_mut().evening_places = places;
        }
        if falling {
            self.call_servers();
        }
        let places = std::mem::take(&mut self.culture_mut().evening_places);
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
        self.culture_mut().evening_places = places;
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
        for o in self.guests() {
            if !o.alive() || o.water_ticks() > 0 || o.has_mounted_vehicle() {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id().as_str()) else {
                continue;
            };
            let here = (o.x() as i32, o.y() as i32);
            if chebyshev(here, center) <= CROWD && self.tile(here.0, here.1) != Tile::Fire {
                *seats.entry((center, here)).or_insert(0usize) += 1;
            }
        }
        let day = tick / DAY_LENGTH;
        let scarce = self.scarcity();
        for idx in 0..self.guests().len() {
            let o = &self.guests()[idx];
            if !o.alive() || o.water_ticks() > 0 || o.has_mounted_vehicle() {
                continue;
            }
            let Some(&center) = places.get(o.lineage_id().as_str()) else {
                continue;
            };
            let here = (o.x() as i32, o.y() as i32);
            // A call that ended on their way in can leave them in the crowd, short of a seat.
            let on_the_way = o
                .wander_target()
                .filter(|&t| racing && !o.has_journey() && chebyshev(t, center) <= SEATS);
            guests.extend(on_the_way.map(|target| (idx, target)));
            if chebyshev(here, center) <= CROWD {
                if self.tile(here.0, here.1) == Tile::Fire {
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
                let o = &mut self.guests_mut()[idx];
                o.set_comfort((o.comfort() + 0.001 * evening as f32).min(1.0));
                continue;
            }
            if on_the_way.is_some() {
                continue;
            }
            let fit = o.energy() > 0.6 && o.hydration() > 0.5 && o.health() > 0.5;
            let free = !o.has_journey()
                && o.wander_target().is_none()
                && !o.has_work()
                && !o.has_shift()
                && o.water_ticks() == 0
                && !o.has_mounted_vehicle()
                && o.nursing_until() <= tick;
            let grown = o.age_stage() != AgeStage::Infant && o.age_stage() != AgeStage::Child;
            if !fit || !free || !grown || chebyshev(here, center) > CALL_REACH {
                continue;
            }
            if o.has_intent() || o.infection() >= 0.4 || o.fear_level() > 0.55 {
                continue;
            }
            if scarce && o.inv_food() == 0 && o.provisions() == 0 {
                continue;
            }
            let interest = o.social_tendency() * 0.55
                + o.loneliness() * 0.45
                + if o.grief_ticks() > 0 { 0.25 } else { 0. };
            let draw = o
                .id()
                .as_str()
                .bytes()
                .fold(day, |v, c| v.wrapping_mul(131).wrapping_add(u64::from(c)));
            if (draw % 1000) as f32 >= interest * 1000. {
                continue;
            }
            let target = (
                center.0 + Self::spread(idx, tick, 3, SEATS),
                center.1 + Self::spread(idx, tick, 4, SEATS),
            );
            // Budget a tick per tile and leave time for one conversation.
            if remaining >= chebyshev(here, target) as u64 + 15 && self.set_outing_target(idx, target) {
                self.guests_mut()[idx].think("heading to the gathering", tick);
                if racing {
                    guests.push((idx, target));
                }
            }
        }
        guests
    }
}
impl<T: World> Gatherings for T {}

fn chebyshev(a: Place, b: Place) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

#[cfg(test)]
#[path = "gatherings_tests.rs"]
mod tests;
