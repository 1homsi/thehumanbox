//! People trading with whoever stands near them: goods for goods, then for coin.

use super::goods::{currency_unit, PriceTable, Trade, TRADABLE_TOOLS};
use super::pay::lid_short;
use super::ports::{Age, Bazaar, News, Pack, Standing, Town, Trader, Workforce};
use super::Economy;
use crate::hashing::FxHashMap as HashMap;

const BARTER_RADIUS: f32 = 3.0;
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

fn surplus(pack: &Pack) -> Option<&'static str> {
    TRADABLE_TOOLS
        .iter()
        .copied()
        .find(|&tool| pack.units(tool) >= 2)
        .or_else(|| {
            ["food", "water", "wood", "stone"]
                .into_iter()
                .find(|good| pack.units(good) >= 3)
        })
}

impl Pack {
    fn units(&self, good: &str) -> u8 {
        match good {
            "food" => self.food,
            "water" => self.water,
            "wood" => self.wood,
            "stone" => self.stone,
            tool => self.tools.get(tool).copied().unwrap_or(0),
        }
    }
}

pub(crate) fn run_barter(world: &mut (impl Bazaar + Trader + News), tick: u64) {
    let packs = world.packs(220);
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let cells = TradeCells::of(packs.iter().map(|p| (p.x, p.y)));
    let mut near = Vec::new();
    for (i, a) in packs.iter().enumerate() {
        let Some(offer) = surplus(a) else {
            continue;
        };
        cells.near(a.x, a.y, &mut near);
        let partner = near.iter().filter(|&&j| j > i).map(|&j| &packs[j]).find(|b| {
            in_reach(a, b)
                && b.units(offer) == 0
                && surplus(b).is_some_and(|wanted| a.units(wanted) == 0 && wanted != offer)
        });
        if let Some(b) = partner {
            pairs.push((a.who, b.who));
        }
    }

    for (a, b) in pairs {
        let (Some(from_a), Some(from_b)) = (surplus(&world.pack(a)), surplus(&world.pack(b))) else {
            continue;
        };
        let (name, tribe) = (world.name(a), world.tribe(a));
        world.hand_over(a, b, from_a);
        world.hand_over(b, a, from_b);
        let first = world.first_barter(a, b);
        let detail = format!("{name} traded {from_a} for {from_b} with {}", world.name(b));
        world.event_at(tick, "trade", &name, &detail);
        if first {
            let line = format!("the people of {} learned to barter", lid_short(&tribe));
            world.event_at(tick, "build", &tribe, &line);
        }
    }
}

struct Shopper {
    pack: Pack,
    age: Age,
}

fn inventory(row: &Shopper, prices: &PriceTable) -> Vec<(&'static str, u32)> {
    let mut offers = Vec::new();
    for (good, minimum, price) in [
        ("food", 3, prices.food),
        ("water", 4, prices.water),
        ("wood", 3, prices.wood),
        ("stone", 3, prices.stone),
    ] {
        if row.pack.units(good) >= minimum && price > 0 {
            offers.push((good, price));
        }
    }
    for &good in TRADABLE_TOOLS {
        if row.pack.units(good) >= 2 {
            let price = prices.price_for(row.age, good);
            if price > 0 {
                offers.push((good, price));
            }
        }
    }
    offers
}

// A one-coin band limits shocks while keeping essentials affordable.
fn market_price(good: &str, base: u32, seller: &Shopper, rows: &[Shopper], near: &[usize]) -> u32 {
    if !matches!(good, "food" | "water" | "wood" | "stone") {
        return base;
    }
    let mut demand = 0;
    let mut supply = 0;
    for r in near.iter().map(|&i| &rows[i]) {
        if r.age < Age::Bronze || !in_reach(&seller.pack, &r.pack) {
            continue;
        }
        let units = r.pack.units(good);
        if units <= 1 {
            demand += 1;
        } else if r.pack.barters && units >= if good == "water" { 4 } else { 3 } {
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

fn in_reach(a: &Pack, b: &Pack) -> bool {
    let radius = if a.tribe == b.tribe {
        BARTER_RADIUS
    } else {
        BARTER_RADIUS * 0.6
    };
    (a.x - b.x).abs() + (a.y - b.y).abs() <= radius
}

pub(crate) fn run_currency_trade(
    economy: &mut Economy,
    world: &mut (impl Bazaar + Workforce + Trader + Town + News),
    tick: u64,
) {
    let mut ages: HashMap<crate::intern::Sym, Age> = HashMap::default();
    let rows: Vec<Shopper> = world
        .packs(400)
        .into_iter()
        .map(|pack| {
            let age = *ages
                .entry(pack.tribe)
                .or_insert_with(|| world.age(&pack.tribe).unwrap_or(Age::PreStone));
            Shopper { pack, age }
        })
        .collect();

    let mut bids = Vec::new();
    let cells = TradeCells::of(rows.iter().map(|row| (row.pack.x, row.pack.y)));
    let mut near = Vec::new();
    for (i, seller) in rows.iter().enumerate() {
        let s = &seller.pack;
        if seller.age < Age::Bronze || !s.barters {
            continue;
        }
        let prices = PriceTable::for_age(seller.age);
        let offers = inventory(seller, &prices);
        if offers.is_empty() {
            continue;
        }
        cells.near(s.x, s.y, &mut near);
        for (good, price) in offers {
            let price = market_price(good, price, seller, &rows, &near);
            let essential = matches!(good, "food" | "water");
            for &j in near.iter().filter(|&&j| j != i) {
                let b = &rows[j].pack;
                if rows[j].age < Age::Bronze || b.coins < price || !in_reach(s, b) {
                    continue;
                }
                if !essential {
                    let budget = PriceTable::for_age(rows[j].age);
                    // Providers plan one serving ahead, releasing savings once stocked.
                    let low = if b.plans_ahead { 2 } else { 1 };
                    let reserve = if b.food <= low { budget.food } else { 0 }
                        + if b.water <= low { budget.water } else { 0 };
                    if b.coins - price < reserve {
                        continue;
                    }
                }
                let enough = u8::from(matches!(good, "food" | "water" | "wood" | "stone"));
                if b.units(good) > enough {
                    continue;
                }
                let distance = ((s.x - b.x).abs() + (s.y - b.y).abs()) * 100.;
                bids.push((!essential, price, distance as u32, i, j, good));
            }
        }
    }
    bids.sort_unstable();
    let mut deals = Vec::new();
    let mut bought = vec![false; rows.len()];
    let mut sold = vec![false; rows.len()];
    for (_, price, _, i, j, good) in bids {
        if !sold[i] && !bought[j] {
            deals.push((rows[i].pack.who, rows[j].pack.who, good, price));
            bought[j] = true;
            sold[i] = true;
        }
    }

    for (seller, buyer, good, price) in deals {
        if world.coins(buyer) < price {
            continue;
        }
        world.hand_over(seller, buyer, good);
        world.take_coins(buyer, price);
        world.give_coins(seller, price);
        let (name, tribe) = (world.name(seller), world.tribe(seller));
        let first = world.first_coin(seller, buyer);
        economy.earn(&tribe, u64::from(price));
        economy.log_trade(Trade {
            tick,
            buyer_id: world.id(buyer).to_string(),
            seller_id: world.id(seller).to_string(),
            good: good.to_string(),
            amount: 1,
            price,
        });
        let unit = currency_unit(world.age(&tribe).unwrap_or(Age::Bronze));
        let detail = format!("{name} sold {good} to {} for {price} {unit}", world.name(buyer));
        world.event_at(tick, "trade", &name, &detail);
        if first {
            let line = format!("the people of {} began using {unit}", lid_short(&tribe));
            world.event_at(tick, "build", &tribe, &line);
        }
    }
}

/// Marks the richest and the poorest quarter of every tribe.
pub(crate) fn update_wealth_labels(world: &mut (impl Bazaar + Workforce + Trader)) {
    let mut by_tribe: HashMap<crate::intern::Sym, Vec<(usize, u32)>> = HashMap::default();
    for who in (0..world.count()).filter(|&who| world.alive(who)) {
        let row = (who, world.coins(who));
        by_tribe.entry(world.tribe(who)).or_default().push(row);
    }
    for mut people in by_tribe.into_values() {
        people.sort_by_key(|&(_, coins)| coins);
        let n = people.len();
        for (k, (who, _)) in people.into_iter().enumerate() {
            let standing = if n < 6 {
                Standing::Middling
            } else if k < n / 4 {
                Standing::Poor
            } else if k >= n * 3 / 4 {
                Standing::Rich
            } else {
                Standing::Middling
            };
            world.set_standing(who, standing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::adapters::economy::run;
    use crate::sim::simulation::Simulation;
    use crate::sim::tribes::eras::Era;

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
            o.knowledge.discoveries_mut().insert("barter".to_string());
            o.x = 10.;
            o.y = 10.;
            o.wealth = 10;
            o.inv_food = if i == 0 { 4 } else { 0 };
            o.inv_water = 0;
            o.inv_wood = 0;
            o.inv_stone = 0;
            o.tools.clear();
        }
        run(&mut sim, |e, w| run_currency_trade(e, w, 100));
        assert_eq!(sim.economy.trades.back().unwrap().price, 3);
        assert_eq!(sim.organisms[1].wealth, 7);
        for o in sim.organisms.iter_mut().skip(2) {
            o.inv_food = 3;
        }
        run(&mut sim, |e, w| run_currency_trade(e, w, 200));
        assert_eq!(sim.economy.trades.len(), 2);
        assert_eq!(sim.economy.trades.back().unwrap().price, 1);
        assert_eq!(sim.organisms[1].inv_food, 2);
        assert_eq!(sim.organisms.iter().map(|o| o.wealth).sum::<u32>(), 50);
        assert_eq!(sim.organisms.iter().map(|o| o.inv_food).sum::<u8>(), 13);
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
            o.knowledge.discoveries_mut().insert("barter".to_string());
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
        run(&mut s, |e, w| run_currency_trade(e, w, 220));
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
        let prices = PriceTable::for_age(Age::Bronze);
        s.organisms[2].aspiration = "provider".into();
        s.organisms[2].inv_wood = 0;
        s.organisms[2].wealth = prices.wood;
        run(&mut s, |e, w| run_currency_trade(e, w, 220));
        assert!(s.economy.trades.is_empty());
        s.organisms[2].inv_food = 3;
        s.organisms[2].inv_water = 3;
        run(&mut s, |e, w| run_currency_trade(e, w, 440));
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
        s.organisms[2].wealth = PriceTable::for_age(Age::Bronze).wood;
        run(&mut s, |e, w| run_currency_trade(e, w, 220));
        assert!(s.economy.trades.is_empty());
        s.organisms[2].inv_food = 2;
        s.organisms[2].inv_water = 2;
        run(&mut s, |e, w| run_currency_trade(e, w, 440));
        assert_eq!(s.organisms[2].inv_wood, 1);
    }
    #[test]
    fn water_finds_a_buyer_when_everyone_has_food() {
        let mut s = street_market();
        s.organisms[2].inv_food = 2;
        s.organisms[1].inv_water = 2;
        s.organisms[0].inv_water = 4;
        run(&mut s, |e, w| run_currency_trade(e, w, 220));
        assert_eq!(s.organisms[2].inv_water, 1);
        assert_eq!(s.organisms[0].inv_water, 3);
        assert_eq!(s.organisms[0].inv_food, 4);
        assert_eq!(s.economy.trades.len(), 1);
    }
}
