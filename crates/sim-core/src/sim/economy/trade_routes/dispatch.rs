use super::*;
use crate::intern::Sym;

/// What someone could spare for a caravan: the good they have most of, and how much of it goes.
pub(crate) fn cargo_candidate(world: &impl Market, who: usize) -> Option<(String, u32)> {
    let keep = if world.energy(who) < 0.45 { 2 } else { 1 };
    let staples = [
        ("wood", 0, 0u8),
        ("stone", 0, 1),
        ("food", keep, 2),
        ("water", 1, 3),
    ];
    let mut candidates: Vec<(String, u32, u8)> = staples
        .into_iter()
        .map(|(good, keep, rank)| {
            (
                good.to_string(),
                world.stock(who, good).saturating_sub(keep),
                rank,
            )
        })
        .collect();
    candidates.extend(world.land_goods(who).into_iter().map(|(good, n)| (good, n, 5)));
    candidates.extend(world.spare_tools(who).into_iter().map(|(tool, n)| (tool, n, 4)));
    candidates
        .into_iter()
        .filter(|(_, count, _)| *count > 0)
        .max_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| b.2.cmp(&a.2))
                .then_with(|| b.0.cmp(&a.0))
        })
        .map(|(cargo, available, _)| (cargo, available.min(3)))
}

pub(crate) fn route_direction(
    route: &TradeRoute,
    sender_lineage: &str,
) -> Option<([i32; 2], [i32; 2], String)> {
    if route.lineage_a == sender_lineage {
        Some((route.a_center, route.b_center, route.lineage_b.clone()))
    } else if route.lineage_b == sender_lineage {
        Some((route.b_center, route.a_center, route.lineage_a.clone()))
    } else {
        None
    }
}

/// The route a caravan from `actor_idx` would take. `fresh` checks each destination against a fresh
/// census, for a caravan really being sent; the cheaper per-tick snapshots serve a check of whether one
/// could be.
pub(crate) fn dispatch_route_index(
    economy: &Economy,
    world: &impl Market,
    who: usize,
    fresh: bool,
) -> Option<usize> {
    if !world.alive(who) || economy.caravans.len() >= MAX_CARAVANS || cargo_candidate(world, who).is_none() {
        return None;
    }
    let tribe = world.tribe(who);
    if tribe.is_empty() {
        return None;
    }
    let mut candidates: Vec<(usize, u64, u32, usize, &str)> = economy
        .trade_routes
        .iter()
        .enumerate()
        .filter_map(|(index, route)| {
            let receiver = if route.lineage_a == tribe {
                route.lineage_b.as_str()
            } else if route.lineage_b == tribe {
                route.lineage_a.as_str()
            } else {
                return None;
            };
            if receiver.is_empty() || tribe == receiver || route_is_embargoed(world, &tribe, receiver) {
                return None;
            }
            let active = economy
                .caravans
                .iter()
                .filter(|caravan| caravan.route_id == route.id)
                .count();
            (active < MAX_CARAVANS_PER_ROUTE).then_some((
                active,
                route.last_dispatch_tick,
                route.id,
                index,
                receiver,
            ))
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    candidates.sort_unstable();
    let mut towns = vec![tribe.as_str()];
    towns.extend(candidates.iter().map(|c| c.4));
    let centres = world.town_centres(&towns, fresh);
    centres[0]?;
    candidates
        .iter()
        .zip(&centres[1..])
        .find(|(_, centre)| centre.is_some())
        .map(|(candidate, _)| candidate.3)
}

pub(crate) fn can_dispatch_caravan(economy: &Economy, world: &impl Market, who: usize) -> bool {
    dispatch_route_index(economy, world, who, false).is_some()
}

pub(crate) fn dispatch_caravan_on_route_index(
    economy: &mut Economy,
    world: &mut impl Market,
    actor_idx: usize,
    route_index: usize,
) -> bool {
    let Some((cargo, amount)) = cargo_candidate(world, actor_idx) else {
        return false;
    };
    dispatch_cargo_on_route_index(economy, world, actor_idx, route_index, cargo, amount)
}

/// Sends `amount` of `cargo` from the actor's own inventory on the route.
pub(crate) fn dispatch_cargo_on_route_index(
    economy: &mut Economy,
    world: &mut impl Market,
    actor_idx: usize,
    route_index: usize,
    cargo: String,
    amount: u32,
) -> bool {
    if !world.alive(actor_idx) {
        return false;
    }
    let actor_lineage = world.tribe(actor_idx);
    let actor_name = world.name(actor_idx);
    let Some(route) = economy.trade_routes.get(route_index) else {
        return false;
    };
    let receiver_lineage = if route.lineage_a == actor_lineage {
        route.lineage_b.clone()
    } else if route.lineage_b == actor_lineage {
        route.lineage_a.clone()
    } else {
        return false;
    };
    let Some((actor_center, receiver_center)) = endpoints_now(world, &actor_lineage, &receiver_lineage)
    else {
        return false;
    };
    let (canonical_a, canonical_a_center, canonical_b, canonical_b_center) = canonical_endpoints(
        actor_lineage.to_string(),
        actor_center,
        receiver_lineage,
        receiver_center,
    );
    if route.lineage_a != canonical_a || route.lineage_b != canonical_b {
        return false;
    }
    if amount == 0 {
        return false;
    }
    let used_caravan_ids: HashSet<u32> = economy.caravans.iter().map(|caravan| caravan.id).collect();
    let Some(id) = allocate_available_id(&mut economy.next_caravan_id, &used_caravan_ids) else {
        return false;
    };

    {
        let route = &mut economy.trade_routes[route_index];
        route.a_center = canonical_a_center;
        route.b_center = canonical_b_center;
    }
    let Some((from, to, receiver_lineage)) =
        route_direction(&economy.trade_routes[route_index], &actor_lineage)
    else {
        return false;
    };
    let centre = to;
    // A town with a working market takes its caravans at the market, not at the town centre.
    let to = market_square(world, &receiver_lineage).unwrap_or(to);
    if !world.on_map(from) || !world.on_map(to) {
        return false;
    }
    if !world.take(actor_idx, &cargo, amount) {
        return false;
    }

    // A caravan on a road makes better time: a route that runs entirely on road takes
    // `CARAVAN_ROAD_HASTE` less time than the same distance over open ground.
    let way = world.way(from, centre);
    let (walk, on_road) = match &way {
        Some(way) => (
            way.walk.max(manhattan_distance(from, to)),
            CARAVAN_ROAD_HASTE + CARAVAN_GRADE_HASTE * f64::from(way.grade),
        ),
        None => (
            manhattan_distance(from, to),
            f64::from(world.road_share(from, to)) * CARAVAN_ROAD_HASTE,
        ),
    };
    let open_ticks = walk.saturating_mul(4).clamp(60, MAX_CARAVAN_TRAVEL_TICKS);
    let travel_ticks = ((open_ticks as f64) * (1.0 - on_road)).round() as u64;
    let straight = f64::from(from[0] - centre[0]).hypot(f64::from(from[1] - centre[1]));
    world.caravan_left(way.as_ref(), straight);
    let age = world.age(&actor_lineage).unwrap_or(Age::Iron);
    let unit_price = PriceTable::for_age(age).price_for(age, &cargo).clamp(1, 100);
    let route_id = economy.trade_routes[route_index].id;
    economy.trade_routes[route_index].last_dispatch_tick = world.now();
    economy.caravans.push(Caravan {
        id,
        route_id,
        sender_lineage: actor_lineage.to_string(),
        receiver_lineage: receiver_lineage.clone(),
        sender_org_id: world.id(actor_idx).to_string(),
        cargo: cargo.clone(),
        amount,
        unit_price,
        departed_tick: world.now(),
        arrives_tick: world.now().saturating_add(travel_ticks),
        from,
        to,
        way: way.map(|w| w.legs).unwrap_or_default(),
        dispatch_state: String::new(),
        kind: CaravanKind::Trade,
    });

    let receiver_name = world.tribe_name(&receiver_lineage);
    world.event(
        "trade",
        &actor_name,
        &format!("{actor_name} dispatched a caravan carrying {amount} {cargo} toward {receiver_name}"),
    );
    true
}

pub(crate) fn dispatch_caravan_on_route(economy: &mut Economy, world: &mut impl Market, who: usize) -> bool {
    match dispatch_route_index(economy, world, who, true) {
        Some(route) => dispatch_caravan_on_route_index(economy, world, who, route),
        None => false,
    }
}

/// Whether one of `partners` is of a tribe the actor's could open its first route to.
pub(crate) fn can_open_route(economy: &Economy, world: &impl Market, who: usize, partners: &[usize]) -> bool {
    if economy.trade_routes.len() >= MAX_TRADE_ROUTES || !world.alive(who) {
        return false;
    }
    let tribe = world.tribe(who);
    let mut tried: Vec<Sym> = Vec::new();
    for &partner in partners {
        if partner >= world.count() || !world.alive(partner) {
            continue;
        }
        let other = world.tribe(partner);
        if other == tribe || tried.contains(&other) {
            continue;
        }
        tried.push(other);
        if tribe.is_empty() || other.is_empty() || has_route_between(economy, &tribe, &other) {
            continue;
        }
        let centres = world.town_centres(&[tribe.as_str(), other.as_str()], false);
        if centres[0].is_none() {
            return false;
        }
        if centres[1].is_some() {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn send_cargo(
    economy: &mut Economy,
    world: &mut impl Market,
    sender: &str,
    receiver: &str,
    from: [i32; 2],
    to: [i32; 2],
    cargo: &str,
    amount: u32,
    kind: CaravanKind,
) -> bool {
    if amount == 0
        || (kind != CaravanKind::Supply && sender == receiver)
        || (kind == CaravanKind::Supply && from == to)
        || !world.on_map(from)
        || !world.on_map(to)
    {
        return false;
    }
    let used: HashSet<u32> = economy.caravans.iter().map(|caravan| caravan.id).collect();
    let Some(id) = allocate_available_id(&mut economy.next_caravan_id, &used) else {
        return false;
    };
    let way = world.way(from, to);
    let (walk, haste) = match &way {
        Some(way) => (
            way.walk.max(manhattan_distance(from, to)),
            CARAVAN_ROAD_HASTE + CARAVAN_GRADE_HASTE * f64::from(way.grade),
        ),
        None => (
            manhattan_distance(from, to),
            f64::from(world.road_share(from, to)) * CARAVAN_ROAD_HASTE,
        ),
    };
    let open_ticks = walk.saturating_mul(4).clamp(60, MAX_CARAVAN_TRAVEL_TICKS);
    let travel_ticks = ((open_ticks as f64) * (1.0 - haste)).round() as u64;
    if let Some(way) = &way {
        world.travel(way);
    }
    economy.caravans.push(Caravan {
        id,
        route_id: 0,
        sender_lineage: sender.to_string(),
        receiver_lineage: receiver.to_string(),
        sender_org_id: String::new(),
        cargo: cargo.to_string(),
        amount,
        unit_price: 0,
        departed_tick: world.now(),
        arrives_tick: world.now().saturating_add(travel_ticks),
        from,
        to,
        way: way.map(|w| w.legs).unwrap_or_default(),
        dispatch_state: String::new(),
        kind,
    });
    true
}
