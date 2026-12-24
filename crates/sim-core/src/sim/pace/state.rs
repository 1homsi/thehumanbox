/// How much of the world is worked out on each call, and for whom.
pub struct Pace {
    pub(crate) focus_points: Vec<(i32, i32, u64)>,
    pub(crate) living: crate::sim::pace::living::Living,
    pub(crate) calm_towns: Option<crate::sim::pace::town_lod::CalmMap>,
    pub(crate) lod_units: Vec<Option<u32>>,
    pub stride: u64,
    pub(crate) lod_steps: Vec<u64>,
    pub(crate) turn_dt: u64,
    pub lod: bool,
    pub(crate) followed: Option<String>,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            focus_points: Vec::new(),
            living: Default::default(),
            calm_towns: None,
            lod_units: Vec::new(),
            stride: 1,
            lod_steps: Vec::new(),
            turn_dt: 1,
            lod: true,
            followed: None,
        }
    }
}
