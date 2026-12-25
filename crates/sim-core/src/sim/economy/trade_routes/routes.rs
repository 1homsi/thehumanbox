use super::*;

pub(crate) fn canonical_endpoints(
    lineage_a: String,
    center_a: [i32; 2],
    lineage_b: String,
    center_b: [i32; 2],
) -> (String, [i32; 2], String, [i32; 2]) {
    if lineage_a <= lineage_b {
        (lineage_a, center_a, lineage_b, center_b)
    } else {
        (lineage_b, center_b, lineage_a, center_a)
    }
}

pub(crate) fn allocate_available_id(next: &mut u32, used: &HashSet<u32>) -> Option<u32> {
    // u32::MAX stays reserved as an invalid sentinel. Imported counters may
    // point at it (or immediately behind it), so probe the bounded live set
    // and wrap instead of permanently exhausting future allocations.
    let mut candidate = if *next == 0 || *next == u32::MAX { 1 } else { *next };
    for _ in 0..=used.len() {
        if !used.contains(&candidate) {
            *next = if candidate == u32::MAX - 1 {
                1
            } else {
                candidate + 1
            };
            return Some(candidate);
        }
        candidate = if candidate == u32::MAX - 1 {
            1
        } else {
            candidate + 1
        };
    }
    None
}

pub(crate) fn manhattan_distance(first: [i32; 2], second: [i32; 2]) -> u64 {
    u64::from(first[0].abs_diff(second[0])) + u64::from(first[1].abs_diff(second[1]))
}

/// Where two tribes' towns stand, from a fresh census: within a tick the shared one can be stale, and a
/// tribe whose last person died earlier in the tick must not be sent goods.
pub(crate) fn endpoints_now(world: &impl Town, first: &str, second: &str) -> Option<([i32; 2], [i32; 2])> {
    if first.is_empty() || second.is_empty() || first == second {
        return None;
    }
    match world.town_centres(&[first, second], true)[..] {
        [Some(a), Some(b)] => Some((a, b)),
        _ => None,
    }
}

/// Lays a permanent route between the actor's tribe and `partner`.
pub(crate) fn open_route(
    economy: &mut Economy,
    world: &mut impl Market,
    actor: usize,
    partner: &str,
) -> bool {
    let actor_lineage = world.tribe(actor).to_string();
    let partner_lineage = partner.to_string();
    let actor_name = world.name(actor);
    let Some((actor_center, partner_center)) = endpoints_now(world, &actor_lineage, &partner_lineage) else {
        return false;
    };
    let (lineage_a, a_center, lineage_b, b_center) =
        canonical_endpoints(actor_lineage, actor_center, partner_lineage, partner_center);

    if let Some(existing) = economy
        .trade_routes
        .iter_mut()
        .find(|route| route.lineage_a == lineage_a && route.lineage_b == lineage_b)
    {
        // Re-contact refreshes map anchors, but duplicate route actions do not
        // earn a reward or campaign progress.
        existing.a_center = a_center;
        existing.b_center = b_center;
        return false;
    }
    if economy.trade_routes.len() >= MAX_TRADE_ROUTES {
        return false;
    }
    let used_route_ids: HashSet<u32> = economy.trade_routes.iter().map(|route| route.id).collect();
    let Some(id) = allocate_available_id(&mut economy.next_trade_route_id, &used_route_ids) else {
        return false;
    };

    economy.trade_routes.push(TradeRoute {
        id,
        lineage_a: lineage_a.clone(),
        lineage_b: lineage_b.clone(),
        a_center,
        b_center,
        established_tick: world.now(),
        last_dispatch_tick: 0,
        deliveries: 0,
        volume: 0,
        way: Vec::new(),
    });

    let a_name = world.tribe_name(&lineage_a);
    let b_name = world.tribe_name(&lineage_b);
    world.event(
        "trade",
        &actor_name,
        &format!("{actor_name} opened a permanent trade route between {a_name} and {b_name}"),
    );
    true
}
