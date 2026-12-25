/// How much of the world is worked out on each call, and for whom.
pub struct Pace {
    focus_points: Vec<(i32, i32, u64)>,
    living: living::Living,
    calm_towns: Option<town_lod::CalmMap>,
    lod_units: Vec<Option<u32>>,
    stride: u64,
    lod_steps: Vec<u64>,
    turn_dt: u64,
    lod: bool,
    followed: Option<String>,
}

impl Pace {
    pub(crate) fn from_saved(focus_points: Vec<(i32, i32, u64)>) -> Self {
        Self {
            focus_points,
            ..Self::default()
        }
    }

    pub fn set_stride(&mut self, ticks: u64) {
        self.stride = ticks;
    }

    pub(crate) fn stride(&self) -> u64 {
        self.stride
    }

    pub fn set_lod(&mut self, enabled: bool) {
        self.lod = enabled;
    }

    pub(crate) fn lod_enabled(&self) -> bool {
        self.lod
    }

    pub(crate) fn set_turn_ticks(&mut self, ticks: u64) {
        self.turn_dt = ticks;
    }

    pub(crate) fn follow(&mut self, id: Option<String>) -> bool {
        if self.followed == id {
            return false;
        }
        self.followed = id;
        self.calm_towns = None;
        true
    }

    #[cfg(test)]
    pub(crate) fn followed(&self) -> Option<&str> {
        self.followed.as_deref()
    }

    pub(crate) fn focus_on(&mut self, x: i32, y: i32, until: u64) {
        self.focus_points.push((x, y, until));
    }

    pub(crate) fn focus_points(&self) -> &[(i32, i32, u64)] {
        &self.focus_points
    }

    pub(crate) fn expire_focus(&mut self, now: u64) {
        self.focus_points.retain(|&(_, _, until)| until > now);
    }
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
