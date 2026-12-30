use super::{
    discoveries::{Hot, KnownBits},
    ports::*,
    tech_tree::{all_tech, Era},
};
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
pub(crate) const TICK_INTERVAL: u64 = 40;

const BASE_RATE: f32 = 0.012;
/// Tiles between a tribe's dwellings and a farming tribe's dwellings for the farming to carry over.
const FARMING_NEIGHBOUR_REACH: i32 = 24;
/// How much faster a tribe with a farming neighbour makes the discovery of agriculture.
const FARMING_NEIGHBOUR_BOOST: f32 = 1.6;

pub(crate) fn tick_tech_progress<B: Site>(
    tick: u64,
    rng: &mut impl Chance,
    organisms: &mut [impl Learner],
    events: &mut impl News,
    lineage_names: &HashMap<String, String>,
    buildings: &[B],
    governments: &HashMap<String, impl Support>,
) {
    if tick == 0 || !crate::sim::beat::falls(tick, TICK_INTERVAL) {
        return;
    }

    struct Tribe {
        discoveries: Vec<u64>,
        members: Vec<usize>,
    }
    let mut tribes: HashMap<crate::intern::Sym, Tribe> = HashMap::default();
    let mut everything: Vec<u64> = Vec::new();
    for (i, org) in organisms.iter().enumerate() {
        if !org.alive() {
            continue;
        }
        let tribe = tribes.entry(org.tribe()).or_insert_with(|| Tribe {
            discoveries: Vec::new(),
            members: Vec::new(),
        });
        tribe.members.push(i);
        let known = org.learning().discoveries().known();
        if tribe.discoveries.len() < known.len() {
            tribe.discoveries.resize(known.len(), 0);
        }
        for (mine, &theirs) in tribe.discoveries.iter_mut().zip(known) {
            *mine |= theirs;
        }
    }
    for tribe in tribes.values() {
        if everything.len() < tribe.discoveries.len() {
            everything.resize(tribe.discoveries.len(), 0);
        }
        for (all, &theirs) in everything.iter_mut().zip(&tribe.discoveries) {
            *all |= theirs;
        }
    }
    let mut by_name: Vec<(&str, u32)> = super::discoveries::known_ids(&everything)
        .map(|id| (super::discoveries::discovery_name(id), id))
        .collect();
    by_name.sort_unstable();
    let index = node_index();
    let mut text = String::new();
    let spans: Vec<(u32, (usize, usize), &[usize])> = by_name
        .iter()
        .map(|&(name, id)| {
            let start = text.len();
            text.push_str(name);
            let nodes = index.by_name.get(name).map_or(&[][..], Vec::as_slice);
            (id, (start, text.len()), nodes)
        })
        .collect();
    let mut tribes: Vec<(String, Known, Vec<usize>)> = tribes
        .into_iter()
        .map(|(lineage, tribe)| {
            let known = spans
                .iter()
                .filter(|&&(id, _, _)| {
                    tribe
                        .discoveries
                        .get(id as usize / 64)
                        .is_some_and(|w| w & (1 << (id % 64)) != 0)
                })
                .map(|&(id, (start, end), nodes)| (start, end, id, nodes))
                .collect();
            (lineage.to_string(), Known(known), tribe.members)
        })
        .collect();

    let tech = all_tech();

    // Iterate lineages in sorted order. This loop draws from `rng` for
    // every candidate node, so `HashMap` iteration order decided which
    // lineage consumed which slice of the shared stream — and therefore
    // which lineage got which invention on which tick. (The comparator
    // further down also drew from `rng`, so the number of draws depended
    // on `max_by`'s internal comparison pattern; that is hoisted out too.)
    tribes.sort_by(|a, b| a.0.cmp(&b.0));
    let farming: Vec<(&str, bool)> = tribes
        .iter()
        .map(|(lid, disc, _)| (lid.as_str(), disc.contains(&text, "agriculture")))
        .collect();
    let neighbours_farm = farming_neighbours(&farming, buildings);
    let mut owned: HashMap<&str, Vec<&B>> = HashMap::default();
    for building in buildings.iter().filter(|building| building.operational()) {
        if let Some(owner) = building.owner() {
            owned.entry(owner).or_default().push(building);
        }
    }
    let evidence_kinds = node_evidence_kinds();
    for (lid, disc, members) in &tribes {
        let pop = members.len();
        if pop == 0 {
            continue;
        }

        let pop_factor = (0.75 + pop as f32 / 6.0).clamp(0.75, 6.0);
        let profile = owned_research_profile(
            tick,
            members,
            organisms,
            owned.get(lid.as_str()).map_or(&[], Vec::as_slice),
            governments.get(lid),
        );

        let known = index.known(disc.nodes());
        for ((i, node), &evidence_kind) in tech.iter().enumerate().zip(evidence_kinds) {
            if known.has(i) {
                continue;
            }
            if !index.prerequisites[i].iter().all(|&(p, at)| match at {
                Some(at) => known.has(at),
                None => disc.contains(&text, p),
            }) {
                continue;
            }
            if !research_requirements_met(node.era, &profile) {
                continue;
            }

            let evidence = evidence_from(evidence_kind, &profile);
            let learned_from_neighbours =
                node.name == "agriculture" && neighbours_farm.contains(lid.as_str());
            let boost = if learned_from_neighbours {
                FARMING_NEIGHBOUR_BOOST
            } else {
                1.0
            };
            let p = (BASE_RATE * node.discovery_rate * pop_factor * profile.capacity * evidence * boost)
                .min(0.85);
            if rng.roll() >= p {
                continue;
            }

            // Discoveries come from the people best positioned to make them,
            // with a small random term so one permanent genius does not author
            // an entire civilization's history. The jitter is drawn once per
            // candidate up front: drawing it inside `max_by` made the number
            // of RNG draws depend on the comparator's internal call pattern
            // rather than on the roster.
            let jitter: Vec<f32> = members.iter().map(|_| rng.roll() * 0.15).collect();
            let skill = discovery_skill(node.name);
            let scores: Vec<f32> = members
                .iter()
                .zip(&jitter)
                .map(|(&m, &j)| researcher_score_with(&organisms[m], skill) + j)
                .collect();
            let pick = members
                .iter()
                .copied()
                .enumerate()
                .max_by(|(ai, _), (bi, _)| scores[*ai].total_cmp(&scores[*bi]))
                // `max_by` yields the *enumerated* item, so the winner has to
                // be looked up through the enumerate index, not the organism
                // index it carries.
                .map(|(member_slot, _)| members[member_slot])
                .unwrap_or(members[0]);
            organisms[pick]
                .learning_mut()
                .discoveries_mut()
                .insert(node.name.to_string());
            credit_know_how(&mut organisms[pick], node.name, tick);
            let name = organisms[pick].name().to_owned();
            let lname = lineage_names.get(lid).cloned().unwrap_or_else(|| lid.clone());
            let detail = if learned_from_neighbours {
                format!("{lname} learned farming from its neighbours")
            } else {
                format!("{} discovered {}", lname, node.name.replace('_', " "))
            };
            events.event(tick, "build", &name, &detail);
        }

        spread_tribal_knowledge(
            rng,
            organisms,
            members,
            disc.names_and_ids(&text),
            profile.literacy,
        );
    }
}

struct Known<'n>(Vec<(usize, usize, u32, &'n [usize])>);

impl Known<'_> {
    fn nodes(&self) -> impl Iterator<Item = &[usize]> + '_ {
        self.0.iter().map(|&(_, _, _, nodes)| nodes)
    }

    fn names_and_ids<'a>(&'a self, text: &'a str) -> impl Iterator<Item = (&'a str, u32)> + 'a {
        self.0
            .iter()
            .map(move |&(start, end, id, _)| (&text[start..end], id))
    }

    fn contains(&self, text: &str, name: &str) -> bool {
        self.0
            .binary_search_by(|&(start, end, _, _)| text[start..end].cmp(name))
            .is_ok()
    }
}

/// The tribes that have no farming of their own but live within `FARMING_NEIGHBOUR_REACH` tiles
/// of a tribe that farms. Farming crosses a border like a fence does not: a neighbour's fields
/// are seen, and their seed and their tools are traded over the hedge. Walks tribes in sorted
/// order and only asks whether a dwelling is near, so the same seed gives the same answer.
fn farming_neighbours(tribes: &[(&str, bool)], buildings: &[impl Site]) -> HashSet<String> {
    let mut dwellings: std::collections::BTreeMap<&str, Vec<(i32, i32)>> = std::collections::BTreeMap::new();
    for b in buildings {
        if !b.operational() || !matches!(b.kind(), SiteKind::Hut | SiteKind::House | SiteKind::Longhouse) {
            continue;
        }
        if let Some(owner) = b.owner() {
            dwellings.entry(owner).or_default().push(b.position());
        }
    }
    let farmers: Vec<&str> = tribes
        .iter()
        .filter(|(_, farms)| *farms)
        .map(|&(lid, _)| lid)
        .collect();
    let cell = |x: i32, y: i32| {
        (
            x.div_euclid(FARMING_NEIGHBOUR_REACH),
            y.div_euclid(FARMING_NEIGHBOUR_REACH),
        )
    };
    let mut farms_by_cell: HashMap<(i32, i32), Vec<_>> = HashMap::default();
    for &f in &farmers {
        for &(x, y) in dwellings.get(f).map_or(&[][..], Vec::as_slice) {
            farms_by_cell.entry(cell(x, y)).or_default().push((f, x, y));
        }
    }
    let mut near = HashSet::default();
    for &(lid, farms) in tribes {
        if farms {
            continue;
        }
        let Some(mine) = dwellings.get(lid) else {
            continue;
        };
        let touches = mine.iter().any(|&(mx, my)| {
            let (cx, cy) = cell(mx, my);
            (cy - 1..=cy + 1).any(|y| {
                (cx - 1..=cx + 1).any(|x| {
                    farms_by_cell.get(&(x, y)).is_some_and(|theirs| {
                        theirs.iter().any(|&(f, tx, ty)| {
                            f != lid && (tx - mx).abs().max((ty - my).abs()) <= FARMING_NEIGHBOUR_REACH
                        })
                    })
                })
            })
        });
        if touches {
            near.insert(lid.to_string());
        }
    }
    near
}

/// What one member of a tribe knows slowly becomes common knowledge: each
/// research tick every known discovery may pass to one more member, faster in
/// a literate tribe. Without this the discoveries that unlock new eras sat
/// with a handful of people and were lost when they died.
fn spread_tribal_knowledge<'a>(
    rng: &mut impl Chance,
    organisms: &mut [impl Learner],
    members: &[usize],
    discoveries: impl Iterator<Item = (&'a str, u32)>,
    literacy: f32,
) {
    let chance = 0.02 + literacy.clamp(0.0, 1.0) * 0.10;
    let mut learners: Vec<usize> = Vec::new();
    for (discovery, id) in discoveries {
        if rng.roll() >= chance {
            continue;
        }
        learners.clear();
        learners.extend(members.iter().copied().filter(|&m| {
            let o = &organisms[m];
            o.alive() && o.age() >= 300 && !o.learning().discoveries().has_id(id)
        }));
        if learners.is_empty() {
            continue;
        }
        // Whoever teaches it has it fresh in mind again. With few who know it they
        // teach often, so lore held by one or two people does not fade.
        let first = rng.pick(members.len());
        if let Some(&teacher) = members[first..].iter().chain(&members[..first]).find(|&&m| {
            let o = &organisms[m];
            o.alive() && o.learning().discoveries().has_id(id)
        }) {
            organisms[teacher].learning_mut().discoveries_mut().touch(id);
        }
        let pick = learners[rng.pick(learners.len())];
        organisms[pick]
            .learning_mut()
            .discoveries_mut()
            .insert(discovery.to_string());
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ResearchProfile {
    capacity: f32,
    literacy: f32,
    scholars: usize,
    makers: usize,
    healers: usize,
    food_workers: usize,
    research_sites: f32,
    laboratory_capacity: f32,
    recent_experiments: usize,
    /// Operational dwellings the tribe owns per member, capped at one. A tribe
    /// that lives in houses has ground to sow near them, so farming discoveries
    /// come easier to settled tribes than to camps that only forage.
    settled: f32,
}

/// The skill whose practice leads to `discovery`, if one does.
pub(crate) fn discovery_skill(discovery: &str) -> Option<Skill> {
    let d = discovery.to_ascii_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| d.contains(w));
    if any(&["medicine", "herb", "surgery", "health", "remedy", "vaccine"]) {
        Some(Skill::Healing)
    } else if any(&[
        "agri",
        "farm",
        "crop",
        "plough",
        "plow",
        "irrigation",
        "mill",
        "seed",
    ]) {
        Some(Skill::Farming)
    } else if any(&[
        "mason", "stone", "quarr", "mining", "metal", "bronze", "iron", "ore",
    ]) {
        Some(Skill::Quarrying)
    } else if any(&["hunt", "spear", "bow", "trap", "animal", "domestic"]) {
        Some(Skill::Hunting)
    } else if any(&["fish", "boat", "sail", "net", "navigation", "harbour", "harbor"]) {
        Some(Skill::Fishing)
    } else if any(&["wood", "axe", "carpent", "forestry", "timber"]) {
        Some(Skill::Woodcutting)
    } else if any(&["architect", "construction", "building", "arch", "bridge"]) {
        Some(Skill::Building)
    } else if any(&["pottery", "weav", "tool", "craft", "textile", "leather", "glass"]) {
        Some(Skill::Crafting)
    } else if any(&["forag", "gather", "food_preservation"]) {
        Some(Skill::Foraging)
    } else {
        None
    }
}

fn owned_research_profile(
    tick: u64,
    members: &[usize],
    organisms: &[impl Learner],
    owned: &[&impl Site],
    government: Option<&impl Support>,
) -> ResearchProfile {
    let mut literacy = 0.0;
    let mut curiosity = 0.0;
    let mut scholarship = 0.0;
    let mut wealth = 0u64;
    let mut scholars = 0usize;
    let mut makers = 0usize;
    let mut healers = 0usize;
    let mut food_workers = 0usize;
    let mut recent_experiments = 0usize;
    for &index in members {
        let org = &organisms[index];
        literacy += org.learning().literacy();
        curiosity += org.curiosity();
        scholarship += org.learning().scholarship();
        wealth = wealth.saturating_add(u64::from(org.wealth()));
        match org.specialty() {
            Some("scholar" | "teacher" | "scribe") => scholars += 1,
            Some("engineer" | "programmer" | "smith" | "builder") => makers += 1,
            Some("healer" | "doctor") => healers += 1,
            Some("farmer" | "hunter") => food_workers += 1,
            _ => {}
        }
        if org.learning().last_experiment_tick() > 0
            && tick.saturating_sub(org.learning().last_experiment_tick()) <= 6_000
        {
            recent_experiments += 1;
        }
    }
    let count = members.len().max(1) as f32;
    let literacy_avg = literacy / count;
    let curiosity_avg = curiosity / count;
    let specialist_ratio = (scholars + makers) as f32 / count;
    // Computers without electricity are mostly furniture.
    let powered = owned.iter().any(|building| building.makes_power());
    let running = |kind: SiteKind| {
        let computes = matches!(
            kind,
            SiteKind::Datacenter | SiteKind::NeuralHub | SiteKind::AiCore
        );
        if computes && !powered {
            UNPOWERED
        } else {
            1.0
        }
    };
    let research_sites = owned
        .iter()
        .map(|building| research_site_weight(building.kind()) * running(building.kind()))
        .sum::<f32>();
    let laboratory_capacity = owned
        .iter()
        .map(|building| laboratory_weight(building.kind()) * running(building.kind()))
        .sum::<f32>();
    let dwellings = owned
        .iter()
        .filter(|building| {
            matches!(
                building.kind(),
                SiteKind::Hut | SiteKind::House | SiteKind::Longhouse
            )
        })
        .count() as f32;
    let settled = (dwellings / count).min(1.0);
    let treasury_factor = government
        .map(|government| (government.treasury() as f32 / (count * 30.0)).min(0.35))
        .unwrap_or(0.0);
    let law_factor = government
        .map(|government| {
            (if government.education() { 0.20 } else { 0.0 })
                + (if government.free_speech() { 0.10 } else { 0.0 })
                + (if government.digital_rights() { 0.08 } else { 0.0 })
        })
        .unwrap_or(0.0);
    let wealth_factor = (wealth as f32 / (count * 20.0)).min(0.25);
    let experimentation_factor = (recent_experiments as f32 / count).min(0.35);
    let capacity = (0.08
        + literacy_avg * 0.70
        + curiosity_avg * 0.35
        + specialist_ratio * 1.8
        + (scholarship / count * 0.4).min(0.3)
        + research_sites.min(1.4)
        + laboratory_capacity.min(0.8)
        + experimentation_factor
        + treasury_factor
        + law_factor
        + wealth_factor)
        .clamp(0.05, 3.5)
        * members.first().map_or(1.0, |&m| organisms[m].studious());
    ResearchProfile {
        capacity,
        literacy: literacy_avg,
        scholars,
        makers,
        healers,
        food_workers,
        research_sites,
        laboratory_capacity,
        recent_experiments,
        settled,
    }
}

/// How much a datacentre or computing lab still helps research in a tribe with no power.
const UNPOWERED: f32 = 0.25;

fn research_site_weight(kind: SiteKind) -> f32 {
    match kind {
        SiteKind::School => 0.12,
        SiteKind::Library => 0.20,
        SiteKind::University => 0.32,
        SiteKind::Observatory => 0.30,
        SiteKind::ResearchLab => 0.48,
        SiteKind::Datacenter => 0.24,
        SiteKind::NeuralHub => 0.40,
        SiteKind::AiCore => 0.55,
        _ => 0.0,
    }
}

fn laboratory_weight(kind: SiteKind) -> f32 {
    match kind {
        SiteKind::University => 0.18,
        SiteKind::Observatory => 0.20,
        SiteKind::ResearchLab => 0.55,
        SiteKind::Datacenter => 0.22,
        SiteKind::NeuralHub => 0.40,
        SiteKind::AiCore => 0.50,
        _ => 0.0,
    }
}

/// Primitive discoveries can emerge from direct practice. Formal knowledge
/// increasingly requires literate specialists, institutions, and recent
/// experimental work; modern science additionally needs an operational lab.
/// A working lab is where its experiments happen, so it is the lab that is
/// required: hands-on experiments are rare in a village, and demanding them
/// as well left tribes stuck at the Space age for good.
fn research_requirements_met(era: Era, profile: &ResearchProfile) -> bool {
    let specialists = profile.scholars + profile.makers + profile.healers;
    let practitioners = specialists + profile.food_workers;
    if era <= Era::Stone {
        true
    } else if era <= Era::Bronze {
        practitioners > 0 || profile.recent_experiments > 0
    } else if era <= Era::Medieval {
        profile.literacy >= 0.05 && (specialists > 0 || profile.recent_experiments > 0)
    } else if era <= Era::Industrial {
        profile.literacy >= 0.15
            && specialists > 0
            && (profile.recent_experiments > 0 || profile.research_sites > 0.0)
    } else {
        profile.literacy >= 0.30 && specialists > 0 && profile.laboratory_capacity > 0.0
    }
}

#[cfg(test)]
fn evidence_multiplier(discovery: &str, profile: &ResearchProfile) -> f32 {
    evidence_from(evidence_kind(discovery), profile)
}

#[derive(Clone, Copy)]
enum Evidence {
    Health,
    Food,
    Machines,
    Learning,
}

fn evidence_kind(discovery: &str) -> Evidence {
    let lower = discovery.to_ascii_lowercase();
    if lower.contains("medicine")
        || lower.contains("health")
        || lower.contains("surgery")
        || lower.contains("vaccine")
    {
        Evidence::Health
    } else if lower.contains("farm")
        || lower.contains("crop")
        || lower.contains("food")
        || lower.contains("agri")
    {
        Evidence::Food
    } else if lower.contains("engine")
        || lower.contains("machine")
        || lower.contains("space")
        || lower.contains("orbit")
        || lower.contains("quantum")
        || lower.contains("computer")
    {
        Evidence::Machines
    } else {
        Evidence::Learning
    }
}

struct NodeIndex {
    by_name: HashMap<&'static str, Vec<usize>>,
    prerequisites: Vec<Vec<(&'static str, Option<usize>)>>,
}

struct KnownNodes(Vec<u64>);

impl KnownNodes {
    fn has(&self, i: usize) -> bool {
        self.0[i / 64] & (1 << (i % 64)) != 0
    }
}

impl NodeIndex {
    fn known<'a>(&self, disc: impl Iterator<Item = &'a [usize]>) -> KnownNodes {
        let mut bits = vec![0u64; all_tech().len().div_ceil(64)];
        for nodes in disc {
            for &i in nodes {
                bits[i / 64] |= 1 << (i % 64);
            }
        }
        KnownNodes(bits)
    }
}

fn node_index() -> &'static NodeIndex {
    static INDEX: std::sync::OnceLock<NodeIndex> = std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let mut by_name: HashMap<&'static str, Vec<usize>> = HashMap::default();
        for (i, node) in all_tech().iter().enumerate() {
            by_name.entry(node.name).or_default().push(i);
        }
        let prerequisites = all_tech()
            .iter()
            .map(|node| {
                node.prerequisites
                    .iter()
                    .map(|&p| (p, by_name.get(p).and_then(|at| at.first().copied())))
                    .collect()
            })
            .collect();
        NodeIndex {
            by_name,
            prerequisites,
        }
    })
}

/// Whether people who know `known` could follow an explanation of `name`, by
/// any of the ways the tree has to it.
pub(crate) fn prerequisites_known(name: &str, known: &KnownBits) -> bool {
    node_index().by_name.get(name).is_none_or(|nodes| {
        nodes
            .iter()
            .any(|&i| all_tech()[i].prerequisites.iter().all(|p| known.knows(p)))
    })
}

fn node_evidence_kinds() -> &'static [Evidence] {
    static KINDS: std::sync::OnceLock<Vec<Evidence>> = std::sync::OnceLock::new();
    KINDS.get_or_init(|| all_tech().iter().map(|node| evidence_kind(node.name)).collect())
}

fn evidence_from(kind: Evidence, profile: &ResearchProfile) -> f32 {
    let practice = match kind {
        Evidence::Health => profile.healers as f32 * 0.08 + profile.research_sites * 0.20,
        Evidence::Food => profile.food_workers as f32 * 0.06 + profile.settled * 0.6,
        Evidence::Machines => profile.makers as f32 * 0.07 + profile.research_sites * 0.22,
        Evidence::Learning => (profile.scholars + profile.makers) as f32 * 0.025,
    };
    let experimentation = (profile.recent_experiments as f32 * 0.05).min(0.30);
    (0.20 + profile.literacy * 0.35 + practice + experimentation).clamp(0.10, 1.8)
}

/// A discoverer skilled at the related work remembers how they came to it.
fn credit_know_how<L: Learner>(org: &mut L, discovery: &str, tick: u64) {
    if let Some(skill) = discovery_skill(discovery).filter(|&s| org.skilled(s)) {
        let text = format!(
            "worked out {} after years of {}",
            discovery.replace('_', " "),
            L::skill_name(skill)
        );
        org.milestone(tick, text);
    }
}

#[cfg(test)]
fn researcher_score(org: &impl Learner, discovery: &str) -> f32 {
    researcher_score_with(org, discovery_skill(discovery))
}

fn researcher_score_with(org: &impl Learner, skill: Option<Skill>) -> f32 {
    let specialty = match org.specialty() {
        Some("scholar" | "teacher" | "scribe") => 0.35,
        Some("engineer" | "programmer" | "doctor") => 0.25,
        _ => 0.0,
    };
    // Whoever has done the related work longest is likeliest to see the next step.
    let hands_on = skill.map_or(0.0, |skill| org.level(skill) * 0.4);
    let studied = (org.learning().scholarship() * 0.15).min(0.3);
    org.learning().literacy() * 0.45 + org.curiosity() * 0.35 + specialty + hands_on + studied
}

pub(crate) fn seed_baseline_discoveries(organisms: &mut [impl Learner], tick: u64) {
    for org in organisms.iter_mut() {
        if !org.alive() {
            continue;
        }
        if !org.learning().discoveries().has(Hot::Foraging) {
            org.learning_mut()
                .discoveries_mut()
                .insert("foraging".to_string());
        }
        if tick >= 1200 && org.age() > 200 && !org.learning().discoveries().has(Hot::Fire) {
            org.learning_mut().discoveries_mut().insert("fire".to_string());
        }
        if tick >= 2400 && org.age() > 400 && !org.learning().discoveries().has(Hot::Shelter) {
            org.learning_mut().discoveries_mut().insert("shelter".to_string());
        }
        if tick >= 3600
            && org.age() > 600
            && !org.learning().discoveries().has(Hot::StoneTools)
            && org.learning().discoveries().has(Hot::Fire)
        {
            org.learning_mut()
                .discoveries_mut()
                .insert("stone_tools".to_string());
        }
    }
}

#[cfg(test)]
#[path = "tech_tests.rs"]
mod tests;
