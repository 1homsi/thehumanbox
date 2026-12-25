//! Work, goods and trade.

mod belongings;
mod state;
pub use belongings::Belongings;
pub use state::Economy;
pub(crate) use state::Saved;

pub(crate) mod barter;
pub mod goods;
pub mod inequality;
pub mod livelihoods;
pub(crate) mod pay;
pub(crate) mod ports;
pub mod relief;
pub mod store_thefts;
pub mod supply;
pub mod trade_routes;

/// How far apart two tiles are, counting a diagonal step as one.
fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}
