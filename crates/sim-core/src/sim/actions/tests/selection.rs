//! Which actions are offered: candidate lists, band masks, place cache, rotation.
use super::*;

#[test]
fn local_place_cache_matches_building_checks_and_refreshes_after_world_changes() {
    let mut sim = Simulation::new(0xcace);
    let lineage = sim.organisms[0].lineage_id.to_string();
    let (x, y) = (sim.organisms[0].x as i32, sim.organisms[0].y as i32);
    sim.settlements.buildings_mut().clear();

    for (id, kind, dx, owner, condition, decorative) in [
        (1, BuildingKind::Market, 1, Some(lineage.clone()), 1.0, false),
        (2, BuildingKind::Library, 7, None, 1.0, false),
        (3, BuildingKind::Hut, 2, Some(lineage.clone()), 1.0, false),
        (4, BuildingKind::Hospital, 3, Some("other".into()), 1.0, false),
        (5, BuildingKind::Forge, 4, Some(lineage.clone()), 0.5, false),
        (6, BuildingKind::Cafe, 2, Some(lineage.clone()), 1.0, true),
    ] {
        let mut building = Building::new(id, kind, x + dx, y, owner, 0);
        building.condition = condition;
        building.decorative = decorative;
        sim.settlements.buildings_mut().push(building);
    }

    let workspaces = [
        Workspace::Any,
        Workspace::Education,
        Workspace::Trade,
        Workspace::Industry,
        Workspace::Worship,
        Workspace::Civic,
        Workspace::Military,
        Workspace::Transport,
        Workspace::Healthcare,
        Workspace::Recreation,
        Workspace::Research,
        Workspace::Cafe,
        Workspace::Fashion,
        Workspace::Butchery,
        Workspace::Brewery,
        Workspace::Workshop,
        Workspace::Forge,
        Workspace::Textile,
        Workspace::Arts,
        Workspace::Writing,
        Workspace::Craft,
        Workspace::Jewelry,
        Workspace::Technical,
        Workspace::Postal,
    ];
    assert_eq!(workspaces.len(), WORKSPACE_KIND_COUNT);
    for (index, &workspace) in workspaces.iter().enumerate() {
        assert_eq!(workspace as usize, index);
    }
    for (query_x, query_y, query_lineage) in [
        (x, y, lineage.as_str()),
        (x + 35, y + 35, lineage.as_str()),
        (x, y, "other"),
    ] {
        let mut cache = LocalPlaceCache::new();
        for workspace in workspaces {
            let expected = near_complete_workspace(&sim, query_lineage, query_x, query_y, workspace);
            assert_eq!(
                cache.workspace(&sim, query_lineage, query_x, query_y, workspace),
                expected
            );
            assert_eq!(
                cache.workspace(&sim, query_lineage, query_x, query_y, workspace),
                expected
            );
        }
        assert_eq!(
            cache.hut(&sim, query_lineage, query_x, query_y),
            near_hut(&sim, query_lineage, query_x, query_y)
        );
    }

    sim.settlements.buildings_mut().clear();
    let mut market = Building::new(7, BuildingKind::Market, x + 1, y, Some(lineage.to_string()), 0);
    market.condition = 1.0;
    sim.settlements.buildings_mut().push(market);
    assert!(LocalPlaceCache::new().workspace(&sim, &lineage, x, y, Workspace::Trade));
    sim.settlements.buildings_mut()[0].damage = 1.0;
    assert!(!LocalPlaceCache::new().workspace(&sim, &lineage, x, y, Workspace::Trade));

    let (remote_x, remote_y) = (x + 35, y + 35);
    for dx in -1..=1 {
        for dy in -1..=1 {
            sim.grid.set(remote_x + dx, remote_y + dy, Tile::Grass);
        }
    }
    let mut old_cache = LocalPlaceCache::new();
    assert!(!old_cache.hut(&sim, &lineage, remote_x, remote_y));
    sim.grid.set(remote_x, remote_y, Tile::Hut);
    assert!(!old_cache.hut(&sim, &lineage, remote_x, remote_y));
    assert!(LocalPlaceCache::new().hut(&sim, &lineage, remote_x, remote_y));
}

#[test]
fn reused_action_buffers_match_fresh_results_across_context_changes() {
    let mut sim = Simulation::new(0xa110);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    let mut actions = Vec::new();
    let mut nearby = Vec::new();

    for (phase, era, tile) in [
        (0, Era::PreStone, Tile::Grass),
        (30, Era::Stone, Tile::Water),
        (60, Era::Modern, Tile::Rock),
        (90, Era::Information, Tile::Food),
    ] {
        sim.tick_count = phase;
        sim.tribes.enter_era(lineage.to_string().into(), era);
        let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
        sim.grid.set(x, y, tile);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let expected = available_actions(&sim, idx, x, y, &spatial);

        actions.push(usize::MAX);
        nearby.push(usize::MAX);
        available_actions_into(&sim, idx, x, y, &spatial, &mut actions, &mut nearby);
        assert_eq!(actions, expected, "action order changed at phase {phase}");
        assert!(!nearby.contains(&usize::MAX));
    }
}

#[test]
fn semantic_validation_lookup_matches_band_tables() {
    let legacy = |action: usize| {
        action >= 540
            || BASE_ACTION_BANDS
                .iter()
                .any(|band| (band.start..=band.end).contains(&action))
    };
    for action in (0..=u16::MAX as usize).chain([usize::MAX]) {
        assert_eq!(
            action_requires_semantic_validation(action),
            legacy(action),
            "lookup diverges from band tables at action {action}"
        );
    }
}

#[test]
fn semantic_base_ranges_have_exactly_one_requirement_for_every_action() {
    for action in [67, 68, 70]
        .into_iter()
        .chain(39..=50)
        .chain(166..=180)
        .chain(276..=315)
        .chain(336..=355)
        .chain(386..=435)
        .chain(436..=455)
        .chain(456..=485)
        .chain(501..=520)
        .chain(536..=537)
    {
        let matches = BASE_ACTION_BANDS
            .iter()
            .filter(|band| (band.start..=band.end).contains(&action))
            .count();
        assert_eq!(matches, 1, "action {action} must have one semantic gate");
    }

    for action in 540..=589 {
        let matches = ACTION_BANDS
            .iter()
            .filter(|band| (band.start..=band.end).contains(&action))
            .count();
        assert_eq!(matches, 1, "domestic action {action} must have one semantic gate");
    }
}

/// `CONTEXT_CHECKED` lets the candidate filter skip the per-module checks for
/// most ids. This holds it to that promise on a world that has been lived in.
#[test]
fn ids_without_a_context_check_pass_every_context_check() {
    let mut sim = Simulation::new(0xc0de);
    for round in 0..4 {
        for _ in 0..150 {
            sim.tick();
        }
        for idx in 0..sim.organisms.len() {
            let org = &sim.organisms[idx];
            if !org.alive {
                continue;
            }
            let (ix, iy) = (org.x as i32, org.y as i32);
            for action in (0..crate::organism::organism::ACTION_ID_SPACE)
                .filter(|a| !super::available::CONTEXT_CHECKED[*a])
            {
                assert!(
                    !action_output_at_capacity(org, action),
                    "capacity, action {action}"
                );
                assert!(
                    agriculture::action_is_possible(&sim, idx, action, ix, iy, true)
                        && agriculture::action_is_possible(&sim, idx, action, ix, iy, false),
                    "agriculture, action {action}, round {round}"
                );
                assert!(
                    religion_expanded::action_is_possible(&sim, idx, action, &[], sim.tick_count),
                    "religion, action {action}, round {round}"
                );
                assert!(
                    relationships_deep::action_is_possible(&sim, idx, action, &[]),
                    "relationships, action {action}, round {round}"
                );
                assert!(
                    crate::sim::adapters::economy::action_is_possible(&sim, idx, action, &[]),
                    "trade routes, action {action}, round {round}"
                );
            }
        }
    }
}
