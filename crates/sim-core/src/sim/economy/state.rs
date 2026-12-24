use crate::hashing::FxHashMap as HashMap;
use std::collections::VecDeque;

/// Work, goods and trade.
pub struct Economy {
    pub(crate) labor: std::collections::BTreeMap<String, crate::sim::economy::livelihoods::Market>,
    /// The craft each tribe is known for (see `civ::society::tribe_crafts`). Runtime only, worked out daily.
    pub(crate) lineage_crafts: HashMap<String, crate::organism::skills::Skill>,
    /// Whether `lineage_crafts` has been worked out since the world was made or loaded. Runtime only.
    pub(crate) lineage_crafts_ready: bool,
    pub trades: VecDeque<crate::sim::economy::goods::Trade>,
    pub trade_routes: Vec<crate::sim::economy::trade_routes::TradeRoute>,
    pub(crate) caravans: Vec<crate::sim::economy::trade_routes::Caravan>,
    pub(crate) next_trade_route_id: u32,
    pub(crate) next_caravan_id: u32,
    /// Coin a tribe has earned by selling goods to other tribes, by lineage (what the
    /// caravans paid its merchants and people). Read by the wealth view and the houses.
    pub trade_income: std::collections::BTreeMap<String, u64>,
    /// Goods a tribe has taken in exchange for its own before money (the Stone age trades
    /// in kind), by lineage. Counted in units of food.
    pub(crate) trade_barter: std::collections::BTreeMap<String, u64>,
    /// The land good each tribe is known for (a mining town, a salt town...), by lineage.
    pub(crate) specialties: std::collections::BTreeMap<String, String>,
}

impl Default for Economy {
    fn default() -> Self {
        Self {
            labor: std::collections::BTreeMap::new(),
            lineage_crafts: HashMap::default(),
            lineage_crafts_ready: false,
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
