use super::*;
use crate::sim::economy::ports::MarketGoer;
use std::collections::BTreeMap;

/// A market day comes round every this many ticks in each tribe with a working market.
pub const MARKET_DAY_TICKS: u64 = 240;
/// A tribe needs this many people alive before its market day brings in any coin.
pub const MARKET_MIN_PEOPLE: usize = 6;
/// Most coin one market day brings in, however large the tribe.
pub const MARKET_MAX_TAKE: u64 = 6;
/// Every this many market days the chronicle names the day (the rest are counted in the card's earnings).
const MARKET_CHRONICLE_EVERY: u64 = 4;
/// The crowd gathers at the market for this many ticks from the start of each market day.
pub(crate) const MARKET_CROWD_TICKS: u64 = 60;
/// People this close to the market's centre are standing at the market.
const MARKET_STAND_RANGE: i32 = 3;
/// Free people this close to the market are called to it on a market day.
const MARKET_CALL_REACH: i32 = 14;
/// Food a person holds above which they have some to sell at market.
const MARKET_SELLER_SPARE: u8 = 3;
/// Most sales one market crowd makes in a day.
const MARKET_MAX_SALES: usize = 4;
/// What one measure of food costs at market, in coin.
const MARKET_FOOD_PRICE: u32 = 1;

/// Where a tribe with a working market gathers on market day and unloads its caravans. With several
/// markets it uses the one nearest the origin.
fn market_squares(world: &impl Town) -> BTreeMap<String, [i32; 2]> {
    let mut squares: BTreeMap<String, [i32; 2]> = BTreeMap::new();
    for (tribe, square) in world.working_markets() {
        squares
            .entry(tribe.to_string())
            .and_modify(|best| *best = (*best).min(square))
            .or_insert(square);
    }
    squares
}

pub(crate) fn market_square(world: &impl Town, tribe: &str) -> Option<[i32; 2]> {
    market_squares(world).get(tribe).copied()
}

/// On a market day each tribe with a working Market sells to its people and to passing
/// merchants: the coin it takes (one for each eight people, up to `MARKET_MAX_TAKE`) is
/// added to its trade earnings, so the tribe card shows it, and a busy market is named in
/// the chronicle.
pub(crate) fn market_days(economy: &mut Economy, world: &mut impl Market) {
    for at in crate::sim::beat::ticks(world.now(), MARKET_DAY_TICKS, 0).filter(|&at| at > 0) {
        market_day(economy, world, at);
    }
}

fn market_day(economy: &mut Economy, world: &mut impl Market, tick: u64) {
    let owners: BTreeSet<String> = world
        .working_markets()
        .into_iter()
        .map(|(tribe, _)| tribe.to_string())
        .collect();
    let day = tick / MARKET_DAY_TICKS;
    for lineage in owners {
        let people = (0..world.count())
            .filter(|&who| world.alive(who) && world.tribe(who) == lineage)
            .count();
        if people < MARKET_MIN_PEOPLE {
            continue;
        }
        let take = ((people / 8) as u64).clamp(1, MARKET_MAX_TAKE);
        *economy.trade_income.entry(lineage.clone()).or_default() += take;
        if day.is_multiple_of(MARKET_CHRONICLE_EVERY) {
            let name = world.tribe_name(&lineage);
            world.event_at(
                tick,
                "trade",
                &name,
                &format!("market day at {name}'s market: {people} people traded and {take} coin came in"),
            );
        }
    }
}

/// On each market day the people of a tribe with a working market walk to it, and those who
/// reach it stand round its stalls for `MARKET_CROWD_TICKS`. A third of the tribe goes out on
/// a given day. When the crowd breaks up, its people trade food for coin (see `market_sales`).
pub(crate) fn market_crowds(economy: &mut Economy, world: &mut impl Market) {
    let tick = world.now();
    let phase = tick % MARKET_DAY_TICKS;
    let open = phase < MARKET_CROWD_TICKS;
    // A raced call can cover the end of two market days.
    let closings = || crate::sim::beat::ticks(tick, MARKET_DAY_TICKS, MARKET_CROWD_TICKS - 1);
    let closing = closings().next().is_some();
    if tick == 0 || !(open || closing) {
        return;
    }
    let squares = market_squares(world);
    if squares.is_empty() {
        return;
    }
    let day = tick / MARKET_DAY_TICKS;
    let mut standing: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for who in 0..world.count() {
        if !world.alive(who) {
            continue;
        }
        let tribe = world.tribe(who);
        let Some(&square) = squares.get(tribe.as_str()) else {
            continue;
        };
        let Some(goer) = world.market_goer(who) else {
            continue;
        };
        let at = world.spot(who);
        let distance = (at[0] - square[0]).abs().max((at[1] - square[1]).abs());
        if distance <= MARKET_STAND_RANGE {
            if closing {
                standing.entry(tribe.to_string()).or_default().push(who);
            }
            world.think(who, "trading at the market");
            continue;
        }
        let MarketGoer {
            energy,
            water,
            health,
            free,
        } = goer;
        let fit = energy > 0.6 && water > 0.5 && health > 0.5;
        if !open
            || distance > MARKET_CALL_REACH
            || !fit
            || !free
            || !(day + who as u64).is_multiple_of(3)
            || !crate::sim::beat::lands(tick, 20, who as u64)
        {
            continue;
        }
        // Someone whose way there is blocked is skipped.
        if world.send_near(who, square, MARKET_STAND_RANGE - 1) {
            world.think(who, "heading to the market");
        }
    }
    for at in closings() {
        for (tribe, attendees) in &standing {
            market_sales(economy, world, tribe, attendees, at);
        }
    }
}

/// The food sold when a market crowd breaks up: each sale moves one measure of food from a
/// seller's pack to a buyer's, and the coin the other way, and is logged as a trade. Only
/// from the coin age on: the Stone age trades in kind and has no coin to pay.
fn market_sales(economy: &mut Economy, world: &mut impl Market, tribe: &str, attendees: &[usize], tick: u64) {
    if !world.age(tribe).is_some_and(|age| age >= Age::Bronze) {
        return;
    }
    let sellers: Vec<usize> = attendees
        .iter()
        .copied()
        .filter(|&who| world.food(who) > MARKET_SELLER_SPARE)
        .collect();
    let buyers: Vec<usize> = attendees
        .iter()
        .copied()
        .filter(|&who| world.food(who) == 0 && world.coins(who) >= MARKET_FOOD_PRICE)
        .collect();
    for (&seller, &buyer) in sellers.iter().zip(buyers.iter()).take(MARKET_MAX_SALES) {
        world.sell_meal(seller, buyer, MARKET_FOOD_PRICE);
        economy.log_trade(Trade {
            tick,
            buyer_id: world.id(buyer).to_string(),
            seller_id: world.id(seller).to_string(),
            good: "food".to_string(),
            amount: 1,
            price: MARKET_FOOD_PRICE,
        });
    }
}

impl Economy {
    pub(crate) fn log_trade(&mut self, trade: Trade) {
        self.trades.push_back(trade);
        while self.trades.len() > TRADE_LOG_CAP {
            self.trades.pop_front();
        }
    }
}
