/// Sickness going round.
#[derive(Default)]
pub struct Health {
    pub(crate) outbreaks: Vec<crate::sim::health::medicine::Outbreak>,
}
