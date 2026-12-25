//! Warbands march. When a raid or a border war starts, the attackers who are not already at the
//! place walk to it: each one plans its way along the roads (a road costs less to walk, so the
//! route keeps to them where it can) and sets out, instead of standing where it was picked.
//! A few marchers per battle, so the walk reads as a band on the road and does not clear a town.
//! The defenders picked for the fight hurry there too: only those at the place fight.

use super::Battle;
use crate::hashing::FxHashMap as HashMap;

/// At most this many attackers of one battle march to it.
const MARCHERS: usize = 6;
/// An attacker this close to the battle's place is already there and does not walk.
const AT_PLACE: i32 = 6;

use super::{Combatant, World};
pub(crate) trait March: World {
    /// Sends the attackers of each new battle who are not yet at its place to march there along the roads.
    fn march_warbands(&mut self, battles: &[Battle]) {
        if battles.is_empty() {
            return;
        }
        let tick = self.now();
        let index: HashMap<String, usize> = self
            .fighters()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive())
            .map(|(i, o)| (o.id().to_string(), i))
            .collect();
        for battle in battles {
            let target = battle.location;
            if !self.tile(target.0, target.1).walkable() {
                continue;
            }
            // Attackers march to the place; defenders hurry there to meet them.
            let mut marched = 0usize;
            for (ids, thought) in [
                (&battle.attacker_orgs, "marching to the battle"),
                (&battle.defender_orgs, "hurrying to defend the tribe"),
            ] {
                let mut candidates = Vec::new();
                for id in ids {
                    let Some(&i) = index.get(id) else { continue };
                    let o = &self.fighters()[i];
                    if o.on_journey()
                        || o.has_destination()
                        || o.energy() < 0.35
                        || o.hydration() < 0.35
                        || o.fear_level() > 0.5
                    {
                        continue;
                    }
                    let here = (o.x() as i32, o.y() as i32);
                    if (here.0 - target.0).abs().max((here.1 - target.1).abs()) <= AT_PLACE {
                        continue;
                    }
                    candidates.push(i);
                }
                let trips: Vec<_> = candidates
                    .iter()
                    .map(|&i| {
                        let o = &self.fighters()[i];
                        ((o.x() as i32, o.y() as i32), target)
                    })
                    .collect();
                let routes = self.routes(&trips);
                let mut side = 0usize;
                for (&i, steps) in candidates.iter().zip(routes) {
                    if side >= MARCHERS {
                        break;
                    }
                    if self.fighters_mut()[i].march_prepared(steps, target, thought, tick) {
                        side += 1;
                        if thought == "marching to the battle" {
                            marched += 1;
                        }
                    }
                }
            }
            if marched > 0 {
                let name = battle
                    .attackers
                    .first()
                    .and_then(|lid| self.known_name(lid))
                    .cloned()
                    .unwrap_or_else(|| "A tribe".to_string());
                let detail = format!(
                    "a band of {marched} marched along the roads to ({}, {})",
                    target.0, target.1
                );
                self.event(tick, "warfare", &name, &detail);
            }
        }
    }
}
impl<T: World> March for T {}
