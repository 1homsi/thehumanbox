use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::math::DetMath;
use crate::sim::config::natural_lineage_limit;
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::targets::*;
pub(crate) use crate::sim::settlements::vacancy::is_home as is_home_kind;
use crate::sim::simulation::civ_tick::lineage_center;
use crate::sim::simulation::civ_tick::lineage_era;
use crate::sim::simulation::civ_tick::lineage_pop;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::war::Exchange;

pub(crate) const FUNCTIONAL_BUILDINGS_CAP: usize = 1600;

// Larger worlds need room for civic services alongside housing. Keep the
// hosted budget unchanged and never evict occupied homes after a population dip.
fn building_capacity(sim: &Simulation) -> usize {
    use crate::sim::config::DEFAULT_MAX_POPULATION;
    if sim.population_limit() <= DEFAULT_MAX_POPULATION || sim.organisms.len() <= DEFAULT_MAX_POPULATION {
        return FUNCTIONAL_BUILDINGS_CAP;
    }
    let living = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .count()
        .min(sim.population_limit());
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
    // lineage share. Era/discovery requirements remain unchanged.
    let lineage_capacity =
        natural_lineage_limit(population_limit).clamp(1, BASELINE_MAX_BUILDING_REQUIREMENT);
    // Preserve authored pacing wherever it is achievable. Only gates above
    // the expected lineage ceiling are lowered; proportional compression
    // would make classical cities appear in settlements of just 3 people.
    base.min(lineage_capacity)
}

pub(crate) fn construction_cost_available(sim: &Simulation, lineage: &str, kind: BuildingKind) -> bool {
    lineage_can_afford_construction(sim, lineage, kind)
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
    sim: &Simulation,
    lineage: &str,
    kind: BuildingKind,
) -> crate::sim::settlements::buildings::ConstructionCost {
    let cost = kind.construction_cost();
    if kind == BuildingKind::Market && lineage_era(sim, lineage) < BuildingKind::Market.era_unlock() {
        return crate::sim::settlements::buildings::ConstructionCost {
            wood: STALL_MARKET_WOOD,
            stone: STALL_MARKET_STONE,
            labor: STALL_MARKET_LABOR,
            ..cost
        };
    }
    cost
}

pub(crate) fn reserve_construction_cost(sim: &mut Simulation, lineage: &str, kind: BuildingKind) -> bool {
    if !construction_cost_available(sim, lineage, kind) {
        return false;
    }
    let cost = project_cost(sim, lineage, kind);

    let mut wood_left = u32::from(cost.wood);
    let mut stone_left = u32::from(cost.stone);
    let mut wealth_left = cost.wealth;
    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage)
    {
        let wood = wood_left.min(u32::from(org.inv_wood));
        org.inv_wood -= wood as u8;
        wood_left -= wood;

        let stone = stone_left.min(u32::from(org.inv_stone));
        org.inv_stone -= stone as u8;
        stone_left -= stone;

        let wealth = wealth_left.min(org.wealth);
        org.wealth -= wealth;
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
pub(crate) fn lineage_can_afford_construction(sim: &Simulation, lineage: &str, kind: BuildingKind) -> bool {
    let cost = project_cost(sim, lineage, kind);
    let tribe = crate::intern::Sym::existing(lineage);
    let (wood, stone, wealth) = sim
        .living()
        .map(|(_, org)| org)
        .filter(|org| Some(org.lineage_id) == tribe)
        .fold((0u32, 0u32, 0u64), |(wood, stone, wealth), org| {
            (
                wood + u32::from(org.inv_wood),
                stone + u32::from(org.inv_stone),
                wealth + u64::from(org.wealth),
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

pub(crate) fn construction_site_is_valid(sim: &Simulation, kind: BuildingKind, x: i32, y: i32) -> bool {
    let (width, height) = kind.footprint();
    construction_terrain_is_valid(sim, kind, x, y)
        && !sim.settlements.buildings.iter().any(|building| {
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
pub(crate) fn construction_terrain_is_valid(sim: &Simulation, kind: BuildingKind, x: i32, y: i32) -> bool {
    use crate::world::grid::{HEIGHT, WIDTH};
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
            || !valid_anchor(sim.grid.get(x, y))
            || !valid_anchor(sim.grid.get(x + i32::from(width) - 1, y))
        {
            return false;
        }
        let mut crosses_water = false;
        for tile_x in x + 1..x + i32::from(width) - 1 {
            match sim.grid.get(tile_x, y) {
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
                if matches!(
                    super::town::zone_of(kind),
                    super::town::Zone::Core | super::town::Zone::Civic
                ) && matches!(
                    sim.grid.get(tile_x, tile_y),
                    Tile::Rock | Tile::Mineral | Tile::Lava
                ) {
                    return false;
                }
                if matches!(
                    sim.grid.get(tile_x, tile_y),
                    Tile::Void | Tile::Water | Tile::Fire | Tile::Campfire | Tile::Hut | Tile::Flooded
                ) {
                    return false;
                }
            }
        }
        if !kind.has_water_for(&sim.grid, x, y) {
            return false;
        }
    }
    (y..y + i32::from(height)).all(|tile_y| {
        (x..x + i32::from(width)).all(|tile_x| {
            !crate::sim::transport::networks::way_blocks(kind, sim.grid.road_at(tile_x, tile_y))
        })
    })
}

pub(crate) fn apply_completed_building_effect(sim: &mut Simulation, kind: BuildingKind, x: i32, y: i32) {
    use crate::world::grid::{TrailKind, WorldGrid};
    use crate::world::tiles::Tile;

    match kind {
        BuildingKind::Well | BuildingKind::Fountain => {
            // Groundwater is a completed well's effect, not a free side
            // effect of selecting the action that opened its project. A
            // fountain's basin holds the same water in the middle of its plaza.
            sim.grid.set(x, y, Tile::Water);
            sim.grid.depth[WorldGrid::idx(x, y)] = 0.0;
        }
        BuildingKind::Bridge => {
            let (width, height) = kind.footprint();
            for tile_y in y..y + i32::from(height) {
                for tile_x in x..x + i32::from(width) {
                    if matches!(sim.grid.get(tile_x, tile_y), Tile::Water | Tile::Flooded) {
                        // Sand is walkable, nonflammable, and cannot regrow
                        // food. The Building entity supplies the bridge visual;
                        // the terrain conversion supplies actual traversal.
                        sim.grid.set(tile_x, tile_y, Tile::Sand);
                        sim.grid.fertility[WorldGrid::idx(tile_x, tile_y)] = 0.0;
                    }
                    // Depth is mutable independently of the tile enum. Keep
                    // the complete footprint traversable after hydrology or
                    // loading an older save regenerated its depth layer.
                    sim.grid.depth[WorldGrid::idx(tile_x, tile_y)] = 0.0;
                    sim.grid.leave_trail(tile_x, tile_y, TrailKind::Path, 5.0);
                }
            }
        }
        _ => {}
    }
}

/// Reasserts the terrain contract of completed infrastructure after mutable
/// hydrology has run or a save has been imported. Collect first so applying an
/// effect can mutably borrow the simulation without aliasing `buildings`.
pub(crate) fn reconcile_operational_infrastructure(sim: &mut Simulation) {
    let infrastructure: Vec<_> = sim
        .settlements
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
        apply_completed_building_effect(sim, kind, x, y);
    }
}

pub(crate) fn can_work_on_construction(org: &crate::organism::organism::Organism) -> bool {
    org.alive && org.age_stage() == AgeStage::Adult && org.energy > 0.20 && org.health > 0.25
}

pub(crate) fn construction_site_has_reachable_worker(
    sim: &Simulation,
    lineage: &str,
    x: i32,
    y: i32,
) -> bool {
    sim.organisms.iter().any(|org| {
        org.lineage_id == lineage
            && can_work_on_construction(org)
            && (org.x - x as f32).abs() + (org.y - y as f32).abs() <= CONSTRUCTION_WORKER_REACH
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
pub(crate) fn automatic_site_has_clearance(sim: &Simulation, kind: BuildingKind, x: i32, y: i32) -> bool {
    if clearance_exempt(kind) {
        return true;
    }
    if sim.flood_ground(kind, x, y) {
        return false;
    }
    let (w, h) = kind.footprint();
    !sim.settlements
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
struct SiteSearch<'a> {
    sim: &'a Simulation,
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

impl<'a> SiteSearch<'a> {
    fn new(
        sim: &'a Simulation,
        lineage: &str,
        kind: BuildingKind,
        preferred_x: i32,
        preferred_y: i32,
    ) -> Self {
        Self::around(sim, lineage, kind, preferred_x, preferred_y, SITE_WINDOW_MARGIN)
    }

    fn around(
        sim: &'a Simulation,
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
        let workers = hands_of(sim, lineage);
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
            sim,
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
                .sim
                .settlements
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
            for town in &self.sim.settlements.towns {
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
            return self.sim.settlements.buildings.iter().any(|building| {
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
                    super::town::town_reserved(self.sim, cx, cy)
                }
            })
        })
    }

    /// Whether the search would start this kind at (x, y).
    fn accepts(&self, x: i32, y: i32) -> bool {
        let (fx, fy) = (x as f32, y as f32);
        self.within_reach
            .is_some_and(|(left, top, right, bottom)| fx >= left && fx <= right && fy >= top && fy <= bottom)
            && construction_terrain_is_valid(self.sim, self.kind, x, y)
            && !self.touches_building(x, y, self.width, self.height)
            && !self.touches_reserved(x, y, self.width, self.height)
            && (clearance_exempt(self.kind)
                || !self.touches_building(x - 2, y - 3, self.width + 4, self.height + 6))
            && self.workers.iter().any(|&(worker_x, worker_y)| {
                (worker_x - x as f32).abs() + (worker_y - y as f32).abs() <= CONSTRUCTION_WORKER_REACH
            })
            && !self.sim.flood_ground(self.kind, x, y)
    }
}

fn hands_of(sim: &Simulation, lineage: &str) -> Vec<(f32, f32)> {
    let counted = HANDS.with_borrow(|hands| {
        hands.as_ref().map(|by_tribe| {
            crate::intern::Sym::existing(lineage)
                .and_then(|tribe| by_tribe.get(&tribe).cloned())
                .unwrap_or_default()
        })
    });
    counted.unwrap_or_else(|| {
        sim.organisms
            .iter()
            .filter(|org| org.lineage_id == lineage && can_work_on_construction(org))
            .map(|org| (org.x, org.y))
            .collect()
    })
}

pub(crate) fn find_construction_site(
    sim: &Simulation,
    lineage: &str,
    kind: BuildingKind,
    preferred_x: i32,
    preferred_y: i32,
) -> Option<(i32, i32)> {
    let search = SiteSearch::new(sim, lineage, kind, preferred_x, preferred_y);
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
    sim: &Simulation,
    lineage: &str,
    kind: BuildingKind,
    town: &super::town::Town,
) -> Option<(i32, i32)> {
    let (lo, hi) = super::town::zone_of(kind).ring()?;
    let (w, h) = kind.footprint();
    let (w, h) = (i32::from(w), i32::from(h));
    let [cx, cy] = town.center;
    let search = SiteSearch::around(sim, lineage, kind, cx, cy, hi + 4);
    // Anchor compatible trades along a common approach. Rotate by town so
    // settlements do not all put their homes on the same side of the plaza.
    use crate::sim::settlements::buildings::BuildingFunction::*;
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

fn jitter(sim: &Simulation) -> (i32, i32) {
    (
        (sim.settlements.next_building_id as i32 * 3) % 16 - 8,
        (sim.settlements.next_building_id as i32 * 5) % 14 - 7,
    )
}

pub(crate) fn try_start_in_town(
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    failed: &mut FailedSites,
) -> bool {
    let index = super::town::town_for(sim, lineage, kind);
    try_start_in_town_at(sim, lineage, kind, index, failed)
}

// A dense capital may no longer fit a hospital or airport. Give one other
// planned town a turn per building pass, retaining normal cost and worker checks.
fn try_another_district(
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    failed: &mut FailedSites,
) -> bool {
    if !construction_cost_available(sim, lineage, kind) {
        return false;
    }
    let preferred = super::town::town_for(sim, lineage, kind);
    let mut alternatives = sim
        .settlements
        .towns
        .iter()
        .enumerate()
        .filter(|(i, t)| Some(*i) != preferred && t.planned && t.lineage == lineage)
        .map(|(i, _)| i);
    let count = alternatives.clone().count();
    if count == 0 {
        return false;
    }
    let index = alternatives.nth((sim.tick_count / BUILD_PASS_TICKS % count as u64) as usize);
    try_start_in_town_at(sim, lineage, kind, index, failed)
}

pub(crate) fn try_start_in_town_at(
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    index: Option<usize>,
    failed: &mut FailedSites,
) -> bool {
    let Some(index) = index else {
        let (cx, cy) = lineage_center(sim, lineage);
        if (cx, cy) == (0, 0) {
            return false;
        }
        let (ox, oy) = jitter(sim);
        let (x, y) = if kind.needs_shore() {
            match super::town::shore_point(sim, kind, (cx, cy)) {
                Some(point) => point,
                None => return false,
            }
        } else {
            (cx + ox, cy + oy)
        };
        return try_start_building_with(sim, lineage, kind, x, y, failed);
    };
    let town = sim.settlements.towns[index].clone();
    let [cx, cy] = town.center;
    let zone = super::town::zone_of(kind);
    let started = if kind.needs_shore() {
        match super::town::shore_point(sim, kind, (cx, cy)) {
            Some((x, y)) => try_start_building_with(sim, lineage, kind, x, y, failed),
            None => false,
        }
    } else if zone == super::town::Zone::Free {
        let (ox, oy) = jitter(sim);
        try_start_building_with(sim, lineage, kind, cx + ox, cy + oy, failed)
    } else if zone == super::town::Zone::Civic && town.planned {
        super::town::civic_anchors_in(sim, lineage, kind, Some(index))
            .into_iter()
            .any(|(x, y)| try_start_building_with(sim, lineage, kind, x, y, failed))
    } else if !construction_cost_available(sim, lineage, kind) || failed.covers(kind, cx, cy) {
        false
    } else {
        let started = find_zone_site(sim, lineage, kind, &town)
            .is_some_and(|(x, y)| start_building_at_valid_site(sim, lineage, kind, x, y));
        if started {
            failed.0.clear();
        } else {
            failed.0.extend(FailedSites::key(kind, cx, cy));
        }
        started
    };
    if started {
        let id = sim.settlements.next_building_id.wrapping_sub(1);
        if let Some(b) = sim.settlements.buildings.iter_mut().rev().find(|b| b.id == id) {
            b.town = Some(town.id);
        }
    }
    started
}

pub(crate) fn construction_capped(sim: &Simulation) -> bool {
    let capacity = building_capacity(sim);
    let functional_count = sim
        .settlements
        .buildings
        .iter()
        .filter(|building| !building.decorative)
        .count();
    functional_count >= capacity && fewer_abandoned_ruins_than(sim, functional_count - capacity + 1)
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
fn lead_available(sim: &Simulation, owner: crate::intern::Sym, x: i32, y: i32) -> bool {
    let open = sim
        .settlements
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
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.lineage_id == owner && can_work_on_construction(o))
    {
        count += 1;
        near |= !sim.settlements.construction_shift.contains_key(&o.id)
            && (o.x - x as f32).abs() + (o.y - y as f32).abs() <= 3.0;
        if near && count > open {
            return true;
        }
    }
    false
}

fn dispatch_waiting(sim: &mut Simulation) {
    if sim.settlements.construction_queue.is_empty() {
        return;
    }
    let mut queue = std::mem::take(&mut sim.settlements.construction_queue);
    let mut dispatched = HashSet::default();
    queue.sort_by_key(|r| crew_rank(r.kind));
    for r in queue {
        // A different project or a player edit can claim the lot while the
        // crew travels. No debit, footprint or road until the first arrival.
        let (w, h) = r.kind.footprint();
        let reserved = r.kind != BuildingKind::Fountain
            && (r.y..r.y + i32::from(h))
                .any(|y| (r.x..r.x + i32::from(w)).any(|x| super::town::town_reserved(sim, x, y)));
        if reserved
            || !automatic_site_has_clearance(sim, r.kind, r.x, r.y)
            || !construction_site_is_valid(sim, r.kind, r.x, r.y)
            || !construction_cost_available(sim, r.owner.as_str(), r.kind)
        {
            continue;
        }
        if !dispatched.contains(&r.owner) && lead_available(sim, r.owner, r.x, r.y) {
            if start_building_at_valid_site(sim, r.owner.as_str(), r.kind, r.x, r.y) {
                dispatched.insert(r.owner);
                if let Some(id) = r.role_town {
                    sim.war.record(Exchange::RoleBuildings);
                    if let Some(b) = sim.settlements.buildings.iter_mut().next_back() {
                        b.town = Some(id);
                    }
                }
            }
            continue;
        }
        sim.settlements.construction_queue.push(r);
    }
}

#[cfg(test)]
pub(crate) fn arrive_at_planned_sites(sim: &mut Simulation) {
    // The isolated planner fixtures skip movement and labour between town passes.
    // Advance a different worker to each proposed lot before dispatch.
    for (o, r) in sim
        .organisms
        .iter_mut()
        .zip(sim.settlements.construction_queue.iter())
    {
        o.x = r.x as f32;
        o.y = r.y as f32;
    }
    for _ in 0..sim.settlements.construction_queue.len() {
        dispatch_waiting(sim);
    }
}

fn send_surveyors(sim: &mut Simulation) {
    for r in &sim.settlements.construction_queue {
        let Some(o) = sim
            .organisms
            .iter_mut()
            .filter(|o| {
                o.lineage_id == r.owner
                    && can_work_on_construction(o)
                    && !sim.settlements.construction_shift.contains_key(&o.id)
                    && o.directive_until <= sim.tick_count
                    && o.journey
                        .as_ref()
                        .is_none_or(|j| j.description.starts_with("going to build a "))
                    && (o.x - r.x as f32).abs() + (o.y - r.y as f32).abs() <= CONSTRUCTION_WORKER_REACH
            })
            .min_by_key(|o| (o.x as i32 - r.x).abs() + (o.y as i32 - r.y).abs())
        else {
            continue;
        };
        let target = (r.x, r.y);
        if !sim.grid.get(r.x, r.y).walkable() {
            continue;
        }
        if o.journey.as_ref().is_none_or(|j| j.target != target) {
            o.begin_journey(
                target,
                &format!("going to build a {}", r.kind.name()),
                sim.tick_count,
            );
        }
        // The pending survey has no building id. It expires next shift.
        sim.settlements.construction_shift.insert(o.id, (None, target));
    }
}

// Population can contract below the built footprint. At capacity a recovering
// town can recycle one of its own disused sites without growing the world.
fn redevelopment(sim: &Simulation, lineage: &str, kind: BuildingKind) -> Option<usize> {
    let owner = crate::intern::Sym::existing(lineage)?;
    let peak = *sim.tribes.recovery_ceiling.get(&owner)?;
    if !crate::sim::settlements::infrastructure::MILESTONES
        .iter()
        .any(|&(target, service)| target <= peak && service == kind)
        || sim
            .settlements
            .buildings
            .iter()
            .any(|b| b.owner_lineage == Some(owner) && !b.decorative && b.kind == kind && !b.is_ruined())
    {
        return None;
    }
    old_ruins(sim)
        .into_iter()
        .filter(|&(_, _, index, held)| {
            let b = &sim.settlements.buildings[index];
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
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    site_x: i32,
    site_y: i32,
) -> bool {
    let capacity = building_capacity(sim);
    let replace = if construction_capped(sim) {
        let Some(index) = redevelopment(sim, lineage, kind) else {
            return false;
        };
        Some(index)
    } else {
        None
    };
    if !construction_site_is_valid(sim, kind, site_x, site_y)
        || !construction_site_has_reachable_worker(sim, lineage, site_x, site_y)
        || !construction_cost_available(sim, lineage, kind)
    {
        return false;
    }
    if !is_palisade_piece(kind) && HANDS.with_borrow(Option::is_some) {
        let Some(owner) = crate::intern::Sym::existing(lineage) else {
            return false;
        };
        if !lead_available(sim, owner, site_x, site_y) {
            if !sim
                .settlements
                .construction_queue
                .iter()
                .any(|r| r.owner == owner && r.kind == kind)
            {
                sim.settlements.construction_queue.push(WorkRequest {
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
        if !reserve_construction_cost(sim, lineage, kind) {
            return false;
        }
        sim.settlements.buildings.remove(index);
    } else {
        let functional_count = sim
            .settlements
            .buildings
            .iter()
            .filter(|building| !building.decorative)
            .count();
        if functional_count >= capacity {
            prune_abandoned_ruins(sim, functional_count - capacity + 1);
        }
        if sim
            .settlements
            .buildings
            .iter()
            .filter(|building| !building.decorative)
            .count()
            >= capacity
        {
            return false;
        }
        if !reserve_construction_cost(sim, lineage, kind) {
            return false;
        }
    }
    let (site_width, site_height) = kind.footprint();
    sim.settlements.buildings.retain(|building| {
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
    let id = sim.settlements.next_building_id;
    sim.settlements.next_building_id += 1;
    let mut building = Building::new(
        id,
        kind,
        site_x,
        site_y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    building.town = super::town::parent_for(sim, lineage, site_x, site_y);
    sim.settlements.buildings.push(building);
    super::town::connect_frontage(sim, kind, site_x, site_y, lineage);
    sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    let cost = project_cost(sim, lineage, kind);
    push_event(
        &mut sim.events,
        sim.tick_count,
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
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    if !clearance_exempt(kind) {
        let Some(owner) = crate::intern::Sym::existing(lineage) else {
            return false;
        };
        let workers = sim
            .organisms
            .iter()
            .filter(|o| o.lineage_id == owner && can_work_on_construction(o))
            .count();
        let pending = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.owner_lineage == Some(owner)
                    && !b.decorative
                    && !b.is_complete()
                    && !is_palisade_piece(b.kind)
            })
            .count();
        if pending >= workers.div_ceil(6).clamp(1, 3) || !automatic_site_has_clearance(sim, kind, x, y) {
            return false;
        }
        let (w, h) = kind.footprint();
        if (y..y + i32::from(h)).any(|ty| {
            (x..x + i32::from(w)).any(|tx| {
                sim.settlements
                    .towns
                    .iter()
                    .any(|t| t.planned && t.reserves(tx, ty))
            })
        }) {
            return false;
        }
    }
    start_building_at_valid_site(sim, lineage, kind, x, y)
}

pub(crate) fn try_start_building(
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
) -> bool {
    try_start_building_with(sim, lineage, kind, x, y, &mut FailedSites::default())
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
    sim: &mut Simulation,
    lineage: &str,
    kind: BuildingKind,
    x: i32,
    y: i32,
    failed: &mut FailedSites,
) -> bool {
    // Starting rejects a project the lineage cannot pay for, and the search
    // does not mutate, so checking cost first is the same decision without
    // the scan.
    if !construction_cost_available(sim, lineage, kind) || failed.covers(kind, x, y) {
        return false;
    }
    let Some((site_x, site_y)) = find_construction_site(sim, lineage, kind, x, y) else {
        failed.0.extend(FailedSites::key(kind, x, y));
        return false;
    };
    let started = start_building_at_valid_site(sim, lineage, kind, site_x, site_y);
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
pub(crate) fn wants_manor(sim: &Simulation, lineage: &str, era: Era, population: usize) -> bool {
    if era < BuildingKind::Manor.era_unlock() || population < PEOPLE_PER_MANOR {
        return false;
    }
    let (wealth, people) = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
        .fold((0u64, 0u64), |(wealth, people), o| {
            (wealth + u64::from(o.wealth), people + 1)
        });
    if people == 0 || wealth < people * u64::from(MANOR_WEALTH_PER_PERSON) {
        return false;
    }
    // Manors standing or under way, so projects in progress count toward the limit.
    let manors = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| !b.decorative && !b.is_ruined() && b.kind == BuildingKind::Manor)
        .filter(|b| b.owner_lineage.as_deref() == Some(lineage))
        .count();
    manors * PEOPLE_PER_MANOR < population && construction_cost_available(sim, lineage, BuildingKind::Manor)
}

/// A clan too big for one roof: a tribe of the Iron age or later that is at least this many
/// beds short raises a longhouse for its kin rather than two more houses.
pub(crate) const LONGHOUSE_SHORTFALL: usize = 4;

/// True when a tribe is short of beds for a whole family and can pay for a longhouse, which
/// seats eight under one roof (see `BuildingKind::capacity`).
pub(crate) fn wants_longhouse(sim: &Simulation, lineage: &str, era: Era, population: usize) -> bool {
    era >= BuildingKind::Longhouse.era_unlock()
        && population
            >= crate::sim::settlements::vacancy::housing_capacity(sim, lineage) + LONGHOUSE_SHORTFALL
        && construction_cost_available(sim, lineage, BuildingKind::Longhouse)
}

pub(crate) fn housing_target(
    sim: &Simulation,
    lineage: &str,
    era: Era,
    population: usize,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    let tribe = crate::intern::Sym::existing(lineage);
    let capacity: usize = sim
        .settlements
        .buildings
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
    if wants_manor(sim, lineage, era, population) {
        return Some(Manor);
    }
    if wants_longhouse(sim, lineage, era, population) {
        return Some(Longhouse);
    }
    [Apartment, TownHouse, House, Hut]
        .into_iter()
        .find(|kind| era >= kind.era_unlock() && construction_cost_available(sim, lineage, *kind))
}

/// True when a tribe whose era has houses cannot yet pay for one, so the next
/// home it raises is a hut (two people) rather than a house (four). The stone
/// fetch then starts, so the house comes sooner.
pub(crate) fn home_waits_for_house(sim: &Simulation, lineage: &str, era: Era) -> bool {
    use BuildingKind::*;
    if era < House.era_unlock() {
        return false;
    }
    let other_home_affordable = [Apartment, TownHouse, House]
        .into_iter()
        .any(|kind| era >= kind.era_unlock() && construction_cost_available(sim, lineage, kind));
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
pub(crate) fn palisade_radius(sim: &Simulation, lineage: &str, cx: i32, cy: i32) -> f32 {
    let dist = |b: &Building| (((b.x - cx).pow(2) + (b.y - cy).pow(2)) as f32).sqrt();
    let owned = || {
        sim.settlements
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
pub(crate) fn raise_palisade(sim: &mut Simulation, lineage: &str) -> usize {
    let (cx, cy) = super::town::main_town(sim, lineage)
        .map(|t| (t.center[0], t.center[1]))
        .unwrap_or_else(|| lineage_center(sim, lineage));
    if (cx, cy) == (0, 0) {
        return 0;
    }
    let unfinished = sim
        .settlements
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
    let available = sim
        .organisms
        .iter()
        .filter(|o| {
            o.lineage_id == lineage
                && can_work_on_construction(o)
                && !sim.settlements.construction_shift.contains_key(&o.id)
        })
        .count();
    let budget = available
        .div_ceil(6)
        .min(PALISADE_ACTIVE_PIECES)
        .saturating_sub(unfinished);
    if budget == 0 {
        return 0;
    }
    let radius = palisade_radius(sim, lineage, cx, cy);
    let ring = palisade_ring(cx, cy, radius);
    let stone_walls = lineage_era(sim, lineage) >= BuildingKind::Wall.era_unlock();
    let mut started = 0;
    if stone_walls {
        started += raise_towers(sim, lineage, &ring, budget);
    }
    // Tiles a building covers, looked up once, so a tile a home already holds
    // costs a set lookup rather than a scan of every building.
    let mut covered: HashSet<(i32, i32)> = HashSet::default();
    for building in sim.settlements.buildings.iter().filter(|b| !b.decorative) {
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
        let on_road = stone_walls && sim.grid.road_at(x, y) != crate::world::grid::ROAD_NONE;
        let desired = if on_road {
            BuildingKind::Gate
        } else if stone_walls {
            BuildingKind::Wall
        } else {
            BuildingKind::Fence
        };
        // Only a finished fence is upgraded: an unfinished one keeps its labour until it stands.
        let fence = sim.settlements.buildings.iter().position(|b| {
            b.kind == BuildingKind::Fence
                && b.x == x
                && b.y == y
                && b.is_complete()
                && b.owner_lineage.as_deref() == Some(lineage)
        });
        if let Some(index) = fence {
            // An old fence becomes stone, once the tribe can pay for the piece.
            if desired != BuildingKind::Fence
                && construction_cost_available(sim, lineage, desired)
                && construction_site_has_reachable_worker(sim, lineage, x, y)
            {
                sim.settlements.buildings.remove(index);
                if start_building_at_valid_site(sim, lineage, desired, x, y) {
                    started += 1;
                }
            }
            continue;
        }
        if !covered.contains(&(x, y))
            && construction_site_is_valid(sim, desired, x, y)
            && start_building_at_valid_site(sim, lineage, desired, x, y)
        {
            started += 1;
        }
    }
    started
}

/// Gives a palisade piece's wood and stone back to the tribe's living members, for a piece
/// abandoned before it stood. Labour was never paid for, so only the materials return.
fn refund_palisade_piece(sim: &mut Simulation, lineage: &str, kind: BuildingKind) {
    let cost = project_cost(sim, lineage, kind);
    let mut wood_back = u32::from(cost.wood);
    let mut stone_back = u32::from(cost.stone);
    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage)
    {
        if wood_back == 0 && stone_back == 0 {
            break;
        }
        let wood = wood_back.min(u32::from(u8::MAX - org.inv_wood));
        org.inv_wood += wood as u8;
        wood_back -= wood;
        let stone = stone_back.min(u32::from(u8::MAX - org.inv_stone));
        org.inv_stone += stone as u8;
        stone_back -= stone;
    }
}

/// Abandons palisade pieces, of every tribe, that stood unfinished for `PALISADE_STALL_TICKS`,
/// refunding their materials. A piece no builder reached would otherwise hold one of its tribe's
/// few palisade slots for ever.
fn abandon_stalled_palisade(sim: &mut Simulation) {
    let now = sim.tick_count;
    let stalled: Vec<(usize, String, BuildingKind)> = sim
        .settlements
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
        refund_palisade_piece(sim, lineage, *kind);
        sim.settlements.buildings.remove(*index);
    }
    if !stalled.is_empty() {
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
}

/// Starts a palisade's towers, one at each cardinal point of the ring that has
/// no tower near it, and returns how many it started. A tower is two tiles
/// square, so the fences, walls and gates its footprint holds give way to it
/// once the tribe can pay for the tower.
fn raise_towers(sim: &mut Simulation, lineage: &str, ring: &[(i32, i32)], budget: usize) -> usize {
    let standing = sim
        .settlements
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
                (0..i32::from(tower_h)).all(|dy| {
                    (0..i32::from(tower_w))
                        .all(|dx| sim.grid.road_at(x + dx, y + dy) == crate::world::grid::ROAD_NONE)
                })
            })
            .unwrap_or(ring[base]);
        let towered = sim.settlements.buildings.iter().any(|b| {
            b.kind == BuildingKind::Tower
                && b.owner_lineage.as_deref() == Some(lineage)
                && (b.x - x).abs() <= 3
                && (b.y - y).abs() <= 3
        });
        if towered
            || !construction_cost_available(sim, lineage, BuildingKind::Tower)
            || !construction_site_has_reachable_worker(sim, lineage, x, y)
        {
            continue;
        }
        let (width, height) = BuildingKind::Tower.footprint();
        let blockers: Vec<usize> = sim
            .settlements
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
            sim.settlements.buildings[i].condition > 0.0 && !sim.settlements.buildings[i].is_complete()
        }) {
            continue;
        }
        for &index in blockers.iter().rev() {
            let piece = sim.settlements.buildings[index].kind;
            if !sim.settlements.buildings[index].is_complete() {
                refund_palisade_piece(sim, lineage, piece);
            }
            sim.settlements.buildings.remove(index);
        }
        if start_building_at_valid_site(sim, lineage, BuildingKind::Tower, x, y) {
            started += 1;
        }
    }
    started
}

/// Starts the craft or civic building a tribe lacks most, outside the project limit, when the
/// limit is full of other sites. Only when no craft or civic project of the tribe is already
/// waiting (see `civic_project_first`), so the slot is not stacked. Returns true if one started.
fn start_lacking_craft_outside_limit(sim: &mut Simulation, lineage: &str, era: Era, pop: usize) -> bool {
    if civic_project_first(sim, lineage) {
        return false;
    }
    let tribe = crate::intern::Sym::existing(lineage);
    let agriculture = sim
        .organisms
        .iter()
        .any(|o| o.alive && Some(o.lineage_id) == tribe && o.knowledge.discoveries().contains("agriculture"));
    let mut craft_held: HashMap<BuildingKind, usize> = HashMap::default();
    for b in sim
        .settlements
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
        if kind == BuildingKind::Market || !construction_cost_available(sim, lineage, kind) {
            continue;
        }
        // On the town's plaza corners only: a craft raised at the tribe's centre pulls its people
        // into one knot, and a town without a plaza has no corner to give it.
        for (cx, cy) in super::town::civic_anchors(sim, lineage, kind) {
            if try_start_building_with(sim, lineage, kind, cx, cy, &mut FailedSites::default()) {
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
pub(crate) fn at_war(sim: &Simulation, lineage: &str) -> bool {
    sim.war.battles().iter().any(|battle| {
        let last_fought = battle.ended_tick.unwrap_or(sim.tick_count);
        last_fought + WAR_MEMORY_TICKS >= sim.tick_count
            && (battle.attackers.iter().any(|l| l == lineage)
                || battle.defenders.iter().any(|l| l == lineage))
    })
}

type Hands = HashMap<crate::intern::Sym, Vec<(f32, f32)>>;

thread_local! {
    static HANDS: std::cell::RefCell<Option<Hands>> = const { std::cell::RefCell::new(None) };
}

/// A stalled job returns unused materials after three planning passes. A
/// market may have been commissioned before the owner's era changed, so
/// never refund more than the cheaper stall. Wages already paid stay spent.
fn clear_abandoned_sites(sim: &mut Simulation) {
    let now = sim.tick_count;
    let mut refunds = Vec::new();
    sim.settlements.buildings.retain(|b| {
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
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    for (owner, id, mut wood, mut stone) in refunds {
        sim.settlements
            .construction_shift
            .retain(|_, (site, _)| *site != Some(id));
        for o in sim
            .organisms
            .iter_mut()
            .filter(|o| o.alive && o.lineage_id == owner)
        {
            let w = wood.min(u32::from(u8::MAX - o.inv_wood));
            let s = stone.min(u32::from(u8::MAX - o.inv_stone));
            o.inv_wood += w as u8;
            o.inv_stone += s as u8;
            wood -= w;
            stone -= s;
            if wood + stone == 0 {
                break;
            }
        }
    }
}

pub(crate) fn tick_buildings_construct(sim: &mut Simulation) {
    sim.settlements.construction_queue.clear();
    clear_abandoned_sites(sim);
    let mut hands = Hands::default();
    for org in sim.organisms.iter().filter(|org| can_work_on_construction(org)) {
        hands.entry(org.lineage_id).or_default().push((org.x, org.y));
    }
    HANDS.set(Some(hands));
    crate::sim::settlements::vacancy::with_one_census(sim, construct_buildings);
    HANDS.set(None);
}

fn construct_buildings(sim: &mut Simulation) {
    let capacity = building_capacity(sim);
    super::town::tick_towns(sim);
    abandon_stalled_palisade(sim);
    let functional_count = sim
        .settlements
        .buildings
        .iter()
        .filter(|building| !building.decorative)
        .count();
    let mut functional_slots = capacity.saturating_sub(functional_count);
    if functional_slots == 0 {
        let needed = functional_count - capacity + 1;
        if !fewer_abandoned_ruins_than(sim, needed) {
            // Reserve one logical slot. The selected project will perform the
            // actual eviction only after its site, worker, and pooled cost all
            // pass non-mutating validation.
            functional_slots = 1;
        }
    }
    if functional_slots == 0 {
        // No general building budget. Only attempt a one-for-one replacement.
        let mut owners: Vec<_> = sim.tribes.recovery_ceiling.keys().copied().collect();
        owners.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        for owner in owners {
            let lid = owner.as_str();
            let era = lineage_era(sim, lid);
            if lineage_pop(sim, lid) < 3 {
                continue;
            }
            for &(target, kind) in crate::sim::settlements::infrastructure::MILESTONES {
                if target > era.advance().unwrap_or(era) {
                    break;
                }
                if era < kind.era_unlock() || redevelopment(sim, lid, kind).is_none() {
                    continue;
                }
                let mut failed = FailedSites::default();
                if try_start_in_town(sim, lid, kind, &mut failed)
                    || try_another_district(sim, lid, kind, &mut failed)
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
    let mut alive_lineages: Vec<String> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.lineage_id.to_string())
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
        let era = lineage_era(sim, &lid);
        let pop = lineage_pop(sim, &lid);
        if pop < 3 {
            continue;
        }
        // A tribe at war raises its palisade before anything else, outside the
        // project limit: fences are cheap and a battle's defence bonus counts them.
        if functional_slots > 0 && at_war(sim, &lid) {
            functional_slots = functional_slots.saturating_sub(raise_palisade(sim, &lid));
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
        relocate_stalled_projects(sim, &lid);
        // Palisade pieces have their own small batch (PALISADE_ACTIVE_PIECES), so an unfinished
        // wall does not use up a project slot and stop the tribe's homes and workshops.
        let pending = sim
            .settlements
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
            let owned: HashSet<BuildingKind> = sim
                .settlements
                .buildings
                .iter()
                .filter(|b| !b.decorative && !b.is_ruined() && b.owner_lineage == Some(tribe))
                .map(|b| b.kind)
                .collect();
            let milestone = crate::sim::settlements::infrastructure::MILESTONES
                .iter()
                .find(|&&(target, kind)| {
                    target <= era.advance().unwrap_or(era)
                        && era >= kind.era_unlock()
                        && !owned.contains(&kind)
                })
                .map(|&(_, kind)| kind);
            if let Some(kind) = milestone {
                if lineage_stone(sim, &lid) < u32::from(project_cost(sim, &lid, kind).stone) {
                    for o in sim
                        .organisms
                        .iter_mut()
                        .filter(|o| o.alive && o.lineage_id == tribe)
                    {
                        o.fetch_stone_until = sim.tick_count + BUILD_PASS_TICKS;
                    }
                }
            }
            if let Some(kind) =
                milestone.or_else(|| research_target(era, pop, sim.population_limit(), &owned))
            {
                let mut failed_sites = FailedSites::default();
                if crate::sim::settlements::vacancy::take_over_empty(sim, &lid, kind)
                    || try_start_in_town(sim, &lid, kind, &mut failed_sites)
                    || (milestone.is_some() && try_another_district(sim, &lid, kind, &mut failed_sites))
                {
                    functional_slots -= 1;
                    continue;
                }
            }
        }
        // A town's market goes ahead of the project queue, so a town busy with homes
        // still raises the market on its plaza. Its people fetch the stone while they wait.
        if super::town::town_market_wanted(sim, &lid, era, pop) {
            if workers > 0 && functional_slots > 0 && super::town::town_market_due(sim, &lid, era, pop) {
                let anchors = super::town::civic_anchors(sim, &lid, BuildingKind::Market);
                for (cx, cy) in anchors {
                    if try_start_building_with(
                        sim,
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
            if lineage_stone(sim, &lid) < u32::from(project_cost(sim, &lid, BuildingKind::Market).stone) {
                let until = sim.tick_count + BUILD_PASS_TICKS;
                for org in sim
                    .organisms
                    .iter_mut()
                    .filter(|org| org.alive && org.lineage_id == tribe)
                {
                    org.fetch_stone_until = until;
                }
            }
        }
        // A full project limit (walls, fences and homes waiting for builders) must not keep a
        // tribe from the craft and civic building it lacks: that one gets a slot of its own.
        if workers > 0
            && functional_slots > 0
            && available_projects == 0
            && start_lacking_craft_outside_limit(sim, &lid, era, pop)
        {
            functional_slots -= 1;
        }
        // A town's fountain goes in the middle of its plaza from the classical age. It is cheap
        // (one stone), so it does not take a project slot.
        if workers > 0 && functional_slots > 0 {
            if let Some((fx, fy)) = super::town::town_fountain_site(sim, &lid, era) {
                if start_building_at_valid_site(sim, &lid, BuildingKind::Fountain, fx, fy) {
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
        let mut existing: HashSet<BuildingKind> = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| !b.decorative && b.owner_lineage == Some(tribe))
            .map(|b| b.kind)
            .collect();
        // Held and reserved craft or civic buildings, standing or not: a
        // project under way already counts toward what the tribe has.
        let mut craft_held: HashMap<BuildingKind, usize> = HashMap::default();
        for b in sim
            .settlements
            .buildings
            .iter()
            .filter(|b| !b.decorative && !b.is_ruined() && b.owner_lineage == Some(tribe))
        {
            *craft_held.entry(b.kind).or_insert(0) += 1;
        }
        let agriculture = sim
            .organisms
            .iter()
            .any(|o| o.alive && o.lineage_id == tribe && o.knowledge.discoveries().contains("agriculture"));
        let needs = Needs::of(sim, &lid, agriculture);
        // Set when a craft or civic project the tribe wants waits on stone it
        // does not hold. The lineage's people then fetch stone for the next pass.
        // A tribe waiting on stone for its next house fetches it too.
        let mut stone_short = home_waits_for_house(sim, &lid, era)
            && lineage_stone(sim, &lid) < u32::from(BuildingKind::House.construction_cost().stone);
        // A growing tribe is always a few homes short, so housing would take
        // every pass. After a home, the next pass goes to the craft or civic
        // building the tribe lacks, whenever it can pay for one.
        let newest_is_home = sim
            .settlements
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
            let civic_first = civic_project_first(sim, &lid);
            if project_index == 0 {
                // A tribe of six raises its workshop before its next home: craft
                // work needs one, and housing would otherwise always come first.
                if let Some(kind) = first_workshop_target(era, pop, &existing) {
                    if try_start_in_town(sim, &lid, kind, &mut failed_sites) {
                        started = Some(kind);
                    }
                }
                let craft_turn = newest_is_home
                    && most_lacking_craft(era, pop, agriculture, &craft_held, &considered)
                        .is_some_and(|kind| construction_cost_available(sim, &lid, kind));
                if let Some(kind) = housing_target(sim, &lid, era, pop)
                    .filter(|_| started.is_none() && !craft_turn && !civic_first)
                {
                    // Move into a home a vanished tribe left before raising one.
                    if !crate::sim::settlements::vacancy::move_into_empty_home(sim, &lid)
                        && try_start_in_town(sim, &lid, kind, &mut failed_sites)
                    {
                        started = Some(kind);
                    }
                }
            }
            // A devout tribe honours the gods who answered it before anything else.
            if started.is_none() {
                if let Some(kind) = devout_target(sim, &lid, era, pop, &considered) {
                    considered.insert(kind);
                    if crate::sim::settlements::vacancy::take_over_empty(sim, &lid, kind)
                        || try_start_in_town(sim, &lid, kind, &mut failed_sites)
                    {
                        started = Some(kind);
                    }
                }
            }
            if started.is_none() && project_index == 0 {
                for (index, kind) in super::town::role_targets(sim, &lid, era, agriculture)
                    .into_iter()
                    .take(ROLE_TRIES)
                {
                    if try_start_in_town_at(sim, &lid, kind, Some(index), &mut failed_sites) {
                        sim.war.record(Exchange::RoleBuildings);
                        started = Some(kind);
                        break;
                    } else if let Some(r) = sim
                        .settlements
                        .construction_queue
                        .iter_mut()
                        .find(|r| r.owner == tribe && r.kind == kind)
                    {
                        r.role_town = Some(sim.settlements.towns[index].id);
                        break;
                    }
                }
            }
            while started.is_none() {
                // The craft or civic building the tribe lacks most comes before
                // the rest of the wishlist; a project it cannot pay for yet
                // leaves the stone it needs on the lineage's wants.
                let craft = most_lacking_craft(era, pop, agriculture, &craft_held, &considered);
                let Some(kind) = craft
                    .or_else(|| next_needed_building(era, pop, sim.population_limit(), &considered, &needs))
                else {
                    break;
                };
                if civic_first && is_home_kind(kind) {
                    considered.insert(kind);
                    continue;
                }
                if craft == Some(kind)
                    && !construction_cost_available(sim, &lid, kind)
                    && u32::from(project_cost(sim, &lid, kind).stone) > lineage_stone(sim, &lid)
                {
                    stone_short = true;
                }
                // Existing civic projects retain their era and population gates.
                considered.insert(kind);
                // A vanished tribe's empty hall nearby serves as well as a new one.
                if crate::sim::settlements::vacancy::take_over_empty(sim, &lid, kind) {
                    started = Some(kind);
                    break;
                }
                if lineage_center(sim, &lid) == (0, 0) {
                    break;
                }
                if try_start_in_town(sim, &lid, kind, &mut failed_sites) {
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
            let until = sim.tick_count + BUILD_PASS_TICKS;
            for org in sim
                .organisms
                .iter_mut()
                .filter(|org| org.alive && org.lineage_id == tribe)
            {
                org.fetch_stone_until = until;
            }
        }
    }
    cap_buildings(sim);
}

/// Stone held across a lineage's living members, the pool construction draws on.
pub(crate) fn lineage_stone(sim: &Simulation, lineage: &str) -> u32 {
    sim.organisms
        .iter()
        .filter(|org| org.alive && org.lineage_id == lineage)
        .map(|org| u32::from(org.inv_stone))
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

fn old_ruins(sim: &Simulation) -> Vec<OldRuin> {
    let now = sim.tick_count;
    sim.settlements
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

pub(crate) fn fewer_abandoned_ruins_than(sim: &Simulation, need: usize) -> bool {
    let old_ruins = old_ruins(sim);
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
    for organism in sim.organisms.iter().filter(|organism| organism.alive) {
        if owners.is_empty() {
            break;
        }
        if pending & organism.lineage_id.bloom_bit() == 0 {
            continue;
        }
        if let Some(at) = owners.iter().position(|(owner, _)| *owner == organism.lineage_id) {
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

pub(crate) fn abandoned_ruin_candidates(sim: &Simulation) -> Vec<(u64, u32, usize)> {
    let old_ruins = old_ruins(sim);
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
    for organism in sim.organisms.iter().filter(|organism| organism.alive) {
        if unseen == 0 {
            break;
        }
        if pending & organism.lineage_id.bloom_bit() == 0 {
            continue;
        }
        if let Some(entry) = owners
            .iter_mut()
            .find(|(owner, seen)| !*seen && *owner == organism.lineage_id)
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

pub(crate) fn prune_abandoned_ruins(sim: &mut Simulation, limit: usize) -> usize {
    if limit == 0 {
        return 0;
    }
    let remove_indices: HashSet<usize> = abandoned_ruin_candidates(sim)
        .into_iter()
        .take(limit)
        .map(|(_, _, index)| index)
        .collect();
    let initial_len = sim.settlements.buildings.len();
    let mut index = 0usize;
    sim.settlements.buildings.retain(|_| {
        let keep = !remove_indices.contains(&index);
        index += 1;
        keep
    });
    let removed = initial_len.saturating_sub(sim.settlements.buildings.len());
    if removed > 0 {
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    removed
}

pub(crate) fn cap_buildings(sim: &mut Simulation) {
    let capacity = building_capacity(sim);
    let mut excess = sim.settlements.buildings.len().saturating_sub(BUILDINGS_SOFT_CAP);
    if excess == 0 {
        return;
    }
    let initial_len = sim.settlements.buildings.len();

    // Ambient props are disposable rendering detail. Functional buildings
    // and wonders represent civilization progress, so a busy old world must
    // never silently erase them just because newer scenery was scattered.
    sim.settlements.buildings.retain(|building| {
        if excess > 0 && building.decorative {
            excess -= 1;
            false
        } else {
            true
        }
    });
    let scenery_removed = initial_len.saturating_sub(sim.settlements.buildings.len());
    if scenery_removed > 0 {
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    // Scenery yields first. Do not evict historic ruins to meet a lower scenery budget.
    excess = sim
        .settlements
        .buildings
        .len()
        .saturating_sub(BUILDINGS_SOFT_CAP.max(capacity));
    if excess > 0 {
        prune_abandoned_ruins(sim, excess);
    }
}

pub(crate) fn tick_building_progress(sim: &mut Simulation) {
    sim.settlements
        .construction_shift
        .retain(|_, (site, _)| site.is_some());
    dispatch_waiting(sim);
    let previous = std::mem::take(&mut sim.settlements.construction_shift);
    let mut order: Vec<usize> = (0..sim.settlements.buildings.len())
        .filter(|&i| !sim.settlements.buildings[i].is_complete() && !sim.settlements.buildings[i].decorative)
        .collect();
    if order.is_empty() {
        send_surveyors(sim);
        return;
    }
    order.sort_by_key(|&i| {
        let b = &sim.settlements.buildings[i];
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
        let organisms = &sim.organisms;
        let mut by_lineage: HashMap<&str, Vec<Worker>> = HashMap::default();
        for (index, org) in organisms.iter().enumerate() {
            if !can_work_on_construction(org) {
                continue;
            }
            let skill = match org.specialty.as_deref() {
                Some("builder" | "carpenter" | "mason" | "engineer") => 1.75,
                Some("smith" | "miner") => 1.30,
                _ => 1.0,
            };
            by_lineage
                .entry(org.lineage_id.as_str())
                .or_default()
                .push(Worker {
                    index,
                    x: org.x,
                    y: org.y,
                    effort: skill * (0.5 + org.energy.clamp(0.0, 1.0) * 0.5),
                });
        }

        let mut remaining = HashMap::default();
        for &i in &order {
            if let Some(owner) = sim.settlements.buildings[i].owner_lineage {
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
        for building_index in order {
            let building = &mut sim.settlements.buildings[building_index];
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
                    let priority = match organisms[worker.index].specialty.as_deref() {
                        Some("doctor" | "healer") => 30.0,
                        Some("builder" | "mason" | "carpenter" | "engineer") => -1.0,
                        _ => 0.0,
                    };
                    let retained = previous
                        .get(&organisms[worker.index].id)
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
                    .filter(|&(x, y)| {
                        sim.grid.get(x, y).walkable() && !sim.grid.is_wet(sim.grid.get(x, y), x, y)
                    })
                    .min_by_key(|&(x, y)| (worker.x as i32 - x).abs() + (worker.y as i32 - y).abs());
                    if let Some(target) = target {
                        if effort == 0.0 {
                            assigned.insert(worker.index);
                            sim.settlements
                                .construction_shift
                                .insert(organisms[worker.index].id, (Some(building.id), target));
                            approaches.push((worker.index, target, building.kind));
                            break;
                        }
                    }
                    continue;
                }
                assigned.insert(worker.index);
                sim.settlements.construction_shift.insert(
                    organisms[worker.index].id,
                    (
                        Some(building.id),
                        (worker.x.round() as i32, worker.y.round() as i32),
                    ),
                );
                effort += worker.effort;
                working.push((worker.index, building.kind, building_index));
                building.occupants.push(organisms[worker.index].id.to_string());
            }
            if effort == 0.0 {
                continue;
            }
            // A stall market a lineage raised before the iron age takes the stall's labour.
            let stall = building.kind == BuildingKind::Market
                && sim
                    .tribes
                    .lineage_eras
                    .get(owner)
                    .copied()
                    .unwrap_or(Era::PreStone)
                    < BuildingKind::Market.era_unlock();
            let labor = if stall {
                f32::from(STALL_MARKET_LABOR)
            } else {
                f32::from(building.kind.construction_cost().labor)
            };
            building.condition = (building.condition + effort / labor).min(1.0);
            building.last_work_tick = Some(sim.tick_count);
            building_changed = true;
            if building.is_complete() {
                sim.settlements
                    .construction_shift
                    .retain(|_, (site, _)| *site != Some(building.id));
                building.built_at_tick = sim.tick_count;
                building.occupants.clear();
                completed.push((owner.to_string(), building.kind, building.x, building.y));
            }
        }
        building_changed
    };

    if building_changed {
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }
    for (worker_index, target, kind) in approaches {
        let worker = &mut sim.organisms[worker_index];
        if worker.journey.as_ref().is_none_or(|j| j.target != target) {
            worker.begin_journey(
                target,
                &format!("going to build a {}", kind.name()),
                sim.tick_count,
            );
        }
    }
    for &(worker_index, kind, _) in &working {
        let worker = &mut sim.organisms[worker_index];
        worker.energy = (worker.energy - 0.006).max(0.0);
        worker.thought = format!("building a {}", kind.name());
    }
    // Building is learned on the site: each pass of work is practice, and the
    // crew watch one another, so a raw hand on a master's crew learns fast.
    for &(worker_index, _, site) in &working {
        let crew: Vec<usize> = working
            .iter()
            .filter(|&&(other, _, other_site)| other_site == site && other != worker_index)
            .map(|&(other, _, _)| other)
            .collect();
        sim.practise_skill(
            worker_index,
            crate::organism::skills::Skill::Building,
            true,
            &crew,
        );
    }
    send_surveyors(sim);
    for (lineage, kind, x, y) in completed {
        // Construction knowledge is earned only when the project becomes
        // operational. Share the canonical building discovery across the
        // owning lineage so an unfinished action cannot unlock technology and
        // the knowledge does not disappear with a single builder.
        for org in sim
            .organisms
            .iter_mut()
            .filter(|org| org.alive && org.lineage_id == lineage)
        {
            org.discover(kind.name());
            for alias in kind.completion_discovery_aliases() {
                org.discover(alias);
            }
        }
        apply_completed_building_effect(sim, kind, x, y);
        push_event(
            &mut sim.events,
            sim.tick_count,
            "built",
            &lineage,
            &format!("completed a {}", kind.name()),
        );
        if is_wonder(kind) {
            let lineage_name = sim.tribes.lineage_names.get(&lineage).cloned().unwrap_or(lineage);
            sim.add_headline((
                sim.tick_count,
                format!(
                    "\u{1F3DB}\u{FE0F} The {} completed a {} — a wonder of their age.",
                    lineage_name,
                    kind.name()
                ),
            ));
        }
    }
}

/// Moves a tribe's unfinished projects that no worker can reach to a site near
/// the tribe's present centre. A project keeps the materials and labour it has.
/// Before this, a site its builders had walked away from kept counting against
/// the lineage's project limit, so a tribe whose projects were all stranded
/// could never start another one.
pub(crate) fn relocate_stalled_projects(sim: &mut Simulation, lineage: &str) {
    let (cx, cy) = super::town::main_town(sim, lineage)
        .map(|t| (t.center[0], t.center[1]))
        .unwrap_or_else(|| lineage_center(sim, lineage));
    if (cx, cy) == (0, 0) {
        return;
    }
    let Some(tribe) = crate::intern::Sym::existing(lineage) else {
        return;
    };
    let workers = hands_of(sim, lineage);
    let stalled: Vec<usize> = sim
        .settlements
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
        let kind = sim.settlements.buildings[index].kind;
        let Some((x, y)) = find_construction_site(sim, lineage, kind, cx, cy) else {
            continue;
        };
        let building = &mut sim.settlements.buildings[index];
        building.x = x;
        building.y = y;
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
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
pub(crate) fn civic_project_first(sim: &Simulation, lineage: &str) -> bool {
    let Some(tribe) = crate::intern::Sym::existing(lineage) else {
        return false;
    };
    sim.settlements.buildings.iter().any(|b| {
        b.owner_lineage == Some(tribe)
            && !b.decorative
            && !b.is_ruined()
            && !b.is_complete()
            && is_civic_project(b.kind)
            && sim.tick_count.saturating_sub(b.built_at_tick) <= CIVIC_FIRST_TICKS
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
mod palisade_tests {
    use super::*;
    use crate::sim::war::warfare::{Battle, BattleScale};

    fn battle(attackers: &[&str], defenders: &[&str], ended: Option<u64>) -> Battle {
        Battle {
            id: "b".into(),
            attackers: attackers.iter().map(|s| s.to_string()).collect(),
            defenders: defenders.iter().map(|s| s.to_string()).collect(),
            attacker_orgs: Vec::new(),
            defender_orgs: Vec::new(),
            scale: BattleScale::Skirmish,
            location: (0, 0),
            started_tick: 1,
            ended_tick: ended,
            casualties_a: 0,
            casualties_d: 0,
            outcome: None,
            initial_a: 1,
            initial_d: 1,
        }
    }

    fn sim_with_battles(battles: Vec<Battle>) -> Simulation {
        let mut sim = Simulation::new(1);
        sim.war.clear_battles();
        sim.war.mobilize(battles);
        sim
    }

    #[test]
    fn the_palisade_ring_is_a_closed_wall_of_touching_tiles() {
        let ring = palisade_ring(100, 100, 7.0);
        assert!(
            (40..=48).contains(&ring.len()),
            "{} tiles on the ring",
            ring.len()
        );
        for &(x, y) in &ring {
            let d = (((x - 100).pow(2) + (y - 100).pow(2)) as f32).sqrt();
            assert!((d - 7.0).abs() < 0.5, "tile at distance {d}");
        }
        // Taken in angle order, every tile touches the next, the last touching the first.
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            assert!(
                (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1,
                "gap between {a:?} and {b:?}"
            );
        }
    }

    fn clansman(id: usize, x: f32, y: f32) -> crate::organism::organism::Organism {
        use crate::organism::{organism::Organism, traits::Traits};
        let mut org = Organism::new(
            format!("clan-{id}"),
            "Clansman".into(),
            x,
            y,
            0,
            String::new(),
            "clan",
            20_000,
            Traits::default(),
        );
        org.alive = true;
        org.age = 10_000;
        org.energy = 0.8;
        org.loneliness = 0.85;
        org.inv_wood = 20;
        org.inv_stone = 20;
        org
    }

    /// A bronze-age clan at war with stone, a road running east and west through its ring.
    fn stone_clan_sim() -> Simulation {
        use crate::world::grid::ROAD_TRACK;
        use crate::world::tiles::Tile;
        let mut sim = Simulation::new(0x57_0E);
        sim.organisms.clear();
        sim.settlements.buildings.clear();
        for y in 30..=70 {
            for x in 30..=70 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for x in 30..=70 {
            sim.grid.road[crate::world::grid::WorldGrid::idx(x, 49)] = ROAD_TRACK;
        }
        for i in 0..12 {
            sim.organisms
                .push(clansman(i, 48.0 + (i % 4) as f32, 48.0 + (i / 4) as f32));
        }
        for org in sim.organisms.iter_mut() {
            org.inv_wood = 40;
        }
        sim.war.mobilize(vec![battle(&["clan"], &["raiders"], None)]);
        sim.tribes.lineage_eras.insert("clan".into(), Era::Stone);
        sim
    }

    fn palisade_count(sim: &Simulation, kind: BuildingKind) -> usize {
        sim.settlements
            .buildings
            .iter()
            .filter(|b| b.kind == kind && b.owner_lineage.as_deref() == Some("clan"))
            .count()
    }

    #[test]
    fn a_bronze_tribe_at_war_builds_stone_walls_with_gates_and_towers() {
        let mut sim = stone_clan_sim();
        // Stone age first: the ring is fences.
        for _ in 0..8 {
            tick_buildings_construct(&mut sim);
            for b in sim.settlements.buildings.iter_mut() {
                b.condition = 1.0;
            }
        }
        assert!(
            palisade_count(&sim, BuildingKind::Fence) > 0,
            "the stone-age ring is fences"
        );
        assert_eq!(palisade_count(&sim, BuildingKind::Wall), 0);
        // Bronze age: the fences become walls, the road crossings gates, and towers stand at the points.
        sim.tribes.lineage_eras.insert("clan".into(), Era::Bronze);
        for _ in 0..60 {
            tick_buildings_construct(&mut sim);
            for b in sim.settlements.buildings.iter_mut() {
                b.condition = 1.0;
            }
        }
        assert!(
            palisade_count(&sim, BuildingKind::Wall) >= 10,
            "walls stand on the ring"
        );
        assert!(
            palisade_count(&sim, BuildingKind::Gate) >= 2,
            "the road through the ring has gates"
        );
        assert_eq!(
            palisade_count(&sim, BuildingKind::Tower),
            PALISADE_TOWERS,
            "four towers"
        );
        assert!(
            palisade_count(&sim, BuildingKind::Fence) < 4,
            "old fences were upgraded to walls, {} fences left",
            palisade_count(&sim, BuildingKind::Fence)
        );
    }

    #[test]
    fn a_tribe_at_war_fences_a_ring_round_its_homes() {
        use crate::world::tiles::Tile;
        let mut sim = Simulation::new(0x9A11);
        sim.organisms.clear();
        sim.settlements.buildings.clear();
        for y in 30..=70 {
            for x in 30..=70 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        // Homes stand on and about the ring a palisade would take, as they do in a grown town.
        let homes = [
            (46, 46),
            (54, 46),
            (46, 54),
            (54, 54),
            (50, 42),
            (50, 58),
            (49, 44),
            (55, 49),
            (45, 50),
            (53, 56),
            (44, 46),
            (56, 53),
        ];
        for (id, (x, y)) in homes.into_iter().enumerate() {
            let hut = Building::new(id as u32 + 1, BuildingKind::Hut, x, y, Some("clan".into()), 0);
            sim.settlements.buildings.push(hut);
        }
        for i in 0..12 {
            sim.organisms
                .push(clansman(i, 48.0 + (i % 4) as f32, 48.0 + (i / 4) as f32));
        }
        sim.war.mobilize(vec![battle(&["clan"], &["raiders"], None)]);
        // A small batch goes up per pass, and builders finish it before the next pass.
        for _ in 0..40 {
            tick_buildings_construct(&mut sim);
            for b in sim.settlements.buildings.iter_mut() {
                b.condition = 1.0;
            }
        }
        let fences: Vec<(i32, i32)> = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Fence)
            .map(|b| (b.x, b.y))
            .collect();
        // A ring round a town of this size is about 2 pi r tiles long.
        assert!(fences.len() >= 40, "only {} fences stand", fences.len());
        // Fences surround the centre: no direction is left open by more than 45 degrees.
        let mut angles: Vec<f32> = fences
            .iter()
            .map(|&(x, y)| ((y - 49) as f32).atan2((x - 49) as f32))
            .collect();
        angles.sort_by(|a, b| a.total_cmp(b));
        let mut widest = angles[0] + std::f32::consts::TAU - angles[angles.len() - 1];
        for pair in angles.windows(2) {
            widest = widest.max(pair[1] - pair[0]);
        }
        assert!(
            widest < std::f32::consts::FRAC_PI_4,
            "the widest gap is {widest} radians"
        );
    }

    #[test]
    fn a_single_available_worker_opens_at_most_one_section() {
        let mut sim = stone_clan_sim();
        for worker in sim.organisms.iter_mut().skip(1) {
            worker.energy = 0.0;
        }
        assert_eq!(raise_palisade(&mut sim, "clan"), 1);
        assert_eq!(raise_palisade(&mut sim, "clan"), 0);
    }

    #[test]
    fn a_tribe_at_war_keeps_a_small_batch_and_drops_pieces_nobody_builds() {
        let mut sim = stone_clan_sim();
        sim.tribes.lineage_eras.insert("clan".into(), Era::Bronze);
        // Nobody works on the pieces here, so each one waits until it is abandoned.
        let mut peak = 0;
        for _ in 0..30 {
            sim.tick_count += BUILD_PASS_TICKS;
            tick_buildings_construct(&mut sim);
            let unfinished = sim
                .settlements
                .buildings
                .iter()
                .filter(|b| is_palisade_piece(b.kind) && !b.is_complete())
                .count();
            peak = peak.max(unfinished);
        }
        assert!(peak >= 1, "the tribe started no palisade piece");
        assert!(
            peak <= PALISADE_ACTIVE_PIECES,
            "{peak} palisade pieces wait for builders at once"
        );
    }

    fn clan_stone(sim: &Simulation) -> u32 {
        sim.organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == "clan")
            .map(|o| u32::from(o.inv_stone))
            .sum()
    }

    #[test]
    fn a_dropped_palisade_piece_returns_its_stone_to_the_tribe() {
        let mut sim = stone_clan_sim();
        sim.organisms[0].inv_stone = 0;
        let before = clan_stone(&sim);
        refund_palisade_piece(&mut sim, "clan", BuildingKind::Wall);
        assert_eq!(clan_stone(&sim), before + 2, "a wall costs two stone");
    }

    #[test]
    fn a_tribe_is_at_war_while_it_fights_and_for_a_while_after() {
        let battles = vec![
            battle(&["river"], &["hill"], None),
            battle(&["sea"], &["lake"], Some(950)),
            battle(&["old"], &["ruin"], Some(100)),
        ];
        let mut sim = sim_with_battles(battles);
        sim.tick_count = 1000;
        assert!(at_war(&sim, "river"));
        assert!(at_war(&sim, "hill"));
        // A battle that ended recently keeps its tribes at war a while; an old one does not.
        assert!(at_war(&sim, "sea"));
        assert!(!at_war(&sim, "old"));
        assert!(!at_war(&sim, "forest"));
    }
}

#[cfg(test)]
mod shift_tests {
    use super::*;

    fn crew(n: usize) -> Simulation {
        let mut sim = Simulation::new(706);
        sim.settlements.buildings.clear();
        sim.organisms.clear();
        for x in 30..60 {
            for y in 30..60 {
                sim.grid.set(x, y, crate::world::tiles::Tile::Grass);
            }
        }
        for i in 0..n {
            let mut o = crate::sim::simulation::civ_tick::tests::test_org(
                &format!("hand-{i}"),
                "Hand",
                "crew",
                40.0,
                40.0,
            );
            o.age = 10000;
            o.inv_wood = 60;
            o.inv_stone = 60;
            o.wealth = 500;
            sim.organisms.push(o);
        }
        sim
    }

    #[test]
    fn a_waiting_request_neither_occupies_land_nor_spends_materials() {
        let mut sim = crew(1);
        sim.settlements.buildings.push(Building::new(
            12,
            BuildingKind::House,
            40,
            40,
            Some("crew".into()),
            0,
        ));
        tick_building_progress(&mut sim);
        let wood = sim.organisms[0].inv_wood;
        HANDS.set(Some(Hands::default()));
        let started = start_building_at_valid_site(&mut sim, "crew", BuildingKind::Hut, 46, 40);
        HANDS.set(None);
        assert!(!started);
        assert_eq!(sim.settlements.construction_queue.len(), 1);
        assert_eq!(sim.settlements.buildings.len(), 1);
        assert_eq!(sim.organisms[0].inv_wood, wood);
        sim.settlements.buildings[0].condition = 0.999;
        tick_building_progress(&mut sim);
        assert!(sim.settlements.buildings[0].is_complete());
        tick_building_progress(&mut sim);
        assert_eq!(sim.settlements.buildings.len(), 1);
        assert_eq!(sim.organisms[0].inv_wood, wood);
        sim.organisms[0].x = 46.0;
        tick_building_progress(&mut sim);
        assert!(sim.settlements.construction_queue.is_empty());
        assert_eq!(sim.settlements.buildings.len(), 2);
        assert!(sim.organisms[0].inv_wood < wood);
    }

    #[test]
    fn two_sites_get_a_worker_each_and_stale_sites_return_materials_once() {
        let mut sim = crew(2);
        for (id, x) in [(1, 39), (2, 42)] {
            sim.settlements.buildings.push(Building::new(
                id,
                BuildingKind::House,
                x,
                40,
                Some("crew".into()),
                0,
            ));
        }
        tick_building_progress(&mut sim);
        assert!(sim.settlements.buildings.iter().all(|b| b.occupants.len() == 1));
        assert_ne!(
            sim.settlements.buildings[0].occupants,
            sim.settlements.buildings[1].occupants
        );
        let wood = sim.organisms[0].inv_wood;
        sim.tick_count = 3 * BUILD_PASS_TICKS;
        sim.settlements.buildings[1].last_work_tick = Some(sim.tick_count);
        clear_abandoned_sites(&mut sim);
        assert_eq!(sim.settlements.buildings.len(), 1);
        assert_eq!(sim.settlements.buildings[0].id, 2);
        let returned = sim.organisms[0].inv_wood - wood;
        assert_eq!(returned, 1);
        assert_eq!(sim.organisms[0].inv_stone, 60);
        clear_abandoned_sites(&mut sim);
        assert_eq!(sim.organisms[0].inv_wood, wood + returned);
    }
}

#[cfg(test)]
#[test]
fn only_a_lost_service_can_replace_a_disused_owned_industrial_ruin() {
    let mut sim = Simulation::new(42);
    sim.tick_count = 10_000;
    let owner = crate::intern::Sym::from("town");
    let mut ruin = Building::new(1, BuildingKind::Shipyard, 12, 12, Some("town".into()), 1);
    ruin.damage = 1.;
    ruin.ruined_at_tick = Some(1);
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(ruin);
    let pad = BuildingKind::Spaceport;
    assert_eq!(redevelopment(&sim, "town", pad), None);
    sim.tribes.recovery_ceiling.insert(owner, Era::Mythic);
    assert_eq!(redevelopment(&sim, "town", pad), Some(0));
    assert_eq!(redevelopment(&sim, "town", BuildingKind::Warehouse), None);
    sim.settlements.buildings[0].stock = 4;
    assert_eq!(redevelopment(&sim, "town", pad), None);
    sim.settlements.buildings[0].stock = 0;
    sim.settlements
        .buildings
        .push(Building::new(2, pad, 32, 32, Some("town".into()), 1));
    assert_eq!(redevelopment(&sim, "town", pad), None);
}
