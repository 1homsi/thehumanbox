pub mod share_grief;
pub mod share_joy;

use super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::simulation::Simulation;

fn emotion_ticks(organism: &Organism, action: usize) -> u32 {
    match action {
        2220 => organism.grief_ticks,
        2221 => organism.joy_ticks,
        _ => 0,
    }
}

fn emotional_partner(sim: &Simulation, idx: usize, action: usize, nearby: &[usize]) -> Option<usize> {
    let actor = sim.organisms.get(idx)?;
    let actor_feels_it = emotion_ticks(actor, action) > 0;
    nearby
        .iter()
        .copied()
        .filter(|&other_idx| other_idx != idx)
        .filter(|&other_idx| {
            sim.organisms.get(other_idx).is_some_and(|other| {
                other.alive
                    && (other.x - actor.x).abs() + (other.y - actor.y).abs() <= 6.0
                    && (actor_feels_it || emotion_ticks(other, action) > 0)
            })
        })
        .min_by(|&left, &right| {
            let a = &sim.organisms[left];
            let b = &sim.organisms[right];
            let a_distance = (a.x - actor.x).abs() + (a.y - actor.y).abs();
            let b_distance = (b.x - actor.x).abs() + (b.y - actor.y).abs();
            (emotion_ticks(a, action) == 0)
                .cmp(&(emotion_ticks(b, action) == 0))
                .then_with(|| a_distance.total_cmp(&b_distance))
                .then_with(|| left.cmp(&right))
        })
}

pub fn action_is_possible(sim: &Simulation, idx: usize, action: usize, nearby: &[usize]) -> bool {
    !matches!(action, 2220 | 2221) || emotional_partner(sim, idx, action, nearby).is_some()
}

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        2220 => share_grief::apply(ctx),
        2221 => share_joy::apply(ctx),
        2222 => ctx.pastime("hold silent company"),
        2223 => ctx.pastime("sit with dying"),
        2224 => ctx.pastime("brush hair of loved"),
        2225 => ctx.pastime("read to partner"),
        2226 => ctx.pastime("help partner dress"),
        2227 => ctx.pastime("hold hand at sickbed"),
        2228 => ctx.pastime("hum at sickbed"),
        2229 => ctx.pastime("wipe brow of loved"),
        2230 => ctx.pastime("rub partner back"),
        2231 => ctx.pastime("wash partner feet"),
        2232 => ctx.pastime("sing to baby"),
        2233 => ctx.pastime("cradle partner"),
        2234 => ctx.pastime("kiss forehead"),
        2235 => ctx.pastime("hold close at night"),
        2236 => ctx.pastime("sleep intertwined"),
        2237 => ctx.pastime("hold through storm"),
        2238 => ctx.pastime("steady through fight"),
        2239 => ctx.pastime("stand back to back"),
        2240 => ctx.pastime("promise at dawn"),
        2241 => ctx.pastime("renew vows"),
        2242 => ctx.pastime("reaffirm oath"),
        2243 => ctx.pastime("share grandparent story"),
        2244 => ctx.pastime("share childhood memory"),
        2245 => ctx.pastime("pass down pendant"),
        2246 => ctx.pastime("pass down blade"),
        2247 => ctx.pastime("pass down recipe"),
        2248 => ctx.pastime("pass down song"),
        2249 => ctx.pastime("pass down garden"),
        2250 => ctx.pastime("pass down blessing"),
        2251 => ctx.pastime("teach kid to swim"),
        2252 => ctx.pastime("teach kid to ride"),
        2253 => ctx.pastime("teach kid to climb"),
        2254 => ctx.pastime("teach kid to fish"),
        2255 => ctx.pastime("forgive old grudge"),
        2256 => ctx.pastime("bury old quarrel"),
        2257 => ctx.pastime("make peace with kin"),
        2258 => ctx.pastime("write letter to lost love"),
        2259 => ctx.pastime("write letter to estranged"),
        2260 => ctx.pastime("mail apology"),
        2261 => ctx.pastime("accept apology"),
        2262 => ctx.pastime("rebuild trust"),
        2263 => ctx.pastime("rebuild friendship"),
        2264 => ctx.pastime("visit old friend"),
        2265 => ctx.pastime("meet for first time"),
        2266 => ctx.pastime("exchange tokens"),
        2267 => ctx.pastime("trade charms"),
        2268 => ctx.pastime("tie friendship cord"),
        2269 => ctx.pastime("knot promise"),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::traits::Traits;
    use crate::sim::actions::try_apply;
    use crate::sim::spatial::SpatialIndex;
    use crate::sim::tribes::eras::Era;

    fn two_neighbors() -> (Simulation, SpatialIndex) {
        let mut sim = Simulation::new(0xe100);
        sim.organisms.clear();
        for (id, name, x) in [("a", "Ari", 40.0), ("b", "Bea", 41.0)] {
            let mut person = Organism::new(
                id,
                name.into(),
                x,
                40.0,
                1,
                String::new(),
                "kin",
                100_000,
                Traits::default(),
            );
            person.age = 40_000;
            sim.organisms.push(person);
        }
        sim.tribes.lineage_eras.insert("kin".into(), Era::Stone);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        (sim, spatial)
    }

    #[test]
    fn sharing_grief_requires_a_present_feeling_neighbor_and_comforts_both_people() {
        let (mut sim, spatial) = two_neighbors();
        assert!(!action_is_possible(&sim, 0, 2220, &[1]));
        assert!(try_apply(&mut sim, 0, 2220, 40, 40, &spatial).is_none());
        assert!(sim.events.is_empty());

        sim.organisms[1].grief_ticks = 80;
        sim.organisms[0].loneliness = 0.50;
        sim.organisms[1].loneliness = 0.40;
        let actor_comfort = sim.organisms[0].comfort;
        let partner_comfort = sim.organisms[1].comfort;
        assert!(action_is_possible(&sim, 0, 2220, &[1]));
        assert!(try_apply(&mut sim, 0, 2220, 40, 40, &spatial).is_some());
        assert_eq!(sim.organisms[1].grief_ticks, 60);
        assert!(sim.organisms[0].comfort > actor_comfort);
        assert!(sim.organisms[1].comfort > partner_comfort);
        assert!(sim.organisms[0].loneliness < 0.50);
        assert!(sim.organisms[1].loneliness < 0.40);
        assert!(sim.organisms[0].thought.contains("Bea"));
        assert!(sim.organisms[1].thought.contains("Ari"));

        sim.organisms[1].x = 60.0;
        assert!(!action_is_possible(&sim, 0, 2220, &[1]));
    }

    #[test]
    fn sharing_joy_spreads_a_real_mood_to_a_neighbor() {
        let (mut sim, spatial) = two_neighbors();
        assert!(!action_is_possible(&sim, 0, 2221, &[1]));
        sim.organisms[0].joy_ticks = 90;
        assert!(action_is_possible(&sim, 0, 2221, &[1]));
        assert!(try_apply(&mut sim, 0, 2221, 40, 40, &spatial).is_some());
        assert_eq!(sim.organisms[0].joy_ticks, 100);
        assert_eq!(sim.organisms[1].joy_ticks, 30);

        sim.organisms[1].alive = false;
        assert!(!action_is_possible(&sim, 0, 2221, &[1]));
    }
}
