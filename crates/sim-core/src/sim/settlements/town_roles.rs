use super::ports::*;

use serde::{Deserialize, Serialize};

use super::buildings::BuildingKind;
use crate::sim::cosmos::DAY_LENGTH;
use crate::world::tiles::Tile;

pub const LAND_REACH: i32 = 14;
const RESCORE_TICKS: u64 = 4 * DAY_LENGTH;
const JUNCTION_ROADS: u8 = 3;
const LEAST_SCORE: f32 = 70.0;
const FERTILE: f32 = 0.3;
const FARM_WEIGHT: f32 = 0.5;
const COAST_WEIGHT: f32 = 2.5;
const ROCK_WEIGHT: f32 = 1.5;
const MINERAL_WEIGHT: f32 = 4.0;
const FOREST_WEIGHT: f32 = 0.45;
const MIN_COAST: u16 = 25;
const ROUTE_END: i32 = 4;
const ROUTE_DELIVERIES: u32 = 3;
const BUSY_ROUTES: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TownRole {
    #[default]
    Mixed,
    Farming,
    Harbour,
    Mining,
    Timber,
    Trade,
    Capital,
}

impl TownRole {
    pub fn name(self) -> &'static str {
        match self {
            TownRole::Mixed => "mixed",
            TownRole::Farming => "farming",
            TownRole::Harbour => "harbour",
            TownRole::Mining => "mining",
            TownRole::Timber => "timber",
            TownRole::Trade => "trade",
            TownRole::Capital => "capital",
        }
    }

    fn words(self) -> &'static str {
        match self {
            TownRole::Mixed => "a market town",
            TownRole::Farming => "a farming town",
            TownRole::Harbour => "a harbour town",
            TownRole::Mining => "a mining town",
            TownRole::Timber => "a timber town",
            TownRole::Trade => "a trade hub",
            TownRole::Capital => "the capital",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            TownRole::Mixed => "\u{1F3D8}\u{FE0F}",
            TownRole::Farming => "\u{1F33E}",
            TownRole::Harbour => "\u{2693}",
            TownRole::Mining => "\u{26CF}\u{FE0F}",
            TownRole::Timber => "\u{1FAB5}",
            TownRole::Trade => "\u{1F42A}",
            TownRole::Capital => "\u{1F451}",
        }
    }

    pub(crate) fn buildings(self) -> &'static [(Age, BuildingKind)] {
        use BuildingKind::*;
        match self {
            TownRole::Farming => &[
                (Age::Bronze, Granary),
                (Age::Medieval, Mill),
                (Age::Medieval, Windmill),
                (Age::Industrial, Silo),
            ],
            TownRole::Harbour => &[
                (Age::Iron, Port),
                (Age::Iron, Fishmonger),
                (Age::Industrial, Dock),
            ],
            TownRole::Mining => &[(Age::Bronze, Quarry), (Age::Bronze, Mine), (Age::Bronze, Smithy)],
            TownRole::Timber => &[
                (Age::Stone, Workshop),
                (Age::Bronze, SawMill),
                (Age::Iron, Tannery),
            ],
            TownRole::Trade => &[
                (Age::Bronze, MarketStall),
                (Age::Medieval, Inn),
                (Age::Industrial, Warehouse),
            ],
            TownRole::Capital => &[
                (Age::Bronze, Monument),
                (Age::Renaissance, Courthouse),
                (Age::Renaissance, CityHall),
            ],
            TownRole::Mixed => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TownLand {
    pub fertile: u16,
    pub coast: u16,
    pub rock: u16,
    pub mineral: u16,
    pub forest: u16,
    pub junction: u8,
    pub routes: u8,
}

impl TownLand {
    pub fn role(&self, capital: bool) -> TownRole {
        if capital {
            return TownRole::Capital;
        }
        if self.junction >= JUNCTION_ROADS
            || (self.junction + 1 >= JUNCTION_ROADS && self.routes >= BUSY_ROUTES)
        {
            return TownRole::Trade;
        }
        let coast = if self.coast >= MIN_COAST {
            f32::from(self.coast) * COAST_WEIGHT
        } else {
            0.0
        };
        let scores = [
            (f32::from(self.fertile) * FARM_WEIGHT, TownRole::Farming),
            (coast, TownRole::Harbour),
            (
                f32::from(self.rock) * ROCK_WEIGHT + f32::from(self.mineral) * MINERAL_WEIGHT,
                TownRole::Mining,
            ),
            (f32::from(self.forest) * FOREST_WEIGHT, TownRole::Timber),
        ];
        let (best, role) =
            scores.into_iter().fold(
                (0.0f32, TownRole::Mixed),
                |acc, s| if s.0 > acc.0 { s } else { acc },
            );
        if best < LEAST_SCORE {
            TownRole::Mixed
        } else {
            role
        }
    }
}

pub(crate) fn town_land(world: &impl World, centre: [i32; 2], id: u32) -> TownLand {
    let mut land = TownLand::default();
    let ground = world.ground();
    for dy in -LAND_REACH..=LAND_REACH {
        for dx in -LAND_REACH..=LAND_REACH {
            let (x, y) = (centre[0] + dx, centre[1] + dy);
            if !Map::in_bounds(x, y) {
                continue;
            }
            match ground.tile(x, y) {
                Tile::Rock => land.rock += 1,
                Tile::Mineral => land.mineral += 1,
                Tile::Grass | Tile::Food | Tile::Sand | Tile::Snow => {
                    if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(ox, oy)| ground.tile(x + ox, y + oy) == Tile::Water)
                    {
                        land.coast += 1;
                    }
                    if ground.wooded(x, y) {
                        land.forest += 1;
                    } else if ground.fertility_at(x, y) >= FERTILE {
                        land.fertile += 1;
                    }
                }
                _ => {}
            }
        }
    }
    let roads = world.roads_at(id, centre);
    let routes = world.trade_routes_at(centre, ROUTE_DELIVERIES, ROUTE_END);
    land.junction = roads.min(usize::from(u8::MAX)) as u8;
    land.routes = routes.min(usize::from(u8::MAX)) as u8;
    land
}

pub(crate) fn score_town_roles(world: &mut impl World) {
    let now = world.now();
    let capitals = world.capitals();
    let mut changes: Vec<(String, TownRole, TownRole)> = Vec::new();
    for i in 0..world.settlements().towns.len() {
        let town = &world.settlements().towns[i];
        let capital = capitals.contains(&town.id);
        let due = town.role_tick == 0
            || now.saturating_sub(town.role_tick) >= RESCORE_TICKS
            || (capital != (town.role == TownRole::Capital));
        if !due {
            continue;
        }
        let role = town_land(world, town.center, town.id).role(capital);
        let town = &mut world.settlements_mut().towns[i];
        let before = town.role;
        let scored = town.role_tick != 0;
        town.role = role;
        town.role_tick = now.max(1);
        if scored && before != role {
            changes.push((town.lineage.to_string(), before, role));
        }
    }
    for (lineage, before, after) in changes {
        if before == TownRole::Capital || after == TownRole::Capital {
            continue;
        }
        world.count_role_change();
        let name = world.tribe_name(&lineage, "a tribe");
        let detail = format!(
            "{} A town of the {name} became {} (it was {}).",
            after.icon(),
            after.words(),
            before.words()
        );
        world.event("milestone", &name, &detail);
    }
}

pub(crate) fn home_town_role(world: &impl World, idx: usize) -> TownRole {
    let o = &world.people()[idx];
    let home = [o.home_x() as i32, o.home_y() as i32];
    world
        .settlements()
        .towns
        .iter()
        .filter(|t| t.lineage == o.lineage_id())
        .map(|t| (t.distance(home[0], home[1]), t.id, t.role))
        .filter(|&(d, _, _)| d <= super::town::PARENT_REACH)
        .min()
        .map_or(TownRole::Mixed, |(_, _, role)| role)
}

#[cfg(test)]
#[path = "town_roles_tests.rs"]
mod tests;
