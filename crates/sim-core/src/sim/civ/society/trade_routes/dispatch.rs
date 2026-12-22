use super::*;

pub(super) fn cargo_candidate(sim: &Simulation, actor_idx: usize) -> Option<(String, u32)> {
    let actor = sim.organisms.get(actor_idx)?;
    let mut candidates = vec![
        ("wood".to_string(), u32::from(actor.inv_wood), 0u8),
        ("stone".to_string(), u32::from(actor.inv_stone), 1u8),
        (
            "food".to_string(),
            u32::from(
                actor
                    .inv_food
                    .saturating_sub(if actor.energy < 0.45 { 2 } else { 1 }),
            ),
            2u8,
        ),
        (
            "water".to_string(),
            u32::from(actor.inv_water.saturating_sub(1)),
            3u8,
        ),
    ];
    let mut tool_names: Vec<&String> = actor
        .tools
        .keys()
        .filter(|name| name.as_str() != "winter_provisions")
        .collect();
    tool_names.sort();
    candidates.extend(
        actor
            .goods
            .iter()
            .map(|(name, &count)| (name.clone(), u32::from(count), 5u8)),
    );
    candidates.extend(tool_names.into_iter().map(|name| {
        (
            name.clone(),
            // The gear they work with stays with them.
            u32::from(actor.tools.get(name).copied().unwrap_or(0))
                .saturating_sub(u32::from(crate::organism::gear::Gear::from_key(name).is_some())),
            4u8,
        )
    }));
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

pub(super) fn consume_cargo(sim: &mut Simulation, actor_idx: usize, cargo: &str, amount: u32) -> bool {
    let Some(actor) = sim.organisms.get_mut(actor_idx) else {
        return false;
    };
    let amount = u8::try_from(amount).unwrap_or(u8::MAX);
    if is_land_good(cargo) {
        return actor.take_land_good(cargo, amount);
    }
    let slot = match cargo {
        "food" => &mut actor.inv_food,
        "water" => &mut actor.inv_water,
        "wood" => &mut actor.inv_wood,
        "stone" => &mut actor.inv_stone,
        tool => {
            let Some(slot) = actor.tools.get_mut(tool) else {
                return false;
            };
            if *slot < amount {
                return false;
            }
            *slot -= amount;
            if *slot == 0 {
                actor.tools.remove(tool);
            }
            return true;
        }
    };
    if *slot < amount {
        return false;
    }
    *slot -= amount;
    true
}

pub(super) fn route_direction(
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
pub(super) fn dispatch_route_index(
    sim: &Simulation,
    actor_idx: usize,
    partner_lineage: Option<&str>,
    fresh: bool,
) -> Option<usize> {
    let actor = sim.organisms.get(actor_idx).filter(|organism| organism.alive)?;
    if sim.caravans.len() >= MAX_CARAVANS || cargo_candidate(sim, actor_idx).is_none() {
        return None;
    }

    let actor_lineage = actor.lineage_id;
    let snapshots = std::cell::OnceCell::new();
    let actor_centre = std::cell::OnceCell::new();
    let reachable = |receiver: &str| {
        if actor_lineage.is_empty() || receiver.is_empty() || actor_lineage == receiver {
            return false;
        }
        let snapshots = snapshots.get_or_init(|| {
            if fresh {
                std::sync::Arc::new(settlements::snapshots(sim))
            } else {
                settlements::snapshots_this_tick(sim)
            }
        });
        actor_centre
            .get_or_init(|| town_centre(sim, snapshots, &actor_lineage))
            .is_some()
            && town_centre(sim, snapshots, receiver).is_some()
    };
    let mut candidates: Vec<(usize, usize, u64, u32)> = sim
        .trade_routes
        .iter()
        .enumerate()
        .filter_map(|(route_index, route)| {
            let receiver_lineage = if route.lineage_a == actor_lineage {
                route.lineage_b.as_str()
            } else if route.lineage_b == actor_lineage {
                route.lineage_a.as_str()
            } else {
                return None;
            };
            if partner_lineage.is_some_and(|requested| requested != receiver_lineage)
                || !reachable(receiver_lineage)
                || route_is_embargoed(sim, &actor_lineage, receiver_lineage)
            {
                return None;
            }
            let active = sim
                .caravans
                .iter()
                .filter(|caravan| caravan.route_id == route.id)
                .count();
            (active < MAX_CARAVANS_PER_ROUTE).then_some((
                route_index,
                active,
                route.last_dispatch_tick,
                route.id,
            ))
        })
        .collect();
    candidates.sort_unstable_by_key(|(_, active, last_dispatch_tick, route_id)| {
        (*active, *last_dispatch_tick, *route_id)
    });
    candidates.first().map(|(route_index, _, _, _)| *route_index)
}

pub fn can_dispatch_caravan(sim: &Simulation, actor_idx: usize) -> bool {
    dispatch_route_index(sim, actor_idx, None, false).is_some()
}

pub(super) fn dispatch_caravan_on_route_index(
    sim: &mut Simulation,
    actor_idx: usize,
    route_index: usize,
) -> bool {
    let Some((cargo, amount)) = cargo_candidate(sim, actor_idx) else {
        return false;
    };
    dispatch_cargo_on_route_index(sim, actor_idx, route_index, cargo, amount)
}

/// Sends `amount` of `cargo` from the actor's own inventory on the route.
pub(super) fn dispatch_cargo_on_route_index(
    sim: &mut Simulation,
    actor_idx: usize,
    route_index: usize,
    cargo: String,
    amount: u32,
) -> bool {
    let Some(actor) = sim.organisms.get(actor_idx).filter(|organism| organism.alive) else {
        return false;
    };
    let actor_lineage = actor.lineage_id;
    let actor_id = actor.id;
    let actor_name = actor.name.clone();
    let Some(route) = sim.trade_routes.get(route_index) else {
        return false;
    };
    let receiver_lineage = if route.lineage_a == actor_lineage {
        route.lineage_b.clone()
    } else if route.lineage_b == actor_lineage {
        route.lineage_a.clone()
    } else {
        return false;
    };
    let Some((actor_center, receiver_center)) =
        settlement_endpoints_now(sim, &actor_lineage, &receiver_lineage)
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
    let used_caravan_ids: HashSet<u32> = sim.caravans.iter().map(|caravan| caravan.id).collect();
    let Some(id) = allocate_available_id(&mut sim.next_caravan_id, &used_caravan_ids) else {
        return false;
    };

    {
        let route = &mut sim.trade_routes[route_index];
        route.a_center = canonical_a_center;
        route.b_center = canonical_b_center;
    }
    let Some((from, to, receiver_lineage)) = route_direction(&sim.trade_routes[route_index], &actor_lineage)
    else {
        return false;
    };
    let centre = to;
    // A town with a working market takes its caravans at the market, not at the town centre.
    let to = market_square(sim, &receiver_lineage).unwrap_or(to);
    if !valid_world_point(from) || !valid_world_point(to) {
        return false;
    }
    if !consume_cargo(sim, actor_idx, &cargo, amount) {
        return false;
    }

    // A caravan on a road makes better time: a route that runs entirely on road takes
    // `CARAVAN_ROAD_HASTE` less time than the same distance over open ground.
    let way = crate::sim::civ::land::road_net::caravan_way(sim, from, centre);
    let (walk, on_road) = match &way {
        Some(way) => (
            way.walk.max(manhattan_distance(from, to)),
            CARAVAN_ROAD_HASTE + CARAVAN_GRADE_HASTE * f64::from(way.grade),
        ),
        None => (
            manhattan_distance(from, to),
            f64::from(sim.grid.road_share(from, to)) * CARAVAN_ROAD_HASTE,
        ),
    };
    let open_ticks = walk.saturating_mul(4).clamp(60, MAX_CARAVAN_TRAVEL_TICKS);
    let travel_ticks = ((open_ticks as f64) * (1.0 - on_road)).round() as u64;
    let straight = f64::from(from[0] - centre[0]).hypot(f64::from(from[1] - centre[1]));
    match &way {
        Some(way) => {
            sim.road_net.stats.caravans_on_roads += 1;
            sim.road_net.stats.caravan_path += way.length;
            sim.road_net.stats.caravan_straight += straight;
            for edge in sim
                .road_net
                .edges
                .iter_mut()
                .filter(|e| way.legs.iter().any(|&(id, _)| id == e.id))
            {
                edge.traffic = edge
                    .traffic
                    .saturating_add(crate::sim::civ::land::road_net::CARAVAN_TRAFFIC);
                edge.last_used = sim.tick_count;
            }
        }
        None => sim.road_net.stats.caravans_off_roads += 1,
    }
    let era = sim
        .lineage_eras
        .get(actor_lineage.as_str())
        .copied()
        .unwrap_or(crate::sim::era::Era::Iron);
    let unit_price = PriceTable::for_era(era).price_for(era, &cargo).clamp(1, 100);
    let route_id = sim.trade_routes[route_index].id;
    sim.trade_routes[route_index].last_dispatch_tick = sim.tick_count;
    sim.caravans.push(Caravan {
        id,
        route_id,
        sender_lineage: actor_lineage.to_string(),
        receiver_lineage: receiver_lineage.clone(),
        sender_org_id: actor_id.to_string(),
        cargo: cargo.clone(),
        amount,
        unit_price,
        departed_tick: sim.tick_count,
        arrives_tick: sim.tick_count.saturating_add(travel_ticks),
        from,
        to,
        way: way.map(|w| w.legs).unwrap_or_default(),
        dispatch_state: String::new(),
        kind: CaravanKind::Trade,
    });

    let receiver_name = sim
        .lineage_names
        .get(&receiver_lineage)
        .cloned()
        .unwrap_or(receiver_lineage);
    push_event(
        &mut sim.events,
        sim.tick_count,
        "trade",
        &actor_name,
        &format!("{actor_name} dispatched a caravan carrying {amount} {cargo} toward {receiver_name}"),
    );
    true
}

pub fn dispatch_caravan_on_route(sim: &mut Simulation, actor_idx: usize) -> bool {
    let Some(route_index) = dispatch_route_index(sim, actor_idx, None, true) else {
        return false;
    };
    dispatch_caravan_on_route_index(sim, actor_idx, route_index)
}

pub fn dispatch_caravan(sim: &mut Simulation, actor_idx: usize, partner_idx: usize) -> bool {
    let Some(actor) = sim.organisms.get(actor_idx).filter(|organism| organism.alive) else {
        return false;
    };
    let Some(partner) = sim.organisms.get(partner_idx).filter(|organism| organism.alive) else {
        return false;
    };
    if actor.lineage_id == partner.lineage_id {
        return false;
    }
    let partner_lineage = partner.lineage_id;
    let Some(route_index) = dispatch_route_index(sim, actor_idx, Some(&partner_lineage), true) else {
        return false;
    };
    dispatch_caravan_on_route_index(sim, actor_idx, route_index)
}

pub fn action_is_possible(sim: &Simulation, actor_idx: usize, action: usize, nearby: &[usize]) -> bool {
    let Some(actor) = sim.organisms.get(actor_idx).filter(|organism| organism.alive) else {
        return false;
    };
    match action {
        287 => {
            if sim.trade_routes.len() >= MAX_TRADE_ROUTES {
                return false;
            }
            let mut actor_centre = None;
            let mut tried: Vec<crate::intern::Sym> = Vec::new();
            nearby.iter().copied().any(|partner_idx| {
                let Some(partner) = sim.organisms.get(partner_idx).filter(|organism| organism.alive) else {
                    return false;
                };
                if partner.lineage_id == actor.lineage_id || tried.contains(&partner.lineage_id) {
                    return false;
                }
                tried.push(partner.lineage_id);
                if actor_centre
                    .get_or_insert_with(|| settlement_centre(sim, &actor.lineage_id))
                    .is_none()
                    || settlement_centre(sim, &partner.lineage_id).is_none()
                {
                    return false;
                }
                let (lineage_a, lineage_b) = if actor.lineage_id.as_str() <= partner.lineage_id.as_str() {
                    (actor.lineage_id, partner.lineage_id)
                } else {
                    (partner.lineage_id, actor.lineage_id)
                };
                !sim.trade_routes
                    .iter()
                    .any(|route| route.lineage_a == lineage_a && route.lineage_b == lineage_b)
            })
        }
        288 | 2704 => can_dispatch_caravan(sim, actor_idx),
        289 => can_receive_due_for_lineage(sim, &actor.lineage_id),
        _ => true,
    }
}

pub fn send_shipment(
    sim: &mut Simulation,
    sender: &str,
    receiver: &str,
    from: [i32; 2],
    to: [i32; 2],
    amount: u32,
    kind: CaravanKind,
) -> bool {
    send_cargo(sim, sender, receiver, from, to, "food", amount, kind)
}

#[allow(clippy::too_many_arguments)]
pub fn send_cargo(
    sim: &mut Simulation,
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
        || !valid_world_point(from)
        || !valid_world_point(to)
    {
        return false;
    }
    let used: HashSet<u32> = sim.caravans.iter().map(|caravan| caravan.id).collect();
    let Some(id) = allocate_available_id(&mut sim.next_caravan_id, &used) else {
        return false;
    };
    let way = crate::sim::civ::land::road_net::caravan_way(sim, from, to);
    let (walk, haste) = match &way {
        Some(way) => (
            way.walk.max(manhattan_distance(from, to)),
            CARAVAN_ROAD_HASTE + CARAVAN_GRADE_HASTE * f64::from(way.grade),
        ),
        None => (
            manhattan_distance(from, to),
            f64::from(sim.grid.road_share(from, to)) * CARAVAN_ROAD_HASTE,
        ),
    };
    let open_ticks = walk.saturating_mul(4).clamp(60, MAX_CARAVAN_TRAVEL_TICKS);
    let travel_ticks = ((open_ticks as f64) * (1.0 - haste)).round() as u64;
    if let Some(way) = &way {
        for edge in sim
            .road_net
            .edges
            .iter_mut()
            .filter(|e| way.legs.iter().any(|&(id, _)| id == e.id))
        {
            edge.traffic = edge
                .traffic
                .saturating_add(crate::sim::civ::land::road_net::CARAVAN_TRAFFIC);
            edge.last_used = sim.tick_count;
        }
    }
    sim.caravans.push(Caravan {
        id,
        route_id: 0,
        sender_lineage: sender.to_string(),
        receiver_lineage: receiver.to_string(),
        sender_org_id: String::new(),
        cargo: cargo.to_string(),
        amount,
        unit_price: 0,
        departed_tick: sim.tick_count,
        arrives_tick: sim.tick_count.saturating_add(travel_ticks),
        from,
        to,
        way: way.map(|w| w.legs).unwrap_or_default(),
        dispatch_state: String::new(),
        kind,
    });
    true
}
