use std::collections::BTreeMap;

/// How ill one person is. Only health changes it; everyone else asks.
#[derive(Clone, Debug, Default)]
pub struct Sickness {
    infection: f32,
    diseases: Vec<(String, u64)>,
    immunity: BTreeMap<String, u64>,
}

impl Sickness {
    pub(crate) fn from_saved(
        infection: f32,
        diseases: Vec<(String, u64)>,
        immunity: BTreeMap<String, u64>,
    ) -> Self {
        Self {
            infection,
            diseases,
            immunity,
        }
    }

    /// How far infection has spread, from none to one.
    #[inline]
    pub fn infection(&self) -> f32 {
        self.infection
    }

    #[inline]
    pub(crate) fn set_infection(&mut self, level: f32) {
        self.infection = level;
    }

    /// Takes `amount` off the infection.
    #[inline]
    pub(crate) fn ease(&mut self, amount: f32) {
        self.infection = (self.infection - amount).max(0.0);
    }

    /// Leaves this share of the infection.
    #[inline]
    pub(crate) fn fade(&mut self, share: f32) {
        self.infection = (self.infection * share).max(0.0);
    }

    /// Raises the infection to at least `level`.
    #[inline]
    pub(crate) fn worsen_to(&mut self, level: f32) {
        self.infection = self.infection.max(level);
    }

    /// The diseases this person carries and when each began, oldest first.
    #[inline]
    pub fn diseases(&self) -> &[(String, u64)] {
        &self.diseases
    }

    pub(crate) fn immunity(&self) -> &BTreeMap<String, u64> {
        &self.immunity
    }

    /// What they cannot catch at `tick`.
    pub fn immune_now(&self, tick: u64) -> Vec<String> {
        let now = self.immunity.iter().filter(|(_, &until)| until > tick);
        now.map(|(disease, _)| disease.clone()).collect()
    }

    #[inline]
    pub(crate) fn has_disease(&self) -> bool {
        !self.diseases.is_empty()
    }

    pub(crate) fn has(&self, disease: &str) -> bool {
        self.diseases.iter().any(|(d, _)| d == disease)
    }

    pub(crate) fn immune_to(&self, disease: &str, tick: u64) -> bool {
        self.immunity.get(disease).is_some_and(|&until| until > tick)
    }

    /// Falls ill unless already ill with it or immune. Returns whether it took.
    pub(crate) fn catch(&mut self, disease: &str, tick: u64) -> bool {
        !self.immune_to(disease, tick) && self.inflict(disease, tick)
    }

    /// Falls ill whether immune or not, but never twice at once.
    pub(crate) fn inflict(&mut self, disease: &str, tick: u64) -> bool {
        let new = !self.has(disease);
        if new {
            self.diseases.push((disease.to_string(), tick));
        }
        new
    }

    /// Ends every disease and the infection, leaving immunity to what was cured until `until`.
    pub(crate) fn cure(&mut self, until: u64) {
        for (disease, _) in self.diseases.drain(..) {
            self.immunity.insert(disease, until);
        }
        self.infection = 0.0;
    }

    /// Ends every disease and the infection, leaving no immunity.
    pub(crate) fn clear(&mut self) {
        self.diseases.clear();
        self.infection = 0.0;
    }

    /// Ends the diseases `over` says have run their course, leaving immunity until `until`.
    pub(super) fn recover(&mut self, until: u64, over: impl Fn(&str, u64) -> bool) {
        let immunity = &mut self.immunity;
        self.diseases.retain(|(disease, started)| {
            let ends = over(disease, *started);
            if ends {
                immunity.insert(disease.clone(), until);
            }
            !ends
        });
    }

    #[cfg(test)]
    pub(crate) fn make_immune(&mut self, disease: &str, until: u64) {
        self.immunity.insert(disease.to_string(), until);
    }
}
