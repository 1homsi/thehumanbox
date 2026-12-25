pub mod build_drying_rack;
pub mod build_hut;
pub mod build_irrigation_canal;
pub mod build_kiln;
pub mod build_lookout;
pub mod build_pasture;
pub mod build_paved_road;
pub mod build_road;
pub mod build_signal_fire;
pub mod build_totem;
pub mod build_well;
pub mod fortify;

use super::ctx::ActionCtx;
use crate::sim::settlements::buildings::BuildingKind;

/// A world building started by an organism action.
///
/// The action owns only the contextual guard and narrative. Material
/// reservation, footprint validation, worker availability, entity creation,
/// and later labor progress all stay in the canonical civilization
/// construction system.
pub(crate) fn start_project(ctx: &mut ActionCtx, kind: BuildingKind, thought: &str, reward: f32) -> f32 {
    let lineage = ctx.lid.clone();
    if !crate::sim::simulation::civ_tick::try_start_building_at(ctx.sim, &lineage, kind, ctx.ix, ctx.iy) {
        return 0.0;
    }
    ctx.think(thought);
    reward
}

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        39 => start_project(ctx, BuildingKind::Wall, "raising a wall", 0.012),
        40 => build_well::dig(ctx, false),
        41 if ctx.water_near => start_project(ctx, BuildingKind::Bridge, "building a bridge", 0.01),
        42 => build_road::apply(ctx),
        43 => start_project(ctx, BuildingKind::Granary, "building a granary", 0.014),
        44 => start_project(ctx, BuildingKind::Watchtower, "building a watchtower", 0.014),
        45 if ctx.water_near => start_project(ctx, BuildingKind::Dock, "building a dock", 0.01),
        46 => build_totem::apply(ctx),
        47 => start_project(ctx, BuildingKind::Shrine, "building a shrine", 0.008),
        48 => start_project(ctx, BuildingKind::Fence, "setting a fence", 0.004),
        49 => build_hut::apply(ctx),
        50 => fortify::apply(ctx),
        166 => build_well::dig(ctx, true),
        167 if ctx.water_near => start_project(ctx, BuildingKind::Aqueduct, "laying an aqueduct", 0.012),
        168 => build_paved_road::apply(ctx),
        169 => start_project(ctx, BuildingKind::Gate, "hanging a gate", 0.010),
        170 => build_kiln::apply(ctx),
        171 if ctx.fire_near => start_project(ctx, BuildingKind::Forge, "building a forge", 0.014),
        172 if !ctx.kin.is_empty() => start_project(ctx, BuildingKind::Market, "setting up a market", 0.012),
        173 => start_project(ctx, BuildingKind::Theatre, "carving an amphitheater", 0.014),
        174 if ctx.org().knowledge.discoveries().contains("chronicle") => {
            start_project(ctx, BuildingKind::Library, "raising a library", 0.016)
        }
        175 if ctx.org().knowledge.discoveries().contains("astronomy") => {
            start_project(ctx, BuildingKind::Observatory, "building an observatory", 0.018)
        }
        176 if ctx.org().knowledge.discoveries().contains("faith")
            || ctx.org().knowledge.discoveries().contains("ritual") =>
        {
            start_project(ctx, BuildingKind::Temple, "raising a temple", 0.020)
        }
        177 => build_irrigation_canal::apply(ctx),
        178 if ctx.water_near => start_project(ctx, BuildingKind::Dock, "laying a quay", 0.012),
        179 => build_signal_fire::apply(ctx),
        180 => build_drying_rack::apply(ctx),
        536 => build_pasture::apply(ctx),
        537 => build_lookout::apply(ctx),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;
    use crate::world::tiles::Tile;

    fn prepare_builder(seed: u64, x: i32, y: i32) -> Simulation {
        let mut sim = Simulation::new(seed);
        sim.settlements.buildings_mut().clear();
        sim.organisms.truncate(1);
        let builder = &mut sim.organisms[0];
        builder.alive = true;
        builder.age = builder.max_age / 2;
        builder.energy = 1.0;
        builder.health = 1.0;
        builder.x = x as f32;
        builder.y = y as f32;
        for tile_y in y - 2..=y + 12 {
            for tile_x in x - 2..=x + 12 {
                sim.grid.set(tile_x, tile_y, Tile::Grass);
            }
        }
        sim
    }

    fn fund_builder(sim: &mut Simulation, kind: BuildingKind) {
        let cost = kind.construction_cost();
        sim.organisms[0]
            .belongings
            .set_wood(u8::try_from(cost.wood).expect("test wood cost fits inventory"));
        sim.organisms[0]
            .belongings
            .set_stone(u8::try_from(cost.stone).expect("test stone cost fits inventory"));
        sim.organisms[0].belongings.set_wealth(cost.wealth);
    }

    #[test]
    fn one_builder_cannot_open_multiple_unfinished_sites_by_walking_away() {
        let mut sim = prepare_builder(705, 100, 100);
        let lineage = sim.organisms[0].lineage_id.to_string();
        let start = crate::sim::simulation::civ_tick::try_start_building_at;
        fund_builder(&mut sim, BuildingKind::Hut);
        assert!(start(&mut sim, &lineage, BuildingKind::Hut, 100, 100));
        sim.organisms[0].x = 108.0;
        fund_builder(&mut sim, BuildingKind::Hut);
        assert!(!start(&mut sim, &lineage, BuildingKind::Hut, 108, 100));
        sim.settlements.buildings_mut()[0].condition = 1.0;
        assert!(start(&mut sim, &lineage, BuildingKind::Hut, 108, 100));
    }

    #[test]
    fn hut_action_requires_a_worker_and_duplicate_site_never_charges_twice() {
        let (x, y) = (100, 100);
        let mut sim = prepare_builder(0xAC71_0001, x, y);
        let cost = BuildingKind::Hut.construction_cost();
        fund_builder(&mut sim, BuildingKind::Hut);
        sim.organisms[0].energy = 0.1;

        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, x, y, &spatial);
            apply(49, &mut ctx)
        };
        assert_eq!(reward, 0.0);
        assert!(sim.settlements.buildings().is_empty());
        assert_eq!(sim.organisms[0].belongings.wood(), cost.wood as u8);

        sim.organisms[0].energy = 1.0;
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, x, y, &spatial);
            apply(49, &mut ctx)
        };
        assert!(reward > 0.0);
        assert_eq!(sim.settlements.buildings().len(), 1);
        assert_eq!(sim.settlements.buildings()[0].kind, BuildingKind::Hut);
        assert!(!sim.settlements.buildings()[0].is_operational());
        assert_eq!(sim.grid.get(x, y), Tile::Grass);
        assert!(!sim.settlements.active_structure_tiles().contains(&(x, y)));

        fund_builder(&mut sim, BuildingKind::Hut);
        let wood_before = sim.organisms[0].belongings.wood();
        let stone_before = sim.organisms[0].belongings.stone();
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, x, y, &spatial);
            apply(49, &mut ctx)
        };
        assert_eq!(reward, 0.0);
        assert_eq!(sim.settlements.buildings().len(), 1);
        assert_eq!(sim.organisms[0].belongings.wood(), wood_before);
        assert_eq!(sim.organisms[0].belongings.stone(), stone_before);
    }

    #[test]
    fn library_and_greenhouse_actions_open_real_scaled_projects() {
        let (x, y) = (120, 120);
        let mut sim = prepare_builder(0xAC71_0002, x, y);
        sim.organisms[0]
            .knowledge
            .discoveries_mut()
            .insert("chronicle".into());
        let library_cost = BuildingKind::Library.construction_cost();
        assert!(library_cost.wood > 1);
        assert!(library_cost.stone > 1);
        fund_builder(&mut sim, BuildingKind::Library);

        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, x, y, &spatial);
            apply(174, &mut ctx)
        };
        assert!(reward > 0.0);
        assert_eq!(sim.organisms[0].belongings.wood(), 0);
        assert_eq!(sim.organisms[0].belongings.stone(), 0);
        assert_eq!(sim.settlements.buildings()[0].kind, BuildingKind::Library);
        assert_eq!(sim.settlements.buildings()[0].condition, 0.0);
        assert!(!sim.organisms[0].knowledge.discoveries().contains("library"));

        sim.settlements.buildings_mut()[0].condition = 0.99;
        sim.tick_count = 20;
        crate::sim::simulation::civ_tick::tick_civ(&mut sim, None);
        assert!(sim.settlements.buildings()[0].is_operational());
        assert!(sim.organisms[0].knowledge.discoveries().contains("library"));

        let greenhouse_x = x + 8;
        sim.organisms[0].x = greenhouse_x as f32;
        sim.grid.set(greenhouse_x - 1, y, Tile::Rock);
        fund_builder(&mut sim, BuildingKind::Greenhouse);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, greenhouse_x, y, &spatial);
            crate::sim::actions::agriculture::apply(353, &mut ctx)
        };
        assert!(reward > 0.0);
        assert_eq!(sim.settlements.buildings().len(), 2);
        assert_eq!(sim.settlements.buildings()[1].kind, BuildingKind::Greenhouse);
        assert!(!sim.settlements.buildings()[1].is_operational());
        assert!(!sim.organisms[0].knowledge.discoveries().contains("greenhouse"));
        assert!(sim
            .events
            .iter()
            .all(|event| event.etype != "built" || !event.detail.contains("greenhouse")));
    }

    #[test]
    fn well_project_reveals_water_and_knowledge_only_after_completion() {
        let (x, y) = (160, 160);
        let mut sim = prepare_builder(0xAC71_0003, x, y);
        fund_builder(&mut sim, BuildingKind::Well);

        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let reward = {
            let mut ctx = ActionCtx::new(&mut sim, 0, x, y, &spatial);
            start_project(&mut ctx, BuildingKind::Well, "digging a test well", 0.05)
        };
        assert!(reward > 0.0);
        assert_eq!(sim.grid.get(x, y), Tile::Grass);
        assert!(!sim.organisms[0].knowledge.discoveries().contains("well"));

        sim.settlements.buildings_mut()[0].condition = 0.99;
        sim.tick_count = 20;
        crate::sim::simulation::civ_tick::tick_civ(&mut sim, None);
        assert!(sim.settlements.buildings()[0].is_operational());
        assert_eq!(sim.grid.get(x, y), Tile::Water);
        assert!(sim.organisms[0].knowledge.discoveries().contains("well"));
    }
}
