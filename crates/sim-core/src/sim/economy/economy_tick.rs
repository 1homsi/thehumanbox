use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::sim::economy::goods::{
    currency_unit_for_era, military_issue_for_era, PriceTable, Trade, MILITARY_EQUIPMENT_COST, TRADABLE_TOOLS,
};
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::{LawKind, FISCAL_CYCLE};

const BARTER_RADIUS: f32 = 3.0;
const TRADE_LOG_CAP: usize = 500;
const TRADE_CELL: f32 = 4.0;

struct TradeCells {
    cells: HashMap<(i32, i32), Vec<usize>>,
    anywhere: Vec<usize>,
    len: usize,
}

impl TradeCells {
    fn of(spots: impl Iterator<Item = (f32, f32)>) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::default();
        let mut anywhere = Vec::new();
        let mut len = 0;
        for (k, (x, y)) in spots.enumerate() {
            len += 1;
            match Self::cell(x, y) {
                Some(cell) => cells.entry(cell).or_default().push(k),
                None => anywhere.push(k),
            }
        }
        Self { cells, anywhere, len }
    }

    fn cell(x: f32, y: f32) -> Option<(i32, i32)> {
        (x.is_finite() && y.is_finite())
            .then(|| ((x / TRADE_CELL).floor() as i32, (y / TRADE_CELL).floor() as i32))
    }

    fn near(&self, x: f32, y: f32, out: &mut Vec<usize>) {
        out.clear();
        let Some((cx, cy)) = Self::cell(x, y) else {
            out.extend(0..self.len);
            return;
        };
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(cell) = self.cells.get(&(cx.saturating_add(dx), cy.saturating_add(dy))) {
                    out.extend_from_slice(cell);
                }
            }
        }
        out.extend_from_slice(&self.anywhere);
        out.sort_unstable();
        out.dedup();
    }
}

pub fn tick_economy(sim: &mut Simulation, tick: u64) {
    // Persistent caravans move and unload independently of the slower barter
    // and fiscal cadences. Keeping this in the economy tick also gives local
    // WASM worlds deterministic delivery timing without a background service.
    super::trade_routes::tick(sim);
    if tick == 0 {
        return;
    }
    for at in crate::sim::beat::ticks(tick, FISCAL_CYCLE, 0) {
        run_fiscal_cycle(sim, at);
        for government in sim.tribes.governments.values_mut() {
            government.ease_tax_rate(1);
        }
    }
    if crate::sim::beat::falls(tick, crate::sim::cosmos::DAY_LENGTH) {
        super::livelihoods::close_day(sim);
        crate::sim::tribes::unrest::tick_unrest(sim, tick);
        crate::sim::tribes::crime::tick_crime(sim, tick);
        sim.tick_store_thefts(tick);
    }
    if crate::sim::beat::falls(tick, 180) {
        run_barter(sim, tick);
    }
    if crate::sim::beat::falls(tick, 220) {
        run_currency_trade(sim, tick);
    }
    if crate::sim::beat::falls(tick, 1200) {
        update_wealth_labels(sim);
    }
}

#[derive(Clone)]
struct FiscalPolicy {
    tax_rate: f32,
    education: bool,
    healthcare: bool,
    safety_net: bool,
    military_service: bool,
    child_labour_ban: bool,
    era: Era,
}

impl FiscalPolicy {
    /// Whether the law keeps `org` off every payroll, private or public.
    fn bars(&self, org: &crate::organism::organism::Organism) -> bool {
        self.child_labour_ban && org.age_stage() == crate::sim::people::age_stage::AgeStage::Teen
    }
}

fn run_fiscal_cycle(sim: &mut Simulation, tick: u64) {
    // Administrators can remit current receipts early through the collection
    // action. Anything still pending is carried into the treasury here before
    // the next payroll, so a lineage without an available administrator never
    // loses lawfully withheld revenue.
    let pending_lineages: Vec<String> = sim.tribes.governments.keys().cloned().collect();
    for lineage in pending_lineages {
        remit_pending_income_taxes(sim, &lineage);
    }

    let shop_anchors: Vec<(f32, f32, &'static str, Option<String>)> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.is_operational())
        .filter_map(|b| {
            let kind = match b.kind {
                crate::sim::settlements::buildings::BuildingKind::Forge => "forge",
                crate::sim::settlements::buildings::BuildingKind::Workshop => "workshop",
                crate::sim::settlements::buildings::BuildingKind::Bakery => "bakery",
                crate::sim::settlements::buildings::BuildingKind::Mill => "mill",
                crate::sim::settlements::buildings::BuildingKind::Windmill => "mill",
                crate::sim::settlements::buildings::BuildingKind::Watermill => "mill",
                crate::sim::settlements::buildings::BuildingKind::Inn => "inn",
                crate::sim::settlements::buildings::BuildingKind::Bank => "bank",
                _ => return None,
            };
            Some((
                b.x as f32 + 0.5,
                b.y as f32 + 0.5,
                kind,
                b.owner_lineage.map(String::from),
            ))
        })
        .collect();

    let policies: HashMap<String, FiscalPolicy> = sim
        .tribes
        .governments
        .iter()
        .map(|(lid, government)| {
            (
                lid.clone(),
                FiscalPolicy {
                    tax_rate: government.effective_tax_rate(),
                    education: government.has_law(LawKind::Education),
                    healthcare: government.has_law(LawKind::Healthcare),
                    safety_net: government.has_law(LawKind::SafetyNet),
                    military_service: government.has_law(LawKind::MilitaryService),
                    child_labour_ban: government.has_law(LawKind::ChildLabour),
                    era: sim
                        .tribes
                        .lineage_eras
                        .get(lid.as_str())
                        .copied()
                        .unwrap_or(Era::PreStone),
                },
            )
        })
        .collect();

    // Private income is created only when an organism produced something or
    // worked at a completed workplace. Public-service income is paid from a
    // lineage treasury below, so money no longer appears twice from two
    // unrelated wage ticks.
    let mut earned = vec![0u32; sim.organisms.len()];
    for (idx, org) in sim.organisms.iter_mut().enumerate() {
        if !org.alive || org.age_stage() == crate::sim::people::age_stage::AgeStage::Elder {
            continue;
        }
        if policies
            .get(org.lineage_id.as_str())
            .is_some_and(|policy| policy.bars(org))
        {
            continue;
        }
        let Some(name) = org.specialty.clone() else {
            continue;
        };
        let base = wage_for(&name);
        if base == 0 {
            continue;
        }
        let income = claim_productive_income(&name, org, &shop_anchors, base);
        if income > 0 {
            org.wealth = org.wealth.saturating_add(income);
            earned[idx] = income;
        }
    }

    // Assess tax across the lineage's whole payroll. Rounding every one-coin
    // wage upward would turn a 2-20% tax law into a 100% tax on subsistence
    // workers. Pooling first preserves the enacted rate while still letting
    // early governments collect from a broad productive population.
    let collected = collect_income_taxes(sim, &policies, &earned, tick);
    for (lid, amount) in collected {
        if let Some(government) = sim.tribes.governments.get_mut(&lid) {
            government.tax_receipts_pending = government.tax_receipts_pending.saturating_add(amount);
        }
    }

    fund_public_services(sim, &policies, tick);
}

/// Move rate-assessed payroll withholding into the public treasury.
///
/// Citizen wealth is deliberately untouched here: `collect_income_taxes`
/// already withheld exactly the enacted share from newly earned income. This
/// makes administration useful without allowing repeated actions to tax the
/// same accumulated savings again.
pub(crate) fn remit_pending_income_taxes(sim: &mut Simulation, lineage: &str) -> u64 {
    let Some(government) = sim.tribes.governments.get_mut(lineage) else {
        return 0;
    };
    let amount = std::mem::take(&mut government.tax_receipts_pending);
    government.treasury = government.treasury.saturating_add(amount);
    amount
}

fn collect_income_taxes(
    sim: &mut Simulation,
    policies: &HashMap<String, FiscalPolicy>,
    earned: &[u32],
    tick: u64,
) -> HashMap<String, u64> {
    let mut contributors: HashMap<String, Vec<usize>> = HashMap::default();
    for (idx, org) in sim.organisms.iter().enumerate() {
        if org.alive
            && earned.get(idx).copied().unwrap_or(0) > 0
            && !(org.wealth <= 2
                && policies
                    .get(org.lineage_id.as_str())
                    .is_some_and(|p| p.safety_net)
                && sim
                    .economy
                    .labor
                    .get(org.lineage_id.as_str())
                    .is_some_and(|m| m.recession))
            && policies
                .get(org.lineage_id.as_str())
                .is_some_and(|policy| policy.tax_rate > 0.0)
        {
            contributors
                .entry(org.lineage_id.to_string())
                .or_default()
                .push(idx);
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
            let base = ((earned[index] as f32 * rate).floor() as u32).min(sim.organisms[index].wealth);
            sim.organisms[index].wealth -= base;
            paid += u64::from(base);
        }
        let mut remainder = target.saturating_sub(paid);
        for &index in &members {
            if remainder == 0 {
                break;
            }
            if sim.organisms[index].wealth > 0 {
                sim.organisms[index].wealth -= 1;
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
    specialty: &str,
    org: &mut crate::organism::organism::Organism,
    anchors: &[(f32, f32, &'static str, Option<String>)],
    base: u32,
) -> u32 {
    // These roles are paid from taxation only when the relevant institution
    // exists. Treating them as private output would mint their salary twice.
    if matches!(
        specialty,
        "healer" | "doctor" | "teacher" | "scholar" | "soldier" | "officer" | "politician"
    ) {
        return 0;
    }

    // A private wage represents a sale. Consume the sold unit so one berry or
    // stone cannot mint income forever merely by remaining in inventory.
    let gathered_output = match specialty {
        "farmer" | "hunter" if org.inv_food >= 3 => {
            org.inv_food -= 1;
            true
        }
        "miner" | "mason" if org.inv_stone > 0 => {
            org.inv_stone -= 1;
            true
        }
        "builder" | "carpenter" if org.inv_wood > 0 => {
            org.inv_wood -= 1;
            true
        }
        "builder" | "carpenter" if org.inv_stone > 0 => {
            org.inv_stone -= 1;
            true
        }
        "sailor" if org.inv_food >= 3 => {
            org.inv_food -= 1;
            true
        }
        "sailor" if org.inv_water >= 3 => {
            org.inv_water -= 1;
            true
        }
        _ => false,
    };
    let workplace_output = shop_bonus_for(specialty, org, anchors) > 0;
    if workplace_output {
        // Workshop and service income represents labor rather than a raw-good
        // sale. Charging energy makes the output part of the organism's real
        // activity budget instead of a free proximity stipend.
        org.energy = (org.energy - 0.012).max(0.0);
    }
    if gathered_output || workplace_output {
        base + u32::from(workplace_output) * base
    } else {
        0
    }
}

fn fund_public_services(sim: &mut Simulation, policies: &HashMap<String, FiscalPolicy>, tick: u64) {
    let mut spent: HashMap<String, u64> = HashMap::default();
    let mut funded_education: HashSet<String> = HashSet::default();
    let mut funded_healthcare: HashSet<String> = HashSet::default();
    for org in sim.organisms.iter_mut() {
        if !org.alive {
            continue;
        }
        let Some(policy) = policies.get(org.lineage_id.as_str()) else {
            continue;
        };
        let already_spent = spent.get(org.lineage_id.as_str()).copied().unwrap_or(0);
        let available = sim
            .tribes
            .governments
            .get(org.lineage_id.as_str())
            .map(|g| g.treasury.saturating_sub(already_spent))
            .unwrap_or(0);
        let specialty = match org.specialty.as_deref() {
            Some(trade) if !policy.bars(org) => trade,
            _ => "",
        };

        let wage = if org.age_stage() == crate::sim::people::age_stage::AgeStage::Elder {
            // Retirement keeps expertise for teaching but ends payroll. Support
            // comes out of the same enacted safety net as other relief.
            u64::from(policy.safety_net && org.wealth < 4)
        } else if policy.education && matches!(specialty, "teacher" | "scholar") && available >= 2 {
            funded_education.insert(org.lineage_id.to_string());
            2
        } else if policy.healthcare && matches!(specialty, "healer" | "doctor") && available >= 3 {
            funded_healthcare.insert(org.lineage_id.to_string());
            3
        } else if policy.military_service && matches!(specialty, "soldier" | "officer") && available >= 3 {
            let military_wage = if specialty == "officer" { 5 } else { 3 };
            let weapon = military_issue_for_era(policy.era);
            if available >= MILITARY_EQUIPMENT_COST + military_wage && !org.has_tool(weapon) {
                org.tools.insert(weapon.to_string(), 1);
                *spent.entry(org.lineage_id.to_string()).or_default() += MILITARY_EQUIPMENT_COST;
            }
            military_wage
        } else if policy.safety_net && org.wealth <= 1 && org.age > 180 && available >= 1 {
            1
        } else {
            0
        };

        let already_spent = spent.get(org.lineage_id.as_str()).copied().unwrap_or(0);
        let available = sim
            .tribes
            .governments
            .get(org.lineage_id.as_str())
            .map(|g| g.treasury.saturating_sub(already_spent))
            .unwrap_or(0);
        let paid = wage.min(available);
        if paid > 0 {
            org.wealth = org.wealth.saturating_add(paid as u32);
            *spent.entry(org.lineage_id.to_string()).or_default() += paid;
        }
    }

    // A funded teacher or clinician serves their community, not merely
    // themselves. Benefits are deliberately gradual so institutions matter
    // across generations without instantly erasing hardship.
    for org in sim.organisms.iter_mut().filter(|org| org.alive) {
        if funded_education.contains(org.lineage_id.as_str()) && org.age > 120 {
            org.literacy = (org.literacy + 0.0025).min(1.0);
        }
        if funded_healthcare.contains(org.lineage_id.as_str()) {
            org.health = (org.health + 0.015).min(1.0);
            org.infection = (org.infection - 0.012).max(0.0);
        }
    }

    for (lid, government) in sim.tribes.governments.iter_mut() {
        government.conscription = policies.get(lid).is_some_and(|policy| policy.military_service);
        government.treasury = government
            .treasury
            .saturating_sub(spent.get(lid).copied().unwrap_or(0));
    }

    if tick.is_multiple_of(2400) {
        for (lid, amount) in spent.iter().filter(|(_, amount)| **amount > 0) {
            push_event(
                &mut sim.events,
                tick,
                "government_spending",
                lid,
                &format!(
                    "{} invested {} from its treasury in public services",
                    lid_short(lid),
                    amount
                ),
            );
        }
    }
}

fn shop_bonus_for(
    specialty: &str,
    org: &crate::organism::organism::Organism,
    anchors: &[(f32, f32, &'static str, Option<String>)],
) -> u32 {
    let wanted: &[&str] = match specialty {
        "smith" => &["forge", "workshop"],
        "baker" => &["bakery"],
        "brewer" => &["inn"],
        "carpenter" | "builder" | "mason" => &["workshop", "mill"],
        "merchant" => &["inn", "bank"],
        "banker" => &["bank"],
        "miller" => &["mill"],
        _ => &[],
    };
    if wanted.is_empty() {
        return 0;
    }
    for (sx, sy, kind, lid) in anchors {
        if !wanted.contains(kind) {
            continue;
        }
        if let Some(lid) = lid {
            if lid != &org.lineage_id {
                continue;
            }
        }
        let d = (org.x - sx).abs() + (org.y - sy).abs();
        if d <= 8.0 {
            return wage_for(specialty);
        }
    }
    0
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

fn surplus(
    food: u8,
    water: u8,
    wood: u8,
    stone: u8,
    tools: &std::collections::BTreeMap<String, u8>,
) -> Option<(String, u8)> {
    for k in TRADABLE_TOOLS {
        let c = tools.get(*k).copied().unwrap_or(0);
        if c >= 2 {
            return Some(((*k).to_string(), c));
        }
    }
    if food >= 3 {
        return Some(("food".into(), food));
    }
    if water >= 3 {
        return Some(("water".into(), water));
    }
    if wood >= 3 {
        return Some(("wood".into(), wood));
    }
    if stone >= 3 {
        return Some(("stone".into(), stone));
    }
    None
}

fn lacks(
    food: u8,
    water: u8,
    wood: u8,
    stone: u8,
    tools: &std::collections::BTreeMap<String, u8>,
    kind: &str,
) -> bool {
    match kind {
        "food" => food == 0,
        "water" => water == 0,
        "wood" => wood == 0,
        "stone" => stone == 0,
        _ => tools.get(kind).copied().unwrap_or(0) == 0,
    }
}

fn give(org_idx: usize, kind: &str, n: u8, sim: &mut Simulation) {
    let o = &mut sim.organisms[org_idx];
    match kind {
        "food" => o.inv_food = o.inv_food.saturating_sub(n),
        "water" => o.inv_water = o.inv_water.saturating_sub(n),
        "wood" => o.inv_wood = o.inv_wood.saturating_sub(n),
        "stone" => o.inv_stone = o.inv_stone.saturating_sub(n),
        _ => {
            let cur = o.tools.get(kind).copied().unwrap_or(0);
            let next = cur.saturating_sub(n);
            if next == 0 {
                o.tools.remove(kind);
            } else {
                o.tools.insert(kind.into(), next);
            }
        }
    }
}

fn take(org_idx: usize, kind: &str, n: u8, sim: &mut Simulation) {
    let o = &mut sim.organisms[org_idx];
    match kind {
        "food" => o.inv_food = o.inv_food.saturating_add(n),
        "water" => o.inv_water = o.inv_water.saturating_add(n),
        "wood" => o.inv_wood = o.inv_wood.saturating_add(n),
        "stone" => o.inv_stone = o.inv_stone.saturating_add(n),
        _ => {
            let cur = o.tools.get(kind).copied().unwrap_or(0);
            let next = (cur as u32 + n as u32).min(8) as u8;
            o.tools.insert(kind.into(), next);
        }
    }
}

struct BarterRow {
    idx: usize,
    x: f32,
    y: f32,
    lid: crate::intern::Sym,
    food: u8,
    water: u8,
    wood: u8,
    stone: u8,
    tools: std::collections::BTreeMap<String, u8>,
}

fn run_barter(sim: &mut Simulation, tick: u64) {
    let snapshot: Vec<BarterRow> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.age > 220)
        .map(|(i, o)| BarterRow {
            idx: i,
            x: o.x,
            y: o.y,
            lid: o.lineage_id,
            food: o.inv_food,
            water: o.inv_water,
            wood: o.inv_wood,
            stone: o.inv_stone,
            tools: o.tools.clone(),
        })
        .collect();

    let mut pairs_done: Vec<(usize, usize)> = Vec::new();
    let cells = TradeCells::of(snapshot.iter().map(|row| (row.x, row.y)));
    let mut near = Vec::new();
    for i in 0..snapshot.len() {
        let a = &snapshot[i];
        let asur = match surplus(a.food, a.water, a.wood, a.stone, &a.tools) {
            Some(s) => s,
            None => continue,
        };
        cells.near(a.x, a.y, &mut near);
        for &j in near.iter().filter(|&&j| j > i) {
            let b = &snapshot[j];
            let cross_lineage = a.lid != b.lid;
            let cap = if cross_lineage {
                BARTER_RADIUS * 0.6
            } else {
                BARTER_RADIUS
            };
            let d = (a.x - b.x).abs() + (a.y - b.y).abs();
            if d > cap {
                continue;
            }
            if !lacks(b.food, b.water, b.wood, b.stone, &b.tools, &asur.0) {
                continue;
            }
            let bsur = match surplus(b.food, b.water, b.wood, b.stone, &b.tools) {
                Some(s) => s,
                None => continue,
            };
            if !lacks(a.food, a.water, a.wood, a.stone, &a.tools, &bsur.0) {
                continue;
            }
            if bsur.0 == asur.0 {
                continue;
            }
            pairs_done.push((a.idx, b.idx));
            pairs_done.push((b.idx, a.idx));
            break;
        }
    }

    for (ai, bi) in pairs_done.iter().step_by(2) {
        let (ai, bi) = (*ai, *bi);
        let a = &sim.organisms[ai];
        let b = &sim.organisms[bi];
        let asur = match surplus(a.inv_food, a.inv_water, a.inv_wood, a.inv_stone, &a.tools) {
            Some(s) => s,
            None => continue,
        };
        let bsur = match surplus(b.inv_food, b.inv_water, b.inv_wood, b.inv_stone, &b.tools) {
            Some(s) => s,
            None => continue,
        };
        let aname = a.name.clone();
        let bname = b.name.clone();
        let lid = a.lineage_id;
        give(ai, &asur.0, 1, sim);
        take(bi, &asur.0, 1, sim);
        give(bi, &bsur.0, 1, sim);
        take(ai, &bsur.0, 1, sim);
        let mut first_barter = false;
        first_barter |= sim.organisms[ai].put_to_use("barter");
        first_barter |= sim.organisms[bi].put_to_use("barter");
        let detail = format!("{} traded {} for {} with {}", aname, asur.0, bsur.0, bname);
        push_event(&mut sim.events, tick, "trade", &aname, &detail);
        if first_barter {
            push_event(
                &mut sim.events,
                tick,
                "build",
                &lid,
                &format!("the people of {} learned to barter", lid_short(&lid)),
            );
        }
    }
}

struct CurrencyRow {
    idx: usize,
    x: f32,
    y: f32,
    lid: crate::intern::Sym,
    food: u8,
    water: u8,
    wood: u8,
    stone: u8,
    tools: std::collections::BTreeMap<String, u8>,
    wealth: u32,
    era: Era,
    barter: bool,
}

fn inventory(row: &CurrencyRow, prices: &PriceTable) -> Vec<(&'static str, u32)> {
    let mut offers = Vec::new();
    for (good, units, minimum, price) in [
        ("food", row.food, 3, prices.food),
        ("water", row.water, 4, prices.water),
        ("wood", row.wood, 3, prices.wood),
        ("stone", row.stone, 3, prices.stone),
    ] {
        if units >= minimum && price > 0 {
            offers.push((good, price));
        }
    }
    for &good in TRADABLE_TOOLS {
        if row.tools.get(good).copied().unwrap_or(0) >= 2 {
            let price = prices.price_for(row.era, good);
            if price > 0 {
                offers.push((good, price));
            }
        }
    }
    offers
}

// Quote staples from the reachable market before clearing any orders.
// A one-coin band limits shocks while keeping essentials affordable.
fn market_price(good: &str, base: u32, seller: &CurrencyRow, rows: &[CurrencyRow], near: &[usize]) -> u32 {
    let mut demand = 0;
    let mut supply = 0;
    for &i in near {
        let r = &rows[i];
        if r.era < Era::Bronze || !in_market(seller, r) {
            continue;
        }
        let units = match good {
            "food" => r.food,
            "water" => r.water,
            "wood" => r.wood,
            "stone" => r.stone,
            _ => return base,
        };
        if units <= 1 {
            demand += 1;
        } else if r.barter && units >= if good == "water" { 4 } else { 3 } {
            supply += 1;
        }
    }
    if demand > supply * 2 {
        base + 1
    } else if supply > demand * 2 {
        base.saturating_sub(1).max(1)
    } else {
        base
    }
}

fn in_market(a: &CurrencyRow, b: &CurrencyRow) -> bool {
    let radius = if a.lid == b.lid {
        BARTER_RADIUS
    } else {
        BARTER_RADIUS * 0.6
    };
    (a.x - b.x).abs() + (a.y - b.y).abs() <= radius
}

fn run_currency_trade(sim: &mut Simulation, tick: u64) {
    let era_map = sim.tribes.lineage_eras.clone();
    let snapshot: Vec<CurrencyRow> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.age > 400)
        .map(|(i, o)| {
            let era = era_map
                .get(o.lineage_id.as_str())
                .copied()
                .unwrap_or(Era::PreStone);
            CurrencyRow {
                idx: i,
                x: o.x,
                y: o.y,
                lid: o.lineage_id,
                food: o.inv_food,
                water: o.inv_water,
                wood: o.inv_wood,
                stone: o.inv_stone,
                tools: o.tools.clone(),
                wealth: o.wealth,
                era,
                barter: o.discoveries.contains("barter"),
            }
        })
        .collect();

    let mut deals: Vec<(usize, usize, String, u32)> = Vec::new();
    let mut bids = Vec::new();
    let cells = TradeCells::of(snapshot.iter().map(|row| (row.x, row.y)));
    let mut near = Vec::new();
    for i in 0..snapshot.len() {
        let s = &snapshot[i];
        if s.era < Era::Bronze || !s.barter {
            continue;
        }
        let prices = PriceTable::for_era(s.era);
        let offers = inventory(s, &prices);
        if offers.is_empty() {
            continue;
        }
        cells.near(s.x, s.y, &mut near);
        for (good, price) in offers {
            let price = market_price(good, price, s, &snapshot, &near);
            for &j in &near {
                if i == j {
                    continue;
                }
                let b = &snapshot[j];
                if b.era < Era::Bronze || b.wealth < price || !in_market(s, b) {
                    continue;
                }
                if !matches!(good, "food" | "water") {
                    let budget = PriceTable::for_era(b.era);
                    // Providers plan one serving ahead, releasing savings once stocked.
                    let low = if sim.organisms[b.idx].aspiration == "provider" {
                        2
                    } else {
                        1
                    };
                    let reserve = if b.food <= low { budget.food } else { 0 }
                        + if b.water <= low { budget.water } else { 0 };
                    if b.wealth - price < reserve {
                        continue;
                    }
                }
                let wants = match good {
                    "food" => b.food <= 1,
                    "water" => b.water <= 1,
                    "wood" => b.wood <= 1,
                    "stone" => b.stone <= 1,
                    k => b.tools.get(k).copied().unwrap_or(0) == 0,
                };
                if !wants {
                    continue;
                }
                let distance = ((s.x - b.x).abs() + (s.y - b.y).abs()) * 100.;
                let essential = matches!(good, "food" | "water");
                bids.push((!essential, price, distance as u32, i, j, good));
            }
        }
    }
    bids.sort_unstable();
    let mut bought = vec![false; snapshot.len()];
    let mut sold = vec![false; snapshot.len()];
    for (_, price, _, i, j, good) in bids {
        if !sold[i] && !bought[j] {
            deals.push((snapshot[i].idx, snapshot[j].idx, good.to_owned(), price));
            bought[j] = true;
            sold[i] = true;
        }
    }

    for (si, bi, good, price) in deals {
        if !sim.organisms[si].alive || !sim.organisms[bi].alive {
            continue;
        }
        if sim.organisms[bi].wealth < price {
            continue;
        }
        give(si, &good, 1, sim);
        take(bi, &good, 1, sim);
        sim.organisms[bi].wealth = sim.organisms[bi].wealth.saturating_sub(price);
        sim.organisms[si].wealth = sim.organisms[si].wealth.saturating_add(price);
        let seller_name = sim.organisms[si].name.clone();
        let buyer_name = sim.organisms[bi].name.clone();
        let buyer_id = sim.organisms[bi].id;
        let seller_id = sim.organisms[si].id;
        let lid = sim.organisms[si].lineage_id;
        let mut first_currency = false;
        first_currency |= sim.organisms[si].put_to_use("currency");
        first_currency |= sim.organisms[bi].put_to_use("currency");
        sim.organisms[si]
            .discoveries
            .touch(crate::organism::organism::discovery_id("barter"));
        sim.economy.labor.entry(lid.to_string()).or_default().receipts += u64::from(price);
        sim.economy.trades.push_back(Trade {
            tick,
            buyer_id: buyer_id.to_string(),
            seller_id: seller_id.to_string(),
            good: good.clone(),
            amount: 1,
            price,
        });
        while sim.economy.trades.len() > TRADE_LOG_CAP {
            sim.economy.trades.pop_front();
        }
        let era = era_map.get(lid.as_str()).copied().unwrap_or(Era::Bronze);
        let unit = currency_unit_for_era(era);
        let detail = format!(
            "{} sold {} to {} for {} {}",
            seller_name, good, buyer_name, price, unit
        );
        push_event(&mut sim.events, tick, "trade", &seller_name, &detail);
        if first_currency {
            push_event(
                &mut sim.events,
                tick,
                "build",
                &lid,
                &format!("the people of {} began using {}", lid_short(&lid), unit),
            );
        }
    }
}

fn update_wealth_labels(sim: &mut Simulation) {
    let mut by_lineage: HashMap<String, Vec<(usize, u32)>> = HashMap::default();
    for (i, o) in sim.organisms.iter().enumerate() {
        if !o.alive {
            continue;
        }
        by_lineage
            .entry(o.lineage_id.to_string())
            .or_default()
            .push((i, o.wealth));
    }
    for (_, mut entries) in by_lineage {
        if entries.len() < 4 {
            for (i, _) in entries {
                sim.organisms[i].discoveries.remove("rich");
                sim.organisms[i].discoveries.remove("poor");
            }
            continue;
        }
        entries.sort_by_key(|(_, w)| *w);
        let n = entries.len();
        let q1 = n / 4;
        let q3 = (n * 3) / 4;
        for (k, (i, _)) in entries.iter().enumerate() {
            let o = &mut sim.organisms[*i];
            o.discoveries.remove("rich");
            o.discoveries.remove("poor");
            if k < q1 && n >= 6 {
                o.discoveries.insert("poor".to_string());
            } else if k >= q3 && n >= 6 {
                o.discoveries.insert("rich".to_string());
            }
        }
    }
}

/// First six *characters* of a lineage id, for event text.
///
/// Deliberately not `&lid[..6]`: that is a byte slice and panics when byte 6
/// falls inside a multi-byte character. `command.rs` clamps caller-supplied
/// lineage ids with `chars().take(64)`, which bounds the character count but
/// says nothing about the byte layout, so a caller-supplied id is still free
/// to be non-ASCII and split a 6-byte prefix.
fn lid_short(lid: &str) -> &str {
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
    use crate::sim::tribes::government::{Government, GovernmentKind, Law};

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
            FiscalPolicy {
                tax_rate: 0.5,
                education: false,
                healthcare: false,
                safety_net: true,
                military_service: false,
                child_labour_ban: false,
                era: Era::Modern,
            },
        );
        s.economy.labor.entry("poor".into()).or_default().recession = true;
        assert_eq!(collect_income_taxes(&mut s, &policies, &[2, 2], 240)["poor"], 1);
        assert_eq!(s.organisms[0].wealth, 2);
        s.economy.labor.get_mut("poor").unwrap().recession = false;
        assert_eq!(collect_income_taxes(&mut s, &policies, &[2, 2], 480)["poor"], 2);
        assert_eq!(s.organisms[0].wealth, 1);
    }

    #[test]
    fn local_shortage_and_restock_change_prices_without_duplicate_purchases() {
        let mut sim = Simulation::new(72);
        sim.organisms.truncate(5);
        assert_eq!(sim.organisms.len(), 5);
        sim.tribes.lineage_eras.insert("shop".into(), Era::Bronze);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.age = 1000;
            o.lineage_id = "shop".into();
            o.discoveries.insert("barter".to_string());
            o.x = 10.;
            o.y = 10.;
            o.wealth = 10;
            o.inv_food = if i == 0 { 4 } else { 0 };
            o.inv_water = 0;
            o.inv_wood = 0;
            o.inv_stone = 0;
            o.tools.clear();
        }
        run_currency_trade(&mut sim, 100);
        assert_eq!(sim.economy.trades.back().unwrap().price, 3);
        assert_eq!(sim.organisms[1].wealth, 7);
        for o in sim.organisms.iter_mut().skip(2) {
            o.inv_food = 3;
        }
        run_currency_trade(&mut sim, 200);
        assert_eq!(sim.economy.trades.len(), 2);
        assert_eq!(sim.economy.trades.back().unwrap().price, 1);
        assert_eq!(sim.organisms[1].inv_food, 2);
        assert_eq!(sim.organisms.iter().map(|o| o.wealth).sum::<u32>(), 50);
        assert_eq!(sim.organisms.iter().map(|o| o.inv_food).sum::<u8>(), 13);
    }

    #[test]
    fn gathered_output_is_required_for_private_income() {
        let mut sim = Simulation::new(71);
        let org = sim.organisms.iter_mut().find(|org| org.alive).unwrap();
        org.specialty = Some("farmer".into());
        org.inv_food = 0;
        assert_eq!(claim_productive_income("farmer", org, &[], 1), 0);
        org.inv_food = 1;
        assert_eq!(claim_productive_income("farmer", org, &[], 1), 0);
        assert_eq!(org.inv_food, 1, "subsistence food must not be sold");
        org.inv_food = 3;
        assert_eq!(claim_productive_income("farmer", org, &[], 1), 1);
        assert_eq!(org.inv_food, 2, "only the surplus food unit should be sold");
        assert_eq!(
            claim_productive_income("farmer", org, &[], 1),
            0,
            "the same food unit cannot pay a second wage"
        );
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

        run_fiscal_cycle(&mut sim, 240);

        assert_eq!(
            sim.organisms.iter().take(5).map(|org| org.wealth).sum::<u32>(),
            504,
            "a 20% tax should withhold one of five new one-coin wages without touching savings"
        );
        assert_eq!(sim.tribes.governments["taxed"].treasury, 0);
        assert_eq!(sim.tribes.governments["taxed"].tax_receipts_pending, 1);

        run_fiscal_cycle(&mut sim, 480);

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

        run_fiscal_cycle(&mut sim, 240);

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
    fn trade_cells_hold_everyone_within_reach_once_and_in_order() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % 4000) as f32 / 37.0 - 20.0
        };
        let mut spots: Vec<(f32, f32)> = (0..400).map(|_| (next(), next())).collect();
        spots[5] = (f32::NAN, 3.0);
        spots[9] = (2.0, f32::INFINITY);
        let cells = TradeCells::of(spots.iter().copied());
        let mut near = Vec::new();
        for (i, &(x, y)) in spots.iter().enumerate() {
            cells.near(x, y, &mut near);
            assert!(near.windows(2).all(|w| w[0] < w[1]), "{i} sorted and unique");
            for (j, &(bx, by)) in spots.iter().enumerate() {
                let d = (x - bx).abs() + (y - by).abs();
                if d <= BARTER_RADIUS || d.is_nan() {
                    assert!(near.contains(&j), "{i} reaches {j}");
                }
            }
        }
    }
    fn street_market() -> Simulation {
        let mut sim = Simulation::new(72);
        sim.organisms.truncate(3);
        sim.tribes.lineage_eras.insert("shop".into(), Era::Bronze);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.age = 1500;
            o.max_age = 3000;
            o.lineage_id = "shop".into();
            o.discoveries.insert("barter".to_string());
            o.x = 10. + i as f32;
            o.y = 10.;
            o.wealth = 10;
            o.inv_food = if i < 2 { 4 } else { 0 };
            o.inv_water = 0;
            o.inv_stone = 0;
            o.inv_wood = 0;
            o.tools.clear();
        }
        sim
    }
    #[test]
    fn same_price_goes_to_the_closer_seller() {
        let mut s = street_market();
        run_currency_trade(&mut s, 220);
        assert_eq!(s.economy.trades.len(), 1);
        assert_eq!(s.organisms[0].inv_food, 4);
        assert_eq!(s.organisms[1].inv_food, 3);
        assert_eq!(s.organisms[2].inv_food, 1);
        assert_eq!(s.organisms.iter().map(|o| o.wealth).sum::<u32>(), 30);
    }
    #[test]
    fn providers_save_for_tomorrow_before_buying_materials() {
        let mut s = street_market();
        for o in &mut s.organisms {
            o.inv_food = 2;
            o.inv_water = 2;
            o.inv_wood = 3;
        }
        let prices = PriceTable::for_era(Era::Bronze);
        s.organisms[2].aspiration = "provider".into();
        s.organisms[2].inv_wood = 0;
        s.organisms[2].wealth = prices.wood;
        run_currency_trade(&mut s, 220);
        assert!(s.economy.trades.is_empty());
        s.organisms[2].inv_food = 3;
        s.organisms[2].inv_water = 3;
        run_currency_trade(&mut s, 440);
        assert_eq!(s.organisms[2].inv_wood, 1);
    }
    #[test]
    fn empty_pantry_protects_the_last_coins() {
        let mut s = street_market();
        for o in &mut s.organisms {
            o.inv_food = 0;
            o.inv_wood = 3;
        }
        s.organisms[2].inv_wood = 0;
        s.organisms[2].wealth = PriceTable::for_era(Era::Bronze).wood;
        run_currency_trade(&mut s, 220);
        assert!(s.economy.trades.is_empty());
        s.organisms[2].inv_food = 2;
        s.organisms[2].inv_water = 2;
        run_currency_trade(&mut s, 440);
        assert_eq!(s.organisms[2].inv_wood, 1);
    }
    #[test]
    fn water_finds_a_buyer_when_everyone_has_food() {
        let mut s = street_market();
        s.organisms[2].inv_food = 2;
        s.organisms[1].inv_water = 2;
        s.organisms[0].inv_water = 4;
        run_currency_trade(&mut s, 220);
        assert_eq!(s.organisms[2].inv_water, 1);
        assert_eq!(s.organisms[0].inv_water, 3);
        assert_eq!(s.organisms[0].inv_food, 4);
        assert_eq!(s.economy.trades.len(), 1);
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
            run_fiscal_cycle(&mut sim, 240);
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
            run_fiscal_cycle(&mut sim, 240);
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
