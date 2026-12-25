use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::goods::{is_land_good, PriceTable, Trade};
use super::ports::{Age, Carrier, Diplomacy, News, Relations, Roads, Town, Trader, Workforce};
use super::Economy;

mod delivery;
mod dispatch;
mod market;
mod merchants;
mod model;
mod routes;
mod specialty;
#[cfg(test)]
mod tests;
mod upkeep;

pub(crate) use delivery::*;
pub(crate) use dispatch::*;
pub(crate) use market::*;
pub(crate) use merchants::*;
pub use model::*;
pub(crate) use routes::*;
pub(crate) use specialty::*;
pub(crate) use upkeep::*;

/// Everything trade asks of the world.
pub(crate) trait Market:
    Workforce + Trader + Carrier + Roads + Relations + Diplomacy + Town + News
{
}
impl<T: Workforce + Trader + Carrier + Roads + Relations + Diplomacy + Town + News> Market for T {}
