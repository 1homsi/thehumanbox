use super::eras::branches::{Branch, Trigger, LAND};
use super::eras::Era;
use super::government::GovernmentKind;
use super::hard_winters::Winters;
use super::ports::*;
use super::tribe_chronicle::Chronicles;
use crate::hashing::FxHashMap as HashMap;
use crate::sim::cosmos::YEAR_LENGTH_TICKS;

use crate::world::tiles::Tile;
use serde::{Deserialize, Serialize};

pub const WAR_MEMORY: u64 = 2 * YEAR_LENGTH_TICKS;
pub const PEACE_MEMORY: u64 = 3 * YEAR_LENGTH_TICKS;
pub const TRADE_MEMORY: u64 = YEAR_LENGTH_TICKS;
pub const ISOLATION_REACH: f32 = 100.0;
pub const LAND_SHARE: f32 = 0.5;
pub const COLLAPSE_MIN_PEAK: u32 = 12;
const FAMINE_MEMORY: f32 = 0.5;
pub const BUSY_ROUTES: usize = 3;
pub const TYRANNY_GINI: f32 = 0.75;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineageBranch {
    pub branch: Option<&'static Branch>,
    pub since: Option<u64>,
    pub peak: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineageBranchSave {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    #[serde(default)]
    pub peak: u32,
}

impl LineageBranch {
    pub fn to_save(self) -> LineageBranchSave {
        LineageBranchSave {
            branch: self.branch.map(|b| b.name.to_string()),
            since: self.since,
            peak: self.peak,
        }
    }

    pub fn from_save(save: &LineageBranchSave, era: Era) -> Self {
        LineageBranch {
            branch: save.branch.as_deref().and_then(|name| era.branch(name)),
            since: save.since,
            peak: save.peak,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Census {
    pub population: u32,
    pub land: [u32; 6],
    pub hungry: u32,
    pub sick: u32,
    pub faithful: u32,
    pub ashen: u32,
    pub fallout: u32,
    pub x_sum: f32,
    pub y_sum: f32,
}

impl Census {
    fn share(&self, n: u32) -> f32 {
        if self.population == 0 {
            0.0
        } else {
            n as f32 / self.population as f32
        }
    }

    fn center(&self) -> (f32, f32) {
        let n = self.population.max(1) as f32;
        (self.x_sum / n, self.y_sum / n)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WarRecord {
    pub won: u32,
    pub lost: u32,
    pub fought_recently: bool,
    pub at_war: bool,
}

fn land_of(grid: &impl Homelands, x: i32, y: i32) -> Option<Trigger> {
    let tile = grid.tile(x, y);
    let biome = grid.biome(x, y);
    if matches!(tile, Tile::Snow | Tile::Ice) || biome == Biome::Tundra {
        return Some(Trigger::Ice);
    }
    let high = grid.elevation(x, y).is_some_and(|h| h > 0.6);
    if high || biome == Biome::Volcanic {
        return Some(Trigger::Mountain);
    }
    if matches!(biome, Biome::Desert | Biome::Badlands) {
        return Some(Trigger::Desert);
    }
    let shore = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|&(dx, dy)| grid.tile(x + dx, y + dy) == Tile::Water);
    if biome == Biome::Wetland || shore {
        return Some(Trigger::Water);
    }
    if grid.wooded(x, y) {
        return Some(Trigger::Forest);
    }
    if biome == Biome::Savanna {
        return Some(Trigger::Steppe);
    }
    None
}

pub fn holds(trigger: Trigger, census: &Census, war: WarRecord, signals: &TribeSignals, peak: u32) -> bool {
    match trigger {
        Trigger::Desert
        | Trigger::Ice
        | Trigger::Forest
        | Trigger::Water
        | Trigger::Mountain
        | Trigger::Steppe => {
            let i = LAND.iter().position(|t| *t == trigger).unwrap_or(0);
            census.share(census.land[i]) >= LAND_SHARE
        }
        Trigger::Famine => {
            signals.winter_memory >= FAMINE_MEMORY
                || (census.population >= 4 && census.share(census.hungry) >= 0.4)
        }
        Trigger::Plague => census.sick >= 4 && census.share(census.sick) >= 0.25,
        Trigger::WarLost => war.lost >= 2 && war.lost > war.won,
        Trigger::WarWon => war.won >= 2 && war.won > war.lost,
        Trigger::Tyrant => signals.tyrant,
        Trigger::Faith => {
            signals.theocracy || (census.population >= 4 && census.share(census.faithful) >= 2.0 / 3.0)
        }
        Trigger::Fallout => census.fallout > 0 && census.share(census.fallout) >= 0.25,
        Trigger::Ash => census.ashen > 0 && census.share(census.ashen) >= 0.25,
        Trigger::Trade => signals.trading,
        Trigger::Isolated => signals.isolated,
        Trigger::Collapse => peak >= COLLAPSE_MIN_PEAK && census.population * 2 <= peak,
        Trigger::Peace => !signals.isolated && !war.at_war && !war.fought_recently,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TribeSignals {
    pub winter_memory: f32,
    pub tyrant: bool,
    pub theocracy: bool,
    pub trading: bool,
    pub isolated: bool,
}

pub fn next_branch(
    era: Era,
    state: LineageBranch,
    now: u64,
    holds: impl Fn(Trigger) -> bool,
) -> Option<Option<&'static Branch>> {
    if state
        .since
        .is_some_and(|since| now.saturating_sub(since) < era.branch_stay())
    {
        return None;
    }
    let chosen = era.choose_branch(holds);
    (chosen.map(|b| b.name) != state.branch.map(|b| b.name)).then_some(chosen)
}

pub(crate) trait Branches: World {
    fn branch_census(&self) -> HashMap<crate::intern::Sym, Census> {
        let now = self.now();
        let fallout: Vec<_> = self.fallout(now).collect();
        let mut out: HashMap<crate::intern::Sym, Census> = HashMap::default();
        for o in self
            .people()
            .iter()
            .filter(|o| o.alive() && !o.lineage_id().is_empty())
        {
            let c = out.entry(o.lineage_id()).or_default();
            let (x, y) = (o.x() as i32, o.y() as i32);
            c.population += 1;
            c.x_sum += o.x();
            c.y_sum += o.y();
            if let Some(land) = land_of(self, x, y) {
                let i = LAND.iter().position(|t| *t == land).unwrap_or(0);
                c.land[i] += 1;
            }
            c.hungry += u32::from(o.energy() < 0.45);
            c.sick += u32::from(o.infection() > 0.3 && o.diseased());
            c.faithful += u32::from(o.faith().is_some() && o.piety() >= 0.5);
            c.ashen += u32::from(matches!(self.tile(x, y), Tile::Ash | Tile::Scorched | Tile::Lava));
            c.fallout += u32::from(fallout.iter().any(|f| {
                let (dx, dy) = (o.x() - f.x, o.y() - f.y);
                dx * dx + dy * dy <= f.radius * f.radius
            }));
        }
        out
    }

    fn war_record(&self, lineage: &str) -> WarRecord {
        let now = self.now();
        let mut record = WarRecord::default();
        let wars = self.involvement(lineage).map(|w| (w, 2));
        let battles = self.engagements(lineage).map(|b| (b, 1));
        for (fight, weight) in wars.chain(battles) {
            let Some(ended) = fight.ended_tick else {
                record.at_war |= weight == 2;
                record.fought_recently = true;
                continue;
            };
            let ago = now.saturating_sub(ended);
            record.fought_recently |= ago <= PEACE_MEMORY;
            if ago <= WAR_MEMORY {
                match fight.won {
                    Some(true) => record.won += weight,
                    Some(false) => record.lost += weight,
                    None => {}
                }
            }
        }
        record
    }

    fn tribe_signals(
        &self,
        lineage: &str,
        gini: f32,
        census: &HashMap<crate::intern::Sym, Census>,
    ) -> TribeSignals {
        let now = self.now();
        let government = self.tribes().governments.get(lineage);
        let stark = gini >= TYRANNY_GINI;
        let unrest = self.tribes().lineage_unrest.get(lineage).copied().unwrap_or(0.0);
        let tyrant = government.is_some_and(|g| {
            let one_ruler = matches!(
                g.kind,
                GovernmentKind::Chiefdom | GovernmentKind::Monarchy | GovernmentKind::Empire
            );
            let harsh = stark || unrest >= 0.5 || g.tax_rate > g.kind.default_tax_rate() + 0.05;
            one_ruler && harsh
        });
        let theocracy = government.is_some_and(|g| g.kind == GovernmentKind::Theocracy);
        let routes = self
            .routes()
            .filter(|r| {
                (r.lineage_a == lineage || r.lineage_b == lineage)
                    && r.deliveries >= 2
                    && now.saturating_sub(r.last_dispatch_tick) <= TRADE_MEMORY
            })
            .count();
        let trading = routes >= BUSY_ROUTES;
        let treaty = self
            .pacts()
            .any(|t| t.expires_tick > now && (t.lineage_a == lineage || t.lineage_b == lineage));
        let here = census.get(lineage).map(Census::center).unwrap_or_default();
        let neighbour = census.iter().any(|(other, c)| {
            if other.as_str() == lineage {
                return false;
            }
            let (x, y) = c.center();
            let (dx, dy) = (x - here.0, y - here.1);
            dx * dx + dy * dy <= ISOLATION_REACH * ISOLATION_REACH
        });
        TribeSignals {
            winter_memory: self.winter_memory(lineage),
            tyrant,
            theocracy,
            trading,
            isolated: !neighbour && !treaty && routes == 0,
        }
    }

    fn reset_lineage_branch(&mut self, lineage: crate::intern::Sym) {
        self.tribes_mut().lineage_branches.shift_remove(&lineage);
    }

    fn update_lineage_branches(&mut self) {
        let census = self.branch_census();
        let gini: HashMap<String, f32> = self
            .inequality()
            .into_iter()
            .map(|(lid, g, _)| (lid, g))
            .collect();
        let mut lineages: Vec<crate::intern::Sym> = census.keys().copied().collect();
        lineages.sort();
        let now = self.now();
        for lid in lineages {
            let c = census[&lid];
            let era = self.era(lid.as_str());
            let mut state = self
                .tribes()
                .lineage_branches
                .get(&lid)
                .copied()
                .unwrap_or_default();
            state.peak = state.peak.max(c.population);
            let war = self.war_record(lid.as_str());
            let tribe_gini = gini.get(lid.as_str()).copied().unwrap_or(0.0);
            let signals = self.tribe_signals(lid.as_str(), tribe_gini, &census);
            let peak = state.peak;
            let step = next_branch(era, state, now, |t| holds(t, &c, war, &signals, peak));
            if let Some(next) = step {
                let before = state.branch;
                state.branch = next;
                state.since = Some(now);
                self.announce_branch(lid, era, before, next);
            }
            self.tribes_mut().lineage_branches.insert(lid, state);
        }
        self.tribes_mut()
            .lineage_branches
            .retain(|lid, _| census.contains_key(lid));
    }

    fn announce_branch(
        &mut self,
        lid: crate::intern::Sym,
        era: Era,
        before: Option<&'static Branch>,
        next: Option<&'static Branch>,
    ) {
        let lname = self
            .tribes()
            .lineage_names
            .get(lid.as_str())
            .cloned()
            .unwrap_or_else(|| lid.to_string());
        let detail = match (before, next) {
            (_, Some(branch)) => format!(
                "{} became the {}: {}",
                lname,
                branch.name.replace('_', " "),
                branch.flavour
            ),
            (Some(left), None) => format!(
                "{} left the {} behind and returned to the {} era: {}",
                lname,
                left.name.replace('_', " "),
                era.name(),
                era.flavour()
            ),
            (None, None) => return,
        };
        self.event(self.now(), "era_branch", Who::Named(&lname), &detail);
        let word = next.map_or(era.name(), |b| b.name);
        let home = self.chronicle_home(&lid);
        self.chronicle(&lid, "era", None, Some(word), home);
    }

    fn lineage_branch(&self, lineage: &str) -> Option<&'static Branch> {
        self.tribes().lineage_branches.get(lineage).and_then(|s| s.branch)
    }
}
impl<T: World> Branches for T {}
