use super::buildings::{Building, BuildingKind};
use super::construction::*;
use super::ports::*;
use crate::hashing::FxHashSet as HashSet;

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
    ground: &impl Ground,
    occupied: &HashSet<(i32, i32)>,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    use crate::world::tiles::Tile;
    footprint_cells(kind, x, y).all(|(tx, ty)| {
        tx >= 0
            && ty >= 0
            && tx < WIDTH as i32
            && ty < HEIGHT as i32
            && !occupied.contains(&(tx, ty))
            && ground.road_at(tx, ty) == ROAD_NONE
            && matches!(
                ground.tile(tx, ty),
                Tile::Grass | Tile::Food | Tile::Ash | Tile::Scorched | Tile::Snow | Tile::Sand
            )
    })
}

// Repair legacy decorative overlap without moving or deleting anyone's home,
// construction project, or ruin. A tile set also reserves props added this tick.
pub(crate) fn reconcile_prop_sites(world: &mut impl World) -> HashSet<(i32, i32)> {
    let mut occupied = footprint_set(world.settlements().buildings.iter().filter(|b| !b.decorative));
    let before = world.settlements().buildings.len();
    let (settlements, _, ground) = world.split();
    settlements.buildings.retain(|b| {
        if !b.decorative {
            return true;
        }
        if !prop_site_is_clear(ground, &occupied, b.kind, b.x, b.y) {
            return false;
        }
        occupied.extend(footprint_cells(b.kind, b.x, b.y));
        true
    });
    if world.settlements().buildings.len() != before {
        world.settlements_mut().buildings_changed();
    }
    occupied
}

const MIN_TOWN_PROPS: usize = 16;

pub(crate) fn tick_scatter_props(world: &mut impl World) {
    use BuildingKind::*;
    let mut occupied = reconcile_prop_sites(world);
    // Sorted: this loop mutates the shared `next_building_id` counter and
    // the shared `occupied` set, so iteration order decided prop kind,
    // site, and building id.
    let mut alive_lineages: Vec<String> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    alive_lineages.sort();
    alive_lineages.dedup();
    let mut new_buildings: Vec<Building> = Vec::new();
    for lid in alive_lineages {
        let pop = world.population(&lid);
        if pop < 3 {
            continue;
        }
        const MAX_DECORATIVE_PER_LINEAGE: usize = 48;
        if world
            .settlements()
            .buildings
            .iter()
            .filter(|building| building.decorative && building.owner_lineage.as_deref() == Some(lid.as_str()))
            .count()
            >= MAX_DECORATIVE_PER_LINEAGE
        {
            continue;
        }
        let era = world.age(&lid);
        let (cx, cy) = super::town::main_town(world, &lid)
            .map(|t| (t.center[0], t.center[1]))
            .unwrap_or_else(|| world.lineage_center(&lid));
        if cx == 0 && cy == 0 {
            continue;
        }

        // Pick a deterministic-ish prop kind based on era+id, biased toward
        // small decorative items so a settlement looks lived-in.
        let palette: &[BuildingKind] = if era >= Age::Modern {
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
        } else if era >= Age::Industrial {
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
        } else if era >= Age::Medieval {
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
        } else if era >= Age::Bronze {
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

        let seed = world.settlements().next_building_id as usize;
        let kind = palette[seed % palette.len()];

        let town = super::town::town_for(world, &lid, kind).map(|i| world.settlements().towns[i].clone());
        if let Some(town) = &town {
            let room = if town.planned {
                town.reserved_tiles().len()
            } else {
                MIN_TOWN_PROPS
            };
            let standing = world
                .settlements()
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
            Some(town) => town_prop_site(world, &occupied, kind, town, seed),
            None => scatter_site(world, &occupied, kind, (cx, cy), seed),
        };
        let Some((site_x, site_y)) = site else {
            continue;
        };
        // Scenery wells still look like wells: one per neighbourhood.
        if kind == Well && world.well_within_reach(site_x, site_y) {
            continue;
        }
        occupied.extend(footprint_cells(kind, site_x, site_y));

        let id = world.settlements().next_building_id;
        world.settlements_mut().next_building_id += 1;
        let mut prop = Building::new(id, kind, site_x, site_y, Some(lid.clone()), world.now());
        prop.condition = 1.0;
        prop.decorative = true;
        prop.town = town.as_ref().map(|t| t.id);
        new_buildings.push(prop);
    }
    if !new_buildings.is_empty() {
        world.settlements_mut().buildings.extend(new_buildings);
        world.settlements_mut().buildings_changed();
    }
    cap_buildings(world);
}

fn scatter_site(
    world: &impl World,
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
        prop_site_is_clear(world.ground(), occupied, kind, x, y).then_some((x, y))
    })
}

fn town_prop_site(
    world: &impl World,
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
        (prop_site_is_clear(world.ground(), occupied, kind, x, y)
            && footprint_cells(kind, x, y).all(|(tx, ty)| !super::town::town_reserved(world, tx, ty)))
        .then_some((x, y))
    })
}
