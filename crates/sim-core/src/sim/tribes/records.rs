use serde::{Deserialize, Serialize};
/// Read-mostly lineage facts collected once at the start of every tick.
/// Civilization systems previously re-counted and re-centred the same
/// populations independently; this keeps those scheduled decisions cheap and
/// internally consistent for the tick.
#[derive(Default, Clone, Copy)]
pub(crate) struct LineageAggregate {
    pub population: usize,
    pub x_sum: f32,
    pub y_sum: f32,
    pub literacy_sum: f32,
    pub energy_sum: f32,
}

impl LineageAggregate {
    pub fn center(self) -> (i32, i32) {
        if self.population == 0 {
            return (0, 0);
        }
        (
            (self.x_sum / self.population as f32) as i32,
            (self.y_sum / self.population as f32) as i32,
        )
    }

    pub fn literacy(self) -> f32 {
        if self.population == 0 {
            0.0
        } else {
            self.literacy_sum / self.population as f32
        }
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StrategyObjective {
    pub strategy: String,
    pub started_tick: u64,
    pub expires_tick: u64,
    pub progress: u32,
    pub target: u32,
    pub completed_tick: Option<u64>,
    pub failed_tick: Option<u64>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StrategyCampaignRecord {
    pub lineage_id: String,
    pub lineage_name: String,
    pub strategy: String,
    pub started_tick: u64,
    pub ended_tick: u64,
    pub progress: u32,
    pub target: u32,
    pub outcome: String,
    pub reason: Option<String>,
}

#[derive(Default, Clone, Copy)]
pub struct Office {
    elder: bool,
    leader: bool,
}
impl Office {
    pub fn is_elder(self) -> bool {
        self.elder
    }
    pub fn is_leader(self) -> bool {
        self.leader
    }
    pub fn serve_as_elder(&mut self, yes: bool) {
        self.elder = yes;
    }
    pub fn lead(&mut self, yes: bool) {
        self.leader = yes;
    }
}
