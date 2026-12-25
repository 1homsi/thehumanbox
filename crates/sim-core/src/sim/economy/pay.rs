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
        base + u32::from(at_work) * base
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
mod tests {
    use super::*;
    use crate::sim::adapters::economy::{remit_pending_income_taxes, run, tick_economy};
    use crate::sim::economy::ports::Age;
    use crate::sim::simulation::Simulation;
    use crate::sim::tribes::eras::Era;
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

    #[test]
    fn subsistence_exemption_ends_with_the_slump() {
        let mut s = Simulation::new(17);
        s.organisms.truncate(2);
        for o in &mut s.organisms {
            o.alive = true;
            o.lineage_id = "poor".into();
            o.wealth = 2;
        }
        s.organisms[1].wealth = 12;
        let mut policies = HashMap::default();
        policies.insert(
            "poor".to_string(),
            Policy {
                tax_rate: 0.5,
                education: false,
                healthcare: false,
                safety_net: true,
                military_service: false,
                child_labour_ban: false,
                age: Age::Modern,
            },
        );
        s.economy.market_mut("poor").recession = true;
        assert_eq!(
            run(&mut s, |e, w| collect_income_taxes(e, w, &policies, &[2, 2], 240))["poor"],
            1
        );
        assert_eq!(s.organisms[0].wealth, 2);
        s.economy.market_mut("poor").recession = false;
        assert_eq!(
            run(&mut s, |e, w| collect_income_taxes(e, w, &policies, &[2, 2], 480))["poor"],
            2
        );
        assert_eq!(s.organisms[0].wealth, 1);
    }

    #[test]
    fn gathered_output_is_required_for_private_income() {
        let mut sim = Simulation::new(71);
        let who = sim.organisms.iter().position(|org| org.alive).unwrap();
        let mut sell = |food: u8| {
            sim.organisms[who].inv_food = food;
            let earner = sim.earner(who).unwrap();
            let income = claim_productive_income(&mut sim, who, "farmer", &earner, &[], 1);
            (income, sim.organisms[who].inv_food)
        };
        assert_eq!(sell(0), (0, 0));
        assert_eq!(sell(1), (0, 1), "subsistence food must not be sold");
        assert_eq!(sell(3), (1, 2), "only the surplus food unit should be sold");
        assert_eq!(sell(2), (0, 2), "one unit must not mint income twice");
    }

    #[test]
    fn tax_law_withholds_only_the_enacted_share_of_new_income_and_remits_once() {
        let mut sim = Simulation::new(72);
        for org in &mut sim.organisms {
            org.alive = false;
        }
        for org in sim.organisms.iter_mut().take(5) {
            org.alive = true;
            org.lineage_id = "taxed".into();
            org.specialty = Some("farmer".into());
            org.inv_food = 3;
            org.wealth = 100;
        }

        let mut government = Government::new("taxed".into(), GovernmentKind::Republic, 1);
        government.tax_rate = 0.2;
        government.laws.push(Law {
            kind: LawKind::Taxation,
            enacted_tick: 1,
        });
        sim.tribes.governments.insert("taxed".into(), government);

        run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));

        assert_eq!(
            sim.organisms.iter().take(5).map(|org| org.wealth).sum::<u32>(),
            504,
            "a 20% tax should withhold one of five new one-coin wages without touching savings"
        );
        assert_eq!(sim.tribes.governments["taxed"].treasury, 0);
        assert_eq!(sim.tribes.governments["taxed"].tax_receipts_pending, 1);

        run(&mut sim, |e, w| run_fiscal_cycle(e, w, 480));

        assert_eq!(
            sim.organisms.iter().take(5).map(|org| org.wealth).sum::<u32>(),
            504
        );
        assert_eq!(sim.tribes.governments["taxed"].treasury, 1);
        assert_eq!(sim.tribes.governments["taxed"].tax_receipts_pending, 0);
        assert_eq!(remit_pending_income_taxes(&mut sim, "taxed"), 0);
        assert_eq!(sim.tribes.governments["taxed"].treasury, 1);
    }

    #[test]
    fn military_law_turns_treasury_funds_into_equipment_and_pay() {
        let mut sim = Simulation::new(73);
        for org in &mut sim.organisms {
            org.alive = false;
        }
        let soldier = &mut sim.organisms[0];
        soldier.alive = true;
        soldier.lineage_id = "guard".into();
        soldier.specialty = Some("soldier".into());
        soldier.wealth = 0;

        let mut government = Government::new("guard".into(), GovernmentKind::Republic, 1);
        government.treasury = 10;
        government.laws.push(Law {
            kind: LawKind::MilitaryService,
            enacted_tick: 1,
        });
        sim.tribes.governments.insert("guard".into(), government);
        sim.tribes.lineage_eras.insert("guard".into(), Era::Industrial);

        run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));

        assert!(sim.organisms[0].has_tool("rifle"));
        assert_eq!(sim.organisms[0].wealth, 3);
        assert_eq!(sim.tribes.governments["guard"].treasury, 3);
        assert!(sim.tribes.governments["guard"].conscription);
    }

    #[test]
    fn lid_short_never_splits_a_character() {
        // ASCII: a clean six-byte prefix.
        assert_eq!(lid_short("abcdefgh"), "abcdef");
        assert_eq!(lid_short("abc"), "abc");
        assert_eq!(lid_short(""), "");

        // Three-byte characters: `&lid[..6]` would have split the third one
        // and panicked. Six whole characters is 18 bytes.
        assert_eq!(
            lid_short("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{7dcf}\u{7dcf}"),
            "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{7dcf}\u{7dcf}"
        );
        // Fewer than six characters must come back whole.
        assert_eq!(lid_short("\u{65e5}\u{672c}\u{8a9e}"), "\u{65e5}\u{672c}\u{8a9e}");

        // A mixed prefix: five ASCII then a three-byte character. The sixth
        // character spans bytes 5..8, so the old `&lid[..6]` split it and
        // panicked; six whole characters is "abcde日".
        assert_eq!(lid_short("abcde\u{65e5}\u{672c}"), "abcde\u{65e5}");
    }

    #[test]
    fn a_child_labour_ban_ends_wages_for_teens() {
        for banned in [false, true] {
            let mut sim = Simulation::new(72);
            sim.organisms.truncate(2);
            for (org, age) in sim.organisms.iter_mut().zip([1200, 2000]) {
                org.alive = true;
                org.age = age;
                org.max_age = 4000;
                org.lineage_id = "mill".into();
                org.specialty = Some("farmer".into());
                org.inv_food = 3;
                org.wealth = 0;
            }
            let mut government = Government::new("mill".into(), GovernmentKind::Democracy, 1);
            if banned {
                government.laws.push(Law {
                    kind: LawKind::ChildLabour,
                    enacted_tick: 1,
                });
            }
            sim.tribes.governments.insert("mill".into(), government);
            run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));
            assert_eq!(sim.organisms[0].wealth, u32::from(!banned));
            assert_eq!(sim.organisms[0].inv_food, if banned { 3 } else { 2 });
            assert_eq!(sim.organisms[1].wealth, 1);
        }
    }

    #[test]
    fn a_child_labour_ban_ends_public_pay_for_teens_but_not_their_relief() {
        for (banned, trade) in [false, true]
            .into_iter()
            .flat_map(|b| ["teacher", "healer", "soldier"].map(|t| (b, t)))
        {
            let mut sim = Simulation::new(73);
            sim.organisms.truncate(1);
            let org = &mut sim.organisms[0];
            org.alive = true;
            (org.age, org.max_age) = (1200, 4000);
            org.lineage_id = "guard".into();
            org.specialty = Some(trade.into());
            org.wealth = 0;
            org.inv_food = 0;
            let mut government = Government::new("guard".into(), GovernmentKind::Republic, 1);
            government.treasury = 20;
            let mut laws = vec![
                LawKind::Education,
                LawKind::Healthcare,
                LawKind::MilitaryService,
                LawKind::SafetyNet,
            ];
            if banned {
                laws.push(LawKind::ChildLabour);
            }
            government.laws.extend(laws.into_iter().map(|kind| Law {
                kind,
                enacted_tick: 1,
            }));
            sim.tribes.governments.insert("guard".into(), government);
            sim.tribes.lineage_eras.insert("guard".into(), Era::Industrial);
            run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));
            assert_eq!(sim.organisms[0].wealth == 1, banned, "{trade}");
            assert_eq!(
                sim.organisms[0].has_tool("rifle"),
                !banned && trade == "soldier",
                "{trade}"
            );
        }
    }

    #[test]
    fn a_raced_call_pays_every_fiscal_cycle_it_covers() {
        let mut sim = Simulation::new(72);
        sim.organisms.truncate(1);
        let org = &mut sim.organisms[0];
        org.alive = true;
        (org.age, org.max_age) = (2000, 4000);
        org.lineage_id = "mill".into();
        org.specialty = Some("farmer".into());
        (org.inv_food, org.wealth) = (4, 0);
        // Ticks 952 to 1207 hold the cycles that end at 960 and 1200.
        sim.tick_count = 1207;
        crate::sim::beat::set_span(256);
        tick_economy(&mut sim, 1207);
        crate::sim::beat::set_span(1);
        assert_eq!((sim.organisms[0].inv_food, sim.organisms[0].wealth), (2, 2));
    }
}
