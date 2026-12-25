//! Making gear: it takes wood or stone and ends as a thing in someone's hands
//! (see `organism::gear`).

use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;
use crate::sim::people::lessons::close_kin;

/// Wood left in the pack before someone makes a spare to trade.
const WOOD_TO_SPARE: u8 = 2;

/// Make a `gear`: for themselves, then for a relative beside them who has none, then one spare.
/// Someone without the makings still works out how it is done, once.
pub(super) fn make(ctx: &mut ActionCtx, gear: Gear, craft: &str, base: f32, thought: &str) -> f32 {
    let me = ctx.org();
    let knew = me.knowledge.discoveries().contains(craft);
    let wearer = if !me.can_use_gear() {
        None
    } else if !me.holds(gear) {
        Some(ctx.idx)
    } else {
        let people = &ctx.sim.organisms;
        ctx.near
            .iter()
            .copied()
            .filter(|&i| {
                let o = &people[i];
                o.can_use_gear()
                    && !o.holds(gear)
                    && close_kin(o, me)
                    && (o.x - me.x).abs().max((o.y - me.y).abs()) <= 3.0
            })
            .min()
            .or_else(|| (me.belongings.wood() >= gear.cost().0 + WOOD_TO_SPARE).then_some(ctx.idx))
    };
    let made = wearer.is_some_and(|wearer| ctx.sim.make_gear(ctx.idx, wearer, gear));
    if made || !knew {
        ctx.craft(craft, base);
        ctx.think(thought);
        return base;
    }
    if ctx.org().holds(gear) {
        ctx.think(&format!("my {} still serves", gear.name()));
    } else {
        ctx.think(&format!("nothing to make a {} from", gear.name()));
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;

    fn workshop() -> Simulation {
        let mut sim = Simulation::new(41);
        sim.organisms.truncate(2);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.x = 100.0 + i as f32;
            o.y = 100.0;
            o.max_age = 6000;
            o.age = 2400;
            o.belongings.tools_mut().clear();
            o.belongings.set_wood(0);
            o.belongings.set_stone(0);
        }
        sim
    }

    fn craft(sim: &mut Simulation, action: usize) -> f32 {
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(sim, 0, 100, 100, &spatial);
        super::super::apply(action, &mut ctx)
    }

    #[test]
    fn each_craft_spends_material_and_leaves_the_thing_in_hand() {
        for (action, gear) in [
            (51, Gear::Spear),
            (52, Gear::Basket),
            (53, Gear::Net),
            (65, Gear::Bow),
            (153, Gear::Hook),
            (154, Gear::Hook),
            (156, Gear::Axe),
        ] {
            let mut sim = workshop();
            sim.organisms[0].belongings.set_wood(2);
            sim.organisms[0].belongings.set_stone(1);
            assert!(craft(&mut sim, action) > 0.0);
            let (wood, stone) = gear.cost();
            let o = &sim.organisms[0];
            assert!(o.holds(gear) && o.knows_gear(gear), "{}", gear.name());
            assert_eq!(
                (o.belongings.wood(), o.belongings.stone()),
                (2 - wood, 1 - stone),
                "{}",
                gear.name()
            );
        }
    }

    #[test]
    fn the_idea_comes_without_material_but_the_thing_does_not() {
        let mut sim = workshop();
        assert!(craft(&mut sim, 51) > 0.0, "the idea is worth something");
        assert!(sim.organisms[0].knowledge.discoveries().contains("spear"));
        assert!(!sim.organisms[0].holds(Gear::Spear));
        assert_eq!(craft(&mut sim, 51), 0.0, "a second go at nothing was rewarded");
    }

    #[test]
    fn a_long_turn_of_crafting_equips_the_family_and_stops() {
        let mut sim = workshop();
        let parent = sim.organisms[0].id.to_string();
        sim.organisms[1].parent_id = parent;
        sim.organisms[0].belongings.set_wood(12);
        for _ in 0..256 {
            craft(&mut sim, 51);
        }
        assert_eq!(sim.organisms[0].belongings.tools()["spear"], 2);
        assert_eq!(sim.organisms[1].belongings.tools()["spear"], 1);
        assert_eq!(sim.organisms[0].belongings.wood(), 9, "wood went into nothing");
        assert_eq!(sim.people.gear_tally().given, 1);
    }
}
