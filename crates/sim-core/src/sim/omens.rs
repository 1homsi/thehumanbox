//! What brews, who heeds the signs, and what becomes of a disaster when its time comes (see `nature::omens`).
//!
//! The gods can turn each one aside: rain keeps a drought from coming, and a ward over the marked ground stills
//! the earth, burns up a falling star and keeps a sickness out. Healing the marked ground cleans it too. People
//! who see the sign over their heads leave the place if they can.

use crate::math::DetMath;
use crate::sim::nature::omens::{drought_brews, meteor_brews, sickness_brews, Omen, OmenKind};
use crate::sim::nature::omens::{QUAKE_EVERY, SAVING_RAIN};
use crate::sim::nature::world_events::{push_event, spread_outbreak, start_drought};
use crate::sim::simulation::Simulation;
use crate::world::grid::{HEIGHT, WIDTH};
use crate::world::tiles::Tile;
use rand::RngExt;

/// How often people look at the signs.
const HEED_TICKS: u64 = 30;
/// Chance at each look that someone standing in the marked place moves off.
const HEED_CHANCE: f32 = 0.25;
/// How far beyond the marked place people and animals go.
const CLEAR_OF_IT: f32 = 6.0;
const QUAKE_RADIUS: i32 = 5;
const METEOR_RADIUS: i32 = 3;

impl Simulation {
    pub(crate) fn tick_omens(&mut self) {
        self.brew_disasters();
        if self.nature.omens().is_empty() {
            return;
        }
        let now = self.tick_count;
        let rain = self.nature.weather().rained(now, 0).min(crate::sim::beat::span());
        for omen in self.nature.omens_mut().iter_mut() {
            omen.rain += rain;
        }
        if crate::sim::beat::falls(now, HEED_TICKS) {
            self.heed_omens();
        }
        let omens = self.nature.omens().to_vec();
        for omen in &omens {
            if omen.kind == OmenKind::Drought && omen.rain >= SAVING_RAIN {
                self.avert(
                    omen,
                    "the rain came in time: the lakes hold, and the drought never came",
                );
            } else if now >= omen.at {
                self.fulfil(omen);
            }
        }
    }

    fn brew_disasters(&mut self) {
        let now = self.tick_count;
        let season = self.season();
        let mult = self.divine.goals().difficulty.disaster_mult();
        // Each die is thrown in every call, whatever is already on its way.
        let drought = drought_brews(season, mult, &mut self.rng);
        let sickness = sickness_brews(season, mult, &mut self.rng);
        let meteor = meteor_brews(now, mult, &mut self.rng);
        let quake = now >= QUAKE_EVERY
            && crate::sim::beat::falls(now, QUAKE_EVERY)
            && self.rng.random::<f32>() < (0.5 * mult).min(0.9);
        let coming = |sim: &Self, kind| sim.nature.omens().iter().any(|o| o.kind == kind);
        if drought && !self.nature.drought().active && !coming(self, OmenKind::Drought) {
            self.foretell(OmenKind::Drought, 0, 0, 0);
        }
        if sickness && !coming(self, OmenKind::Sickness) {
            let (x, y) = self.somewhere(5);
            let radius = self.rng.random_range(8..=14);
            self.foretell(OmenKind::Sickness, x, y, radius);
        }
        if quake && !coming(self, OmenKind::Earthquake) {
            let (x, y) = self.near_or_far(0.5);
            self.foretell(OmenKind::Earthquake, x, y, QUAKE_RADIUS);
        }
        if meteor && !coming(self, OmenKind::Meteor) {
            let (x, y) = self.near_or_far(0.35);
            self.foretell(OmenKind::Meteor, x, y, METEOR_RADIUS);
        }
    }

    fn somewhere(&mut self, margin: i32) -> (i32, i32) {
        (
            self.rng.random_range(margin..WIDTH as i32 - margin),
            self.rng.random_range(margin..HEIGHT as i32 - margin),
        )
    }

    /// A place on land: with chance `near`, close to where a tribe lives.
    fn near_or_far(&mut self, near: f32) -> (i32, i32) {
        let mut camps: Vec<(crate::intern::Sym, (i32, i32))> = self
            .tribes
            .census()
            .iter()
            .filter(|(_, tribe)| tribe.population > 0)
            .map(|(id, tribe)| (*id, tribe.center()))
            .collect();
        camps.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        let by_camp = self.rng.random::<f32>() < near && !camps.is_empty();
        let mut at = (WIDTH as i32 / 2, HEIGHT as i32 / 2);
        for _ in 0..30 {
            at = if by_camp {
                let (_, (cx, cy)) = camps[self.rng.random_range(0..camps.len())];
                (
                    (cx + self.rng.random_range(-8..=8)).clamp(5, WIDTH as i32 - 6),
                    (cy + self.rng.random_range(-8..=8)).clamp(5, HEIGHT as i32 - 6),
                )
            } else {
                self.somewhere(8)
            };
            if !matches!(self.grid.get(at.0, at.1), Tile::Water | Tile::Void) {
                break;
            }
        }
        at
    }

    pub(crate) fn foretell(&mut self, kind: OmenKind, x: i32, y: i32, radius: i32) {
        let now = self.tick_count;
        self.nature.omens_mut().push(Omen {
            kind,
            x,
            y,
            radius,
            since: now,
            at: now + kind.warning(),
            rain: 0,
        });
        push_event(&mut self.events, now, "omen", "world", kind.sign());
        if kind == OmenKind::Earthquake {
            self.startle_animals(x, y, QUAKE_RADIUS as f32 + CLEAR_OF_IT);
        }
    }

    /// Wild animals leave ground that is about to shake, and settle further off.
    fn startle_animals(&mut self, x: i32, y: i32, reach: f32) {
        let (fx, fy) = (x as f32, y as f32);
        for a in self.wildlife.animals_mut().iter_mut() {
            if !a.alive || a.keeper.is_some() || a.bonded_org.is_some() {
                continue;
            }
            if (a.x - fx).det_hypot(a.y - fy) > reach {
                continue;
            }
            let to = away_from((fx, fy), (a.x, a.y), reach + CLEAR_OF_IT);
            if !matches!(self.grid.get(to.0, to.1), Tile::Water | Tile::Void) {
                a.range = Some(to);
                a.homing = true;
            }
        }
    }

    /// Where someone at `at` gets clear of a place without crossing water: straight away from it, or else as
    /// near to that as the shore lets them. None when water is on every side.
    fn dry_way_out(&self, from: (f32, f32), at: (f32, f32), reach: f32) -> Option<(i32, i32)> {
        const TURNS: [f32; 7] = [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8];
        let (dx, dy) = (at.0 - from.0, at.1 - from.1);
        TURNS.iter().find_map(|turn| {
            let (sin, cos) = (turn.det_sin(), turn.det_cos());
            let toward = (from.0 + dx * cos - dy * sin, from.1 + dx * sin + dy * cos);
            let to = away_from(from, toward, reach);
            let (wx, wy) = (to.0 as f32 - at.0, to.1 as f32 - at.1);
            let steps = wx.det_hypot(wy).ceil().max(1.0) as i32;
            let dry = (1..=steps).all(|s| {
                let share = s as f32 / steps as f32;
                let (x, y) = ((at.0 + wx * share) as i32, (at.1 + wy * share) as i32);
                let tile = self.grid.get(x, y);
                tile.walkable() && !self.grid.is_wet(tile, x, y)
            });
            dry.then_some(to)
        })
    }

    /// People under a sign walk clear of the place. Not everyone looks up, and some have to be told twice.
    fn heed_omens(&mut self) {
        let now = self.tick_count;
        let omens = self.nature.omens().to_vec();
        for omen in omens.iter().filter(|o| o.radius > 0) {
            for i in 0..self.organisms.len() {
                let o = &self.organisms[i];
                if !o.alive || o.journey.is_some() || !omen.covers(o.x, o.y, 2.0) {
                    continue;
                }
                if self.rng.random::<f32>() >= HEED_CHANCE {
                    continue;
                }
                let (fx, fy) = (omen.x as f32, omen.y as f32);
                let reach = omen.radius as f32 + CLEAR_OF_IT;
                let Some(to) = self.dry_way_out((fx, fy), (o.x, o.y), reach) else {
                    continue;
                };
                let o = &mut self.organisms[i];
                o.wander_target = Some(to);
                o.think(
                    match omen.kind {
                        OmenKind::Meteor => "a red star hangs over us; we should not be here",
                        OmenKind::Earthquake => "the birds have gone; we should go too",
                        _ => "the rats are out by day; this place is not clean",
                    },
                    now,
                );
            }
        }
    }

    fn forget_omen(&mut self, omen: &Omen) {
        self.nature
            .omens_mut()
            .retain(|o| !(o.kind == omen.kind && o.since == omen.since));
    }

    fn avert(&mut self, omen: &Omen, told: &str) {
        self.forget_omen(omen);
        push_event(&mut self.events, self.tick_count, "answered", "world", told);
    }

    fn fulfil(&mut self, omen: &Omen) {
        if omen.radius > 0 && self.warded(omen.x as f32, omen.y as f32) {
            self.avert(
                omen,
                match omen.kind {
                    OmenKind::Meteor => "the red star broke apart over the gods' ward",
                    OmenKind::Earthquake => "the ground stirred, and the gods' ward held it still",
                    _ => "the sickness found no way past the gods' ward",
                },
            );
            return;
        }
        self.forget_omen(omen);
        let now = self.tick_count;
        match omen.kind {
            OmenKind::Drought => {
                if !self.nature.drought().active {
                    start_drought(
                        self.nature.drought_mut(),
                        &mut self.grid,
                        now,
                        &mut self.history,
                        &mut self.events,
                        &mut self.rng,
                    );
                    self.add_headline((
                        now,
                        "\u{1F325}\u{FE0F} A drought grips the land — water retreats and crops wither."
                            .to_string(),
                    ));
                }
            }
            OmenKind::Sickness => spread_outbreak(
                &mut self.organisms,
                &mut self.grid,
                (omen.x as f32, omen.y as f32),
                omen.radius as f32,
                now,
                &mut self.history,
                &mut self.events,
            ),
            OmenKind::Earthquake => {
                self.cmd_earthquake(omen.x, omen.y, omen.radius);
            }
            OmenKind::Meteor => {
                self.cmd_meteor(omen.x, omen.y, omen.radius);
            }
        }
    }

    /// Healing the place where a sickness gathers cleans it before anyone falls ill.
    pub(crate) fn cleanse_omens(&mut self, x: f32, y: f32) {
        let gathering = self
            .nature
            .omens()
            .iter()
            .copied()
            .find(|o| o.kind == OmenKind::Sickness && o.covers(x, y, 0.0));
        if let Some(omen) = gathering {
            self.avert(
                &omen,
                "the gods cleaned the ground before the sickness could spread",
            );
        }
    }
}

/// The tile `reach` tiles out from `from`, on the side `at` stands on.
fn away_from(from: (f32, f32), at: (f32, f32), reach: f32) -> (i32, i32) {
    let (dx, dy) = (at.0 - from.0, at.1 - from.1);
    let d = dx.det_hypot(dy);
    let (ux, uy) = if d < 0.5 { (1.0, 0.0) } else { (dx / d, dy / d) };
    let to = ((from.0 + ux * reach) as i32, (from.1 + uy * reach) as i32);
    (to.0.clamp(2, WIDTH as i32 - 3), to.1.clamp(2, HEIGHT as i32 - 3))
}

#[cfg(test)]
#[path = "omens_tests.rs"]
mod tests;
