use super::*;

/// Exchange surplus goods. Never take the purchase back as payment or
/// consume the buyer's last meal. Full packs force a different offer.
fn barter_in_kind(world: &mut impl Market, buyer: usize, seller: usize, owed: u32, purchase: &str) -> u32 {
    if buyer == seller {
        return 0;
    }
    let mut left = owed;
    for good in ["stone", "wood", "food"] {
        if good == purchase || left == 0 {
            continue;
        }
        let keep = match good {
            "food" if world.energy(buyer) < 0.45 => 2,
            "food" => 1,
            _ => 0,
        };
        let available = world.stock(buyer, good).saturating_sub(keep);
        let accepted = world.add(seller, good, left.min(available));
        world.take(buyer, good, accepted);
        left -= accepted;
    }
    owed - left
}

fn settle_purchase(
    world: &mut impl Market,
    buyer: usize,
    seller: usize,
    owed: u32,
    cargo: &str,
    barter: bool,
) -> u32 {
    if buyer == seller || owed == 0 {
        return 0;
    }
    if barter {
        return barter_in_kind(world, buyer, seller, owed, cargo);
    }
    let paid = owed.min(world.coins(buyer)).min(u32::MAX - world.coins(seller));
    world.take_coins(buyer, paid);
    world.give_coins(seller, paid);
    paid
}

fn tribe_members(world: &impl Market, tribe: &str) -> Vec<usize> {
    (0..world.count())
        .filter(|&who| world.alive(who) && world.tribe(who) == tribe)
        .collect()
}

pub(crate) fn ordered_recipients(
    world: &impl Market,
    members: &[usize],
    destination: [i32; 2],
    cargo: &str,
) -> Vec<usize> {
    let mut recipients: Vec<usize> = members
        .iter()
        .copied()
        .filter(|&who| world.room(who, cargo) > 0)
        .collect();
    recipients.sort_by(|&a, &b| {
        manhattan_distance(world.spot(a), destination)
            .cmp(&manhattan_distance(world.spot(b), destination))
            .then_with(|| world.id(a).cmp(&world.id(b)))
    });
    recipients
}

pub(crate) fn closest_sender(world: &impl Market, caravan: &Caravan) -> Option<usize> {
    let sender = (0..world.count()).find(|&who| world.alive(who) && world.id(who) == caravan.sender_org_id);
    sender.or_else(|| {
        tribe_members(world, &caravan.sender_lineage)
            .into_iter()
            .min_by(|&a, &b| {
                manhattan_distance(world.spot(a), caravan.from)
                    .cmp(&manhattan_distance(world.spot(b), caravan.from))
                    .then_with(|| world.id(a).cmp(&world.id(b)))
            })
    })
}

pub(crate) fn deliver_caravan(
    economy: &mut Economy,
    world: &mut impl Market,
    caravan_id: u32,
    members: Option<&[usize]>,
) -> bool {
    let Some(caravan_index) = economy
        .caravans
        .iter()
        .position(|caravan| caravan.id == caravan_id)
    else {
        return false;
    };
    let caravan = economy.caravans[caravan_index].clone();
    if caravan.amount == 0 || caravan.arrives_tick > world.now() {
        return false;
    }

    let mut recipients = match members {
        Some(members) => ordered_recipients(world, members, caravan.to, &caravan.cargo),
        None => {
            let members = tribe_members(world, &caravan.receiver_lineage);
            ordered_recipients(world, &members, caravan.to, &caravan.cargo)
        }
    };
    let relief = caravan.kind == CaravanKind::Relief && caravan.cargo == "food";
    if relief {
        // Retain destination distance as a tie-breaker. Families with empty
        // cupboards and the least energy receive their share first.
        recipients.sort_by_key(|&i| (world.food(i), (world.energy(i) * 100.) as u32, world.coins(i)));
    }
    let Some(&primary_recipient) = recipients.first() else {
        return false;
    };
    let mut remaining = caravan.amount;
    let mut delivered = 0u32;
    let sender_idx = closest_sender(world, &caravan);
    let bartering = world
        .age(&caravan.sender_lineage)
        .is_none_or(|age| age < Age::Bronze);
    let mut budget = MAX_PAYMENT_PER_DELIVERY;
    let mut settled = 0;
    loop {
        let before = remaining;
        for &recipient_idx in &recipients {
            let share = if relief { 1 } else { remaining };
            let accepted = world.add(recipient_idx, &caravan.cargo, share);
            if let Some(seller) = sender_idx {
                // Each recipient pays only for their own share. Unpaid amounts
                // never carry over to another household.
                let owed = caravan.unit_price.saturating_mul(accepted).min(budget);
                budget -= owed;
                settled += settle_purchase(world, recipient_idx, seller, owed, &caravan.cargo, bartering);
            }
            delivered += accepted;
            remaining -= accepted;
            if remaining == 0 {
                break;
            }
        }
        if !relief || remaining == 0 || remaining == before {
            break;
        }
    }
    if delivered == 0 {
        return false;
    }

    if bartering && settled > 0 {
        *economy
            .trade_barter
            .entry(caravan.sender_lineage.clone())
            .or_insert(0) += u64::from(settled);
    }
    let paid = if bartering { 0 } else { settled };

    if paid > 0 {
        *economy
            .trade_income
            .entry(caravan.sender_lineage.clone())
            .or_insert(0) += u64::from(paid);
    }

    let buyer_name = world.name(primary_recipient);
    let seller_id = sender_idx.map_or_else(|| caravan.sender_org_id.clone(), |who| world.id(who).to_string());
    if caravan.sender_lineage != caravan.receiver_lineage {
        let warmth = 0.025
            * match sender_idx {
                Some(seller) => 0.6 + 0.4 * world.speak_alike(primary_recipient, seller),
                None => 0.6,
            };
        world.warm_to(primary_recipient, &caravan.sender_lineage, warmth);
        if let Some(seller) = sender_idx {
            world.warm_to(seller, &caravan.receiver_lineage, warmth);
        }
        world.met_in_trade(&caravan.sender_lineage, primary_recipient, sender_idx);
    }

    economy.log_trade(Trade {
        tick: world.now(),
        buyer_id: world.id(primary_recipient).to_string(),
        seller_id,
        good: caravan.cargo.clone(),
        amount: delivered,
        price: paid,
    });
    if let Some(route) = economy
        .trade_routes
        .iter_mut()
        .find(|route| route.id == caravan.route_id)
    {
        route.volume = route.volume.saturating_add(u64::from(delivered));
    }

    let completed = delivered >= caravan.amount;
    let mut first_arrival = false;
    if completed {
        crate::sim::economy::relief::remember_shipment(
            world,
            caravan.kind,
            &caravan.sender_lineage,
            &caravan.receiver_lineage,
        );
    }
    if completed && !caravan.kind.is_trade() {
        economy.caravans.remove(caravan_index);
    } else if completed {
        economy.caravans.remove(caravan_index);
        if let Some(route) = economy
            .trade_routes
            .iter_mut()
            .find(|route| route.id == caravan.route_id)
        {
            first_arrival = route.deliveries == 0;
            route.deliveries = route.deliveries.saturating_add(1);
        }
        world.traded(&caravan.sender_lineage);
        world.traded(&caravan.receiver_lineage);

        if !caravan.dispatch_state.is_empty() {
            let reward = (0.014 + delivered as f32 * 0.004 + paid as f32 * 0.000_04).clamp(0.014, 0.040);
            world.credit_dispatch(&caravan.sender_org_id, &caravan.dispatch_state, reward);
        }
    } else if let Some(active) = economy.caravans.get_mut(caravan_index) {
        active.amount = active.amount.saturating_sub(delivered);
    }

    let receiver_name = world.tribe_name(&caravan.receiver_lineage);
    world.event(
        "trade",
        &buyer_name,
        &format!(
            "{buyer_name} unloaded {delivered} {} for {receiver_name}, paying {paid}",
            caravan.cargo
        ),
    );
    if first_arrival {
        // The chronicle's news view shows this once per route: the first time
        // two tribes' caravans have really reached each other.
        let sender_name = world.tribe_name(&caravan.sender_lineage);
        world.event(
            "trade_route",
            &sender_name,
            &format!(
                "the first caravan from {sender_name} reached {receiver_name}, bringing {delivered} {}",
                caravan.cargo
            ),
        );
    }
    true
}

pub(crate) fn deliver_due_for_lineage(
    economy: &mut Economy,
    world: &mut impl Market,
    lineage_id: &str,
    latest_arrival: u64,
    limit: usize,
    members: Option<&[usize]>,
) -> usize {
    let mut due_ids: Vec<(u64, u32)> = economy
        .caravans
        .iter()
        .filter(|caravan| caravan.receiver_lineage == lineage_id && caravan.arrives_tick <= latest_arrival)
        .map(|caravan| (caravan.arrives_tick, caravan.id))
        .collect();
    due_ids.sort_unstable();
    due_ids
        .into_iter()
        .take(limit)
        .filter(|(_, caravan_id)| deliver_caravan(economy, world, *caravan_id, members))
        .count()
}

pub(crate) fn receive_due_for_lineage(economy: &mut Economy, world: &mut impl Market, tribe: &str) -> bool {
    let now = world.now();
    !tribe.is_empty() && deliver_due_for_lineage(economy, world, tribe, now, 1, None) > 0
}

pub(crate) fn can_receive_due_for_lineage(economy: &Economy, world: &impl Market, tribe: &str) -> bool {
    economy.caravans.iter().any(|caravan| {
        caravan.receiver_lineage == tribe
            && caravan.arrives_tick <= world.now()
            && tribe_members(world, tribe)
                .into_iter()
                .any(|who| world.room(who, &caravan.cargo) > 0)
    })
}
