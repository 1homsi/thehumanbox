use crate::math::DetMath;
use rand::{Rng, RngExt};
use serde::Serialize;

/// `#[serde(default)]` is load-bearing: this struct sits inside every
/// `OrgSave`, so without a container default a single newly added trait
/// would make every existing save fail to parse — and the load path
/// answers a parse failure by starting a brand-new world.
#[derive(Clone, Debug, Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Traits {
    pub curiosity: f32,
    pub aggression: f32,
    pub fear: f32,
    pub memory_strength: f32,
    pub social_tendency: f32,
    pub resilience: f32,
}

impl Default for Traits {
    fn default() -> Self {
        Traits {
            curiosity: 0.5,
            aggression: 0.5,
            fear: 0.5,
            memory_strength: 0.5,
            social_tendency: 0.5,
            resilience: 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    Curiosity,
    Aggression,
    Fear,
    Memory,
    Sociability,
    Resilience,
}

impl Trait {
    pub const ALL: [Trait; 6] = [
        Trait::Curiosity,
        Trait::Aggression,
        Trait::Fear,
        Trait::Memory,
        Trait::Sociability,
        Trait::Resilience,
    ];
}

fn clamp_trait(v: f32) -> f32 {
    v.clamp(0.1, 0.9)
}

/// Normal sample with mean 0 and standard deviation `sigma`, by Box-Muller on
/// the deterministic `DetMath` functions. rand_distr's ziggurat calls the
/// platform's exp and ln, so its samples differed between native and wasm.
fn gauss(rng: &mut impl Rng, sigma: f32) -> f32 {
    // u1 in (0, 1] keeps ln finite; u2 in [0, 1) gives the angle.
    let u1 = 1.0 - rng.random::<f32>();
    let u2 = rng.random::<f32>();
    sigma * (-2.0 * u1.det_ln()).sqrt() * (std::f32::consts::TAU * u2).det_cos()
}

impl Traits {
    /// Moves one trait by `by`, within what people can be.
    pub fn lean(&mut self, which: Trait, by: f32) {
        let value = match which {
            Trait::Curiosity => &mut self.curiosity,
            Trait::Aggression => &mut self.aggression,
            Trait::Fear => &mut self.fear,
            Trait::Memory => &mut self.memory_strength,
            Trait::Sociability => &mut self.social_tendency,
            Trait::Resilience => &mut self.resilience,
        };
        *value = clamp_trait(*value + by);
    }

    pub fn random(rng: &mut impl Rng) -> Self {
        let std = 0.2f32;
        Traits {
            curiosity: clamp_trait(0.5 + gauss(rng, std)),
            aggression: clamp_trait(0.5 + gauss(rng, std)),
            fear: clamp_trait(0.5 + gauss(rng, std)),
            memory_strength: clamp_trait(0.5 + gauss(rng, std)),
            social_tendency: clamp_trait(0.5 + gauss(rng, std)),
            resilience: clamp_trait(0.5 + gauss(rng, std)),
        }
    }

    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        let std = 0.07f32;
        Traits {
            curiosity: clamp_trait(self.curiosity + gauss(rng, std)),
            aggression: clamp_trait(self.aggression + gauss(rng, std)),
            fear: clamp_trait(self.fear + gauss(rng, std)),
            memory_strength: clamp_trait(self.memory_strength + gauss(rng, std)),
            social_tendency: clamp_trait(self.social_tendency + gauss(rng, std)),
            resilience: clamp_trait(self.resilience + gauss(rng, std)),
        }
    }

    pub fn mix(&self, other: &Traits, rng: &mut impl Rng) -> Self {
        macro_rules! pick {
            ($a:expr, $b:expr) => {
                if rng.random::<bool>() {
                    $a
                } else {
                    $b
                }
            };
        }
        Traits {
            curiosity: pick!(self.curiosity, other.curiosity),
            aggression: pick!(self.aggression, other.aggression),
            fear: pick!(self.fear, other.fear),
            memory_strength: pick!(self.memory_strength, other.memory_strength),
            social_tendency: pick!(self.social_tendency, other.social_tendency),
            resilience: pick!(self.resilience, other.resilience),
        }
    }
}
