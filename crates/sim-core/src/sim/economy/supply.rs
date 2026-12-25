//! Goods sent from towns that have plenty to towns that run short.

use std::collections::{BTreeMap, BTreeSet};

use super::chebyshev;
use super::ports::{StoreKind, Tally};
use super::relief::{befriends, Aid};
use super::trade_routes::{manhattan_distance, route_is_embargoed, send_cargo, CaravanKind};
use super::Economy;
use crate::sim::cosmos::DAY_LENGTH;

pub const SUPPLY_STEP: u64 = DAY_LENGTH;
const SUPPLY_PHASE: u64 = DAY_LENGTH * 3 / 4;
pub const GOODS: [&str; 3] = ["food", "wood", "stone"];
const NEED: [u32; 3] = [3, 1, 1];
const KEEP: [u32; 3] = [6, 3, 3];
const MIN_PEOPLE: usize = 3;
const MIN_LOAD: u32 = 6;
const MAX_LOAD: u32 = 24;
const MAX_PER_DAY: usize = 16;
const SUPPLY_REACH: i32 = 120;
const CANDIDATES: usize = 4;
const OVERLAND_REACH: i32 = 40;
const OVERLAND_COST: u64 = 2;
const HELD: u32 = 1;
const BUILD_STONE: u32 = 3;

#[derive(Clone, Copy, Debug)]
enum Source {
    Store(usize),
    Person(usize),
}

#[derive(Clone, Debug, Default)]
struct Ledger {
    id: u32,
    lineage: String,
    role: &'static str,
    centre: [i32; 2],
    people: Vec<usize>,
    stores: Vec<(usize, StoreKind)>,
    stock: [u32; 3],
    builders: u32,
    mill: bool,
    bakery: bool,
    granary: bool,
    bread: u32,
    /// Grain the ovens are about to need.
    flour: u32,
}

impl Ledger {
    fn building(&self, good: usize) -> u32 {
        if good == 0 {
            self.flour
        } else if good == 2 {
            self.builders * BUILD_STONE
        } else {
            0
        }
    }

    fn short(&self, good: usize) -> u32 {
        if self.people.len() < MIN_PEOPLE {
            return 0;
        }
        (NEED[good] * self.people.len() as u32 + self.building(good)).saturating_sub(self.stock[good])
    }

    fn spare(&self, good: usize) -> u32 {
        if self.people.len() < MIN_PEOPLE {
            return 0;
        }
        self.stock[good].saturating_sub(KEEP[good] * self.people.len() as u32 + self.building(good))
    }
}

pub(crate) fn tick_supply(economy: &mut Economy, world: &mut impl Aid) {
    let now = world.now();
    if now == 0 || !crate::sim::beat::lands(now, SUPPLY_STEP, SUPPLY_PHASE) {
        return;
    }
    let mut ledgers = ledgers(world);
    if ledgers.is_empty() {
        return;
    }
    for ledger in &ledgers {
        // Caravans unload into packs. Move only household surplus into
        // the local mill's grain reserve; total town stock is unchanged.
        let mut target = ledger.building(0);
        for &(store, kind) in &ledger.stores {
            if target == 0 {
                break;
            }
            if kind != StoreKind::Granary {
                continue;
            }
            target = target.saturating_sub(world.stock_in(store));
            for &who in &ledger.people {
                if target == 0 {
                    break;
                }
                let moved = world.stock(who, "food").saturating_sub(NEED[0]).min(target);
                world.take(who, "food", moved);
                world.put(store, moved);
                target -= moved;
            }
        }
        let (mut short, mut spare) = (0u8, 0u8);
        for good in 0..GOODS.len() {
            if ledger.short(good) >= MIN_LOAD {
                short |= 1 << good;
            }
            if ledger.spare(good) >= MIN_LOAD {
                spare |= 1 << good;
            }
        }
        world.mark_supply(ledger.id, short, spare);
    }
    match_supply(economy, world, &mut ledgers);
}

fn ledgers<W: Aid>(world: &W) -> Vec<Ledger> {
    let mut ledgers: Vec<Ledger> = world
        .towns()
        .into_iter()
        .map(|t| Ledger {
            id: t.id,
            lineage: t.tribe.to_string(),
            centre: t.centre,
            role: t.role,
            ..Default::default()
        })
        .collect();
    let mut by_lineage: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, l) in ledgers.iter().enumerate() {
        by_lineage.entry(l.lineage.clone()).or_default().push(i);
    }
    for home in world.households() {
        let town = by_lineage.get(home.tribe.as_str()).and_then(|towns| {
            towns
                .iter()
                .map(|&i| (chebyshev(ledgers[i].centre, home.home), ledgers[i].id, i))
                .filter(|&(d, _, _)| d <= W::TOWN_REACH)
                .min()
        });
        if let Some((_, _, i)) = town {
            let l = &mut ledgers[i];
            l.people.push(home.who);
            l.builders += u32::from(home.fetches_stone);
            for good in 0..GOODS.len() {
                l.stock[good] += u32::from(home.held[good]);
            }
        }
    }
    let index: BTreeMap<u32, usize> = ledgers.iter().enumerate().map(|(i, l)| (l.id, i)).collect();
    for store in world.stores() {
        let Some(&i) = store.town.and_then(|id| index.get(&id)) else {
            continue;
        };
        let town = &mut ledgers[i];
        if store.tribe.as_deref() != Some(town.lineage.as_str()) {
            continue;
        }
        match store.kind {
            StoreKind::Granary | StoreKind::Warehouse => {
                town.granary |= store.kind == StoreKind::Granary;
                town.stock[0] += store.stock;
                town.stores.push((store.index, store.kind));
            }
            StoreKind::Mill => town.mill = true,
            StoreKind::Bakery => {
                town.bakery = true;
                town.bread += store.stock;
            }
        }
    }
    for town in &mut ledgers {
        if town.mill && town.bakery && town.granary {
            // Order up to three baking cycles without overstocking the shelf.
            town.flour = W::SHELF.saturating_sub(town.bread).min(3 * W::BATCH);
        }
    }
    ledgers
}

fn supply_friends(world: &impl Aid, donor: &str, needy: &str) -> bool {
    donor == needy
        || (!route_is_embargoed(world, donor, needy) && befriends(world, donor, needy, &BTreeMap::new()))
}

fn match_supply(economy: &mut Economy, world: &mut impl Aid, ledgers: &mut [Ledger]) {
    let mut en_route: BTreeSet<([i32; 2], String)> = economy
        .caravans
        .iter()
        .filter(|c| c.kind == CaravanKind::Supply)
        .map(|c| (c.to, c.cargo.clone()))
        .collect();
    let mut sent = 0;
    for good in 0..GOODS.len() {
        let mut needy: Vec<(u32, u32, usize)> = ledgers
            .iter()
            .enumerate()
            .filter(|(_, l)| l.short(good) >= MIN_LOAD)
            .map(|(i, l)| {
                let buffer = if good == 0 { l.building(good) } else { 0 };
                (u32::MAX - l.short(good).saturating_sub(buffer), l.id, i)
            })
            .collect();
        needy.sort_unstable();
        for (_, _, n) in needy {
            if sent >= MAX_PER_DAY {
                return;
            }
            let to = ledgers[n].centre;
            if en_route.contains(&(to, GOODS[good].to_string())) {
                continue;
            }
            let mut near: Vec<(i32, u32, usize)> = ledgers
                .iter()
                .enumerate()
                .filter(|&(d, l)| {
                    d != n && l.spare(good) >= MIN_LOAD && chebyshev(l.centre, to) <= SUPPLY_REACH
                })
                .filter(|(_, l)| supply_friends(world, &l.lineage, &ledgers[n].lineage))
                .map(|(d, l)| (chebyshev(l.centre, to), l.id, d))
                .collect();
            near.sort_unstable();
            let donor = near
                .into_iter()
                .take(CANDIDATES)
                .filter_map(|(gap, id, d)| match world.way(ledgers[d].centre, to) {
                    Some(way) => Some((way.walk, id, d)),
                    None if gap <= OVERLAND_REACH => {
                        Some((OVERLAND_COST * manhattan_distance(ledgers[d].centre, to), id, d))
                    }
                    None => None,
                })
                .min();
            let Some((_, _, d)) = donor else {
                continue;
            };
            let want = ledgers[n].short(good).min(ledgers[d].spare(good)).min(MAX_LOAD);
            let taken = take_supply(world, &ledgers[d], good, want);
            let amount: u32 = taken.iter().map(|&(_, a)| a).sum();
            if amount == 0 {
                continue;
            }
            let (sender, receiver) = (ledgers[d].lineage.clone(), ledgers[n].lineage.clone());
            let from = ledgers[d].centre;
            if !send_cargo(
                economy,
                world,
                &sender,
                &receiver,
                from,
                to,
                GOODS[good],
                amount,
                CaravanKind::Supply,
            ) {
                give_back(world, good, &taken);
                continue;
            }
            let on_road = economy.caravans.last().is_some_and(|c| !c.way.is_empty());
            ledgers[d].stock[good] -= amount;
            ledgers[n].stock[good] += amount;
            en_route.insert((to, GOODS[good].to_string()));
            sent += 1;
            world.tally(Tally::Supply {
                good,
                amount,
                on_road,
                within: sender == receiver,
            });
            let (role, goods) = (ledgers[d].role, GOODS[good]);
            let detail = if sender == receiver {
                format!("sent {amount} {goods} from their {role} town to a town short of it")
            } else {
                format!(
                    "sent {amount} {goods} from their {role} town to the {}, who were short of it",
                    world.named(&receiver, "a tribe")
                )
            };
            world.event("trade", &world.named(&sender, "a tribe"), &detail);
        }
    }
}

fn take_supply(world: &mut impl Aid, ledger: &Ledger, good: usize, want: u32) -> Vec<(Source, u32)> {
    let mut taken = Vec::new();
    let mut left = want;
    if good == 0 {
        let mut stores = world.stores();
        stores.retain(|s| ledger.stores.iter().any(|&(store, _)| store == s.index));
        stores.sort_unstable_by_key(|s| (std::cmp::Reverse(s.stock), s.id, s.index));
        for store in stores {
            let take = store.stock.min(left);
            if take > 0 {
                world.draw(store.index, take);
                left -= take;
                taken.push((Source::Store(store.index), take));
            }
        }
    }
    let mut carriers: Vec<(u32, usize)> = ledger
        .people
        .iter()
        .map(|&who| (world.stock(who, GOODS[good]), who))
        .filter(|&(held, _)| held > HELD)
        .collect();
    carriers.sort_unstable_by_key(|&(held, who)| (std::cmp::Reverse(held), who));
    for (held, who) in carriers {
        if left == 0 {
            break;
        }
        let take = (held - HELD).min(left);
        world.take(who, GOODS[good], take);
        left -= take;
        taken.push((Source::Person(who), take));
    }
    taken
}

fn give_back(world: &mut impl Aid, good: usize, taken: &[(Source, u32)]) {
    for &(at, amount) in taken {
        match at {
            Source::Person(who) => world.give_back(who, GOODS[good], amount),
            Source::Store(store) => world.put(store, amount),
        }
    }
}

#[cfg(test)]
#[path = "supply_tests.rs"]
mod tests;
