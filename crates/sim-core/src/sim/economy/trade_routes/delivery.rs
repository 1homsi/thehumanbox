use super::*;

/// Exchange surplus goods. Never take the purchase back as payment or
/// consume the buyer's last meal. Full packs force a different offer.
fn barter_in_kind(sim: &mut Simulation, buyer: usize, seller: usize, owed: u32, purchase: &str) -> u32 {
    if buyer == seller {
        return 0;
    }
    let mut left = owed;
    for good in ["stone", "wood", "food"] {
        if good == purchase || left == 0 {
            continue;
        }
        let o = &sim.organisms[buyer];
        let available = match good {
            "stone" => o.inv_stone,
            "wood" => o.inv_wood,
            _ => o.inv_food.saturating_sub(if o.energy < 0.45 { 2 } else { 1 }),
        };
        let accepted = add_cargo(sim, seller, good, left.min(u32::from(available)));
        let o = &mut sim.organisms[buyer];
        match good {
            "stone" => o.inv_stone -= accepted as u8,
            "wood" => o.inv_wood -= accepted as u8,
            _ => o.inv_food -= accepted as u8,
        }
        left -= accepted;
    }
    owed - left
}

fn settle_purchase(
    sim: &mut Simulation,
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
        return barter_in_kind(sim, buyer, seller, owed, cargo);
    }
    let paid = owed
        .min(sim.organisms[buyer].wealth)
        .min(u32::MAX - sim.organisms[seller].wealth);
    sim.organisms[buyer].wealth -= paid;
    sim.organisms[seller].wealth += paid;
    paid
}

pub(crate) fn cargo_room(sim: &Simulation, organism_idx: usize, cargo: &str) -> u32 {
    let organism = &sim.organisms[organism_idx];
    match cargo {
        "food" => organism.room_for(crate::organism::organism::Carried::Food),
        "water" => organism.room_for(crate::organism::organism::Carried::Water),
        "wood" => organism.room_for(crate::organism::organism::Carried::Wood),
        "stone" => organism.room_for(crate::organism::organism::Carried::Stone),
        land if is_land_good(land) => organism.land_good_room(land),
        tool => u32::from(u8::MAX.saturating_sub(organism.tools.get(tool).copied().unwrap_or(0))),
    }
}

pub(crate) fn add_cargo(sim: &mut Simulation, organism_idx: usize, cargo: &str, amount: u32) -> u32 {
    let room = cargo_room(sim, organism_idx, cargo);
    let accepted = amount.min(room).min(u32::from(u8::MAX));
    if accepted == 0 {
        return 0;
    }
    let accepted_u8 = accepted as u8;
    let organism = &mut sim.organisms[organism_idx];
    if is_land_good(cargo) {
        return u32::from(organism.add_land_good(cargo, accepted_u8));
    }
    match cargo {
        "food" => organism.inv_food = organism.inv_food.saturating_add(accepted_u8),
        "water" => organism.inv_water = organism.inv_water.saturating_add(accepted_u8),
        "wood" => organism.inv_wood = organism.inv_wood.saturating_add(accepted_u8),
        "stone" => organism.inv_stone = organism.inv_stone.saturating_add(accepted_u8),
        tool => {
            let slot = organism.tools.entry(tool.to_string()).or_insert(0);
            *slot = slot.saturating_add(accepted_u8);
        }
    }
    accepted
}

fn tribe_members(sim: &Simulation, lineage_id: &str) -> Vec<usize> {
    sim.organisms
        .iter()
        .enumerate()
        .filter(|(_, organism)| organism.alive && organism.lineage_id == lineage_id)
        .map(|(idx, _)| idx)
        .collect()
}

pub(crate) fn ordered_recipients(
    sim: &Simulation,
    lineage_id: &str,
    destination: [i32; 2],
    cargo: &str,
) -> Vec<usize> {
    ordered_recipients_among(sim, &tribe_members(sim, lineage_id), destination, cargo)
}

fn ordered_recipients_among(
    sim: &Simulation,
    members: &[usize],
    destination: [i32; 2],
    cargo: &str,
) -> Vec<usize> {
    let mut recipients: Vec<usize> = members
        .iter()
        .copied()
        .filter(|&idx| cargo_room(sim, idx, cargo) > 0)
        .collect();
    recipients.sort_by(|left, right| {
        let left_org = &sim.organisms[*left];
        let right_org = &sim.organisms[*right];
        let left_distance = manhattan_distance([left_org.x as i32, left_org.y as i32], destination);
        let right_distance = manhattan_distance([right_org.x as i32, right_org.y as i32], destination);
        left_distance
            .cmp(&right_distance)
            .then_with(|| left_org.id.cmp(&right_org.id))
    });
    recipients
}

pub(crate) fn closest_sender(sim: &Simulation, caravan: &Caravan) -> Option<usize> {
    if let Some(index) = sim
        .organisms
        .iter()
        .position(|organism| organism.alive && organism.id == caravan.sender_org_id)
    {
        return Some(index);
    }
    sim.organisms
        .iter()
        .enumerate()
        .filter(|(_, organism)| organism.alive && organism.lineage_id == caravan.sender_lineage)
        .min_by(|(_, left), (_, right)| {
            let left_distance = manhattan_distance([left.x as i32, left.y as i32], caravan.from);
            let right_distance = manhattan_distance([right.x as i32, right.y as i32], caravan.from);
            left_distance
                .cmp(&right_distance)
                .then_with(|| left.id.cmp(&right.id))
        })
        .map(|(index, _)| index)
}

pub(crate) fn deliver_caravan(sim: &mut Simulation, caravan_id: u32, members: Option<&[usize]>) -> bool {
    let Some(caravan_index) = sim
        .economy
        .caravans
        .iter()
        .position(|caravan| caravan.id == caravan_id)
    else {
        return false;
    };
    let caravan = sim.economy.caravans[caravan_index].clone();
    if caravan.amount == 0 || caravan.arrives_tick > sim.tick_count {
        return false;
    }

    let mut recipients = match members {
        Some(members) => ordered_recipients_among(sim, members, caravan.to, &caravan.cargo),
        None => ordered_recipients(sim, &caravan.receiver_lineage, caravan.to, &caravan.cargo),
    };
    let relief = caravan.kind == CaravanKind::Relief && caravan.cargo == "food";
    if relief {
        // Retain destination distance as a tie-breaker. Families with empty
        // cupboards and the least energy receive their share first.
        recipients.sort_by_key(|&i| {
            let o = &sim.organisms[i];
            (o.inv_food, (o.energy * 100.) as u32, o.wealth)
        });
    }
    let Some(&primary_recipient) = recipients.first() else {
        return false;
    };
    let mut remaining = caravan.amount;
    let mut delivered = 0u32;
    let sender_idx = closest_sender(sim, &caravan);
    let bartering = sim
        .tribes
        .lineage_eras
        .get(caravan.sender_lineage.as_str())
        .is_none_or(|era| *era < crate::sim::tribes::eras::Era::Bronze);
    let mut budget = MAX_PAYMENT_PER_DELIVERY;
    let mut settled = 0;
    loop {
        let before = remaining;
        for &recipient_idx in &recipients {
            let share = if relief { 1 } else { remaining };
            let accepted = add_cargo(sim, recipient_idx, &caravan.cargo, share);
            if let Some(seller) = sender_idx {
                // Each recipient pays only for their own share. Unpaid amounts
                // never carry over to another household.
                let owed = caravan.unit_price.saturating_mul(accepted).min(budget);
                budget -= owed;
                settled += settle_purchase(sim, recipient_idx, seller, owed, &caravan.cargo, bartering);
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
        *sim.economy
            .trade_barter
            .entry(caravan.sender_lineage.clone())
            .or_insert(0) += u64::from(settled);
    }
    let paid = if bartering { 0 } else { settled };

    if paid > 0 {
        *sim.economy
            .trade_income
            .entry(caravan.sender_lineage.clone())
            .or_insert(0) += u64::from(paid);
    }

    let buyer_id = sim.organisms[primary_recipient].id;
    let buyer_name = sim.organisms[primary_recipient].name.clone();
    let seller_id = sender_idx
        .map(|index| sim.organisms[index].id)
        .unwrap_or_else(|| caravan.sender_org_id.clone().into());
    if caravan.sender_lineage != caravan.receiver_lineage {
        let warmth = 0.025
            * match sender_idx {
                Some(seller) => {
                    0.6 + 0.4
                        * crate::sim::culture::tongues::between(
                            &sim.organisms[primary_recipient],
                            &sim.organisms[seller],
                        )
                }
                None => 0.6,
            };
        sim.organisms[primary_recipient].update_attitude(&caravan.sender_lineage, warmth);
        if let Some(sender_idx) = sender_idx {
            sim.organisms[sender_idx].update_attitude(&caravan.receiver_lineage, warmth);
            sim.talk_over_trade(primary_recipient, sender_idx);
        }
        sim.share_craft_by_trade(&caravan.sender_lineage, primary_recipient, sender_idx);
    }

    sim.economy.trades.push_back(Trade {
        tick: sim.tick_count,
        buyer_id: buyer_id.to_string(),
        seller_id: seller_id.to_string(),
        good: caravan.cargo.clone(),
        amount: delivered,
        price: paid,
    });
    while sim.economy.trades.len() > TRADE_LOG_CAP {
        sim.economy.trades.pop_front();
    }
    if let Some(route) = sim
        .economy
        .trade_routes
        .iter_mut()
        .find(|route| route.id == caravan.route_id)
    {
        route.volume = route.volume.saturating_add(u64::from(delivered));
    }

    let completed = delivered >= caravan.amount;
    let mut first_arrival = false;
    if completed {
        sim.note_shipment_delivered(caravan.kind, &caravan.sender_lineage, &caravan.receiver_lineage);
    }
    if completed && !caravan.kind.is_trade() {
        sim.economy.caravans.remove(caravan_index);
    } else if completed {
        sim.economy.caravans.remove(caravan_index);
        if let Some(route) = sim
            .economy
            .trade_routes
            .iter_mut()
            .find(|route| route.id == caravan.route_id)
        {
            first_arrival = route.deliveries == 0;
            route.deliveries = route.deliveries.saturating_add(1);
        }
        sim.record_strategy_progress(&caravan.sender_lineage, "trade");
        sim.record_strategy_progress(&caravan.receiver_lineage, "trade");

        if !caravan.dispatch_state.is_empty() {
            if let Some(sender) = sim
                .organisms
                .iter_mut()
                .find(|organism| organism.alive && organism.id == caravan.sender_org_id)
            {
                let reward = (0.014 + delivered as f32 * 0.004 + paid as f32 * 0.000_04).clamp(0.014, 0.040);
                sender.learn(&caravan.dispatch_state, 288, reward, &caravan.dispatch_state);
            }
        }
    } else if let Some(active) = sim.economy.caravans.get_mut(caravan_index) {
        active.amount = active.amount.saturating_sub(delivered);
    }

    let receiver_name = sim
        .tribes
        .lineage_names
        .get(&caravan.receiver_lineage)
        .cloned()
        .unwrap_or_else(|| caravan.receiver_lineage.clone());
    push_event(
        &mut sim.events,
        sim.tick_count,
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
        let sender_name = sim
            .tribes
            .lineage_names
            .get(&caravan.sender_lineage)
            .cloned()
            .unwrap_or_else(|| caravan.sender_lineage.clone());
        push_event(
            &mut sim.events,
            sim.tick_count,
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
    sim: &mut Simulation,
    lineage_id: &str,
    latest_arrival: u64,
    limit: usize,
    members: Option<&[usize]>,
) -> usize {
    let mut due_ids: Vec<(u64, u32)> = sim
        .economy
        .caravans
        .iter()
        .filter(|caravan| caravan.receiver_lineage == lineage_id && caravan.arrives_tick <= latest_arrival)
        .map(|caravan| (caravan.arrives_tick, caravan.id))
        .collect();
    due_ids.sort_unstable();
    due_ids
        .into_iter()
        .take(limit)
        .filter(|(_, caravan_id)| deliver_caravan(sim, *caravan_id, members))
        .count()
}

pub fn receive_due_for_lineage(sim: &mut Simulation, lineage_id: &str) -> bool {
    if lineage_id.is_empty() {
        return false;
    }
    deliver_due_for_lineage(sim, lineage_id, sim.tick_count, 1, None) > 0
}

pub(crate) fn can_receive_due_for_lineage(sim: &Simulation, lineage_id: &str) -> bool {
    sim.economy.caravans.iter().any(|caravan| {
        caravan.receiver_lineage == lineage_id
            && caravan.arrives_tick <= sim.tick_count
            && !ordered_recipients(sim, lineage_id, caravan.to, &caravan.cargo).is_empty()
    })
}
