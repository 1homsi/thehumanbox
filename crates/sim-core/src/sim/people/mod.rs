//! How people live: growing up, work, love, moods and each other's company.

mod state;
pub(crate) use state::PendingLearn;
pub use state::People;

pub(crate) mod ports;

pub mod age_stage;
pub(crate) mod callings;
pub mod courtship;
pub mod craft_exchange;
pub mod daily_work;
pub mod family_outings;
pub mod gear;
pub mod generations;
pub mod growth;
pub mod head_start;
pub mod households;
pub mod lessons;
pub mod memory_pressure;
pub mod moments;
pub mod newcomers;
pub mod orphans;
pub mod practice;
pub mod relations;
pub(crate) mod responders;
pub mod routine;
pub(crate) mod separation;
pub mod service;
pub mod skills;
pub mod social;
pub mod spawn;
pub mod specialty;
pub mod speeches;
pub(crate) mod swimming;
pub mod travel_groups;
pub mod tribe_crafts;
pub mod wander;
pub mod weddings;
pub mod working_day;
