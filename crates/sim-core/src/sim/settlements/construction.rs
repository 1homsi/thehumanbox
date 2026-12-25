use super::buildings::{Building, BuildingKind};
use super::ports::*;
use super::targets::*;
pub(crate) use super::vacancy::is_home as is_home_kind;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::math::DetMath;
use crate::sim::config::natural_lineage_limit;

pub(crate) const FUNCTIONAL_BUILDINGS_CAP: usize = 1600;

// Larger worlds need room for civic services alongside housing. Keep the
// hosted budget unchanged and never evict occupied homes after a population dip.
fn building_capacity(world: &impl World) -> usize {
    use crate::sim::config::DEFAULT_MAX_POPULATION;
    if world.population_limit() <= DEFAULT_MAX_POPULATION || world.people().len() <= DEFAULT_MAX_POPULATION {
        return FUNCTIONAL_BUILDINGS_CAP;
    }
    let living = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .count()
        .min(world.population_limit());
    FUNCTIONAL_BUILDINGS_CAP + living.saturating_sub(DEFAULT_MAX_POPULATION)
}

pub(crate) const BUILDINGS_SOFT_CAP: usize = 1500;

pub(crate) const RUIN_RETENTION_TICKS: u64 = 1_200;

/// Ticks between building passes (see `tick_buildings_construct`).
pub(crate) const BUILD_PASS_TICKS: u64 = 240;

pub(crate) const REPAIR_GRACE_TICKS: u64 = 600;

pub(crate) const BASELINE_MAX_BUILDING_REQUIREMENT: usize = 450;

pub(crate) const CONSTRUCTION_WORKER_REACH: f32 = 18.0;

pub(crate) fn construction_population_requirement(base: usize, population_limit: usize) -> usize {
    // Building thresholds were originally authored for a single lineage that
    // could grow to 450 people. A local world intentionally protects multiple
    // lineages, so scale that secondary gate to the largest sustainable
    // lineage share. Age/discovery requirements remain unchanged.
    let lineage_capacity =
        natural_lineage_limit(population_limit).clamp(1, BASELINE_MAX_BUILDING_REQUIREMENT);
    // Preserve authored pacing wherever it is achievable. Only gates above
    // the expected lineage ceiling are lowered; proportional compression
    // would make classical cities appear in settlements of just 3 people.
    base.min(lineage_capacity)
}

pub(crate) fn construction_cost_available(world: &impl World, lineage: &str, kind: BuildingKind) -> bool {
    lineage_can_afford_construction(world, lineage, kind)
}

/// Wood and stone an open-air market of stalls costs. A lineage that has not
/// reached the iron age raises stalls on its plaza, not a market hall.
pub(crate) const STALL_MARKET_WOOD: u16 = 6;
pub(crate) const STALL_MARKET_STONE: u16 = 2;
/// Labour an open-air market takes: about a house's, not a market hall's.
pub(crate) const STALL_MARKET_LABOR: u16 = 16;

/// What a project of `kind` costs the lineage now. Before the iron age a market
/// is the cheap open-air kind; from the iron age it costs the full market hall.
pub(crate) fn project_cost(
    world: &impl World,
    lineage: &str,
    kind: BuildingKind,
) -> super::buildings::ConstructionCost {
    let cost = kind.construction_cost();
    if kind == BuildingKind::Market && world.age(lineage) < BuildingKind::Market.unlocked_in() {
        return super::buildings::ConstructionCost {
            wood: STALL_MARKET_WOOD,
            stone: STALL_MARKET_STONE,
            labor: STALL_MARKET_LABOR,
            ..cost
        };
    }
    cost
}

pub(crate) fn reserve_construction_cost(world: &mut impl World, lineage: &str, kind: BuildingKind) -> bool {
    if !construction_cost_available(world, lineage, kind) {
        return false;
    }
    let cost = project_cost(world, lineage, kind);

    let mut wood_left = u32::from(cost.wood);
    let mut stone_left = u32::from(cost.stone);
    let mut wealth_left = cost.wealth;
    for org in world
        .people_mut()
        .iter_mut()
        .filter(|org| org.alive() && org.lineage_id() == lineage)
    {
        let wood = wood_left.min(u32::from(org.inv_wood()));
        org.take_wood(wood as u8);
        wood_left -= wood;

        let stone = stone_left.min(u32::from(org.inv_stone()));
        org.take_stone(stone as u8);
        stone_left -= stone;

        let wealth = wealth_left.min(org.wealth());
        org.pay(wealth);
        wealth_left -= wealth;
        if wood_left == 0 && stone_left == 0 && wealth_left == 0 {
            break;
        }
    }
    debug_assert_eq!((wood_left, stone_left, wealth_left), (0, 0, 0));
    true
}

/// Uses the same pooled-lineage accounting as construction reservation, but
/// without mutating inventory. Action selection can therefore avoid offering
/// a project that its effect would immediately reject for missing inputs.
pub(crate) fn lineage_can_afford_construction(world: &impl World, lineage: &str, kind: BuildingKind) -> bool {
    let cost = project_cost(world, lineage, kind);
    let tribe = crate::intern::Sym::existing(lineage);
    let (wood, stone, wealth) = world
        .living()
        .map(|(_, org)| org)
        .filter(|org| Some(org.lineage_id()) == tribe)
        .fold((0u32, 0u32, 0u64), |(wood, stone, wealth), org| {
            (
                wood + u32::from(org.inv_wood()),
                stone + u32::from(org.inv_stone()),
                wealth + u64::from(org.wealth()),
            )
        });
    wood >= u32::from(cost.wood) && stone >= u32::from(cost.stone) && wealth >= u64::from(cost.wealth)
}

pub(crate) fn building_footprints_overlap(
    a_x: i32,
    a_y: i32,
    a_width: u8,
    a_height: u8,
    b_x: i32,
    b_y: i32,
    b_width: u8,
    b_height: u8,
) -> bool {
    a_x < b_x + i32::from(b_width)
        && a_x + i32::from(a_width) > b_x
        && a_y < b_y + i32::from(b_height)
        && a_y + i32::from(a_height) > b_y
}

pub(crate) fn construction_site_is_valid(world: &impl World, kind: BuildingKind, x: i32, y: i32) -> bool {
    let (width, height) = kind.footprint();
    construction_terrain_is_valid(world, kind, x, y)
        && !world.settlements().buildings.iter().any(|building| {
            !building.decorative
                && building_footprints_overlap(
                    x,
                    y,
                    width,
                    height,
                    building.x,
                    building.y,
                    building.footprint().0,
                    building.footprint().1,
                )
        })
}

/// The ground part of `construction_site_is_valid`: bounds and terrain, not the
/// buildings already standing there.
pub(crate) fn construction_terrain_is_valid(world: &impl World, kind: BuildingKind, x: i32, y: i32) -> bool {
    use crate::world::tiles::Tile;

    let (width, height) = kind.footprint();
    if x < 0 || y < 0 || x + i32::from(width) > WIDTH as i32 || y + i32::from(height) > HEIGHT as i32 {
        return false;
    }

    if kind == BuildingKind::Bridge {
        // A bridge spans a four-tile horizontal channel: dry land anchors
        // both ends, while at least one interior tile must actually be water.
        // Water is invalid for every other construction kind.
        let valid_anchor = |tile| {
            matches!(
                tile,
                Tile::Grass | Tile::Food | Tile::Ash | Tile::Scorched | Tile::Snow | Tile::Sand
            )
        };
        if height != 1
            || width < 3
            || !valid_anchor(world.tile(x, y))
            || !valid_anchor(world.tile(x + i32::from(width) - 1, y))
        {
            return false;
        }
        let mut crosses_water = false;
        for tile_x in x + 1..x + i32::from(width) - 1 {
            match world.tile(tile_x, y) {
                Tile::Water => crosses_water = true,
                tile if valid_anchor(tile) => {}
                _ => return false,
            }
        }
        if !crosses_water {
            return false;
        }
    } else {
        for tile_y in y..y + i32::from(height) {
            for tile_x in x..x + i32::from(width) {
                // Nothing is built on a mountain, not even with one corner: a mine or a castle stands at its foot.
                if matches!(
                    world.tile(tile_x, tile_y),
                    Tile::Void
                        | Tile::Water
                        | Tile::Fire
                        | Tile::Campfire
                        | Tile::Hut
                        | Tile::Flooded
                        | Tile::Rock
                        | Tile::Mineral
                        | Tile::Lava
                ) {
                    return false;
                }
            }
        }
        if !kind.has_water_for(world.ground(), x, y) {
            return false;
        }
    }
    (y..y + i32::from(height)).all(|tile_y| {
        (x..x + i32::from(width)).all(|tile_x| !world.way_blocks(kind, world.road_at(tile_x, tile_y)))
    })
}

pub(crate) fn apply_completed_building_effect(world: &mut impl World, kind: BuildingKind, x: i32, y: i32) {
    use crate::world::tiles::Tile;

    match kind {
        BuildingKind::Well | BuildingKind::Fountain => {
            // Groundwater is a completed well's effect, not a free side
            // effect of selecting the action that opened its project. A
            // fountain's basin holds the same water in the middle of its plaza.
            world.set(x, y, Tile::Water);
            world.ground_mut().drain(x, y);
        }
        BuildingKind::Bridge => {
            let (width, height) = kind.footprint();
            for tile_y in y..y + i32::from(height) {
                for tile_x in x..x + i32::from(width) {
                    if matches!(world.tile(tile_x, tile_y), Tile::Water | Tile::Flooded) {
                        // Sand is walkable, nonflammable, and cannot regrow
                        // food. The Building entity supplies the bridge visual;
                        // the terrain conversion supplies actual traversal.
                        world.set(tile_x, tile_y, Tile::Sand);
                        world.ground_mut().make_barren(tile_x, tile_y);
                    }
                    // Depth is mutable independently of the tile enum. Keep
                    // the complete footprint traversable after hydrology or
                    // loading an older save regenerated its depth layer.
                    world.ground_mut().drain(tile_x, tile_y);
                    world.ground_mut().wear_path(tile_x, tile_y, 5.0);
                }
            }
        }
        _ => {}
    }
}

/// Reasserts the terrain contract of completed infrastructure after mutable
/// hydrology has run or a save has been imported. Collect first so applying an
/// effect can mutably borrow the simulation without aliasing `buildings`.
pub(crate) fn reconcile_operational_infrastructure(world: &mut impl World) {
    let infrastructure: Vec<_> = world
        .settlements()
        .buildings
        .iter()
        .filter(|building| {
            building.is_operational()
                && matches!(
                    building.kind,
                    BuildingKind::Well | BuildingKind::Fountain | BuildingKind::Bridge
                )
        })
        .map(|building| (building.kind, building.x, building.y))
        .collect();
    for (kind, x, y) in infrastructure {
        apply_completed_building_effect(world, kind, x, y);
    }
}

pub(crate) fn can_work_on_construction(org: &impl Resident) -> bool {
    org.alive() && org.grown() && org.energy() > 0.20 && org.health() > 0.25
}

pub(crate) fn construction_site_has_reachable_worker(
    world: &impl World,
    lineage: &str,
    x: i32,
    y: i32,
) -> bool {
    world.people().iter().any(|org| {
        org.lineage_id() == lineage
            && can_work_on_construction(org)
            && (org.x() - x as f32).abs() + (org.y() - y as f32).abs() <= CONSTRUCTION_WORKER_REACH
    })
}

// Automatic settlements leave a lane between structures. Exact player/action
// placement still uses the strict footprint check; connected infrastructure
// such as walls and bridges must remain possible.
fn clearance_exempt(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Bridge | BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Aqueduct
    )
}

/// Clearance for a citizen building at their feet. The planner applies the
/// same rule through its occupancy window in `SiteSearch`.
pub(crate) fn automatic_site_has_clearance(world: &impl World, kind: BuildingKind, x: i32, y: i32) -> bool {
    if clearance_exempt(kind) {
        return true;
    }
    if world.flood_ground(kind, x, y) {
        return false;
    }
    let (w, h) = kind.footprint();
    !world
        .settlements()
        .buildings
        .iter()
        .filter(|b| !b.decorative)
        .any(|b| {
            let (bw, bh) = b.footprint();
            building_footprints_overlap(x - 2, y - 3, w + 4, h + 6, b.x, b.y, bw, bh)
        })
}

/// Ring radius, in tiles, that a site search covers around its preferred point.
pub(crate) const SITE_SEARCH_RADIUS: i32 = 12;

/// Tiles the occupancy window extends past the search ring on every side. It
/// covers the clearance lane too (two tiles west, three north, and the far edge of
/// the footprint plus the lane), so each candidate's tests stay inside it.
const SITE_WINDOW_MARGIN: i32 = 16;

/// The buildings and workers a site search tests, gathered once per search.
/// Each candidate then reads a few cells of the window instead of scanning
/// every building once for overlap and again for clearance. The tests are the
/// same as `construction_site_is_valid`, `automatic_site_has_clearance` and
/// `construction_site_has_reachable_worker`, so each tile gets the same answer.
struct SiteSearch<'a, W> {
    world: &'a W,
    kind: BuildingKind,
    width: u8,
    height: u8,
    window_x: i32,
    window_y: i32,
    window_width: i32,
    window_height: i32,
    cells: std::cell::OnceCell<(Vec<bool>, Vec<bool>)>,
    /// Positions of the lineage's workers who can work on a site.
    workers: Vec<(f32, f32)>,
    within_reach: Option<(f32, f32, f32, f32)>,
}

impl<'a, W: World> SiteSearch<'a, W> {
    fn new(world: &'a W, lineage: &str, kind: BuildingKind, preferred_x: i32, preferred_y: i32) -> Self {
        Self::around(world, lineage, kind, preferred_x, preferred_y, SITE_WINDOW_MARGIN)
    }

    fn around(
        world: &'a W,
        lineage: &str,
        kind: BuildingKind,
        preferred_x: i32,
        preferred_y: i32,
        margin: i32,
    ) -> Self {
        let (width, height) = kind.footprint();
        let window_x = preferred_x - margin;
        let window_y = preferred_y - margin;
        let window_width = 2 * margin + i32::from(width) + 4;
        let window_height = 2 * margin + i32::from(height) + 4;
        let workers = hands_of(world, lineage);
        let within_reach = workers.iter().fold(None, |bounds, &(x, y)| {
            let (left, top, right, bottom) = bounds.unwrap_or((x, y, x, y));
            Some((left.min(x), top.min(y), right.max(x), bottom.max(y)))
        });
        let within_reach = within_reach.map(|(left, top, right, bottom)| {
            (
                left - CONSTRUCTION_WORKER_REACH,
                top - CONSTRUCTION_WORKER_REACH,
                right + CONSTRUCTION_WORKER_REACH,
                bottom + CONSTRUCTION_WORKER_REACH,
            )
        });
        Self {
            world,
            kind,
            width,
            height,
            window_x,
            window_y,
            window_width,
            window_height,
            cells: std::cell::OnceCell::new(),
            workers,
            within_reach,
        }
    }

    fn cells(&self) -> &(Vec<bool>, Vec<bool>) {
        self.cells.get_or_init(|| {
            let (window_x, window_y) = (self.window_x, self.window_y);
            let (window_width, window_height) = (self.window_width, self.window_height);
            let mut occupied = vec![false; (window_width * window_height) as usize];
            for building in self
                .world
                .settlements()
                .buildings
                .iter()
                .filter(|building| !building.decorative)
            {
                let (building_width, building_height) = building.footprint();
                let left = building.x.max(window_x);
                let top = building.y.max(window_y);
                let right = (building.x + i32::from(building_width)).min(window_x + window_width);
                let bottom = (building.y + i32::from(building_height)).min(window_y + window_height);
                for y in top..bottom {
                    for x in left..right {
                        occupied[((y - window_y) * window_width + (x - window_x)) as usize] = true;
                    }
                }
            }
            let mut reserved = vec![false; occupied.len()];
            for town in &self.world.settlements().towns {
                town.each_reserved_tile(|x, y| {
                    if (window_x..window_x + window_width).contains(&x)
                        && (window_y..window_y + window_height).contains(&y)
                    {
                        reserved[((y - window_y) * window_width + (x - window_x)) as usize] = true;
                    }
                });
            }
            (occupied, reserved)
        })
    }

    /// Whether a `width` by `height` footprint at (x, y) overlaps a standing
    /// building. A rectangle that leaves the window falls back to the scan.
    fn touches_building(&self, x: i32, y: i32, width: u8, height: u8) -> bool {
        let (w, h) = (i32::from(width), i32::from(height));
        let inside = x >= self.window_x
            && y >= self.window_y
            && x + w <= self.window_x + self.window_width
            && y + h <= self.window_y + self.window_height;
        if !inside {
            return self.world.settlements().buildings.iter().any(|building| {
                !building.decorative && {
                    let (building_width, building_height) = building.footprint();
                    building_footprints_overlap(
                        x,
                        y,
                        width,
                        height,
                        building.x,
                        building.y,
                        building_width,
                        building_height,
                    )
                }
            });
        }
        let occupied = &self.cells().0;
        (y..y + h).any(|cy| {
            let row = (cy - self.window_y) * self.window_width - self.window_x;
            (x..x + w).any(|cx| occupied[(row + cx) as usize])
        })
    }

    /// Whether a footprint at (x, y) covers a tile a town keeps open.
    fn touches_reserved(&self, x: i32, y: i32, width: u8, height: u8) -> bool {
        let reserved = &self.cells().1;
        (y..y + i32::from(height)).any(|cy| {
            (x..x + i32::from(width)).any(|cx| {
                let (wx, wy) = (cx - self.window_x, cy - self.window_y);
                if (0..self.window_width).contains(&wx) && (0..self.window_height).contains(&wy) {
                    reserved[(wy * self.window_width + wx) as usize]
                } else {
                    super::town::town_reserved(self.world, cx, cy)
                }
            })
        })
    }

    /// Whether the search would start this kind at (x, y).
    fn accepts(&self, x: i32, y: i32) -> bool {
        let (fx, fy) = (x as f32, y as f32);
        self.within_reach
            .is_some_and(|(left, top, right, bottom)| fx >= left && fx <= right && fy >= top && fy <= bottom)
            && construction_terrain_is_valid(self.world, self.kind, x, y)
            && !self.touches_building(x, y, self.width, self.height)
            && !self.touches_reserved(x, y, self.width, self.height)
            && (clearance_exempt(self.kind)
                || !self.touches_building(x - 2, y - 3, self.width + 4, self.height + 6))
            && self.workers.iter().any(|&(worker_x, worker_y)| {
                (worker_x - x as f32).abs() + (worker_y - y as f32).abs() <= CONSTRUCTION_WORKER_REACH
            })
            && !self.world.flood_ground(self.kind, x, y)
    }
}

fn hands_of(world: &impl World, lineage: &str) -> Vec<(f32, f32)> {
    let counted = HANDS.with_borrow(|hands| {
        hands.as_ref().map(|by_tribe| {
            crate::intern::Sym::existing(lineage)
                .and_then(|tribe| by_tribe.get(&tribe).cloned())
                .unwrap_or_default()
        })
    });
    counted.unwrap_or_else(|| {
        world
            .people()
            .iter()
            .filter(|org| org.lineage_id() == lineage && can_work_on_construction(*org))
            .map(|org| (org.x(), org.y()))
            .collect()
    })
}

pub(crate) fn find_construction_site(
    world: &impl World,
    lineage: &str,
    kind: BuildingKind,
    preferred_x: i32,
    preferred_y: i32,
) -> Option<(i32, i32)> {
    let search = SiteSearch::new(world, lineage, kind, preferred_x, preferred_y);
    let (left, top, right, bottom) = search.within_reach?;
    if ((preferred_x + SITE_SEARCH_RADIUS) as f32) < left
        || ((preferred_x - SITE_SEARCH_RADIUS) as f32) > right
        || ((preferred_y + SITE_SEARCH_RADIUS) as f32) < top
        || ((preferred_y - SITE_SEARCH_RADIUS) as f32) > bottom
    {
        return None;
    }
    if search.accepts(preferred_x, preferred_y) {
        return Some((preferred_x, preferred_y));
    }
    // Automatic plans use a preferred settlement offset. Search a compact
    // ring around it so water or another structure delays only this site,
    // rather than charging resources or permanently blocking construction.
    for radius in 1i32..=SITE_SEARCH_RADIUS {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() != radius && dy.abs() != radius {
                    continue;
                }
                let x = preferred_x + dx;
                let y = preferred_y + dy;
                if search.accepts(x, y) {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

fn find_zone_site(
    world: &impl World,
    lineage: &str,
    kind: BuildingKind,
    town: &super::town::Town,
) -> Option<(i32, i32)> {
    let (lo, hi) = super::town::zone_of(kind).ring()?;
    let (w, h) = kind.footprint();
    let (w, h) = (i32::from(w), i32::from(h));
    let [cx, cy] = town.center;
    let search = SiteSearch::around(world, lineage, kind, cx, cy, hi + 4);
    // Anchor compatible trades along a common approach. Rotate by town so
    // settlements do not all put their homes on the same side of the plaza.
    use super::buildings::BuildingFunction::*;
    let side = match kind.function() {
        Housing | Healthcare | Education => 0,
        Trade | Recreation | Worship => 1,
        Industry | Infrastructure => 2,
        Military | Civic => 3,
    };
    let (ax, ay) = [(0, -1), (1, 0), (0, 1), (-1, 0)][(side + town.id as usize) % 4];
    let mut best = None;
    let mut best_score = i32::MAX;
    for d in lo..=hi {
        for dy in -d..=d {
            for dx in -d..=d {
                if dx.abs() != d && dy.abs() != d {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                if !search.accepts(x, y) {
                    continue;
                }
                if !town.planned {
                    return Some((x, y));
                }
                let street = super::town::fronts_a_street(town, x, y, w, h);
                let facing = town.reserves(x + w / 2, y + h);
                let district = dx * ax + dy * ay >= (d + 1) / 2;
                let score = d
                    + if street { 0 } else { 16 }
                    + if facing { 0 } else { 2 }
                    + if district { 0 } else { 7 };
                if score < best_score {
                    best_score = score;
                    best = Some((x, y));
                }
            }
        }
        if best_score <= d {
            break;
        }
    }
    best
}

const ROLE_TRIES: usize = 2;

fn jitter(world: &impl World) -> (i32, i32) {
    (
        (world.settlements().next_building_id as i32 * 3) % 16 - 8,
        (world.settlements().next_building_id as i32 * 5) % 14 - 7,
    )
}

pub(crate) fn try_start_in_town(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    failed: &mut FailedSites,
) -> bool {
    let index = super::town::town_for(world, lineage, kind);
    try_start_in_town_at(world, lineage, kind, index, failed)
}

// A dense capital may no longer fit a hospital or airport. Give one other
// planned town a turn per building pass, retaining normal cost and worker checks.
fn try_another_district(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    failed: &mut FailedSites,
) -> bool {
    if !construction_cost_available(world, lineage, kind) {
        return false;
    }
    let preferred = super::town::town_for(world, lineage, kind);
    let mut alternatives = world
        .settlements()
        .towns
        .iter()
        .enumerate()
        .filter(|(i, t)| Some(*i) != preferred && t.planned && t.lineage == lineage)
        .map(|(i, _)| i);
    let count = alternatives.clone().count();
    if count == 0 {
        return false;
    }
    let index = alternatives.nth((world.now() / BUILD_PASS_TICKS % count as u64) as usize);
    try_start_in_town_at(world, lineage, kind, index, failed)
}

pub(crate) fn try_start_in_town_at(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    index: Option<usize>,
    failed: &mut FailedSites,
) -> bool {
    let Some(index) = index else {
        let (cx, cy) = world.lineage_center(lineage);
        if (cx, cy) == (0, 0) {
            return false;
        }
        let (ox, oy) = jitter(world);
        let (x, y) = if kind.needs_shore() {
            match super::town::shore_point(world, kind, (cx, cy)) {
                Some(point) => point,
                None => return false,
            }
        } else {
            (cx + ox, cy + oy)
        };
        return try_start_building_with(world, lineage, kind, x, y, failed);
    };
    let town = world.settlements().towns[index].clone();
    let [cx, cy] = town.center;
    let zone = super::town::zone_of(kind);
    let started = if kind.needs_shore() {
        match super::town::shore_point(world, kind, (cx, cy)) {
            Some((x, y)) => try_start_building_with(world, lineage, kind, x, y, failed),
            None => false,
        }
    } else if zone == super::town::Zone::Free {
        let (ox, oy) = jitter(world);
        try_start_building_with(world, lineage, kind, cx + ox, cy + oy, failed)
    } else if zone == super::town::Zone::Civic && town.planned {
        super::town::civic_anchors_in(world, lineage, kind, Some(index))
            .into_iter()
            .any(|(x, y)| try_start_building_with(world, lineage, kind, x, y, failed))
    } else if !construction_cost_available(world, lineage, kind) || failed.covers(kind, cx, cy) {
        false
    } else {
        let started = find_zone_site(world, lineage, kind, &town)
            .is_some_and(|(x, y)| start_building_at_valid_site(world, lineage, kind, x, y));
        if started {
            failed.0.clear();
        } else {
            failed.0.extend(FailedSites::key(kind, cx, cy));
        }
        started
    };
    if started {
        let id = world.settlements().next_building_id.wrapping_sub(1);
        if let Some(b) = world
            .settlements_mut()
            .buildings
            .iter_mut()
            .rev()
            .find(|b| b.id == id)
        {
            b.town = Some(town.id);
        }
    }
    started
}

pub(crate) fn construction_capped(world: &impl World) -> bool {
    let capacity = building_capacity(world);
    let functional_count = world
        .settlements()
        .buildings
        .iter()
        .filter(|building| !building.decorative)
        .count();
    functional_count >= capacity && fewer_abandoned_ruins_than(world, functional_count - capacity + 1)
}

#[derive(Clone, Debug)]
pub(crate) struct WorkRequest {
    role_town: Option<u32>,
    owner: crate::intern::Sym,
    kind: BuildingKind,
    x: i32,
    y: i32,
}

// Allocate one lead per project before committing pooled materials. The
// ordinary town wishlist re-evaluates outstanding demand every 240 ticks.
fn lead_available(world: &impl World, owner: crate::intern::Sym, x: i32, y: i32) -> bool {
    let open = world
        .settlements()
        .buildings
        .iter()
        .filter(|b| {
            b.owner_lineage == Some(owner)
                && !b.decorative
                && !b.is_complete()
                && !b.is_ruined()
                && !is_palisade_piece(b.kind)
        })
        .count();
    let mut count = 0;
    let mut near = false;
    for o in world
        .people()
        .iter()
        .filter(|o| o.lineage_id() == owner && can_work_on_construction(*o))
    {
        count += 1;
        near |= !world.settlements().construction_shift.contains_key(&o.id())
            && (o.x() - x as f32).abs() + (o.y() - y as f32).abs() <= 3.0;
        if near && count > open {
            return true;
        }
    }
    false
}

fn dispatch_waiting(world: &mut impl World) {
    if world.settlements().construction_queue.is_empty() {
        return;
    }
    let mut queue = std::mem::take(&mut world.settlements_mut().construction_queue);
    let mut dispatched = HashSet::default();
    queue.sort_by_key(|r| crew_rank(r.kind));
    for r in queue {
        // A different project or a player edit can claim the lot while the
        // crew travels. No debit, footprint or road until the first arrival.
        let (w, h) = r.kind.footprint();
        let reserved = r.kind != BuildingKind::Fountain
            && (r.y..r.y + i32::from(h))
                .any(|y| (r.x..r.x + i32::from(w)).any(|x| super::town::town_reserved(world, x, y)));
        if reserved
            || !automatic_site_has_clearance(world, r.kind, r.x, r.y)
            || !construction_site_is_valid(world, r.kind, r.x, r.y)
            || !construction_cost_available(world, r.owner.as_str(), r.kind)
        {
            continue;
        }
        if !dispatched.contains(&r.owner) && lead_available(world, r.owner, r.x, r.y) {
            if start_building_at_valid_site(world, r.owner.as_str(), r.kind, r.x, r.y) {
                dispatched.insert(r.owner);
                if let Some(id) = r.role_town {
                    world.count_role_building();
                    if let Some(b) = world.settlements_mut().buildings.iter_mut().next_back() {
                        b.town = Some(id);
                    }
                }
            }
            continue;
        }
        world.settlements_mut().construction_queue.push(r);
    }
}

#[cfg(test)]
pub(crate) fn arrive_at_planned_sites(world: &mut impl World) {
    // The isolated planner fixtures skip movement and labour between town passes.
    // Advance a different worker to each proposed lot before dispatch.
    let lots: Vec<_> = world
        .settlements()
        .construction_queue
        .iter()
        .map(|r| (r.x as f32, r.y as f32))
        .collect();
    for (o, (x, y)) in world.people_mut().iter_mut().zip(lots) {
        o.stand_at(x, y);
    }
    for _ in 0..world.settlements().construction_queue.len() {
        dispatch_waiting(world);
    }
}

fn send_surveyors(world: &mut impl World) {
    let now = world.now();
    for i in 0..world.settlements().construction_queue.len() {
        let request = &world.settlements().construction_queue[i];
        let (owner, x, y) = (request.owner, request.x, request.y);
        let errand = format!("going to build a {}", request.kind.name());
        let surveyor = world
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                o.lineage_id() == owner
                    && can_work_on_construction(*o)
                    && !world.settlements().construction_shift.contains_key(&o.id())
                    && !o.under_orders(now)
                    && o.errand()
                        .is_none_or(|errand| errand.starts_with("going to build a "))
                    && (o.x() - x as f32).abs() + (o.y() - y as f32).abs() <= CONSTRUCTION_WORKER_REACH
            })
            .min_by_key(|(_, o)| (o.x() as i32 - x).abs() + (o.y() as i32 - y).abs())
            .map(|(who, _)| who);
        let Some(who) = surveyor else {
            continue;
        };
        if !world.tile(x, y).walkable() {
            continue;
        }
        let o = &mut world.people_mut()[who];
        if o.destination() != Some((x, y)) {
            o.begin_journey((x, y), &errand, now);
        }
        let id = o.id();
        // The pending survey has no building id. It expires next shift.
        world
            .settlements_mut()
            .construction_shift
            .insert(id, (None, (x, y)));
    }
}

// Population can contract below the built footprint. At capacity a recovering
// town can recycle one of its own disused sites without growing the world.
fn redevelopment(world: &impl World, lineage: &str, kind: BuildingKind) -> Option<usize> {
    let owner = crate::intern::Sym::existing(lineage)?;
    let peak = world.recovery_goal(owner)?;
    if !super::infrastructure::MILESTONES
        .iter()
        .any(|&(target, service)| target <= peak && service == kind)
        || world
            .settlements()
            .buildings
            .iter()
            .any(|b| b.owner_lineage == Some(owner) && !b.decorative && b.kind == kind && !b.is_ruined())
    {
        return None;
    }
    old_ruins(world)
        .into_iter()
        .filter(|&(_, _, index, held)| {
            let b = &world.settlements().buildings[index];
            held == Some(owner)
                && !b.decorative
                && b.occupants.is_empty()
                && b.stock == 0
                && matches!(b.kind, BuildingKind::Warehouse | BuildingKind::Shipyard)
        })
        .min_by_key(|&(tick, id, _, _)| (tick, id))
        .map(|(_, _, index, _)| index)
}

pub(crate) fn start_building_at_valid_site(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    site_x: i32,
    site_y: i32,
) -> bool {
    let capacity = building_capacity(world);
    let replace = if construction_capped(world) {
        let Some(index) = redevelopment(world, lineage, kind) else {
            return false;
        };
        Some(index)
    } else {
        None
    };
    if !construction_site_is_valid(world, kind, site_x, site_y)
        || !construction_site_has_reachable_worker(world, lineage, site_x, site_y)
        || !construction_cost_available(world, lineage, kind)
    {
        return false;
    }
    if !is_palisade_piece(kind) && HANDS.with_borrow(Option::is_some) {
        let Some(owner) = crate::intern::Sym::existing(lineage) else {
            return false;
        };
        if !lead_available(world, owner, site_x, site_y) {
            if !world
                .settlements()
                .construction_queue
                .iter()
                .any(|r| r.owner == owner && r.kind == kind)
            {
                world.settlements_mut().construction_queue.push(WorkRequest {
                    role_town: None,
                    owner,
                    kind,
                    x: site_x,
                    y: site_y,
                });
            }
            return false;
        }
    }
    if let Some(index) = replace {
        if !reserve_construction_cost(world, lineage, kind) {
            return false;
        }
        world.settlements_mut().buildings.remove(index);
    } else {
        let functional_count = world
            .settlements()
            .buildings
            .iter()
            .filter(|building| !building.decorative)
            .count();
        if functional_count >= capacity {
            prune_abandoned_ruins(world, functional_count - capacity + 1);
        }
        if world
            .settlements()
            .buildings
            .iter()
            .filter(|building| !building.decorative)
            .count()
            >= capacity
        {
            return false;
        }
        if !reserve_construction_cost(world, lineage, kind) {
            return false;
        }
    }
    let (site_width, site_height) = kind.footprint();
    world.settlements_mut().buildings.retain(|building| {
        !building.decorative
            || !building_footprints_overlap(
                site_x,
                site_y,
                site_width,
                site_height,
                building.x,
                building.y,
                building.footprint().0,
                building.footprint().1,
            )
    });
    let id = world.settlements().next_building_id;
    world.settlements_mut().next_building_id += 1;
    let mut building = Building::new(id, kind, site_x, site_y, Some(lineage.to_string()), world.now());
    building.town = super::town::parent_for(world, lineage, site_x, site_y);
    world.settlements_mut().buildings.push(building);
    super::town::connect_frontage(world, kind, site_x, site_y, lineage);
    world.settlements_mut().buildings_changed();
    let cost = project_cost(world, lineage, kind);
    world.event(
        "construction_started",
        lineage,
        &format!(
            "started a {} using {} wood, {} stone, and {} wealth",
            kind.name(),
            cost.wood,
            cost.stone,
            cost.wealth
        ),
    );
    true
}

/// Opens a construction project at an exact, player-selected site.
///
/// Action-driven construction must never silently move a project or consume
/// materials for a blocked footprint. Validation and worker availability are
/// therefore checked before the lineage's pooled cost is reserved.
pub(crate) fn try_start_building_at(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    if !clearance_exempt(kind) {
        let Some(owner) = crate::intern::Sym::existing(lineage) else {
            return false;
        };
        let workers = world
            .people()
            .iter()
            .filter(|o| o.lineage_id() == owner && can_work_on_construction(*o))
            .count();
        let pending = world
            .settlements()
            .buildings
            .iter()
            .filter(|b| {
                b.owner_lineage == Some(owner)
                    && !b.decorative
                    && !b.is_complete()
                    && !is_palisade_piece(b.kind)
            })
            .count();
        if pending >= workers.div_ceil(6).clamp(1, 3) || !automatic_site_has_clearance(world, kind, x, y) {
            return false;
        }
        let (w, h) = kind.footprint();
        if (y..y + i32::from(h)).any(|ty| {
            (x..x + i32::from(w)).any(|tx| {
                world
                    .settlements()
                    .towns
                    .iter()
                    .any(|t| t.planned && t.reserves(tx, ty))
            })
        }) {
            return false;
        }
    }
    start_building_at_valid_site(world, lineage, kind, x, y)
}

pub(crate) fn try_start_building(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    try_start_building_with(world, lineage, kind, x, y, &mut FailedSites::default())
}

/// Site searches that came up empty during one lineage's construction pass.
///
/// A failed search scans up to 625 tiles against every building and worker,
/// and a pass used to repeat it for each candidate kind. Every check except a
/// bridge's only gets stricter as the footprint grows, so a footprint that
/// covers a failed one around the same anchor fails too and can be skipped.
#[derive(Default)]
pub(crate) struct FailedSites(Vec<(i32, i32, u8, u8, bool)>);

impl FailedSites {
    fn key(kind: BuildingKind, x: i32, y: i32) -> Option<(i32, i32, u8, u8, bool)> {
        if kind == BuildingKind::Bridge {
            return None;
        }
        let (w, h) = kind.footprint();
        let clearance_exempt = matches!(
            kind,
            BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Aqueduct
        );
        Some((x, y, w, h, clearance_exempt))
    }

    fn covers(&self, kind: BuildingKind, x: i32, y: i32) -> bool {
        let Some((x, y, w, h, exempt)) = Self::key(kind, x, y) else {
            return false;
        };
        self.0
            .iter()
            .any(|&(fx, fy, fw, fh, fe)| fx == x && fy == y && fe == exempt && w >= fw && h >= fh)
    }
}

pub(crate) fn try_start_building_with(
    world: &mut impl World,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
    failed: &mut FailedSites,
) -> bool {
    // Starting rejects a project the lineage cannot pay for, and the search
    // does not mutate, so checking cost first is the same decision without
    // the scan.
    if !construction_cost_available(world, lineage, kind) || failed.covers(kind, x, y) {
        return false;
    }
    let Some((site_x, site_y)) = find_construction_site(world, lineage, kind, x, y) else {
        failed.0.extend(FailedSites::key(kind, x, y));
        return false;
    };
    let started = start_building_at_valid_site(world, lineage, kind, site_x, site_y);
    if started {
        // Starting can prune abandoned ruins and free land.
        failed.0.clear();
    }
    started
}

/// Average wealth per person at which a tribe counts as rich enough for a
/// manor. A person starts with five, and furnishing a home from a cupboard
/// up to a four-poster bed already asks for more than eight.
pub(crate) const MANOR_WEALTH_PER_PERSON: u32 = 8;
/// A manor houses twelve, so a tribe raises one per this many people and its
/// homes stay mostly houses.
pub(crate) const PEOPLE_PER_MANOR: usize = 24;

/// True when a tribe is rich enough, and large enough, to raise a manor
/// (the home of its richest families) rather than the houses and huts of
/// the rest. Poorer tribes keep to the cheaper homes.
pub(crate) fn wants_manor(world: &impl World, lineage: &str, era: Age, population: usize) -> bool {
    if era < BuildingKind::Manor.unlocked_in() || population < PEOPLE_PER_MANOR {
        return false;
    }
    let (wealth, people) = world
        .people()
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == lineage)
        .fold((0u64, 0u64), |(wealth, people), o| {
            (wealth + u64::from(o.wealth()), people + 1)
        });
    if people == 0 || wealth < people * u64::from(MANOR_WEALTH_PER_PERSON) {
        return false;
    }
    // Manors standing or under way, so projects in progress count toward the limit.
    let manors = world
        .settlements()
        .buildings
        .iter()
        .filter(|b| !b.decorative && !b.is_ruined() && b.kind == BuildingKind::Manor)
        .filter(|b| b.owner_lineage.as_deref() == Some(lineage))
        .count();
    manors * PEOPLE_PER_MANOR < population && construction_cost_available(world, lineage, BuildingKind::Manor)
}

/// A clan too big for one roof: a tribe of the Iron age or later that is at least this many
/// beds short raises a longhouse for its kin rather than two more houses.
pub(crate) const LONGHOUSE_SHORTFALL: usize = 4;

/// True when a tribe is short of beds for a whole family and can pay for a longhouse, which
/// seats eight under one roof (see `BuildingKind::capacity`).
pub(crate) fn wants_longhouse(world: &impl World, lineage: &str, era: Age, population: usize) -> bool {
    era >= BuildingKind::Longhouse.unlocked_in()
        && population >= super::vacancy::housing_capacity(world, lineage) + LONGHOUSE_SHORTFALL
        && construction_cost_available(world, lineage, BuildingKind::Longhouse)
}

pub(crate) fn housing_target(
    world: &impl World,
    lineage: &str,
    era: Age,
    population: usize,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    let tribe = crate::intern::Sym::existing(lineage);
    let capacity: usize = world.settlements().buildings
        .iter()
        .filter(|b| tribe.is_some() && b.owner_lineage == tribe && !b.decorative && !b.is_ruined())
        .filter(|b| {
            matches!(
                b.kind,
                Hut | House | Longhouse | Manor | TownHouse | Apartment | Skyscraper
            )
        })
        // Reserved homes count too, so unfinished projects cannot cause a building flood.
        .map(|b| usize::from(b.kind.capacity()))
        .sum();
    if capacity >= population {
        return None;
    }
    if wants_manor(world, lineage, era, population) {
        return Some(Manor);
    }
    if wants_longhouse(world, lineage, era, population) {
        return Some(Longhouse);
    }
    [Apartment, TownHouse, House, Hut]
        .into_iter()
        .find(|kind| era >= kind.unlocked_in() && construction_cost_available(world, lineage, *kind))
}

/// True when a tribe whose era has houses cannot yet pay for one, so the next
/// home it raises is a hut (two people) rather than a house (four). The stone
/// fetch then starts, so the house comes sooner.
pub(crate) fn home_waits_for_house(world: &impl World, lineage: &str, era: Age) -> bool {
    use BuildingKind::*;
    if era < House.unlocked_in() {
        return false;
    }
    let other_home_affordable = [Apartment, TownHouse, House]
        .into_iter()
        .any(|kind| era >= kind.unlocked_in() && construction_cost_available(world, lineage, kind));
    !other_home_affordable
}

/// Most palisade pieces a tribe keeps unfinished at once. A small batch is finished before the
/// next one is started, so stone and labour are not sunk into pieces no builder reaches.
pub(crate) const PALISADE_ACTIVE_PIECES: usize = 6;
/// A palisade piece nobody has worked on for this long is abandoned and its materials go back to
/// the tribe. Work on a piece resets the clock, so one a builder is raising is never dropped.
pub(crate) const PALISADE_STALL_TICKS: u64 = 4 * BUILD_PASS_TICKS;
/// The palisade stands between these distances from the tribe's centre.
const PALISADE_MIN_RADIUS: f32 = 6.0;
const PALISADE_MAX_RADIUS: f32 = 12.0;

/// The tiles of the ring of `radius` round (cx, cy), in angle order. A tile is
/// on the ring when its centre lies within half a tile of the circle, so the
/// fences of a whole ring touch one another all the way round.
pub(crate) fn palisade_ring(cx: i32, cy: i32, radius: f32) -> Vec<(i32, i32)> {
    let reach = radius.ceil() as i32 + 1;
    let mut tiles: Vec<(i32, i32)> = (-reach..=reach)
        .flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| (((dx * dx + dy * dy) as f32).sqrt() - radius).abs() < 0.5)
        .map(|(dx, dy)| (cx + dx, cy + dy))
        .collect();
    let angle = |&(x, y): &(i32, i32)| ((y - cy) as f32).det_atan2((x - cx) as f32);
    tiles.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    tiles
}

/// The radius a tribe's palisade stands on. A tribe with fences keeps the ring
/// it has; one without takes the reach of its homes plus a tile, so the wall
/// stands round the town rather than through it.
pub(crate) fn palisade_radius(world: &impl World, lineage: &str, cx: i32, cy: i32) -> f32 {
    let dist = |b: &Building| (((b.x - cx).pow(2) + (b.y - cy).pow(2)) as f32).sqrt();
    let owned = || {
        world
            .settlements()
            .buildings
            .iter()
            .filter(|b| !b.decorative && b.owner_lineage.as_deref() == Some(lineage))
    };
    let fences: Vec<f32> = owned().filter(|b| is_palisade_piece(b.kind)).map(dist).collect();
    let radius = if fences.is_empty() {
        owned().map(dist).fold(0.0, f32::max) + 1.0
    } else {
        fences.iter().sum::<f32>() / fences.len() as f32
    };
    radius.clamp(PALISADE_MIN_RADIUS, PALISADE_MAX_RADIUS)
}

/// The pieces a palisade is built from: fences, and once a tribe has stone and
/// the bronze age, walls with gates across its roads and towers at the points.
pub(crate) fn is_palisade_piece(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Fence | BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Tower
    )
}

/// Towers a palisade stands at the four cardinal points of its ring.
const PALISADE_TOWERS: usize = 4;

/// Starts a tribe's palisade on its ring and returns how many pieces it
/// started. A tile a home, a road or the water already holds is skipped, so the
/// wall runs round the buildings instead of being scattered wherever a site
/// happens to be free. A tribe in the bronze age with stone raises stone walls,
/// a gate on each road that crosses the ring and a few towers, and upgrades the
/// fences it already has to walls.
pub(crate) fn raise_palisade(world: &mut impl World, lineage: &str) -> usize {
    let (cx, cy) = super::town::main_town(world, lineage)
        .map(|t| (t.center[0], t.center[1]))
        .unwrap_or_else(|| world.lineage_center(lineage));
    if (cx, cy) == (0, 0) {
        return 0;
    }
    let unfinished = world
        .settlements()
        .buildings
        .iter()
        .filter(|b| {
            !b.decorative
                && !b.is_ruined()
                && !b.is_complete()
                && b.owner_lineage.as_deref() == Some(lineage)
                && is_palisade_piece(b.kind)
        })
        .count();
    // Each settlement used to open six sections even if it had only one
    // builder. Budget against free hands, including ongoing work in the cap.
    let available = world
        .people()
        .iter()
        .filter(|o| {
            o.lineage_id() == lineage
                && can_work_on_construction(*o)
                && !world.settlements().construction_shift.contains_key(&o.id())
        })
        .count();
    let budget = available
        .div_ceil(6)
        .min(PALISADE_ACTIVE_PIECES)
        .saturating_sub(unfinished);
    if budget == 0 {
        return 0;
    }
    let radius = palisade_radius(world, lineage, cx, cy);
    let ring = palisade_ring(cx, cy, radius);
    let stone_walls = world.age(lineage) >= BuildingKind::Wall.unlocked_in();
    let mut started = 0;
    if stone_walls {
        started += raise_towers(world, lineage, &ring, budget);
    }
    // Tiles a building covers, looked up once, so a tile a home already holds
    // costs a set lookup rather than a scan of every building.
    let mut covered: HashSet<(i32, i32)> = HashSet::default();
    for building in world.settlements().buildings.iter().filter(|b| !b.decorative) {
        let (width, height) = building.footprint();
        for dy in 0..i32::from(height) {
            for dx in 0..i32::from(width) {
                covered.insert((building.x + dx, building.y + dy));
            }
        }
    }
    for (x, y) in ring {
        if started >= budget {
            break;
        }
        let on_road = stone_walls && world.road_at(x, y) != ROAD_NONE;
        let desired = if on_road {
            BuildingKind::Gate
        } else if stone_walls {
            BuildingKind::Wall
        } else {
            BuildingKind::Fence
        };
        // Only a finished fence is upgraded: an unfinished one keeps its labour until it stands.
        let fence = world.settlements().buildings.iter().position(|b| {
            b.kind == BuildingKind::Fence
                && b.x == x
                && b.y == y
                && b.is_complete()
                && b.owner_lineage.as_deref() == Some(lineage)
        });
        if let Some(index) = fence {
            // An old fence becomes stone, once the tribe can pay for the piece.
            // Checked before the fence goes: a wall is wider, and may reach onto rock where the fence did not.
            if desired != BuildingKind::Fence
                && construction_terrain_is_valid(world, desired, x, y)
                && construction_cost_available(world, lineage, desired)
                && construction_site_has_reachable_worker(world, lineage, x, y)
            {
                world.settlements_mut().buildings.remove(index);
                if start_building_at_valid_site(world, lineage, desired, x, y) {
                    started += 1;
                }
            }
            continue;
        }
        if !covered.contains(&(x, y))
            && construction_site_is_valid(world, desired, x, y)
            && start_building_at_valid_site(world, lineage, desired, x, y)
        {
            started += 1;
        }
    }
    started
}

/// Gives a palisade piece's wood and stone back to the tribe's living members, for a piece
/// abandoned before it stood. Labour was never paid for, so only the materials return.
fn refund_palisade_piece(world: &mut impl World, lineage: &str, kind: BuildingKind) {
    let cost = project_cost(world, lineage, kind);
    let mut wood_back = u32::from(cost.wood);
    let mut stone_back = u32::from(cost.stone);
    for org in world
        .people_mut()
        .iter_mut()
        .filter(|org| org.alive() && org.lineage_id() == lineage)
    {
        if wood_back == 0 && stone_back == 0 {
            break;
        }
        let wood = wood_back.min(u32::from(u8::MAX - org.inv_wood()));
        org.add_wood(wood as u8);
        wood_back -= wood;
        let stone = stone_back.min(u32::from(u8::MAX - org.inv_stone()));
        org.add_stone(stone as u8);
        stone_back -= stone;
    }
}

/// Abandons palisade pieces, of every tribe, that stood unfinished for `PALISADE_STALL_TICKS`,
/// refunding their materials. A piece no builder reached would otherwise hold one of its tribe's
/// few palisade slots for ever.
fn abandon_stalled_palisade(world: &mut impl World) {
    let now = world.now();
    let stalled: Vec<(usize, String, BuildingKind)> = world
        .settlements()
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            !b.decorative
                && !b.is_ruined()
                && !b.is_complete()
                && is_palisade_piece(b.kind)
                && now.saturating_sub(b.last_work_tick.unwrap_or(b.built_at_tick)) >= PALISADE_STALL_TICKS
        })
        .filter_map(|(index, b)| Some((index, b.owner_lineage.map(String::from)?, b.kind)))
        .collect();
    for (index, lineage, kind) in stalled.iter().rev() {
        refund_palisade_piece(world, lineage, *kind);
        world.settlements_mut().buildings.remove(*index);
    }
    if !stalled.is_empty() {
        world.settlements_mut().buildings_changed();
    }
}

/// Starts a palisade's towers, one at each cardinal point of the ring that has
/// no tower near it, and returns how many it started. A tower is two tiles
/// square, so the fences, walls and gates its footprint holds give way to it
/// once the tribe can pay for the tower.
fn raise_towers(world: &mut impl World, lineage: &str, ring: &[(i32, i32)], budget: usize) -> usize {
    let standing = world
        .settlements()
        .buildings
        .iter()
        .filter(|b| {
            !b.decorative && b.kind == BuildingKind::Tower && b.owner_lineage.as_deref() == Some(lineage)
        })
        .count();
    if ring.is_empty() || standing >= PALISADE_TOWERS {
        return 0;
    }
    let mut started = 0;
    for point in 0..PALISADE_TOWERS {
        if started >= budget {
            break;
        }
        // The nearest ring tile from the cardinal point whose tower footprint
        // holds no road, so a gate on a road never has its tower standing on it.
        let base = point * ring.len() / PALISADE_TOWERS;
        let (tower_w, tower_h) = BuildingKind::Tower.footprint();
        let (x, y) = (0..ring.len())
            .map(|k| ring[(base + k) % ring.len()])
            .find(|&(x, y)| {
                (0..i32::from(tower_h))
                    .all(|dy| (0..i32::from(tower_w)).all(|dx| world.road_at(x + dx, y + dy) == ROAD_NONE))
            })
            .unwrap_or(ring[base]);
        let towered = world.settlements().buildings.iter().any(|b| {
            b.kind == BuildingKind::Tower
                && b.owner_lineage.as_deref() == Some(lineage)
                && (b.x - x).abs() <= 3
                && (b.y - y).abs() <= 3
        });
        if towered
            || !construction_terrain_is_valid(world, BuildingKind::Tower, x, y)
            || !construction_cost_available(world, lineage, BuildingKind::Tower)
            || !construction_site_has_reachable_worker(world, lineage, x, y)
        {
            continue;
        }
        let (width, height) = BuildingKind::Tower.footprint();
        let blockers: Vec<usize> = world
            .settlements()
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                is_palisade_piece(b.kind) && b.owner_lineage.as_deref() == Some(lineage) && {
                    let (bw, bh) = b.footprint();
                    building_footprints_overlap(x, y, width, height, b.x, b.y, bw, bh)
                }
            })
            .map(|(i, _)| i)
            .collect();
        // A piece already under way keeps its labour: the tower waits for a point it can take.
        if blockers.iter().any(|&i| {
            world.settlements().buildings[i].condition > 0.0
                && !world.settlements().buildings[i].is_complete()
        }) {
            continue;
        }
        for &index in blockers.iter().rev() {
            let piece = world.settlements().buildings[index].kind;
            if !world.settlements().buildings[index].is_complete() {
                refund_palisade_piece(world, lineage, piece);
            }
            world.settlements_mut().buildings.remove(index);
        }
        if start_building_at_valid_site(world, lineage, BuildingKind::Tower, x, y) {
            started += 1;
        }
    }
    started
}

/// Starts the craft or civic building a tribe lacks most, outside the project limit, when the
/// limit is full of other sites. Only when no craft or civic project of the tribe is already
/// waiting (see `civic_project_first`), so the slot is not stacked. Returns true if one started.
fn start_lacking_craft_outside_limit(world: &mut impl World, lineage: &str, era: Age, pop: usize) -> bool {
    if civic_project_first(world, lineage) {
        return false;
    }
    let tribe = crate::intern::Sym::existing(lineage);
    let agriculture = world
        .people()
        .iter()
        .any(|o| o.alive() && Some(o.lineage_id()) == tribe && o.knows("agriculture"));
    let mut craft_held: HashMap<BuildingKind, usize> = HashMap::default();
    for b in world
        .settlements()
        .buildings
        .iter()
        .filter(|b| tribe.is_some() && b.owner_lineage == tribe && !b.decorative && !b.is_ruined())
    {
        *craft_held.entry(b.kind).or_insert(0) += 1;
    }
    let mut considered: HashSet<BuildingKind> = HashSet::default();
    while let Some(kind) = most_lacking_craft(era, pop, agriculture, &craft_held, &considered) {
        considered.insert(kind);
        // Markets keep their own path (the town's market on its plaza), so they are not taken here.
        if kind == BuildingKind::Market || !construction_cost_available(world, lineage, kind) {
            continue;
        }
        // On the town's plaza corners only: a craft raised at the tribe's centre pulls its people
        // into one knot, and a town without a plaza has no corner to give it.
        for (cx, cy) in super::town::civic_anchors(world, lineage, kind) {
            if try_start_building_with(world, lineage, kind, cx, cy, &mut FailedSites::default()) {
                return true;
            }
        }
    }
    false
}

/// How long after a battle a tribe still counts as at war, so its palisade
/// stands between one construction pass and the next (passes run every 240 ticks).
pub(crate) const WAR_MEMORY_TICKS: u64 = 600;

/// True while a battle a tribe takes part in is being fought, or ended within
/// `WAR_MEMORY_TICKS`.
pub(crate) fn at_war(world: &impl World, lineage: &str) -> bool {
    world.fought_within(lineage, WAR_MEMORY_TICKS)
}

type Hands = HashMap<crate::intern::Sym, Vec<(f32, f32)>>;

thread_local! {
    static HANDS: std::cell::RefCell<Option<Hands>> = const { std::cell::RefCell::new(None) };
}

/// A stalled job returns unused materials after three planning passes. A
/// market may have been commissioned before the owner's era changed, so
/// never refund more than the cheaper stall. Wages already paid stay spent.
fn clear_abandoned_sites(world: &mut impl World) {
    let now = world.now();
    let mut refunds = Vec::new();
    world.settlements_mut().buildings.retain(|b| {
        if b.decorative
            || b.is_complete()
            || b.is_ruined()
            || is_palisade_piece(b.kind)
            || now.saturating_sub(b.last_work_tick.unwrap_or(b.built_at_tick)) < 3 * BUILD_PASS_TICKS
        {
            return true;
        }
        let Some(owner) = b.owner_lineage else { return true };
        let cost = b.kind.construction_cost();
        let (wood, stone) = if b.kind == BuildingKind::Market {
            (STALL_MARKET_WOOD, STALL_MARKET_STONE)
        } else {
            (cost.wood, cost.stone)
        };
        let salvage = 0.75 * (1.0 - b.condition.clamp(0.0, 1.0));
        let units = (f32::from(wood + stone) * salvage) as u32;
        let timber = (f32::from(wood) * salvage).round() as u32;
        let timber = timber.min(units);
        refunds.push((owner, b.id, timber, units - timber));
        false
    });
    if !refunds.is_empty() {
        world.settlements_mut().buildings_changed();
    }
    for (owner, id, mut wood, mut stone) in refunds {
        world
            .settlements_mut()
            .construction_shift
            .retain(|_, (site, _)| *site != Some(id));
        for o in world
            .people_mut()
            .iter_mut()
            .filter(|o| o.alive() && o.lineage_id() == owner)
        {
            let w = wood.min(u32::from(u8::MAX - o.inv_wood()));
            let s = stone.min(u32::from(u8::MAX - o.inv_stone()));
            o.add_wood(w as u8);
            o.add_stone(s as u8);
            wood -= w;
            stone -= s;
            if wood + stone == 0 {
                break;
            }
        }
    }
}

pub(crate) fn tick_buildings_construct(world: &mut impl World) {
    world.settlements_mut().construction_queue.clear();
    clear_abandoned_sites(world);
    let mut hands = Hands::default();
    for org in world.people().iter().filter(|org| can_work_on_construction(*org)) {
        hands
            .entry(org.lineage_id())
            .or_default()
            .push((org.x(), org.y()));
    }
    HANDS.set(Some(hands));
    super::vacancy::with_one_census(world, construct_buildings);
    HANDS.set(None);
}

fn construct_buildings(world: &mut impl World) {
    let capacity = building_capacity(world);
    super::town::tick_towns(world);
    abandon_stalled_palisade(world);
    let functional_count = world
        .settlements()
        .buildings
        .iter()
        .filter(|building| !building.decorative)
        .count();
    let mut functional_slots = capacity.saturating_sub(functional_count);
    if functional_slots == 0 {
        let needed = functional_count - capacity + 1;
        if !fewer_abandoned_ruins_than(world, needed) {
            // Reserve one logical slot. The selected project will perform the
            // actual eviction only after its site, worker, and pooled cost all
            // pass non-mutating validation.
            functional_slots = 1;
        }
    }
    if functional_slots == 0 {
        // No general building budget. Only attempt a one-for-one replacement.
        let mut owners = world.recovering();
        owners.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        for owner in owners {
            let lid = owner.as_str();
            let era = world.age(lid);
            if world.population(lid) < 3 {
                continue;
            }
            for &(target, kind) in super::infrastructure::MILESTONES {
                if target > era.next() {
                    break;
                }
                if era < kind.unlocked_in() || redevelopment(world, lid, kind).is_none() {
                    continue;
                }
                let mut failed = FailedSites::default();
                if try_start_in_town(world, lid, kind, &mut failed)
                    || try_another_district(world, lid, kind, &mut failed)
                {
                    return;
                }
            }
        }
        return;
    }
    // Sort before iterating: this loop consumes a shared `functional_slots`
    // budget and derives building offsets from `next_building_id`, so
    // `HashSet` order decided *which* lineage got the hospital. `std`
    // HashSet is randomly seeded per process, which broke seed
    // reproducibility.
    let mut alive_lineages: Vec<String> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    alive_lineages.sort();
    alive_lineages.dedup();
    for lid in alive_lineages {
        if functional_slots == 0 {
            break;
        }
        let Some(tribe) = crate::intern::Sym::existing(&lid) else {
            continue;
        };
        let era = world.age(&lid);
        let pop = world.population(&lid);
        if pop < 3 {
            continue;
        }
        // A tribe at war raises its palisade before anything else, outside the
        // project limit: fences are cheap and a battle's defence bonus counts them.
        if functional_slots > 0 && at_war(world, &lid) {
            functional_slots = functional_slots.saturating_sub(raise_palisade(world, &lid));
        }
        // Finish a manageable number of projects before reserving more land
        // and materials. Children and exhausted residents are not a workforce.
        let workers = HANDS.with_borrow(|hands| {
            hands
                .as_ref()
                .and_then(|hands| hands.get(&tribe).map(Vec::len))
                .unwrap_or(0)
        });
        let project_limit = workers.div_ceil(6).clamp(1, 3);
        relocate_stalled_projects(world, &lid);
        // Palisade pieces have their own small batch (PALISADE_ACTIVE_PIECES), so an unfinished
        // wall does not use up a project slot and stop the tribe's homes and workshops.
        let pending = world
            .settlements()
            .buildings
            .iter()
            .filter(|b| {
                !b.decorative
                    && !b.is_complete()
                    && !is_palisade_piece(b.kind)
                    && b.owner_lineage == Some(tribe)
            })
            .count();
        let available_projects = project_limit.saturating_sub(pending);
        // Labs come before everything: a stalled wonder or a run of huts must
        // not keep a tribe from the schools its sciences depend on, so the next
        // research building is started even when the town is busy.
        if workers > 0 && functional_slots > 0 {
            let owned: HashSet<BuildingKind> = world
                .settlements()
                .buildings
                .iter()
                .filter(|b| !b.decorative && !b.is_ruined() && b.owner_lineage == Some(tribe))
                .map(|b| b.kind)
                .collect();
            let milestone = super::infrastructure::MILESTONES
                .iter()
                .find(|&&(target, kind)| {
                    target <= era.next() && era >= kind.unlocked_in() && !owned.contains(&kind)
                })
                .map(|&(_, kind)| kind);
            if let Some(kind) = milestone {
                if lineage_stone(world, &lid) < u32::from(project_cost(world, &lid, kind).stone) {
                    let until = world.now() + BUILD_PASS_TICKS;
                    for o in world
                        .people_mut()
                        .iter_mut()
                        .filter(|o| o.alive() && o.lineage_id() == tribe)
                    {
                        o.fetch_stone_until(until);
                    }
                }
            }
            if let Some(kind) =
                milestone.or_else(|| research_target(era, pop, world.population_limit(), &owned))
            {
                let mut failed_sites = FailedSites::default();
                if super::vacancy::take_over_empty(world, &lid, kind)
                    || try_start_in_town(world, &lid, kind, &mut failed_sites)
                    || (milestone.is_some() && try_another_district(world, &lid, kind, &mut failed_sites))
                {
                    functional_slots -= 1;
                    continue;
                }
            }
        }
        // A town's market goes ahead of the project queue, so a town busy with homes
        // still raises the market on its plaza. Its people fetch the stone while they wait.
        if super::town::town_market_wanted(world, &lid, era, pop) {
            if workers > 0 && functional_slots > 0 && super::town::town_market_due(world, &lid, era, pop) {
                let anchors = super::town::civic_anchors(world, &lid, BuildingKind::Market);
                for (cx, cy) in anchors {
                    if try_start_building_with(
                        world,
                        &lid,
                        BuildingKind::Market,
                        cx,
                        cy,
                        &mut FailedSites::default(),
                    ) {
                        functional_slots -= 1;
                        break;
                    }
                }
            }
            if lineage_stone(world, &lid) < u32::from(project_cost(world, &lid, BuildingKind::Market).stone) {
                let until = world.now() + BUILD_PASS_TICKS;
                for org in world
                    .people_mut()
                    .iter_mut()
                    .filter(|org| org.alive() && org.lineage_id() == tribe)
                {
                    org.fetch_stone_until(until);
                }
            }
        }
        // A full project limit (walls, fences and homes waiting for builders) must not keep a
        // tribe from the craft and civic building it lacks: that one gets a slot of its own.
        if workers > 0
            && functional_slots > 0
            && available_projects == 0
            && start_lacking_craft_outside_limit(world, &lid, era, pop)
        {
            functional_slots -= 1;
        }
        // A town's fountain goes in the middle of its plaza from the classical age. It is cheap
        // (one stone), so it does not take a project slot.
        if workers > 0 && functional_slots > 0 {
            if let Some((fx, fy)) = super::town::town_fountain_site(world, &lid, era) {
                if start_building_at_valid_site(world, &lid, BuildingKind::Fountain, fx, fy) {
                    functional_slots -= 1;
                }
            }
        }
        if workers == 0 || available_projects == 0 {
            continue;
        }
        let builds_this_pass = if pop >= 40 {
            3
        } else if pop >= 20 {
            2
        } else {
            1
        };
        let mut failed_sites = FailedSites::default();
        let mut existing: HashSet<BuildingKind> = world
            .settlements()
            .buildings
            .iter()
            .filter(|b| !b.decorative && b.owner_lineage == Some(tribe))
            .map(|b| b.kind)
            .collect();
        // Held and reserved craft or civic buildings, standing or not: a
        // project under way already counts toward what the tribe has.
        let mut craft_held: HashMap<BuildingKind, usize> = HashMap::default();
        for b in world
            .settlements()
            .buildings
            .iter()
            .filter(|b| !b.decorative && !b.is_ruined() && b.owner_lineage == Some(tribe))
        {
            *craft_held.entry(b.kind).or_insert(0) += 1;
        }
        let agriculture = world
            .people()
            .iter()
            .any(|o| o.alive() && o.lineage_id() == tribe && o.knows("agriculture"));
        let needs = Needs::of(world, &lid, agriculture);
        // Set when a craft or civic project the tribe wants waits on stone it
        // does not hold. The lineage's people then fetch stone for the next pass.
        // A tribe waiting on stone for its next house fetches it too.
        let mut stone_short = home_waits_for_house(world, &lid, era)
            && lineage_stone(world, &lid) < u32::from(BuildingKind::House.construction_cost().stone);
        // A growing tribe is always a few homes short, so housing would take
        // every pass. After a home, the next pass goes to the craft or civic
        // building the tribe lacks, whenever it can pay for one.
        let newest_is_home = world
            .settlements()
            .buildings
            .iter()
            .filter(|b| !b.decorative && b.owner_lineage == Some(tribe))
            .max_by_key(|b| b.id)
            .is_some_and(|b| {
                matches!(
                    b.kind,
                    BuildingKind::Hut
                        | BuildingKind::House
                        | BuildingKind::Longhouse
                        | BuildingKind::TownHouse
                        | BuildingKind::Apartment
                )
            });
        for project_index in 0..builds_this_pass.min(available_projects) {
            if functional_slots == 0 {
                break;
            }
            let mut considered = existing.clone();
            let mut started = None;
            // A started market, temple or other craft and civic project is finished before
            // a new home is begun (see `civic_project_first`).
            let civic_first = civic_project_first(world, &lid);
            if project_index == 0 {
                // A tribe of six raises its workshop before its next home: craft
                // work needs one, and housing would otherwise always come first.
                if let Some(kind) = first_workshop_target(era, pop, &existing) {
                    if try_start_in_town(world, &lid, kind, &mut failed_sites) {
                        started = Some(kind);
                    }
                }
                let craft_turn = newest_is_home
                    && most_lacking_craft(era, pop, agriculture, &craft_held, &considered)
                        .is_some_and(|kind| construction_cost_available(world, &lid, kind));
                if let Some(kind) = housing_target(world, &lid, era, pop)
                    .filter(|_| started.is_none() && !craft_turn && !civic_first)
                {
                    // Move into a home a vanished tribe left before raising one.
                    if !super::vacancy::move_into_empty_home(world, &lid)
                        && try_start_in_town(world, &lid, kind, &mut failed_sites)
                    {
                        started = Some(kind);
                    }
                }
            }
            // A devout tribe honours the gods who answered it before anything else.
            if started.is_none() {
                if let Some(kind) = devout_target(world, &lid, era, pop, &considered) {
                    considered.insert(kind);
                    if super::vacancy::take_over_empty(world, &lid, kind)
                        || try_start_in_town(world, &lid, kind, &mut failed_sites)
                    {
                        started = Some(kind);
                    }
                }
            }
            if started.is_none() && project_index == 0 {
                for (index, kind) in super::town::role_targets(world, &lid, era, agriculture)
                    .into_iter()
                    .take(ROLE_TRIES)
                {
                    let town = world.settlements().towns[index].id;
                    if try_start_in_town_at(world, &lid, kind, Some(index), &mut failed_sites) {
                        world.count_role_building();
                        started = Some(kind);
                        break;
                    } else if let Some(r) = world
                        .settlements_mut()
                        .construction_queue
                        .iter_mut()
                        .find(|r| r.owner == tribe && r.kind == kind)
                    {
                        r.role_town = Some(town);
                        break;
                    }
                }
            }
            while started.is_none() {
                // The craft or civic building the tribe lacks most comes before
                // the rest of the wishlist; a project it cannot pay for yet
                // leaves the stone it needs on the lineage's wants.
                let craft = most_lacking_craft(era, pop, agriculture, &craft_held, &considered);
                let Some(kind) = craft.or_else(|| {
                    next_needed_building(era, pop, world.population_limit(), &considered, &needs)
                }) else {
                    break;
                };
                if civic_first && is_home_kind(kind) {
                    considered.insert(kind);
                    continue;
                }
                if craft == Some(kind)
                    && !construction_cost_available(world, &lid, kind)
                    && u32::from(project_cost(world, &lid, kind).stone) > lineage_stone(world, &lid)
                {
                    stone_short = true;
                }
                // Existing civic projects retain their era and population gates.
                considered.insert(kind);
                // A vanished tribe's empty hall nearby serves as well as a new one.
                if super::vacancy::take_over_empty(world, &lid, kind) {
                    started = Some(kind);
                    break;
                }
                if world.lineage_center(&lid) == (0, 0) {
                    break;
                }
                if try_start_in_town(world, &lid, kind, &mut failed_sites) {
                    started = Some(kind);
                    break;
                }
            }
            let Some(kind) = started else { break };
            existing.insert(kind);
            if CRAFT_CIVIC.iter().any(|need| need.kind == kind) {
                *craft_held.entry(kind).or_insert(0) += 1;
            }
            functional_slots -= 1;
        }
        if stone_short {
            let until = world.now() + BUILD_PASS_TICKS;
            for org in world
                .people_mut()
                .iter_mut()
                .filter(|org| org.alive() && org.lineage_id() == tribe)
            {
                org.fetch_stone_until(until);
            }
        }
    }
    cap_buildings(world);
}

/// Stone held across a lineage's living members, the pool construction draws on.
pub(crate) fn lineage_stone(world: &impl World, lineage: &str) -> u32 {
    world
        .people()
        .iter()
        .filter(|org| org.alive() && org.lineage_id() == lineage)
        .map(|org| u32::from(org.inv_stone()))
        .sum()
}

pub(crate) fn is_wonder(kind: BuildingKind) -> bool {
    use BuildingKind::*;
    matches!(
        kind,
        Cathedral | Castle | Pyramid | Ziggurat | Coliseum | University | Observatory | Stadium | Museum
    )
}

type OldRuin = (u64, u32, usize, Option<crate::intern::Sym>);

fn old_ruins(world: &impl World) -> Vec<OldRuin> {
    let now = world.now();
    world
        .settlements()
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(index, building)| {
            if !building.is_ruined() || is_wonder(building.kind) {
                return None;
            }
            let ruin_origin = building
                .ruined_at_tick
                .or(building.last_damage_tick)
                .unwrap_or(building.built_at_tick);
            let old_enough = now.saturating_sub(ruin_origin) >= RUIN_RETENTION_TICKS;
            let recently_repaired = building
                .last_repair_tick
                .is_some_and(|repair_tick| now.saturating_sub(repair_tick) <= REPAIR_GRACE_TICKS);
            (old_enough && !recently_repaired).then_some((
                ruin_origin,
                building.id,
                index,
                building.owner_lineage,
            ))
        })
        .collect()
}

pub(crate) fn fewer_abandoned_ruins_than(world: &impl World, need: usize) -> bool {
    let old_ruins = old_ruins(world);
    if old_ruins.len() < need {
        return true;
    }
    let mut owners: Vec<(crate::intern::Sym, usize)> = Vec::new();
    let mut ownerless = 0usize;
    for &(_, _, _, owner) in &old_ruins {
        match owner {
            None => ownerless += 1,
            Some(owner) => match owners.iter_mut().find(|(o, _)| *o == owner) {
                Some(entry) => entry.1 += 1,
                None => owners.push((owner, 1)),
            },
        }
    }
    if ownerless >= need {
        return false;
    }
    let mut left = old_ruins.len();
    let mut pending = owners
        .iter()
        .fold(0u64, |bits, (owner, _)| bits | owner.bloom_bit());
    for organism in world.people().iter().filter(|organism| organism.alive()) {
        if owners.is_empty() {
            break;
        }
        if pending & organism.lineage_id().bloom_bit() == 0 {
            continue;
        }
        if let Some(at) = owners
            .iter()
            .position(|(owner, _)| *owner == organism.lineage_id())
        {
            left -= owners.swap_remove(at).1;
            if left < need {
                return true;
            }
            pending = owners
                .iter()
                .fold(0u64, |bits, (owner, _)| bits | owner.bloom_bit());
        }
    }
    left < need
}

pub(crate) fn abandoned_ruin_candidates(world: &impl World) -> Vec<(u64, u32, usize)> {
    let old_ruins = old_ruins(world);
    if old_ruins.is_empty() {
        return Vec::new();
    }
    let mut owners: Vec<(crate::intern::Sym, bool)> = Vec::new();
    for &(_, _, _, owner) in &old_ruins {
        if let Some(owner) = owner {
            if !owners.iter().any(|&(o, _)| o == owner) {
                owners.push((owner, false));
            }
        }
    }
    let mut unseen = owners.len();
    let unseen_bits = |owners: &[(crate::intern::Sym, bool)]| {
        owners
            .iter()
            .filter(|(_, seen)| !seen)
            .fold(0u64, |bits, (owner, _)| bits | owner.bloom_bit())
    };
    let mut pending = unseen_bits(&owners);
    for organism in world.people().iter().filter(|organism| organism.alive()) {
        if unseen == 0 {
            break;
        }
        if pending & organism.lineage_id().bloom_bit() == 0 {
            continue;
        }
        if let Some(entry) = owners
            .iter_mut()
            .find(|(owner, seen)| !*seen && *owner == organism.lineage_id())
        {
            entry.1 = true;
            unseen -= 1;
            pending = unseen_bits(&owners);
        }
    }
    let mut candidates: Vec<(u64, u32, usize)> = old_ruins
        .into_iter()
        .filter(|&(_, _, _, owner)| {
            owner.is_none_or(|owner| owners.iter().any(|&(o, living)| o == owner && !living))
        })
        .map(|(origin, id, index, _)| (origin, id, index))
        .collect();
    candidates.sort_unstable();
    candidates
}

pub(crate) fn prune_abandoned_ruins(world: &mut impl World, limit: usize) -> usize {
    if limit == 0 {
        return 0;
    }
    let remove_indices: HashSet<usize> = abandoned_ruin_candidates(world)
        .into_iter()
        .take(limit)
        .map(|(_, _, index)| index)
        .collect();
    let initial_len = world.settlements().buildings.len();
    let mut index = 0usize;
    world.settlements_mut().buildings.retain(|_| {
        let keep = !remove_indices.contains(&index);
        index += 1;
        keep
    });
    let removed = initial_len.saturating_sub(world.settlements().buildings.len());
    if removed > 0 {
        world.settlements_mut().buildings_changed();
    }
    removed
}

pub(crate) fn cap_buildings(world: &mut impl World) {
    let capacity = building_capacity(world);
    let mut excess = world
        .settlements()
        .buildings
        .len()
        .saturating_sub(BUILDINGS_SOFT_CAP);
    if excess == 0 {
        return;
    }
    let initial_len = world.settlements().buildings.len();

    // Ambient props are disposable rendering detail. Functional buildings
    // and wonders represent civilization progress, so a busy old world must
    // never silently erase them just because newer scenery was scattered.
    world.settlements_mut().buildings.retain(|building| {
        if excess > 0 && building.decorative {
            excess -= 1;
            false
        } else {
            true
        }
    });
    let scenery_removed = initial_len.saturating_sub(world.settlements().buildings.len());
    if scenery_removed > 0 {
        world.settlements_mut().buildings_changed();
    }
    // Scenery yields first. Do not evict historic ruins to meet a lower scenery budget.
    excess = world
        .settlements()
        .buildings
        .len()
        .saturating_sub(BUILDINGS_SOFT_CAP.max(capacity));
    if excess > 0 {
        prune_abandoned_ruins(world, excess);
    }
}

pub(crate) fn tick_building_progress(world: &mut impl World) {
    world
        .settlements_mut()
        .construction_shift
        .retain(|_, (site, _)| site.is_some());
    dispatch_waiting(world);
    let previous = std::mem::take(&mut world.settlements_mut().construction_shift);
    let mut order: Vec<usize> = (0..world.settlements().buildings.len())
        .filter(|&i| {
            !world.settlements().buildings[i].is_complete() && !world.settlements().buildings[i].decorative
        })
        .collect();
    if order.is_empty() {
        send_surveyors(world);
        return;
    }
    order.sort_by_key(|&i| {
        let b = &world.settlements().buildings[i];
        (crew_rank(b.kind), b.occupants.is_empty(), i)
    });
    #[derive(Clone, Copy)]
    struct Worker {
        index: usize,
        x: f32,
        y: f32,
        effort: f32,
    }

    let mut completed: Vec<(String, BuildingKind, i32, i32)> = Vec::new();
    let mut approaches = Vec::new();
    let mut working = Vec::new();
    let building_changed = {
        let organisms = world.people();
        let mut by_lineage: HashMap<&str, Vec<Worker>> = HashMap::default();
        for (index, org) in organisms.iter().enumerate() {
            if !can_work_on_construction(org) {
                continue;
            }
            let skill = match org.specialty() {
                Some("builder" | "carpenter" | "mason" | "engineer") => 1.75,
                Some("smith" | "miner") => 1.30,
                _ => 1.0,
            };
            by_lineage
                .entry(org.lineage_id().as_str())
                .or_default()
                .push(Worker {
                    index,
                    x: org.x(),
                    y: org.y(),
                    effort: skill * (0.5 + org.energy().clamp(0.0, 1.0) * 0.5),
                });
        }

        let mut remaining = HashMap::default();
        for &i in &order {
            if let Some(owner) = world.settlements().buildings[i].owner_lineage {
                *remaining.entry(owner).or_insert(0usize) += 1;
            }
        }
        let mut assigned = HashSet::default();
        let mut building_changed = false;
        // Schools and laboratories get their crews first: handing hands out
        // in build order left the newest research project with no one while
        // older huts and wonders kept every worker, and a tribe without a lab
        // never learns anything past the Industrial age. Craft and civic
        // projects come next, so a market or temple is finished before the
        // walls and houses started after it take the workers.
        let now = world.now();
        for building_index in order {
            let stall_age = world.settlements().buildings[building_index]
                .owner_lineage
                .map(|owner| world.age(owner.as_str()));
            let (settlements, organisms, ground) = world.split();
            let building = &mut settlements.buildings[building_index];
            if building.is_complete() || building.decorative {
                continue;
            }
            building_changed |= !building.occupants.is_empty();
            building.occupants.clear();
            let Some(owner) = building.owner_lineage.as_deref() else {
                continue;
            };
            let Some(lineage_workers) = by_lineage.get(owner) else {
                continue;
            };
            let bx = building.x as f32;
            let by = building.y as f32;
            let mut nearby: Vec<(f32, Worker)> = lineage_workers
                .iter()
                .copied()
                .filter(|worker| !assigned.contains(&worker.index))
                .filter_map(|worker| {
                    let distance = (worker.x - bx).abs() + (worker.y - by).abs();
                    let (width, height) = building.footprint();
                    let on_site = (worker.x - worker.x.clamp(bx, bx + f32::from(width) - 1.0)).abs()
                        + (worker.y - worker.y.clamp(by, by + f32::from(height) - 1.0)).abs()
                        <= 3.0;
                    // The same reach is enforced before materials are charged,
                    // so a fallback site cannot create a permanently stalled
                    // project beyond every worker's travel range.
                    // Keep medical staff available when other hands can take the job.
                    let priority = match organisms[worker.index].specialty() {
                        Some("doctor" | "healer") => 30.0,
                        Some("builder" | "mason" | "carpenter" | "engineer") => -1.0,
                        _ => 0.0,
                    };
                    let retained = previous
                        .get(&organisms[worker.index].id())
                        .is_some_and(|(id, _)| *id == Some(building.id));
                    (distance <= CONSTRUCTION_WORKER_REACH).then_some((
                        distance / worker.effort + priority
                            - if on_site { 40.0 } else { 0.0 }
                            - if retained { 12.0 } else { 0.0 },
                        worker,
                    ))
                })
                .collect();
            nearby.sort_by(|(score_a, worker_a), (score_b, worker_b)| {
                score_a
                    .total_cmp(score_b)
                    .then_with(|| worker_a.index.cmp(&worker_b.index))
            });

            // Keep a hand available for each remaining site before giving
            // this one extra workers. Never send a crowd to scout an empty lot.
            let waiting = remaining.get_mut(owner).expect("counted project");
            *waiting -= 1;
            let crew_capacity = building
                .kind
                .construction_crew_capacity()
                .min(nearby.len().saturating_sub(*waiting).max(1));
            let crew: Vec<Worker> = nearby
                .into_iter()
                .take(crew_capacity)
                .map(|(_, worker)| worker)
                .collect();
            if crew.is_empty() {
                continue;
            }
            let mut effort = 0.0;
            for worker in &crew {
                let (width, height) = building.footprint();
                let distance = (worker.x - worker.x.clamp(bx, bx + f32::from(width) - 1.0)).abs()
                    + (worker.y - worker.y.clamp(by, by + f32::from(height) - 1.0)).abs();
                if distance > 3.0 {
                    let target = [
                        (building.x - 1, building.y),
                        (building.x, building.y - 1),
                        (building.x + i32::from(width), building.y),
                        (building.x, building.y + i32::from(height)),
                    ]
                    .into_iter()
                    .filter(|&(x, y)| ground.tile(x, y).walkable() && !ground.is_wet(x, y))
                    .min_by_key(|&(x, y)| (worker.x as i32 - x).abs() + (worker.y as i32 - y).abs());
                    if let Some(target) = target {
                        if effort == 0.0 {
                            assigned.insert(worker.index);
                            settlements
                                .construction_shift
                                .insert(organisms[worker.index].id(), (Some(building.id), target));
                            approaches.push((worker.index, target, building.kind));
                            break;
                        }
                    }
                    continue;
                }
                assigned.insert(worker.index);
                settlements.construction_shift.insert(
                    organisms[worker.index].id(),
                    (
                        Some(building.id),
                        (worker.x.round() as i32, worker.y.round() as i32),
                    ),
                );
                effort += worker.effort;
                working.push((worker.index, building.kind, building_index));
                building.occupants.push(organisms[worker.index].id().to_string());
            }
            if effort == 0.0 {
                continue;
            }
            // A stall market a lineage raised before the iron age takes the stall's labour.
            let stall = building.kind == BuildingKind::Market
                && stall_age.is_some_and(|age| age < BuildingKind::Market.unlocked_in());
            let labor = if stall {
                f32::from(STALL_MARKET_LABOR)
            } else {
                f32::from(building.kind.construction_cost().labor)
            };
            building.condition = (building.condition + effort / labor).min(1.0);
            building.last_work_tick = Some(now);
            building_changed = true;
            if building.is_complete() {
                settlements
                    .construction_shift
                    .retain(|_, (site, _)| *site != Some(building.id));
                building.built_at_tick = now;
                building.occupants.clear();
                completed.push((owner.to_string(), building.kind, building.x, building.y));
            }
        }
        building_changed
    };

    if building_changed {
        world.settlements_mut().buildings_changed();
    }
    let now = world.now();
    for (worker_index, target, kind) in approaches {
        let worker = &mut world.people_mut()[worker_index];
        if worker.destination() != Some(target) {
            worker.begin_journey(target, &format!("going to build a {}", kind.name()), now);
        }
    }
    for &(worker_index, kind, _) in &working {
        let worker = &mut world.people_mut()[worker_index];
        worker.set_energy((worker.energy() - 0.006).max(0.0));
        worker.set_thought(format!("building a {}", kind.name()));
    }
    // Building is learned on the site: each pass of work is practice, and the
    // crew watch one another, so a raw hand on a master's crew learns fast.
    for &(worker_index, _, site) in &working {
        let crew: Vec<usize> = working
            .iter()
            .filter(|&&(other, _, other_site)| other_site == site && other != worker_index)
            .map(|&(other, _, _)| other)
            .collect();
        world.practise_building(worker_index, &crew);
    }
    send_surveyors(world);
    for (lineage, kind, x, y) in completed {
        // Construction knowledge is earned only when the project becomes
        // operational. Share the canonical building discovery across the
        // owning lineage so an unfinished action cannot unlock technology and
        // the knowledge does not disappear with a single builder.
        for org in world
            .people_mut()
            .iter_mut()
            .filter(|org| org.alive() && org.lineage_id() == lineage)
        {
            org.discover(kind.name());
            for alias in kind.completion_discovery_aliases() {
                org.discover(alias);
            }
        }
        apply_completed_building_effect(world, kind, x, y);
        world.event("built", &lineage, &format!("completed a {}", kind.name()));
        if is_wonder(kind) {
            let lineage_name = world.tribe_name(&lineage, &lineage);
            world.headline(format!(
                "\u{1F3DB}\u{FE0F} The {} completed a {} — a wonder of their age.",
                lineage_name,
                kind.name()
            ));
        }
    }
}

/// Moves a tribe's unfinished projects that no worker can reach to a site near
/// the tribe's present centre. A project keeps the materials and labour it has.
/// Before this, a site its builders had walked away from kept counting against
/// the lineage's project limit, so a tribe whose projects were all stranded
/// could never start another one.
pub(crate) fn relocate_stalled_projects(world: &mut impl World, lineage: &str) {
    let (cx, cy) = super::town::main_town(world, lineage)
        .map(|t| (t.center[0], t.center[1]))
        .unwrap_or_else(|| world.lineage_center(lineage));
    if (cx, cy) == (0, 0) {
        return;
    }
    let Some(tribe) = crate::intern::Sym::existing(lineage) else {
        return;
    };
    let workers = hands_of(world, lineage);
    let stalled: Vec<usize> = world
        .settlements()
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            !b.decorative
                && !b.is_complete()
                && !is_palisade_piece(b.kind)
                && b.owner_lineage == Some(tribe)
                && !workers.iter().any(|&(x, y)| {
                    (x - b.x as f32).abs() + (y - b.y as f32).abs() <= CONSTRUCTION_WORKER_REACH
                })
        })
        .map(|(index, _)| index)
        .collect();
    for index in stalled {
        let kind = world.settlements().buildings[index].kind;
        let Some((x, y)) = find_construction_site(world, lineage, kind, cx, cy) else {
            continue;
        };
        let building = &mut world.settlements_mut().buildings[index];
        building.x = x;
        building.y = y;
        world.settlements_mut().buildings_changed();
    }
}

pub(crate) fn is_research_building(kind: BuildingKind) -> bool {
    use BuildingKind::*;
    matches!(
        kind,
        School | Library | Observatory | University | Datacenter | ResearchLab
    )
}

/// A craft or civic building (the kinds in `CRAFT_CIVIC`): a workshop, forge,
/// bakery, temple, market, guild hall or city hall.
pub(crate) fn is_civic_project(kind: BuildingKind) -> bool {
    CRAFT_CIVIC.iter().any(|need| need.kind == kind)
}

/// How long a started craft or civic project holds back the next home (three build passes).
/// After that the tribe builds homes again, so a project nobody can finish cannot stop housing.
pub(crate) const CIVIC_FIRST_TICKS: u64 = 3 * BUILD_PASS_TICKS;

/// True while a craft or civic project the lineage started is unfinished and no older than
/// `CIVIC_FIRST_TICKS`. Its builders come before the other sites, and the tribe starts no new home
/// meanwhile, so a market or temple is finished instead of waiting behind a row of houses.
pub(crate) fn civic_project_first(world: &impl World, lineage: &str) -> bool {
    let Some(tribe) = crate::intern::Sym::existing(lineage) else {
        return false;
    };
    world.settlements().buildings.iter().any(|b| {
        b.owner_lineage == Some(tribe)
            && !b.decorative
            && !b.is_ruined()
            && !b.is_complete()
            && is_civic_project(b.kind)
            && world.now().saturating_sub(b.built_at_tick) <= CIVIC_FIRST_TICKS
    })
}

/// The order builders are handed sites in: research buildings, then craft and civic projects,
/// then everything else, each group in build order.
pub(crate) fn crew_rank(kind: BuildingKind) -> u8 {
    if is_research_building(kind) {
        0
    } else if is_civic_project(kind)
        || matches!(
            kind,
            BuildingKind::Well | BuildingKind::Clinic | BuildingKind::Hospital
        )
    {
        1
    } else if is_home_kind(kind) {
        2
    } else {
        3
    }
}

#[cfg(test)]
#[path = "construction_palisade_tests.rs"]
mod palisade_tests;

#[cfg(test)]
#[path = "construction_shift_tests.rs"]
mod shift_tests;

#[cfg(test)]
#[path = "construction_more_tests.rs"]
mod more_tests;
