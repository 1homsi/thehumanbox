use super::*;
use crate::intern::Sym;

/// Two tribes whose settlement centres are this close (Manhattan distance) can open a route.
pub(crate) const MERCHANT_ROUTE_REACH: u64 = 60;
/// How often merchants look for a new route to open.
pub(crate) const MERCHANT_ROUTE_SCAN_TICKS: u64 = 120;
/// How often routes are checked for a caravan to send.
pub(crate) const MERCHANT_DISPATCH_SCAN_TICKS: u64 = 30;
/// A route sends at most one caravan per this many ticks.
pub(crate) const CARAVAN_INTERVAL_TICKS: u64 = 240;
/// Most units of one good a merchant loads onto a caravan.
pub(crate) const MERCHANT_LOAD: u32 = 3;
/// Units of a good a donor keeps for their own needs.
const DONOR_KEEP: u32 = 2;
/// A tribe sends a good only when it has at least this many units per person to spare.
const SPARE_PER_PERSON: f32 = 2.0;
/// Land goods are made a few at a time, so a tribe that makes one sends it at a lower bar.
const LAND_SPARE_PER_PERSON: f32 = 0.1;
/// A tribe with this many units of a land good per person pays the era's price for it.
const LAND_FULL_PER_PERSON: f32 = 1.0;
/// Goods a merchant can carry between tribes: the staples, then what the land gives
/// (see `economy::LAND_GOODS`). Tools and water stay at home.
const TRADE_GOOD_COUNT: usize = 9;
const TRADE_GOODS: [&str; TRADE_GOOD_COUNT] = [
    "food", "wood", "stone", "clay", "salt", "ore", "spice", "ochre", "fur",
];

/// How long a war keeps its road closed after its last battle between the two tribes ends.
/// A battle lasts about fifteen ticks, far less than a caravan takes to cross, so without
/// this the closed road (and the bandits on it) would be gone before anyone could see it.
pub const WAR_ROAD_TICKS: u64 = 240;

/// Two tribes at war: a battle between them is still on, or ended less than `WAR_ROAD_TICKS`
/// ago, so no caravan passes between them.
pub(crate) fn route_is_embargoed(world: &impl Relations, first: &str, second: &str) -> bool {
    !first.is_empty()
        && !second.is_empty()
        && first != second
        && world.fought_within(first, second, WAR_ROAD_TICKS)
}

/// Caravans between tribes under an agreement leave twice as often.
fn caravan_interval(world: &impl Relations, first: &str, second: &str) -> u64 {
    if world.trade_treaty(first, second) {
        CARAVAN_INTERVAL_TICKS / 2
    } else {
        CARAVAN_INTERVAL_TICKS
    }
}

/// Longest wait bargaining without a common language adds, as a share of the interval.
const BARGAINING: f32 = 0.5;
/// Most a seller who cannot explain the goods loses on the price.
const POOR_BARGAIN: f32 = 0.25;

/// The units per person a tribe must have before it sends a good.
fn spare_per_person(good: &str) -> f32 {
    if is_land_good(good) {
        LAND_SPARE_PER_PERSON
    } else {
        SPARE_PER_PERSON
    }
}

pub(crate) fn has_route_between(economy: &Economy, first: &str, second: &str) -> bool {
    economy.trade_routes.iter().any(|route| {
        (route.lineage_a == first && route.lineage_b == second)
            || (route.lineage_a == second && route.lineage_b == first)
    })
}

/// A merchant opens a route to the nearest neighbouring tribe whose settlement
/// stands within reach of theirs and that has no route yet.
pub(crate) fn open_merchant_routes(economy: &mut Economy, world: &mut impl Market) {
    if economy.trade_routes.len() >= MAX_TRADE_ROUTES {
        return;
    }
    let mut centers = world.settlements(false);
    centers.retain(|_, centre| world.on_map(*centre));
    let merchants: Vec<usize> = (0..world.count())
        .filter(|&who| world.alive(who) && world.is_merchant(who))
        .collect();
    let mut without_partner: Vec<Sym> = Vec::new();
    for merchant_idx in merchants {
        if economy.trade_routes.len() >= MAX_TRADE_ROUTES {
            break;
        }
        let lineage = world.tribe(merchant_idx);
        if without_partner.contains(&lineage) {
            continue;
        }
        let Some(&center) = centers.get(lineage.as_str()) else {
            continue;
        };
        let mut best: Option<(u64, &String)> = None;
        for (other, other_center) in &centers {
            if *other == lineage
                || has_route_between(economy, &lineage, other)
                || route_is_embargoed(world, &lineage, other)
            {
                continue;
            }
            let distance = manhattan_distance(center, *other_center);
            // Friends reach further: a tribe under an agreement is worth the longer road.
            let reach = if world.trade_treaty(&lineage, other) {
                MERCHANT_ROUTE_REACH * 2
            } else {
                MERCHANT_ROUTE_REACH
            };
            if distance > reach {
                continue;
            }
            if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                best = Some((distance, other));
            }
        }
        let Some((_, partner)) = best else {
            without_partner.push(lineage);
            continue;
        };
        let partner = partner.clone();
        open_route(economy, world, merchant_idx, &partner);
    }
}

/// The goods a tribe has to spare that the other tribe is short of, with the
/// gap per person between the two tribes. Stock is compared per person, so a
/// big tribe is not a rich one by size alone.
fn surplus_goods(world: &impl Market, sender: &str, receiver: &str) -> Vec<(&'static str, f32)> {
    let (sender_people, sender_stock) = lineage_stock(world, sender);
    let (receiver_people, receiver_stock) = lineage_stock(world, receiver);
    if sender_people == 0 || receiver_people == 0 {
        return Vec::new();
    }
    TRADE_GOODS
        .iter()
        .enumerate()
        .filter_map(|(index, good)| {
            let sends = sender_stock[index] as f32 / sender_people as f32;
            let gets = receiver_stock[index] as f32 / receiver_people as f32;
            (sends >= spare_per_person(good) && gets < sends * 0.5).then_some((*good, sends - gets))
        })
        .collect()
}

/// The good for the next caravan on a route. The staples go first, by the largest
/// gap, as they always have: food, wood and stone are what a short tribe needs
/// most, so a land good never takes a caravan from them. A land good travels only
/// when no staple is spare and the other tribe is short of it; those goods then
/// take turns, by the route's history.
fn surplus_good(
    economy: &Economy,
    world: &impl Market,
    route_index: usize,
    sender: &str,
    receiver: &str,
) -> Option<&'static str> {
    let goods = surplus_goods(world, sender, receiver);
    let mut best_staple: Option<(f32, &'static str)> = None;
    for &(good, gap) in goods.iter().filter(|(good, _)| !is_land_good(good)) {
        if best_staple.is_none_or(|(best_gap, _)| gap > best_gap) {
            best_staple = Some((gap, good));
        }
    }
    if let Some((_, good)) = best_staple {
        return Some(good);
    }
    if goods.is_empty() {
        return None;
    }
    let route = &economy.trade_routes[route_index];
    let turn = (route.deliveries as usize).wrapping_add((world.now() / CARAVAN_INTERVAL_TICKS) as usize);
    goods.get(turn % goods.len()).map(|(good, _)| *good)
}

/// Living people in a tribe and their combined stock of each trade good.
fn lineage_stock(world: &impl Market, tribe: &str) -> (u32, [u32; TRADE_GOOD_COUNT]) {
    let mut people = 0u32;
    let mut stock = [0u32; TRADE_GOOD_COUNT];
    let Some(tribe) = Sym::existing(tribe) else {
        return (people, stock);
    };
    for who in (0..world.count()).filter(|&who| world.alive(who) && world.tribe(who) == tribe) {
        people += 1;
        for (index, good) in TRADE_GOODS.iter().enumerate() {
            stock[index] += world.stock(who, good);
        }
    }
    (people, stock)
}

/// Brings goods from the sender's people to the merchant, nearest first. Donors
/// keep a small reserve, so a merchant only takes a tribe's spare food or timber.
fn gather_for_merchant(world: &mut impl Market, sender: &str, merchant_idx: usize, good: &str, want: u32) {
    let at = world.spot(merchant_idx);
    let mut donors: Vec<(u64, String, usize)> = (0..world.count())
        .filter(|&who| who != merchant_idx && world.alive(who) && world.tribe(who) == sender)
        .map(|who| {
            (
                manhattan_distance(at, world.spot(who)),
                world.id(who).to_string(),
                who,
            )
        })
        .collect();
    donors.sort();
    let mut need = want.saturating_sub(world.stock(merchant_idx, good));
    for (_, _, donor_idx) in donors {
        if need == 0 {
            break;
        }
        // Staples keep a small reserve at home; land goods are all for trade.
        let keep = if is_land_good(good) { 0 } else { DONOR_KEEP };
        let spare = world.stock(donor_idx, good).saturating_sub(keep);
        let take = spare.min(need).min(world.room(merchant_idx, good));
        if take == 0 || !world.take(donor_idx, good, take) {
            continue;
        }
        let accepted = world.add(merchant_idx, good, take);
        need = need.saturating_sub(accepted);
    }
}

/// Sends one caravan from `sender` to `receiver` on the route, loaded by the
/// sender's merchant. Returns false when the sender has no merchant, nothing to
/// spare, or the route cannot carry it now.
fn send_merchant_caravan(
    economy: &mut Economy,
    world: &mut impl Market,
    route_index: usize,
    sender: &str,
    receiver: &str,
) -> bool {
    let Some(merchant_idx) = (0..world.count())
        .find(|&who| world.alive(who) && world.is_merchant(who) && world.tribe(who) == sender)
    else {
        return false;
    };
    let Some(good) = surplus_good(economy, world, route_index, sender, receiver) else {
        return false;
    };
    // Protect personal supplies before collecting goods earmarked for export.
    let reserve = if matches!(good, "food" | "water") {
        world.stock(merchant_idx, good).min(DONOR_KEEP)
    } else {
        0
    };
    gather_for_merchant(world, sender, merchant_idx, good, MERCHANT_LOAD + reserve);
    let carried = world
        .stock(merchant_idx, good)
        .saturating_sub(reserve)
        .min(MERCHANT_LOAD);
    if carried == 0 {
        return false;
    }
    if !dispatch_cargo_on_route_index(
        economy,
        world,
        merchant_idx,
        route_index,
        good.to_string(),
        carried,
    ) {
        return false;
    }
    // The price rises with scarcity: a tribe with none of the good in store pays
    // up to double the era's price for it.
    let (receiver_people, receiver_stock) = lineage_stock(world, receiver);
    let index = TRADE_GOODS.iter().position(|name| *name == good).unwrap_or(0);
    let per_person = receiver_stock[index] as f32 / receiver_people.max(1) as f32;
    let full = if is_land_good(good) {
        LAND_FULL_PER_PERSON
    } else {
        1.0
    };
    let scarcity = (1.0 - per_person / full).clamp(0.0, 1.0);
    let bargain = 1.0 - POOR_BARGAIN * (1.0 - world.understanding(sender, receiver));
    if let Some(caravan) = economy.caravans.last_mut() {
        let base = caravan.unit_price as f32;
        caravan.unit_price = (base * (1.0 + scarcity) * bargain).round().clamp(1.0, 200.0) as u32;
    }
    true
}

/// Each route with no caravan on the road and a full interval since its last
/// one sends a caravan from whichever side has goods to spare.
pub(crate) fn run_merchant_caravans(economy: &mut Economy, world: &mut impl Market) {
    let tick = world.now();
    for route_index in 0..economy.trade_routes.len() {
        if economy.caravans.len() >= MAX_CARAVANS {
            break;
        }
        let route = &economy.trade_routes[route_index];
        let (route_id, last_dispatch) = (route.id, route.last_dispatch_tick);
        let (lineage_a, lineage_b) = (route.lineage_a.clone(), route.lineage_b.clone());
        if route_is_embargoed(world, &lineage_a, &lineage_b) {
            continue;
        }
        let interval = caravan_interval(world, &lineage_a, &lineage_b);
        if last_dispatch != 0 && tick.saturating_sub(last_dispatch) < interval {
            continue;
        }
        if economy
            .caravans
            .iter()
            .any(|caravan| caravan.route_id == route_id)
        {
            continue;
        }
        let waited = tick.saturating_sub(last_dispatch);
        let longest = interval + (interval as f32 * BARGAINING) as u64;
        if last_dispatch != 0 && waited < longest {
            let strange = 1.0 - world.understanding(&lineage_a, &lineage_b);
            if waited < interval + (interval as f32 * BARGAINING * strange) as u64 {
                continue;
            }
        }
        // Alternate which side is tried first, so neither tribe always sends.
        let a_first = (u64::from(route_id) + tick / CARAVAN_INTERVAL_TICKS).is_multiple_of(2);
        let directions = if a_first {
            [(lineage_a.clone(), lineage_b.clone()), (lineage_b, lineage_a)]
        } else {
            [(lineage_b.clone(), lineage_a.clone()), (lineage_a, lineage_b)]
        };
        for (sender, receiver) in directions {
            if send_merchant_caravan(economy, world, route_index, &sender, &receiver) {
                break;
            }
        }
    }
}

/// Bandits raid caravans on the road while their two tribes are at war: each
/// caravan in transit between them is seized with a one-in-four chance at each scan.
pub(crate) fn raid_embargoed_caravans(economy: &mut Economy, world: &mut impl Market) {
    let tick = world.now();
    let exposed: Vec<usize> = economy
        .caravans
        .iter()
        .enumerate()
        .filter(|(_, caravan)| {
            caravan.departed_tick <= tick
                && tick < caravan.arrives_tick
                && route_is_embargoed(world, &caravan.sender_lineage, &caravan.receiver_lineage)
        })
        .map(|(index, _)| index)
        .collect();
    for index in exposed.into_iter().rev() {
        if world.roll() >= 0.25 {
            continue;
        }
        let caravan = economy.caravans.remove(index);
        let sender = world.tribe_name(&caravan.sender_lineage);
        let detail = format!(
            "bandits in the war between {sender} and {} seized {} {} from a caravan",
            world.tribe_name(&caravan.receiver_lineage),
            caravan.amount,
            caravan.cargo
        );
        world.event("trade", &sender, &detail);
    }
}
