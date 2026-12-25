use super::Outbreak;

/// Outbreaks kept on record.
const MAX_OUTBREAKS: usize = 40;

/// Sickness going round.
#[derive(Default)]
pub struct Health {
    outbreaks: Vec<Outbreak>,
}

impl Health {
    pub(crate) fn from_saved(outbreaks: Vec<Outbreak>) -> Self {
        Self { outbreaks }
    }

    /// Every outbreak on record, past ones too, oldest first.
    pub(crate) fn outbreaks(&self) -> &[Outbreak] {
        &self.outbreaks
    }

    pub(crate) fn ongoing(&self, tick: u64) -> impl Iterator<Item = &Outbreak> {
        self.outbreaks.iter().filter(move |o| o.ongoing(tick))
    }

    pub(crate) fn record(&mut self, outbreak: Outbreak) {
        self.outbreaks.push(outbreak);
        if self.outbreaks.len() > MAX_OUTBREAKS {
            self.outbreaks.remove(0);
        }
    }
}
