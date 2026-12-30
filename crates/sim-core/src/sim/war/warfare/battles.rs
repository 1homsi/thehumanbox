use super::*;

pub(crate) struct BattleInstitutions<'a, E, G, B, F> {
    pub lineage_eras: &'a HashMap<crate::intern::Sym, E>,
    pub governments: &'a HashMap<String, G>,
    pub buildings: &'a [B],
    pub grid: &'a F,
    pub in_war: &'a HashSet<String>,
}

/// A person killed in a battle. Battle deaths skip the mortality phase, so
/// this does the bookkeeping that phase does: the cause, the life story, and
/// the death counts (totals and the year the stats panel charts them in).
fn fall_in_battle(org: &mut impl Combatant, tick: u64, history: &mut impl Casualties) {
    org.fall();
    org.log_life(tick, "death", format!("fell in battle at age {}", org.age()));
    history.combat_death(tick);
}

/// How close (in tiles) a fighter must be to a battle's place to fight in it: a battle ranges over the land around
/// it, but someone at home across the island is not in it.
pub const AT_BATTLE: i32 = 25;

/// Health below which a fighter may leave the battle.
const WITHDRAW_AT: f32 = 0.25;

/// A fighter just wounded below `WITHDRAW_AT` in this exchange may leave the
/// fight and make for home, instead of fighting on until they fall: the
/// fearful often, the bold seldom. Each fighter weighs it once, when the wound
/// comes; whoever stays fights on. Their side is weaker for every one who
/// goes, and a side that loses enough of its fighters, dead or gone, breaks.
fn withdraw_wounded(
    ids: &mut Vec<String>,
    index: &HashMap<String, usize>,
    organisms: &mut [impl Combatant],
    health_before: &HashMap<String, f32>,
    tick: u64,
    rng: &mut rand_chacha::ChaCha8Rng,
) -> u32 {
    use rand::RngExt;
    let mut left = 0;
    ids.retain(|id| {
        let Some(&i) = index.get(id) else {
            return true;
        };
        let o = &mut organisms[i];
        let just_wounded =
            health_before.get(id).is_some_and(|&h| h >= WITHDRAW_AT) && o.health() < WITHDRAW_AT;
        if !o.alive() || !just_wounded {
            return true;
        }
        if rng.random::<f32>() >= 0.1 + 0.4 * o.fear() {
            return true;
        }
        o.think("wounded, leaving the fight", tick);
        o.log_life(tick, "battle", "came away wounded from a battle".to_string());
        o.head_home();
        left += 1;
        false
    });
    left
}

pub(crate) fn tick_battles<C: Combatant>(
    tick: u64,
    rng: &mut rand_chacha::ChaCha8Rng,
    battles: &mut Vec<Battle>,
    treaties: &mut Vec<Treaty>,
    organisms: &mut [C],
    events: &mut impl Dispatches,
    history: &mut impl Casualties,
    institutions: BattleInstitutions<'_, impl Arms + Copy, impl Military, impl Defence, impl Earthworks>,
    field_fortifications: &[FieldFortification],
) {
    use rand::RngExt;
    let mut signed: Vec<(String, String, TreatyKind)> = Vec::new();
    let index: HashMap<String, usize> = {
        let wanted: HashSet<&str> = battles
            .iter()
            .filter(|battle| battle.ended_tick.is_none())
            .flat_map(|battle| {
                battle
                    .attacker_orgs
                    .iter()
                    .chain(&battle.defender_orgs)
                    .map(String::as_str)
            })
            .collect();
        let mut index = HashMap::default();
        for (i, o) in organisms.iter().enumerate() {
            if wanted.contains(o.id().as_str()) {
                index.entry(o.id().to_string()).or_insert(i);
            }
        }
        index
    };
    for battle in battles.iter_mut() {
        if battle.ended_tick.is_some() {
            continue;
        }

        let att_alive: Vec<usize> = battle
            .attacker_orgs
            .iter()
            .filter_map(|id| index.get(id).copied())
            .filter(|&i| organisms[i].alive())
            .collect();
        let def_alive: Vec<usize> = battle
            .defender_orgs
            .iter()
            .filter_map(|id| index.get(id).copied())
            .filter(|&i| organisms[i].alive())
            .collect();

        let defender_wall_bonus =
            nearby_operational_defense(institutions.buildings, &battle.defenders, battle.location)
                || nearby_field_fortification(
                    field_fortifications,
                    &battle.defenders,
                    battle.location,
                    institutions.grid,
                );

        let att_era = battle
            .attackers
            .first()
            .and_then(|lid| institutions.lineage_eras.get(lid.as_str()).copied())
            .is_some_and(|era| era.modern());
        let def_era = battle
            .defenders
            .first()
            .and_then(|lid| institutions.lineage_eras.get(lid.as_str()).copied())
            .is_some_and(|era| era.modern());
        let att_policy_bonus = battle
            .attackers
            .first()
            .map(|lid| military_policy_bonus(institutions.governments.get(lid)))
            .unwrap_or(0.0);
        let def_policy_bonus = battle
            .defenders
            .first()
            .map(|lid| military_policy_bonus(institutions.governments.get(lid)))
            .unwrap_or(0.0);

        let base_dmg = 0.06f32;
        let health_before: HashMap<String, f32> = att_alive
            .iter()
            .chain(def_alive.iter())
            .map(|&i| (organisms[i].id().to_string(), organisms[i].health()))
            .collect();

        // A combatant can die to fire, illness, or another system between
        // battle ticks. Resolve the empty side below instead of indexing an
        // empty force while trying to manufacture one combat pair.
        //
        // Only those at the battle trade blows. A fighter still on the way (or
        // never set out) is not hurt where they stand: before, someone resting
        // at home a hundred tiles off "fell in battle".
        let at_battle = |i: &usize| {
            let o = &organisms[*i];
            (o.x() as i32 - battle.location.0)
                .abs()
                .max((o.y() as i32 - battle.location.1).abs())
                <= AT_BATTLE
        };
        let att_here: Vec<usize> = att_alive.iter().copied().filter(at_battle).collect();
        let def_here: Vec<usize> = def_alive.iter().copied().filter(at_battle).collect();
        let pairs = att_here.len().min(def_here.len());
        for k in 0..pairs {
            let ai = att_here[k];
            let di = def_here[k % def_here.len()];
            let att_style = combat_style_for(&organisms[ai], att_era);
            let def_style = combat_style_for(&organisms[di], def_era);
            let a_bonus = soldier_bonus(&organisms[ai]) + att_policy_bonus;
            let d_bonus = soldier_bonus(&organisms[di]) + def_policy_bonus;
            // A defender behind a completed wall/field fortification takes
            // reduced damage. This multiplier has to sit on `a_dmg` (the
            // damage dealt *to* the defender); putting it on `d_dmg` made a
            // defensive structure boost the defender's own output by 50%
            // while granting no mitigation at all.
            let a_dmg = base_dmg
                * damage_multiplier(att_style)
                * organisms[ai].might()
                * (1.0 + a_bonus)
                * (0.7 + rng.random::<f32>() * 0.6)
                * if defender_wall_bonus { 0.65 } else { 1.0 };
            let d_dmg = base_dmg
                * damage_multiplier(def_style)
                * organisms[di].might()
                * (1.0 + d_bonus)
                * (0.7 + rng.random::<f32>() * 0.6);

            let (a_id, d_id) = (organisms[ai].id(), organisms[di].id());
            organisms[di].wound((organisms[di].health() - a_dmg).max(0.0), a_id, tick, true);
            let di_falls = organisms[di].health() <= 0.0 && organisms[di].alive();
            if di_falls {
                fall_in_battle(&mut organisms[di], tick, history);
                battle.casualties_d += 1;
            }

            organisms[ai].wound((organisms[ai].health() - d_dmg).max(0.0), d_id, tick, true);
            let ai_falls = organisms[ai].health() <= 0.0 && organisms[ai].alive();
            if ai_falls {
                fall_in_battle(&mut organisms[ai], tick, history);
                battle.casualties_a += 1;
            }
            // Felling someone wears a weapon as a kill in the hunt does, and the winner takes up the fallen's.
            for (falls, fallen, victor) in [(di_falls, di, ai), (ai_falls, ai, di)] {
                if !falls {
                    continue;
                }
                organisms[victor].wear_weapon();
                C::take_spoils(organisms, fallen, victor, tick);
            }
        }

        withdraw_wounded(
            &mut battle.attacker_orgs,
            &index,
            organisms,
            &health_before,
            tick,
            rng,
        );
        withdraw_wounded(
            &mut battle.defender_orgs,
            &index,
            organisms,
            &health_before,
            tick,
            rng,
        );

        let att_now = battle
            .attacker_orgs
            .iter()
            .filter_map(|id| index.get(id).copied())
            .filter(|&i| organisms[i].alive())
            .count() as f32;
        let def_now = battle
            .defender_orgs
            .iter()
            .filter_map(|id| index.get(id).copied())
            .filter(|&i| organisms[i].alive())
            .count() as f32;
        let a_frac = att_now / battle.initial_a.max(1) as f32;
        let d_frac = def_now / battle.initial_d.max(1) as f32;
        let elapsed = tick.saturating_sub(battle.started_tick);

        let timed_out = elapsed >= MAX_BATTLE_TICKS;
        let a_broken = a_frac < STRENGTH_BREAK_FRAC;
        let d_broken = d_frac < STRENGTH_BREAK_FRAC;
        if a_broken || d_broken || timed_out {
            let outcome = if a_broken && d_broken {
                BattleOutcome::Stalemate
            } else if d_broken {
                BattleOutcome::AttackerVictory
            } else if a_broken {
                BattleOutcome::DefenderVictory
            } else if a_frac > d_frac {
                BattleOutcome::AttackerVictory
            } else if d_frac > a_frac {
                BattleOutcome::DefenderVictory
            } else {
                BattleOutcome::Stalemate
            };
            battle.ended_tick = Some(tick);
            battle.outcome = Some(outcome);

            let a_lid = battle.attackers.first().cloned().unwrap_or_default();
            let b_lid = battle.defenders.first().cloned().unwrap_or_default();
            events.event(
                tick,
                "battle_ended",
                &battle.id,
                &format!(
                    "{} vs {}: {} (cas {}/{})",
                    a_lid,
                    b_lid,
                    outcome.name(),
                    battle.casualties_a,
                    battle.casualties_d
                ),
            );

            let loser = match outcome {
                BattleOutcome::AttackerVictory => Some((b_lid.clone(), a_lid.clone())),
                BattleOutcome::DefenderVictory => Some((a_lid.clone(), b_lid.clone())),
                BattleOutcome::Stalemate => None,
            };
            if let Some((loser_lid, winner_lid)) = loser.filter(|_| !institutions.in_war.contains(&battle.id))
            {
                let dominance = if outcome == BattleOutcome::AttackerVictory {
                    a_frac
                } else {
                    d_frac
                };
                let kind = if dominance > 0.75 && rng.random::<f32>() < 0.35 {
                    TreatyKind::Vassalage
                } else if rng.random::<f32>() < 0.5 {
                    TreatyKind::NonAggression
                } else {
                    TreatyKind::Trade
                };
                signed.push((loser_lid, winner_lid, kind));
            }
        }
    }

    for (a, b, kind) in signed {
        let expires = tick.saturating_add(2000 + (rng.random::<u64>() % 4000));
        if !establish_treaty(treaties, organisms, &a, &b, kind, tick, expires) {
            continue;
        }
        events.event(
            tick,
            "treaty_signed",
            &a,
            &format!("{} signs {} with {}", a, kind.name(), b),
        );
        if matches!(kind, TreatyKind::Vassalage) {
            events.event(
                tick,
                "vassal_state",
                &a,
                &format!("{} becomes vassal of {}", a, b),
            );
        }
    }

    consolidate_treaties(treaties, tick);

    let mut active_finished: Vec<usize> = Vec::new();
    for (i, b) in battles.iter().enumerate() {
        if b.ended_tick.is_some() {
            active_finished.push(i);
        }
    }
    if battles.len() > 50 {
        let to_remove = battles.len() - 50;
        let mut removed = 0;
        let mut i = 0;
        while i < battles.len() && removed < to_remove {
            if battles[i].ended_tick.is_some() {
                battles.remove(i);
                removed += 1;
            } else {
                i += 1;
            }
        }
    }
    let _ = active_finished;
}

pub(crate) fn combat_style_for(org: &impl Combatant, modern: bool) -> CombatStyle {
    if org.has_tool("rifle") {
        if modern {
            CombatStyle::Modern
        } else {
            CombatStyle::Rifle
        }
    } else if org.has_tool("musket") {
        CombatStyle::Musket
    } else if org.has_tool("sword") || org.has_tool("iron_sword") || org.has_tool("bow") {
        CombatStyle::Sword
    } else if org.has_tool("spear") || org.has_tool("bronze_spear") || org.has_tool("stone_spear") {
        CombatStyle::Spear
    } else {
        CombatStyle::Brawl
    }
}

pub(crate) fn military_policy_bonus(government: Option<&impl Military>) -> f32 {
    let Some(government) = government else {
        return 0.0;
    };
    if !government.requires_service() {
        return 0.0;
    }
    // An enacted service law improves coordination. A funded treasury adds a
    // smaller logistics bonus, capped so equipment and individual skill still
    // decide battles.
    0.08 + (government.treasury() as f32 / 500.0).min(0.12)
}

pub(crate) fn soldier_bonus(o: &impl Combatant) -> f32 {
    let training: f32 = match o.specialty() {
        Some("officer") => 0.38,
        Some("soldier") => 0.24,
        _ => 0.0,
    };
    let equipment: f32 = if o.has_tool("rifle") {
        0.34
    } else if o.has_tool("musket") {
        0.25
    } else if o.has_tool("sword") || o.has_tool("bow") {
        0.16
    } else if o.has_tool("spear") {
        0.10
    } else if o.knows("spear") {
        // Sharpened sticks and stones, by someone who knows what a spear is.
        0.04
    } else {
        0.0
    };
    let readiness = (0.55 + 0.25 * o.energy() + 0.20 * o.health()).clamp(0.4, 1.0);
    (training + equipment) * readiness
}

pub(crate) fn is_defensive_building(kind: DefenceKind) -> bool {
    matches!(
        kind,
        DefenceKind::Wall
            | DefenceKind::Tower
            | DefenceKind::Watchtower
            | DefenceKind::Barracks
            | DefenceKind::Castle
            | DefenceKind::Gate
            | DefenceKind::Fence
    )
}

pub(crate) fn nearby_operational_defense(
    buildings: &[impl Defence],
    defenders: &[String],
    loc: (i32, i32),
) -> bool {
    buildings.iter().any(|building| {
        if !building.operational() || !is_defensive_building(building.kind()) {
            return false;
        }
        let Some(owner) = building.owner() else {
            return false;
        };
        if !defenders.iter().any(|lineage| lineage == owner) {
            return false;
        }
        let (width, height) = building.footprint();
        let nearest_x = loc
            .0
            .clamp(building.position().0, building.position().0 + width - 1);
        let nearest_y = loc
            .1
            .clamp(building.position().1, building.position().1 + height - 1);
        (loc.0 - nearest_x).abs() <= 3 && (loc.1 - nearest_y).abs() <= 3
    })
}

pub(crate) fn nearby_field_fortification(
    fortifications: &[FieldFortification],
    defenders: &[String],
    loc: (i32, i32),
    grid: &impl Earthworks,
) -> bool {
    fortifications.iter().any(|fortification| {
        grid.structure_at(fortification.x, fortification.y) > 0.0
            && defenders
                .iter()
                .any(|lineage| lineage == &fortification.lineage_id)
            && (loc.0 - fortification.x).abs() <= 3
            && (loc.1 - fortification.y).abs() <= 3
    })
}
