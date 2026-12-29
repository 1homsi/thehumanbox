//! Wages, taxes and what the public purse pays for.

use super::goods::{military_issue, MILITARY_EQUIPMENT_COST};
use super::ports::{Carrier, Earner, News, Payroll, Policy, Stage, Trader, Treasury, Workforce, Workplace};
use super::Economy;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::intern::Sym;

/// Everything pay asks of the world.
pub(crate) trait Employer: Workforce + Trader + Carrier + Payroll + Treasury + News {}
impl<T: Workforce + Trader + Carrier + Payroll + Treasury + News> Employer for T {}

/// Whether the law keeps someone off every payroll, private or public.
fn bars(policy: &Policy, stage: Stage) -> bool {
    policy.child_labour_ban && stage == Stage::Teen
}

pub(crate) fn run_fiscal_cycle(economy: &Economy, world: &mut impl Employer, tick: u64) {
    // Administrators can remit current receipts early through the collection
    // action. Anything still pending is carried into the treasury here before
    // the next payroll, so a lineage without an available administrator never
    // loses lawfully withheld revenue.
    world.remit_all_taxes();
    let workplaces = world.workplaces();
    let policies: HashMap<String, Policy> = world.policies().into_iter().collect();

    // Private income is created only when an organism produced something or
    // worked at a completed workplace. Public-service income is paid from a
    // lineage treasury below, so money no longer appears twice from two
    // unrelated wage ticks.
    let mut earned = vec![0u32; world.count()];
    for who in 0..world.count() {
        let Some(earner) = world.earner(who) else {
            continue;
        };
        if earner.stage == Stage::Elder
            || policies
                .get(earner.tribe.as_str())
                .is_some_and(|policy| bars(policy, earner.stage))
        {
            continue;
        }
        let Some(trade) = &earner.trade else {
            continue;
        };
        let base = wage_for(trade);
        if base == 0 {
            continue;
        }
        let income = claim_productive_income(world, who, trade, &earner, &workplaces, base);
        if income > 0 {
            world.give_coins(who, income);
            earned[who] = income;
        }
    }

    // Assess tax across the lineage's whole payroll. Rounding every one-coin
    // wage upward would turn a 2-20% tax law into a 100% tax on subsistence
    // workers. Pooling first preserves the enacted rate while still letting
    // early governments collect from a broad productive population.
    for (tribe, amount) in collect_income_taxes(economy, world, &policies, &earned, tick) {
        world.withhold_taxes(&tribe, amount);
    }

    fund_public_services(world, &policies, tick);
}

fn collect_income_taxes(
    economy: &Economy,
    world: &mut impl Employer,
    policies: &HashMap<String, Policy>,
    earned: &[u32],
    tick: u64,
) -> HashMap<String, u64> {
    let mut contributors: HashMap<String, Vec<usize>> = HashMap::default();
    for who in (0..world.count()).filter(|&who| world.alive(who) && earned[who] > 0) {
        let tribe = world.tribe(who);
        let Some(policy) = policies.get(tribe.as_str()) else {
            continue;
        };
        let spared = world.coins(who) <= 2 && policy.safety_net && economy.in_recession(&tribe);
        if policy.tax_rate > 0.0 && !spared {
            contributors.entry(tribe.to_string()).or_default().push(who);
        }
    }

    let mut collected = HashMap::default();
    for (lineage, mut members) in contributors {
        let rate = policies[&lineage].tax_rate;
        let total_income: u64 = members.iter().map(|index| u64::from(earned[*index])).sum();
        let target = ((total_income as f64 * f64::from(rate)).floor() as u64).min(total_income);
        if target == 0 {
            continue;
        }

        // Rotate equal fractional assessments each fiscal cycle so the same
        // low-wage worker is not always the one who contributes the remainder.
        let member_count = members.len();
        members.rotate_left(((tick / 240) as usize) % member_count);
        members.sort_by(|a, b| {
            let a_fraction = earned[*a] as f32 * rate - (earned[*a] as f32 * rate).floor();
            let b_fraction = earned[*b] as f32 * rate - (earned[*b] as f32 * rate).floor();
            b_fraction.total_cmp(&a_fraction)
        });

        let mut paid = 0u64;
        for &index in &members {
            let base = ((earned[index] as f32 * rate).floor() as u32).min(world.coins(index));
            world.take_coins(index, base);
            paid += u64::from(base);
        }
        let mut remainder = target.saturating_sub(paid);
        for &index in &members {
            if remainder == 0 {
                break;
            }
            if world.coins(index) > 0 {
                world.take_coins(index, 1);
                paid += 1;
                remainder -= 1;
            }
        }
        if paid > 0 {
            collected.insert(lineage, paid);
        }
    }
    collected
}

fn claim_productive_income(
    world: &mut impl Employer,
    who: usize,
    trade: &str,
    earner: &Earner,
    workplaces: &[Workplace],
    base: u32,
) -> u32 {
    // These roles are paid from taxation only when the relevant institution
    // exists. Treating them as private output would mint their salary twice.
    if matches!(
        trade,
        "healer" | "doctor" | "teacher" | "scholar" | "soldier" | "officer" | "politician"
    ) {
        return 0;
    }

    // A private wage represents a sale. Consume the sold unit so one berry or
    // stone cannot mint income forever merely by remaining in inventory.
    let sold: &[(&str, u32)] = match trade {
        "farmer" | "hunter" => &[("food", 3)],
        "miner" | "mason" => &[("stone", 1)],
        "builder" | "carpenter" => &[("wood", 1), ("stone", 1)],
        "sailor" => &[("food", 3), ("water", 3)],
        _ => &[],
    };
    let sold = sold
        .iter()
        .find(|&&(good, least)| world.stock(who, good) >= least);
    if let Some((good, _)) = sold {
        world.take(who, good, 1);
    }
    let at_work = works_at_a_shop(trade, earner, workplaces);
    if at_work {
        // Workshop and service income represents labor rather than a raw-good
        // sale. Charging energy makes the output part of the organism's real
        // activity budget instead of a free proximity stipend.
        world.tire(who, 0.012);
    }
    if sold.is_some() || at_work {
        base + u32::from(at_work) * base + u32::from(earner.economist)
    } else {
        0
    }
}

fn fund_public_services(world: &mut impl Employer, policies: &HashMap<String, Policy>, tick: u64) {
    let mut spent: HashMap<String, u64> = HashMap::default();
    let mut funded_education: HashSet<Sym> = HashSet::default();
    let mut funded_healthcare: HashSet<Sym> = HashSet::default();
    for who in 0..world.count() {
        let Some(earner) = world.earner(who) else {
            continue;
        };
        let Some(policy) = policies.get(earner.tribe.as_str()) else {
            continue;
        };
        let tribe = earner.tribe;
        let available = unspent(world, tribe, &spent);
        let coins = world.coins(who);
        let trade = match earner.trade.as_deref() {
            Some(trade) if !bars(policy, earner.stage) => trade,
            _ => "",
        };

        let wage = if earner.stage == Stage::Elder {
            // Retirement keeps expertise for teaching but ends payroll. Support
            // comes out of the same enacted safety net as other relief.
            u64::from(policy.safety_net && coins < 4)
        } else if policy.education && matches!(trade, "teacher" | "scholar") && available >= 2 {
            funded_education.insert(tribe);
            2
        } else if policy.healthcare && matches!(trade, "healer" | "doctor") && available >= 3 {
            funded_healthcare.insert(tribe);
            3
        } else if policy.military_service && matches!(trade, "soldier" | "officer") && available >= 3 {
            let military_wage = if trade == "officer" { 5 } else { 3 };
            let weapon = military_issue(policy.age);
            if available >= MILITARY_EQUIPMENT_COST + military_wage && world.issue(who, weapon) {
                *spent.entry(tribe.to_string()).or_default() += MILITARY_EQUIPMENT_COST;
            }
            military_wage
        } else if policy.safety_net && coins <= 1 && world.ticks_lived(who) > 180 && available >= 1 {
            1
        } else {
            0
        };

        let paid = wage.min(unspent(world, tribe, &spent));
        if paid > 0 {
            world.give_coins(who, paid as u32);
            *spent.entry(tribe.to_string()).or_default() += paid;
        }
    }

    // A funded teacher or clinician serves their community, not merely
    // themselves. Benefits are deliberately gradual so institutions matter
    // across generations without instantly erasing hardship.
    if !funded_education.is_empty() || !funded_healthcare.is_empty() {
        for who in 0..world.count() {
            if !world.alive(who) {
                continue;
            }
            let tribe = world.tribe(who);
            if funded_education.contains(&tribe) && world.ticks_lived(who) > 120 {
                world.schooled(who, 0.0025);
            }
            if funded_healthcare.contains(&tribe) {
                world.treated(who, 0.015, 0.012);
            }
        }
    }

    for (tribe, policy) in policies {
        world.keep_army(tribe, policy.military_service);
        world.spend_treasury(tribe, spent.get(tribe).copied().unwrap_or(0));
    }

    if tick.is_multiple_of(2400) {
        for (tribe, amount) in spent.iter().filter(|(_, amount)| **amount > 0) {
            let line = format!(
                "{} invested {} from its treasury in public services",
                lid_short(tribe),
                amount
            );
            world.event_at(tick, "government_spending", tribe, &line);
        }
    }
}

/// What a tribe's treasury still holds after what was `spent` from it.
fn unspent(world: &impl Treasury, tribe: Sym, spent: &HashMap<String, u64>) -> u64 {
    let spent = spent.get(tribe.as_str()).copied().unwrap_or(0);
    let treasury = world.treasury(&tribe);
    treasury.map_or(0, |coins| coins.saturating_sub(spent))
}

fn works_at_a_shop(trade: &str, earner: &Earner, workplaces: &[Workplace]) -> bool {
    let wanted: &[&str] = match trade {
        "smith" => &["forge", "workshop"],
        "baker" => &["bakery"],
        "brewer" => &["inn"],
        "carpenter" | "builder" | "mason" => &["workshop", "mill"],
        "merchant" => &["inn", "bank"],
        "banker" => &["bank"],
        "miller" => &["mill"],
        _ => return false,
    };
    workplaces.iter().any(|shop| {
        wanted.contains(&shop.kind)
            && shop.tribe.is_none_or(|tribe| tribe == earner.tribe)
            && (earner.at.0 - shop.at.0).abs() + (earner.at.1 - shop.at.1).abs() <= 8.0
    })
}

fn wage_for(name: &str) -> u32 {
    match name {
        "farmer" | "hunter" | "miner" => 1,
        "smith" | "builder" | "weaver" | "baker" | "carpenter" | "mason" | "brewer" => 2,
        "merchant" | "sailor" => 3,
        "healer" | "priest" | "artist" | "scribe" | "scholar" => 2,
        "engineer" | "teacher" | "soldier" => 4,
        "doctor" | "lawyer" | "banker" | "officer" => 6,
        "pilot" | "journalist" | "actor" | "athlete" | "politician" => 8,
        "programmer" => 12,
        _ => 0,
    }
}

/// First six *characters* of a lineage id, for event text.
///
/// Deliberately not `&lid[..6]`: that is a byte slice and panics when byte 6
/// falls inside a multi-byte character. `command.rs` clamps caller-supplied
/// lineage ids with `chars().take(64)`, which bounds the character count but
/// says nothing about the byte layout, so a caller-supplied id is still free
/// to be non-ASCII and split a 6-byte prefix.
pub(super) fn lid_short(lid: &str) -> &str {
    match lid.char_indices().nth(6) {
        // The 7th character starts exactly at byte 6, so the first six
        // characters are all single-byte and `lid[..6]` is on a boundary.
        Some((6, _)) => &lid[..6],
        // Fewer than six characters, or the 6th is multi-byte: fall back to
        // the largest boundary at or before six characters.
        Some((byte, _)) => &lid[..byte],
        None => lid,
    }
}

#[cfg(test)]
#[path = "pay_tests.rs"]
mod tests;
