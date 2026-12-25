use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::settlements::buildings::{BuildingKind, BuildingList};
use crate::sim::settlements::village_stores::GRANARY_CAP;

const PACK_RESERVE: u8 = 2;

/// The spatial index can return buildings outside the requested square.
/// Measure from the nearest edge and use the building id to break ties.
pub(crate) fn destination(o: &Organism, buildings: &BuildingList) -> Option<usize> {
    if o.inv_food <= PACK_RESERVE
        || o.energy < 0.55
        || o.hydration < 0.35
        || o.water_ticks > 0
        || o.mounted_vehicle.is_some()
    {
        return None;
    }
    let (x, y) = (o.x as i32, o.y as i32);
    let mut best = None;
    buildings.visit_near(x, y, 1, |i, b| {
        if b.kind == BuildingKind::Granary
            && b.owner_lineage == Some(o.lineage_id)
            && b.is_operational()
            && b.stock < GRANARY_CAP
        {
            let (bx, by) = b.closest_footprint_tile(x, y);
            let distance = x.abs_diff(bx) + y.abs_diff(by);
            let key = (distance, b.stock, b.id, i);
            if distance <= 1 && best.is_none_or(|old| key < old) {
                best = Some(key);
            }
        }
        false
    });
    best.map(|(_, _, _, i)| i)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let Some(i) = destination(ctx.org(), &ctx.sim.settlements.buildings) else {
        return 0.0;
    };
    let amount = u32::from(ctx.org().inv_food - PACK_RESERVE)
        .min(GRANARY_CAP - ctx.sim.settlements.buildings[i].stock);
    ctx.org_mut().inv_food -= amount as u8;
    ctx.sim.settlements.buildings[i].stock += amount;
    ctx.think("putting spare food in the granary");
    ctx.discover("granaries", "stocked food for winter");
    0.004
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::actions::try_apply;
    use crate::sim::farming::village_fields::Tribe;
    use crate::sim::settlements::buildings::Building;
    use crate::sim::settlements::village_stores::ration;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;

    #[test]
    fn a_neighbour_can_eat_the_food_left_at_the_granary() {
        let mut s = Simulation::new(81);
        s.settlements.buildings.clear();
        let o = &mut s.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.inv_food = 5;
        let owner = o.lineage_id;
        s.organisms[1].lineage_id = owner;
        s.organisms[1].inv_food = 0;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let store = |s: &mut Simulation| try_apply(s, 0, 146, 100, 100, &spatial).unwrap_or_default();
        let mut granary = Building::new(1, BuildingKind::Granary, 106, 100, Some(owner.to_string()), 0);
        granary.condition = 1.;
        s.settlements.buildings.push(granary);
        assert_eq!(store(&mut s), 0.);
        let mut local = Building::new(2, BuildingKind::Granary, 101, 100, Some("other".into()), 0);
        local.condition = 1.;
        s.settlements.buildings.push(local);
        assert_eq!(store(&mut s), 0.);
        s.settlements.buildings[1].owner_lineage = Some(owner);
        s.settlements.buildings[1].damage = 1.;
        assert_eq!(store(&mut s), 0.);
        s.settlements.buildings[1].damage = 0.;
        s.organisms[0].energy = 0.3;
        assert_eq!(store(&mut s), 0.);
        assert_eq!(s.organisms[0].inv_food, 5);
        s.organisms[0].energy = 0.9;
        s.settlements.buildings[1].stock = GRANARY_CAP - 1;
        assert!(store(&mut s) > 0.);
        assert_eq!(store(&mut s), 0.);
        assert_eq!(s.settlements.buildings[1].stock, GRANARY_CAP);
        assert_eq!(s.organisms[0].inv_food, 4);
        assert_eq!(s.settlements.buildings[0].stock, 0);
        s.settlements.buildings[1].stock = 0;
        assert!(store(&mut s) > 0.);
        assert_eq!(store(&mut s), 0.);
        assert_eq!(s.organisms[0].inv_food, PACK_RESERVE);
        assert_eq!(s.settlements.buildings[1].stock, 2);
        ration(
            &mut s,
            &Tribe {
                lineage: owner.to_string(),
                members: vec![0, 1],
                dwellings: vec![],
            },
        );
        assert_eq!(s.organisms[1].inv_food, 1);
        assert_eq!(s.settlements.buildings[1].stock, 1);
    }
}
