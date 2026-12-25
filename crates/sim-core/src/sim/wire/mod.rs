//! What the last frame sent to the player said, so the next can send only changes.

use serde_json::Value;

const STATIC_LAYER_TICKS: u64 = 60;

// Origin and dimensions of the last streamed viewport.
type Window = (i32, i32, usize, usize);
type StructureBase = (Window, Vec<[u16; 3]>);

pub struct Wire {
    cached_tribal_relations: Value,
    cached_lineage_sizes: Value,
    slow_compute_tick: u64,
    serialized_building_state_revision: u64,
    serialized_planting_revision: u64,
    /// The structure layer the last stream frame described, so a hot frame can send only what
    /// changed.
    serialized_structure: Option<StructureBase>,
    /// The tick of the last stream frame that carried the static grid layers (trails, fertility,
    /// hazard, roads), so they go out every `STATIC_LAYER_TICKS` whatever the emit cadence.
    serialized_static_tick: u64,
    cached_territory: Value,
}

impl Default for Wire {
    fn default() -> Self {
        Self {
            cached_tribal_relations: Value::Array(vec![]),
            cached_lineage_sizes: Value::Array(vec![]),
            slow_compute_tick: 0,
            serialized_building_state_revision: 0,
            serialized_planting_revision: 0,
            serialized_structure: None,
            serialized_static_tick: 0,
            cached_territory: Value::Null,
        }
    }
}

impl Wire {
    pub(crate) fn needs_summary(&self, tick: u64) -> bool {
        tick == 0 || tick.saturating_sub(self.slow_compute_tick) >= 60
    }

    pub(crate) fn invalidate_summary(&mut self) {
        self.slow_compute_tick = 0;
    }

    pub(crate) fn cache_relations(&mut self, relations: Value) {
        self.cached_tribal_relations = relations;
    }

    pub(crate) fn cache_sizes(&mut self, sizes: Value) {
        self.cached_lineage_sizes = sizes;
    }

    pub(crate) fn finish_summary(&mut self, territory: Value, tick: u64) {
        self.cached_territory = territory;
        self.slow_compute_tick = tick;
    }

    pub(crate) fn tribal_relations(&self) -> &Value {
        &self.cached_tribal_relations
    }

    pub(crate) fn lineage_sizes(&self) -> &Value {
        &self.cached_lineage_sizes
    }

    pub(crate) fn territory(&self) -> &Value {
        &self.cached_territory
    }

    // A joiner's full frame leaves the stream's static layer schedule alone.
    pub(crate) fn include_static(&mut self, tick: u64, include_cold: bool) -> bool {
        let due = tick <= 1 || tick.saturating_sub(self.serialized_static_tick) >= STATIC_LAYER_TICKS;
        let include = include_cold || due;
        if due && !include_cold {
            self.serialized_static_tick = tick;
        }
        include
    }

    pub(crate) fn structure_base(
        &self,
        window: Window,
        force_full: bool,
        include_static: bool,
    ) -> Option<&[[u16; 3]]> {
        self.serialized_structure
            .as_ref()
            .filter(|(w, _)| !force_full && !include_static && *w == window)
            .map(|(_, cells)| cells.as_slice())
    }

    pub(crate) fn sent_structure(&mut self, window: Window, cells: Vec<[u16; 3]>) {
        self.serialized_structure = Some((window, cells));
    }

    pub(crate) fn buildings_changed(&self, revision: u64) -> bool {
        revision != self.serialized_building_state_revision
    }

    pub(crate) fn sent_buildings(&mut self, revision: u64) {
        self.serialized_building_state_revision = revision;
    }

    pub(crate) fn plantings_changed(&self, revision: u64) -> bool {
        revision != self.serialized_planting_revision
    }

    pub(crate) fn sent_plantings(&mut self, revision: u64) {
        self.serialized_planting_revision = revision;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joiner_does_not_delay_the_next_static_frame() {
        let mut wire = Wire::default();
        assert!(wire.include_static(1, false));
        assert!(!wire.include_static(60, false));
        assert!(wire.include_static(61, true));
        assert!(wire.include_static(62, false));
        assert!(!wire.include_static(121, false));
        assert!(wire.include_static(122, false));
    }

    #[test]
    fn structure_deltas_require_the_same_window() {
        let mut wire = Wire::default();
        let window = (4, 5, 10, 12);
        assert!(wire.structure_base(window, false, false).is_none());
        wire.sent_structure(window, vec![[1, 2, 3]]);
        assert_eq!(wire.structure_base(window, false, false).unwrap(), &[[1, 2, 3]]);
        assert!(wire.structure_base(window, true, false).is_none());
        assert!(wire.structure_base(window, false, true).is_none());
        assert!(wire.structure_base((5, 5, 10, 12), false, false).is_none());
        assert!(wire.structure_base((4, 5, 11, 12), false, false).is_none());
    }
}
