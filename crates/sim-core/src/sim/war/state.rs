use crate::hashing::FxHashMap as HashMap;

/// Battles, treaties and how tribes stand towards each other.
pub struct War {
    /// How weary of war each tribe is, and how many of its people have fallen.
    pub lineage_war_weariness: HashMap<String, crate::sim::war::war_weariness::WarWeariness>,
    pub(crate) battles: Vec<crate::sim::war::warfare::Battle>,
    pub(crate) next_battle_id: u32,
    pub treaties: Vec<crate::sim::war::warfare::Treaty>,
    pub diplomacy: crate::sim::war::diplomacy::Diplomacy,
    pub(crate) field_fortifications: Vec<crate::sim::war::warfare::FieldFortification>,
}

impl Default for War {
    fn default() -> Self {
        Self {
            lineage_war_weariness: HashMap::default(),
            battles: Vec::new(),
            next_battle_id: 1,
            treaties: Vec::new(),
            diplomacy: Default::default(),
            field_fortifications: Vec::new(),
        }
    }
}
