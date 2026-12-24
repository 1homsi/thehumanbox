use crate::hashing::FxHashSet as HashSet;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::construction::*;
use crate::sim::simulation::civ_tick::lineage_center;
use crate::sim::simulation::civ_tick::lineage_era;
use crate::sim::simulation::civ_tick::lineage_pop;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

pub(crate) fn footprint_cells(kind: BuildingKind, x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> {
    let (w, h) = kind.footprint();
    (y..y + i32::from(h)).flat_map(move |ty| (x..x + i32::from(w)).map(move |tx| (tx, ty)))
}

pub(crate) fn footprint_set<'a>(
    buildings: impl Iterator<Item = &'a Building> + Clone,
) -> HashSet<(i32, i32)> {
    let cells = buildings
        .clone()
        .map(|b| {
            let (w, h) = b.kind.footprint();
            usize::from(w) * usize::from(h)
        })
        .sum();
    let mut out = HashSet::with_capacity_and_hasher(cells, Default::default());
    for b in buildings {
        out.extend(footprint_cells(b.kind, b.x, b.y));
    }
    out
}

pub(crate) fn prop_site_is_clear(
    grid: &crate::world::grid::WorldGrid,
    occupied: &HashSet<(i32, i32)>,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    use crate::world::{
        grid::{HEIGHT, WIDTH},
        tiles::Tile,
    };
    footprint_cells(kind, x, y).all(|(tx, ty)| {
        tx >= 0
            && ty >= 0
            && tx < WIDTH as i32
            && ty < HEIGHT as i32
            && !occupied.contains(&(tx, ty))
            && grid.road_at(tx, ty) == crate::world::grid::ROAD_NONE
            && matches!(
                grid.get(tx, ty),
                Tile::Grass | Tile::Food | Tile::Ash | Tile::Scorched | Tile::Snow | Tile::Sand
            )
    })
}

// Repair legacy decorative overlap without moving or deleting anyone's home,
// construction project, or ruin. A tile set also reserves props added this tick.
pub(crate) fn reconcile_prop_sites(sim: &mut Simulation) -> HashSet<(i32, i32)> {
    let mut occupied = footprint_set(sim.settlements.buildings.iter().filter(|b| !b.decorative));
    let before = sim.settlements.buildings.len();
    sim.settlements.buildings.retain(|b| {
        if !b.decorative {
            return true;
        }
        if !prop_site_is_clear(&sim.grid, &occupied, b.kind, b.x, b.y) {
            return false;
        }
        occupied.extend(footprint_cells(b.kind, b.x, b.y));
        true
    });
    if sim.settlements.buildings.len() != before {
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    occupied
}

const MIN_TOWN_PROPS: usize = 16;

pub(crate) fn tick_scatter_props(sim: &mut Simulation) {
    use BuildingKind::*;
    let mut occupied = reconcile_prop_sites(sim);
    // Sorted: this loop mutates the shared `next_building_id` counter and
    // the shared `occupied` set, so iteration order decided prop kind,
    // site, and building id.
    let mut alive_lineages: Vec<String> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.lineage_id.to_string())
        .collect();
    alive_lineages.sort();
    alive_lineages.dedup();
    let mut new_buildings: Vec<Building> = Vec::new();
    for lid in alive_lineages {
        let pop = lineage_pop(sim, &lid);
        if pop < 3 {
            continue;
        }
        const MAX_DECORATIVE_PER_LINEAGE: usize = 48;
        if sim
            .settlements
            .buildings
            .iter()
            .filter(|building| building.decorative && building.owner_lineage.as_deref() == Some(lid.as_str()))
            .count()
            >= MAX_DECORATIVE_PER_LINEAGE
        {
            continue;
        }
        let era = lineage_era(sim, &lid);
        let (cx, cy) = super::town::main_town(sim, &lid)
            .map(|t| (t.center[0], t.center[1]))
            .unwrap_or_else(|| lineage_center(sim, &lid));
        if cx == 0 && cy == 0 {
            continue;
        }

        // Pick a deterministic-ish prop kind based on era+id, biased toward
        // small decorative items so a settlement looks lived-in.
        let palette: &[BuildingKind] = if era >= Era::Modern {
            &[
                Lamppost,
                StreetLight,
                Bench,
                Signpost,
                TelephonePole,
                BillBoard,
                BusStop,
                Crosswalk,
                Cart,
                Well,
                FlagPole,
                Kiosk,
                FoodTruck,
                Fence,
                Gate,
                NeonSign,
                Drone,
                ChargingStation,
                SolarPanel,
            ]
        } else if era >= Era::Industrial {
            &[
                Lamppost,
                StreetLight,
                Bench,
                Signpost,
                TelephonePole,
                BillBoard,
                BusStop,
                Cart,
                Well,
                FlagPole,
                Kiosk,
                MarketStall,
                FoodCart,
                Fence,
                Gate,
                Crosswalk,
            ]
        } else if era >= Era::Medieval {
            &[
                Lamppost,
                Bench,
                Signpost,
                Cart,
                Well,
                FlagPole,
                Kiosk,
                MarketStall,
                FoodCart,
                Fence,
                Gate,
                Pavilion,
                Gazebo,
                Bandstand,
                Tent,
                Watchtower,
                Shrine,
                Monument,
                Obelisk,
                GraveStone,
            ]
        } else if era >= Era::Bronze {
            &[
                Bench,
                Signpost,
                Cart,
                Well,
                MarketStall,
                FoodCart,
                Fence,
                Gate,
                Tent,
                Watchtower,
                Shrine,
                Monument,
                Obelisk,
                GraveStone,
                Pond,
                Garden,
            ]
        } else {
            &[Tent, Cart, Well, Signpost, Shrine, GraveStone]
        };

        let seed = sim.settlements.next_building_id as usize;
        let kind = palette[seed % palette.len()];

        let town = super::town::town_for(sim, &lid, kind).map(|i| sim.settlements.towns[i].clone());
        if let Some(town) = &town {
            let room = if town.planned {
                town.reserved_tiles().len()
            } else {
                MIN_TOWN_PROPS
            };
            let standing = sim
                .settlements
                .buildings
                .iter()
                .chain(new_buildings.iter())
                .filter(|b| b.decorative && b.town == Some(town.id))
                .count();
            if standing >= room.max(MIN_TOWN_PROPS) {
                continue;
            }
        }
        let site = match &town {
            Some(town) => town_prop_site(sim, &occupied, kind, town, seed),
            None => scatter_site(sim, &occupied, kind, (cx, cy), seed),
        };
        let Some((site_x, site_y)) = site else {
            continue;
        };
        // Scenery wells still look like wells: one per neighbourhood.
        if kind == Well
            && crate::sim::actions::construction::build_well::well_within_reach(sim, site_x, site_y)
        {
            continue;
        }
        occupied.extend(footprint_cells(kind, site_x, site_y));

        let id = sim.settlements.next_building_id;
        sim.settlements.next_building_id += 1;
        let mut prop = Building::new(id, kind, site_x, site_y, Some(lid.clone()), sim.tick_count);
        prop.condition = 1.0;
        prop.decorative = true;
        prop.town = town.as_ref().map(|t| t.id);
        new_buildings.push(prop);
    }
    if !new_buildings.is_empty() {
        sim.settlements.buildings.extend(new_buildings);
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    cap_buildings(sim);
}

fn scatter_site(
    sim: &Simulation,
    occupied: &HashSet<(i32, i32)>,
    kind: BuildingKind,
    (cx, cy): (i32, i32),
    seed: usize,
) -> Option<(i32, i32)> {
    let offsets = [
        (-7, -3),
        (5, -6),
        (-4, 6),
        (8, 2),
        (-9, 1),
        (3, 7),
        (6, -5),
        (-2, -8),
        (1, 5),
        (-6, -1),
        (4, -2),
        (-8, 4),
        (2, -7),
        (7, 6),
        (-3, 8),
        (9, -3),
        (-5, 5),
        (0, 9),
    ];
    (0..offsets.len()).find_map(|offset| {
        let (dx, dy) = offsets[(seed + offset) % offsets.len()];
        let (x, y) = (cx + dx, cy + dy);
        prop_site_is_clear(&sim.grid, occupied, kind, x, y).then_some((x, y))
    })
}

fn town_prop_site(
    sim: &Simulation,
    occupied: &HashSet<(i32, i32)>,
    kind: BuildingKind,
    town: &super::town::Town,
    seed: usize,
) -> Option<(i32, i32)> {
    let [cx, cy] = town.center;
    let mut candidates: Vec<(i32, i32, i32)> = Vec::new();
    if town.planned {
        let paved: HashSet<(i32, i32)> = town.reserved_tiles().into_iter().collect();
        for &(x, y) in &paved {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !paved.contains(&(nx, ny)) {
                    candidates.push((town.distance(nx, ny), ny, nx));
                }
            }
        }
    } else {
        for d in 2i32..=6 {
            for dy in -d..=d {
                for dx in -d..=d {
                    if dx.abs().max(dy.abs()) == d {
                        candidates.push((d, cy + dy, cx + dx));
                    }
                }
            }
        }
    }
    candidates.sort_unstable();
    candidates.dedup();
    let n = candidates.len();
    (0..n).find_map(|k| {
        let (_, y, x) = candidates[(seed + k) % n];
        (prop_site_is_clear(&sim.grid, occupied, kind, x, y)
            && footprint_cells(kind, x, y).all(|(tx, ty)| !super::town::town_reserved(sim, tx, ty)))
        .then_some((x, y))
    })
}
