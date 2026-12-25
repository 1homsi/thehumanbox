use super::goods::Trade;
use super::trade_routes::{Caravan, TradeRoute};
use std::collections::{BTreeMap, VecDeque};

/// Work, goods and trade.
pub struct Economy {
    pub(super) labor: BTreeMap<String, super::livelihoods::Market>,
    pub(super) trades: VecDeque<Trade>,
    pub(super) trade_routes: Vec<TradeRoute>,
    pub(super) caravans: Vec<Caravan>,
    pub(super) next_trade_route_id: u32,
    pub(super) next_caravan_id: u32,
    /// Coin a tribe has earned by selling goods to other tribes, by lineage (what the
    /// caravans paid its merchants and people). Read by the wealth view and the houses.
    pub(super) trade_income: BTreeMap<String, u64>,
    /// Goods a tribe has taken in exchange for its own before money (the Stone age trades
    /// in kind), by lineage. Counted in units of food.
    pub(super) trade_barter: BTreeMap<String, u64>,
    /// The land good each tribe is known for (a mining town, a salt town...), by lineage.
    pub(super) specialties: BTreeMap<String, String>,
}

impl Default for Economy {
    fn default() -> Self {
        Self {
            labor: BTreeMap::new(),
            trades: VecDeque::new(),
            trade_routes: Vec::new(),
            caravans: Vec::new(),
            next_trade_route_id: 1,
            next_caravan_id: 1,
            trade_income: Default::default(),
            trade_barter: Default::default(),
            specialties: Default::default(),
        }
    }
}

/// What a save holds of the economy.
pub(crate) struct Saved {
    pub labor: BTreeMap<String, super::livelihoods::Market>,
    pub trades: VecDeque<Trade>,
    pub trade_routes: Vec<TradeRoute>,
    pub caravans: Vec<Caravan>,
    pub next_trade_route_id: u32,
    pub next_caravan_id: u32,
    pub trade_income: BTreeMap<String, u64>,
    pub trade_barter: BTreeMap<String, u64>,
    pub specialties: BTreeMap<String, String>,
}

impl Economy {
    pub(crate) fn from_saved(saved: Saved) -> Self {
        Self {
            labor: saved.labor,
            trades: saved.trades,
            trade_routes: saved.trade_routes,
            caravans: saved.caravans,
            next_trade_route_id: saved.next_trade_route_id,
            next_caravan_id: saved.next_caravan_id,
            trade_income: saved.trade_income,
            trade_barter: saved.trade_barter,
            specialties: saved.specialties,
        }
    }

    pub(crate) fn to_saved(&self) -> Saved {
        Saved {
            labor: self.labor.clone(),
            trades: self.trades.clone(),
            trade_routes: self.trade_routes.clone(),
            caravans: self.caravans.clone(),
            next_trade_route_id: self.next_trade_route_id,
            next_caravan_id: self.next_caravan_id,
            trade_income: self.trade_income.clone(),
            trade_barter: self.trade_barter.clone(),
            specialties: self.specialties.clone(),
        }
    }

    /// The last trades, oldest first.
    pub fn trades(&self) -> &VecDeque<Trade> {
        &self.trades
    }

    pub fn trade_routes(&self) -> &[TradeRoute] {
        &self.trade_routes
    }

    pub fn caravans(&self) -> &[Caravan] {
        &self.caravans
    }

    /// Coin each tribe has earned from other tribes.
    pub fn trade_income(&self) -> &BTreeMap<String, u64> {
        &self.trade_income
    }

    /// Goods each tribe was paid in before it had coin, in units of food.
    pub(crate) fn trade_barter(&self) -> &BTreeMap<String, u64> {
        &self.trade_barter
    }

    /// The land good each tribe is known for.
    pub(crate) fn specialties(&self) -> &BTreeMap<String, String> {
        &self.specialties
    }

    /// Remembers what someone saw when they sent off a caravan this tick, so its delivery can teach them.
    pub(crate) fn note_dispatch(&mut self, sender: &str, now: u64, seen: &str) {
        let caravan = self
            .caravans
            .iter_mut()
            .rev()
            .find(|c| c.sender_org_id == sender && c.departed_tick == now && c.dispatch_state.is_empty());
        if let Some(caravan) = caravan {
            caravan.dispatch_state = seen.to_string();
        }
    }

    #[cfg(test)]
    pub(crate) fn clear_caravans(&mut self) {
        self.caravans.clear();
    }
}
