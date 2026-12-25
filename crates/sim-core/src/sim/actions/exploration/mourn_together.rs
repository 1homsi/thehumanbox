use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::config::DAY_LENGTH;
use crate::sim::people::lessons::close_kin;
use crate::sim::people::relations::RIVAL_TRUST;

fn recently_supported(o: &Organism, now: u64) -> bool {
    o.conversations
        .iter()
        .any(|c| c.kind == "mourning" && now.saturating_sub(c.tick) < DAY_LENGTH / 4)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let me = ctx.org();
    if recently_supported(me, ctx.tick) || me.health <= 0. || me.travel.mounted_vehicle().is_some() {
        return 0.;
    }
    // A bereaved friend can belong to another town. Prefer a real bond,
    // then unmet need, with a stable tie-break independent of spatial order.
    let listener = ctx
        .near
        .iter()
        .copied()
        .filter_map(|i| {
            let other = &ctx.sim.organisms[i];
            if i == ctx.idx
                || !other.alive
                || other.health <= 0.
                || other.travel.mounted_vehicle().is_some()
                || (me.x - other.x).abs().max((me.y - other.y).abs()) > 1.
                || (other.grief_ticks == 0 && me.grief_ticks == 0)
                || recently_supported(other, ctx.tick)
                || me
                    .org_trust
                    .get(other.id.as_str())
                    .is_some_and(|&v| v <= RIVAL_TRUST)
                || other
                    .org_trust
                    .get(me.id.as_str())
                    .is_some_and(|&v| v <= RIVAL_TRUST)
            {
                return None;
            }
            let family = close_kin(me, other) || close_kin(other, me);
            let friends =
                me.friends.contains_key(other.id.as_str()) && other.friends.contains_key(me.id.as_str());
            if !family && !friends && (me.lineage_id != other.lineage_id || other.grief_ticks == 0) {
                return None;
            }
            Some((family || friends, other.grief_ticks, std::cmp::Reverse(i)))
        })
        .max();
    let Some((close, _, std::cmp::Reverse(peer))) = listener else {
        return 0.;
    };
    let (speaker, listener) = if me.grief_ticks > ctx.sim.organisms[peer].grief_ticks {
        (ctx.idx, peer)
    } else {
        (peer, ctx.idx)
    };
    let tick = ctx.tick;
    let (first, second) = crate::sim::people::courtship::generate_conversation_pair(
        &ctx.sim.organisms[speaker],
        &ctx.sim.organisms[listener],
        tick,
        "mourning",
        &mut ctx.sim.rng,
    );
    for (a, b, entry) in [(speaker, listener, first), (listener, speaker, second)] {
        let other = &ctx.sim.organisms[b];
        let (name, who, lineage) = (other.name.clone(), other.id.to_string(), other.lineage_id);
        let person = &mut ctx.sim.organisms[a];
        if person.grief_ticks > 0 {
            // Companionship softens grief; the last part fades with time.
            let relief = (person.grief_ticks / 4).min(if close { 18 } else { 8 });
            person.grief_ticks -= relief;
            person.comfort = (person.comfort + if close { 0.06 } else { 0.03 }).min(1.);
        }
        person.loneliness = (person.loneliness - 0.08).max(0.);
        person.record_conversation_outcome(&who, lineage.as_str(), &name, "mourning", Some("loss"), tick);
        person.store_conversation(entry);
        person.think("remembering someone together", tick);
    }
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn mourning_needs_company_and_cannot_repeat_each_tick() {
        let mut s = Simulation::new(42);
        for o in &mut s.organisms[..3] {
            o.x = 100.;
            o.y = 100.;
            o.health = 1.;
            o.alive = true;
            o.grief_ticks = 0;
        }
        let a = s.organisms[0].id.to_string();
        let b = s.organisms[1].id.to_string();
        s.organisms[1].lineage_id = "elsewhere".into();
        s.organisms[1].grief_ticks = 100;
        s.organisms[0].friends.insert(b.clone(), "Bea".into());
        s.organisms[1].friends.insert(a.clone(), "Ash".into());
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let visit = |s: &mut Simulation| {
            apply(&mut ActionCtx::with_neighbours(
                s,
                0,
                100,
                100,
                &spatial,
                Some((vec![1, 2], vec![])),
            ))
        };
        s.organisms[1].x = 103.;
        assert_eq!(visit(&mut s), 0.);
        s.organisms[1].x = 101.;
        s.organisms[1].org_trust.insert(a.clone(), -0.5);
        assert_eq!(visit(&mut s), 0.);
        s.organisms[1].org_trust.remove(&a);
        s.organisms[2].lineage_id = s.organisms[0].lineage_id;
        s.organisms[2].grief_ticks = 200;
        assert!(visit(&mut s) > 0.);
        assert_eq!(s.organisms[1].grief_ticks, 82);
        assert_eq!(s.organisms[2].grief_ticks, 200);
        assert_eq!(
            s.organisms[0].conversations.back().unwrap().id,
            s.organisms[1].conversations.back().unwrap().id
        );
        assert!(s.organisms[1].org_trust[&a] > 0.);
        let chat = s.organisms[1].conversations.back().unwrap();
        assert_eq!(chat.meanings.len(), 2);
        assert_eq!(chat.lines[0][0], s.organisms[1].name);
        s.tick_count += 1;
        assert_eq!(visit(&mut s), 0.);
        s.tick_count += DAY_LENGTH / 4;
        assert!(visit(&mut s) > 0.);
    }
}
