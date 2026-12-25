//! The dead are remembered, and kept in one place. A tribe lays its grown
//! dead in a cemetery: a shrine in the middle of a gridded yard a little way
//! from the houses, filled from the heart outwards. When the yard is full the
//! oldest stones weather away to make room, so a village that has lasted for
//! generations has a graveyard to show for it and not a scatter of stones
//! across its streets.

use super::ports::*;
use crate::hashing::FxHashSet;
use crate::math::DetMath;

/// Ticks between burials.
pub(crate) const GRAVE_STEP: u64 = 120;
/// Gravestones laid per pass.
const PER_PASS: usize = 4;
/// Most gravestones one tribe's cemetery holds.
const MAX_PER_TRIBE: usize = 48;
/// Farthest from its home a death is still carried to the cemetery, in tiles.
const HOME_RANGE: f32 = 18.0;
/// How far from the tribe's home its cemetery lies, in tiles.
const CEMETERY_DISTANCE: f32 = 13.0;
/// How far the yard reaches from its shrine, in tiles.
const YARD_REACH: i32 = 6;

/// A stable angle for a tribe's cemetery, so it is always on the same side.
fn cemetery_angle(lineage: &str) -> f32 {
    let mut h: u32 = 2166136261;
    for b in lineage.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16777619);
    }
    (h % 360) as f32 * std::f32::consts::PI / 180.0
}

/// Plots of a yard around its shrine at (cx, cy): every other tile in rows
/// and columns, nearest the shrine first.
fn yard_plots(cx: i32, cy: i32) -> Vec<(i32, i32)> {
    let mut plots: Vec<(i32, i32)> = (-YARD_REACH..=YARD_REACH)
        .step_by(2)
        .flat_map(|dy| (-YARD_REACH..=YARD_REACH).step_by(2).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| (dx, dy) != (0, 0))
        .collect();
    plots.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));
    plots.into_iter().map(|(dx, dy)| (cx + dx, cy + dy)).collect()
}

pub(crate) trait Burial: World {
    /// A funeral helps only on reaching the cemetery. A companion already
    /// there can offer more comfort than a solitary visit.
    fn pay_respects(&mut self, idx: usize) {
        let me = &self.guests()[idx];
        let here = (me.x() as i32, me.y() as i32);
        let near = |x: i32, y: i32| (here.0 - x).abs().max((here.1 - y).abs());
        if !me.alive()
            || me.grief_ticks() == 0
            || !self.venues().iter().any(|b| {
                b.kind() == BuildingKind::GraveStone
                    && b.owner_lineage().as_deref() == Some(me.lineage_id().as_str())
                    && near(b.x(), b.y()) <= 4
            })
        {
            return;
        }
        let companion = self
            .guests()
            .iter()
            .enumerate()
            .filter(|(j, o)| {
                *j != idx
                    && o.alive()
                    && o.lineage_id() == me.lineage_id()
                    && o.grief_ticks() > 0
                    && near(o.x() as i32, o.y() as i32) <= 2
                    && me.trust().get(o.id().as_str()).is_none_or(|&t| t > -0.2)
            })
            .min_by_key(|(j, o)| (!me.close_kin(o), !me.friend(o.id().as_str()), *j))
            .map(|(_, o)| o.id().to_string());
        let tick = self.now();
        let me = &mut self.guests_mut()[idx];
        me.set_comfort((me.comfort() + 0.05).min(1.));
        me.set_grief_ticks(
            me.grief_ticks()
                .saturating_sub(if companion.is_some() { 36 } else { 12 }),
        );
        if let Some(id) = companion {
            let trust = me.trust_mut(id);
            *trust = (*trust + 0.05).min(1.);
            me.set_loneliness((me.loneliness() - 0.1).max(0.));
            me.think("remembering someone together", tick);
        } else {
            me.think("paying my respects", tick);
        }
    }

    /// Where a tribe's cemetery lies: the first of eight bearings from its
    /// home whose shrine tile and most of whose yard are clear.
    fn cemetery_site(
        &mut self,
        lineage: &str,
        home: (f32, f32),
        occupied: &FxHashSet<(i32, i32)>,
    ) -> Option<(i32, i32)> {
        if let Some(&site) = self.culture().cemeteries.get(lineage) {
            return Some(site);
        }
        let start = cemetery_angle(lineage);
        for step in 0..8 {
            let a = start + step as f32 * std::f32::consts::FRAC_PI_4;
            let c = (
                (home.0 + a.det_cos() * CEMETERY_DISTANCE).round() as i32,
                (home.1 + a.det_sin() * CEMETERY_DISTANCE).round() as i32,
            );
            if !self.clear(occupied, BuildingKind::Shrine, c.0, c.1) {
                continue;
            }
            let room = yard_plots(c.0, c.1)
                .into_iter()
                .filter(|&(x, y)| self.clear(occupied, BuildingKind::GraveStone, x, y))
                .count();
            if room >= 16 {
                self.culture_mut().cemeteries.insert(lineage.to_string(), c);
                return Some(c);
            }
        }
        None
    }

    fn tick_graves(&mut self) {
        if self.culture().grave_queue.is_empty() {
            return;
        }
        let queue: Vec<(String, f32, f32)> = std::mem::take(&mut self.culture_mut().grave_queue);
        let mut occupied = self.occupied();
        let mut laid = 0;
        for (lineage, x, y) in queue {
            if laid >= PER_PASS {
                self.culture_mut().grave_queue.push((lineage, x, y));
                continue;
            }
            let Some(home) = self.homes().get(&lineage).map(|h| (h[0] as f32, h[1] as f32)) else {
                continue;
            };
            if (x - home.0).det_hypot(y - home.1) > HOME_RANGE {
                continue;
            }
            let Some((cx, cy)) = self.cemetery_site(&lineage, home, &occupied) else {
                continue;
            };
            // A cemetery has its shrine before its first grave.
            let has_shrine = self
                .venues()
                .iter()
                .any(|b| b.kind() == BuildingKind::Shrine && b.decorative() && (b.x(), b.y()) == (cx, cy));
            if !has_shrine {
                let id = self.next_site();
                self.monument(id, BuildingKind::Shrine, cx, cy, lineage.clone(), self.now());
                occupied.extend(Self::cells(BuildingKind::Shrine, cx, cy));
            }
            // A full yard lets its oldest stone weather away.
            let mut mine: Vec<(u64, u32)> = self
                .venues()
                .iter()
                .filter(|b| {
                    b.kind() == BuildingKind::GraveStone
                        && b.owner_lineage().as_deref() == Some(lineage.as_str())
                })
                .map(|b| (b.built_at_tick(), b.id()))
                .collect();
            if mine.len() >= MAX_PER_TRIBE {
                mine.sort();
                let (_, oldest) = mine[0];
                if let Some(old) = self.venues().iter().find(|b| b.id() == oldest) {
                    for cell in Self::cells(old.kind(), old.x(), old.y()) {
                        occupied.swap_remove(&cell);
                    }
                }
                self.remove_monument(oldest);
            }
            let Some((sx, sy)) = yard_plots(cx, cy)
                .into_iter()
                .find(|&(px, py)| self.clear(&occupied, BuildingKind::GraveStone, px, py))
            else {
                continue;
            };
            let id = self.next_site();
            let mut mourners: Vec<_> = self
                .guests()
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    o.alive()
                        && o.lineage_id().as_str() == lineage
                        && o.grief_ticks() > 0
                        && o.infection() < 0.4
                        && o.health() > 0.45
                        && !o.has_work()
                        && o.fear_level() < 0.4
                        && o.energy() > 0.5
                        && o.hydration() > 0.5
                        && !o.has_intent()
                        && !o.has_journey()
                        && o.wander_target().is_none()
                        && !o.has_mounted_vehicle()
                        && (o.x() - x).det_hypot(o.y() - y) <= HOME_RANGE
                })
                .map(|(i, o)| {
                    (
                        std::cmp::Reverse(o.grief_ticks()),
                        (o.x() - x).det_hypot(o.y() - y) as u32,
                        i,
                    )
                })
                .collect();
            mourners.sort_unstable();
            let mut places = yard_plots(sx, sy)
                .into_iter()
                .filter(|&(x, y)| {
                    (x, y) != (sx, sy)
                        && (x - sx).abs().max((y - sy).abs()) <= 2
                        && !occupied.contains(&(x, y))
                        && self.is_good_land_target(x, y)
                })
                .take(5)
                .collect::<Vec<_>>()
                .into_iter();
            let tick = self.now();
            for (_, _, i) in mourners {
                let Some(place) = places.next() else {
                    break;
                };
                self.guests_mut()[i].begin_journey(place, "walking with the mourners", tick);
                if self.guests()[i].has_journey() {
                    self.guests_mut()[i].think("walking with the mourners", tick);
                }
            }
            self.monument(id, BuildingKind::GraveStone, sx, sy, lineage, self.now());
            occupied.insert((sx, sy));
            laid += 1;
        }
        if laid > 0 {
            self.changed();
        }
    }
}
impl<T: World> Burial for T {}

#[cfg(test)]
#[path = "graves_tests.rs"]
mod tests;
