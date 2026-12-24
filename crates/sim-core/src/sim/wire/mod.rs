//! What the last frame sent to the player said, so the next can send only changes.

pub struct Wire {
    pub(crate) cached_tribal_relations: serde_json::Value,
    pub(crate) cached_lineage_sizes: serde_json::Value,
    pub(crate) slow_compute_tick: u64,
    pub(crate) serialized_building_state_revision: u64,
    pub(crate) serialized_planting_revision: u64,
    /// The structure layer the last stream frame described, so a hot frame can send only what
    /// changed.
    pub(crate) serialized_structure: Option<crate::sim::simulation::StructureBase>,
    /// The tick of the last stream frame that carried the static grid layers (trails, fertility,
    /// hazard, roads), so they go out every `STATIC_LAYER_TICKS` whatever the emit cadence.
    pub(crate) serialized_static_tick: u64,
    pub(crate) cached_territory: serde_json::Value,
}

impl Default for Wire {
    fn default() -> Self {
        Self {
            cached_tribal_relations: serde_json::Value::Array(vec![]),
            cached_lineage_sizes: serde_json::Value::Array(vec![]),
            slow_compute_tick: 0,
            serialized_building_state_revision: 0,
            serialized_planting_revision: 0,
            serialized_structure: None,
            serialized_static_tick: 0,
            cached_territory: serde_json::Value::Null,
        }
    }
}
