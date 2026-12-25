//! What families do with their idle time.
//!
//! A child keeps close to the nearest available parent. When neither is available it
//! keeps close to the family home. Near that anchor, a child plays with a
//! child of the same lineage who is also close by, so small groups form
//! around the homes. An elder sits beside the campfire at night, and the
//! children who gather there learn a little from them.
//!
//! Short social walks use precise intents. Longer trips use wander targets, so
//! the choice of action still decides how a person moves. Positioning comes
//! first: the learning bonus is small.

use super::age_stage::AgeStage;
use crate::hashing::FxHashMap;
use crate::organism::mind::{Intent, Purpose};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::world::tiles::Tile;

/// A child further than this from its anchor (mother, father or home) is walked back to it.
const KEEP_CLOSE: i32 = 4;
/// Playmates must be this close to the anchor, so play stays near home.
const PLAY_RANGE: i32 = 4;
/// How far an elder will walk to reach a campfire at night.
const FIRE_REACH: i32 = 8;
/// Children this close to an elder who sits by the fire may learn from them.
const LESSON_RANGE: i32 = 3;
/// Literacy a child gains per lesson by the fire. Small on purpose.
const LESSON_LITERACY: f32 = 0.0006;

pub(crate) fn chebyshev(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// A deterministic offset in `-range..=range`, different for each person and tick.
pub(crate) fn spread(idx: usize, tick: u64, salt: u64, range: i32) -> i32 {
    let h = (idx as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(tick.wrapping_mul(31))
        .wrapping_add(salt.wrapping_mul(7919));
    let span = (2 * range + 1) as u64;
    (h % span) as i32 - range
}

impl Simulation {
    /// Gives an idle person somewhere to be. Does nothing for anyone already walking somewhere.
    pub(crate) fn assign_family_outing(
        &mut self,
        idx: usize,
        spatial: &SpatialIndex,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    ) {
        {
            let o = &self.organisms[idx];
            if !o.alive
                || (o.age_stage() == AgeStage::Child
                    && super::routine::lunch_break(self.tick_count % crate::sim::cosmos::DAY_LENGTH))
                || o.journey.is_some()
                || o.intent.is_some()
                || o.wander_target.is_some()
                || o.energy < 0.35
                || o.hydration < 0.35
                || o.fear_level > 0.5
            {
                return;
            }
        }
        match AgeStage::from_age(self.organisms[idx].age, self.organisms[idx].max_age) {
            AgeStage::Infant => self.keep_with_anchor(idx, spatial, org_idx_by_id, false),
            AgeStage::Child => self.keep_with_anchor(idx, spatial, org_idx_by_id, true),
            AgeStage::Elder if self.is_night() => self.sit_by_the_fire(idx, spatial),
            AgeStage::Adult | AgeStage::Teen
                if self.nature.weather().kind < 2 && self.on_minute(90, idx as u64) =>
            {
                if self.is_night() {
                    self.join_fire(idx);
                } else {
                    self.walk_with_partner(idx, org_idx_by_id);
                }
            }
            _ => {}
        }
    }

    // Ordinary wander targets are discarded within six tiles. Once both paths
    // are checked, promote each short walk to an exact, interruptible intent.
    fn start_social_walk(&mut self, idx: usize, thought: &'static str) {
        let purpose = if self.is_night() {
            Purpose::Home
        } else {
            Purpose::Play
        };
        let o = &mut self.organisms[idx];
        let Some(target) = o.wander_target.take() else {
            return;
        };
        let here = (o.x as i32, o.y as i32);
        o.intent = Some(Intent::new(
            purpose,
            here,
            target,
            0,
            None,
            thought,
            self.tick_count,
        ));
        o.think(thought, self.tick_count);
    }

    fn join_fire(&mut self, idx: usize) {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        let Some(fire) = o.nearest_visible(&self.grid, Tile::Campfire, FIRE_REACH) else {
            return;
        };
        let seats = [
            (1, 0),
            (0, 1),
            (-1, 0),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ];
        if chebyshev(here, fire) <= 1 {
            return;
        }
        for k in 0..seats.len() {
            let (dx, dy) = seats[(idx + k) % seats.len()];
            if self.set_outing_target(idx, (fire.0 + dx, fire.1 + dy)) {
                self.start_social_walk(idx, "gathering by the fire");
                break;
            }
        }
    }

    fn walk_with_partner(&mut self, idx: usize, ids: &FxHashMap<crate::intern::Sym, usize>) {
        let o = &self.organisms[idx];
        let Some(&mate) = o.partner_id.as_deref().and_then(|id| ids.get(id)) else {
            return;
        };
        let other = &self.organisms[mate];
        if !other.alive
            || other.partner_id.as_deref() != Some(o.id.as_str())
            || other.fear_level > 0.5
            || other.energy < 0.35
            || other.hydration < 0.35
            || other.journey.is_some()
            || other.intent.is_some()
            || other.wander_target.is_some()
            || idx == mate
        {
            return;
        }
        let here = (o.x as i32, o.y as i32);
        let there = (other.x as i32, other.y as i32);
        if chebyshev(here, there) > 3 {
            return;
        }
        let tick = self.tick_count;
        // Reserve two neighbouring destinations together. Never leave either partner
        // committed to a walk if the other side of the path is blocked.
        let step = if spread(idx, tick, 4, 2) > 0 { 2 } else { -2 };
        let target = (here.0 + step, here.1 + spread(idx, tick, 3, 1));
        let beside = (target.0, target.1 + if there.1 > here.1 { 1 } else { -1 });
        if self.set_outing_target(idx, target) {
            if self.set_outing_target(mate, beside) {
                for i in [idx, mate] {
                    self.start_social_walk(i, "walking hand in hand");
                }
            } else {
                self.organisms[idx].wander_target = None;
            }
        }
    }

    /// Do not send a child after a parent leaving on an expedition.
    fn living_guardian(
        &self,
        idx: usize,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    ) -> Option<usize> {
        let o = &self.organisms[idx];
        [Some(o.parent_id.as_str()), o.father_id.as_deref()]
            .into_iter()
            .flatten()
            .filter(|id| !id.is_empty())
            .filter_map(|id| org_idx_by_id.get(id).copied())
            .filter(|&g| {
                let parent = &self.organisms[g];
                g != idx
                    && parent.alive
                    && parent.journey.is_none()
                    && parent.water_ticks == 0
                    && parent.mounted_vehicle.is_none()
                    && !o
                        .route
                        .borrow()
                        .recently_blocked((parent.x as i32, parent.y as i32))
            })
            .min_by_key(|&g| {
                let parent = &self.organisms[g];
                chebyshev((o.x as i32, o.y as i32), (parent.x as i32, parent.y as i32))
            })
    }

    /// Keeps a child (or an infant, which does not play) beside its anchor, and lets a child play with a playmate near it.
    fn keep_with_anchor(
        &mut self,
        idx: usize,
        spatial: &SpatialIndex,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
        may_play: bool,
    ) {
        let tick = self.tick_count;
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        // In school hours a child's anchor is the school of its tribe (see `working_day`), not its mother.
        let pupil = &self.organisms[idx];
        let lid = pupil.lineage_id;
        let school = if may_play
            && pupil.sickness.infection() < 0.4
            && pupil.energy >= 0.4
            && pupil.hydration >= 0.4
        {
            self.local_school(idx)
        } else {
            None
        };
        let anchor = match (school, self.living_guardian(idx, org_idx_by_id)) {
            (Some(s), _) => s,
            (None, Some(g)) => (self.organisms[g].x as i32, self.organisms[g].y as i32),
            (None, None) => (
                self.organisms[idx].home_x as i32,
                self.organisms[idx].home_y as i32,
            ),
        };
        if chebyshev(here, anchor) > KEEP_CLOSE {
            let target = (
                anchor.0 + spread(idx, tick, 1, 1),
                anchor.1 + spread(idx, tick, 2, 1),
            );
            if school.is_some() {
                if self.set_outing_target(idx, target) {
                    self.organisms[idx].think("going to school", tick);
                }
                return;
            }
            // A single random offset can land in water or inside a wall.
            // Try the rest of the doorstep before abandoning the reunion.
            let nearby = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (anchor.0 + dx, anchor.1 + dy)));
            for site in std::iter::once(target).chain(nearby) {
                let tile = self.grid.get(site.0, site.1);
                if !tile.walkable() || tile == Tile::Ice || self.grid.is_wet(tile, site.0, site.1) {
                    continue;
                }
                if self.set_outing_target(idx, site) {
                    if chebyshev(here, anchor) <= KEEP_CLOSE + 2 {
                        self.start_social_walk(idx, "returning to family");
                    }
                    break;
                }
            }
            return;
        }
        if !may_play
            || self.nature.weather().kind >= 2
            || self.is_night()
            || school.is_some()
            || !self.on_minute(120, idx as u64 % 60)
        {
            return;
        }
        let mate = spatial
            .query(anchor.0, anchor.1, PLAY_RANGE + 2)
            .into_iter()
            .filter(|&i| i != idx)
            .filter(|&i| {
                let o = &self.organisms[i];
                o.alive
                    && o.energy >= 0.35
                    && o.hydration >= 0.35
                    && o.fear_level <= 0.5
                    && o.journey.is_none()
                    && o.intent.is_none()
                    && o.lineage_id == lid
                    && AgeStage::from_age(o.age, o.max_age) == AgeStage::Child
                    && chebyshev((o.x as i32, o.y as i32), anchor) <= PLAY_RANGE
            })
            .min_by_key(|&i| {
                let o = &self.organisms[i];
                ((o.x as i32 - here.0).abs() + (o.y as i32 - here.1).abs(), i)
            });
        if let Some(mate) = mate {
            let target = (self.organisms[mate].x as i32, self.organisms[mate].y as i32);
            // A tag at arm's length reverses the chase. Keep the escape inside
            // the guardian's play area, even at the edge of the village.
            if chebyshev(target, here) <= 1 && self.organisms[mate].wander_target.is_none() {
                for (dx, dy) in [(2, 0), (0, 2), (-2, 0), (0, -2)]
                    .into_iter()
                    .cycle()
                    .skip((tick / 120) as usize % 4)
                    .take(4)
                {
                    let escape = (here.0 + dx, here.1 + dy);
                    if chebyshev(escape, anchor) <= PLAY_RANGE
                        && chebyshev(escape, target) >= 2
                        && self.set_outing_target(idx, escape)
                    {
                        if self.set_outing_target(mate, here) {
                            self.start_social_walk(idx, "running away in tag");
                            self.start_social_walk(mate, "playing tag");
                            return;
                        }
                        self.organisms[idx].wander_target = None;
                    }
                }
            }
            if self.set_outing_target(idx, target) {
                self.start_social_walk(idx, "playing with friends");
            }
        }
    }

    /// An elder with no other business walks to the nearest campfire after dark and sits beside it.
    /// Children who gather there learn a little from them (see `teach_by_the_fire`).
    fn sit_by_the_fire(&mut self, idx: usize, spatial: &SpatialIndex) {
        let tick = self.tick_count;
        if self.on_minute(90, idx as u64) {
            let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            if let Some(fire) = self.organisms[idx].nearest_visible(&self.grid, Tile::Campfire, FIRE_REACH) {
                if chebyshev(here, fire) > 1 && self.set_outing_target(idx, fire) {
                    self.organisms[idx].think("sitting by the fire", tick);
                }
            }
        }
        if self.on_minute(30, idx as u64) {
            self.teach_by_the_fire(idx, spatial);
        }
    }

    /// Children within reach of an elder who sits by the fire gain a little
    /// literacy, and the old ways of the work the elder is best at.
    fn teach_by_the_fire(&mut self, idx: usize, spatial: &SpatialIndex) {
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let at_fire = (-1i32..=1)
            .any(|dx| (-1i32..=1).any(|dy| self.grid.get(here.0 + dx, here.1 + dy) == Tile::Campfire));
        if !at_fire {
            return;
        }
        let lid = self.organisms[idx].lineage_id;
        let pupils: Vec<usize> = spatial
            .query(here.0, here.1, LESSON_RANGE + 1)
            .into_iter()
            .filter(|&i| {
                let o = &self.organisms[i];
                i != idx
                    && o.alive
                    && o.lineage_id == lid
                    && AgeStage::from_age(o.age, o.max_age) == AgeStage::Child
                    && chebyshev((o.x as i32, o.y as i32), here) <= LESSON_RANGE
            })
            .collect();
        for &p in &pupils {
            let pupil = &mut self.organisms[p];
            pupil.knowledge.practise_reading(LESSON_LITERACY, 1.0);
        }
        self.pass_on_the_old_ways(idx, &pupils);
        self.tell_of_a_loss(idx, &pupils);
    }

    /// An elder who still heeds what a death taught them tells the children
    /// of it, and the children take a share of the caution.
    fn tell_of_a_loss(&mut self, idx: usize, pupils: &[usize]) {
        use crate::organism::lessons::TOLD;
        let Some(&lesson) = self.organisms[idx].knowledge.lessons().heeded().first() else {
            return;
        };
        if pupils.is_empty() {
            return;
        }
        let told = self.organisms[idx].knowledge.lessons().strength(lesson) * TOLD;
        let tick = self.tick_count;
        let thought = format!("telling the children of {}", lesson.told_as());
        self.organisms[idx].think(&thought, tick);
        for &p in pupils {
            self.organisms[p].knowledge.lessons_mut().learn(lesson, told);
        }
    }

    /// A skilled elder tells the children by the fire how the work is done: half
    /// what watching it done would teach, and never past the elder.
    fn pass_on_the_old_ways(&mut self, idx: usize, pupils: &[usize]) {
        use crate::organism::skills;
        let Some((skill, level)) = self.organisms[idx]
            .skills
            .best()
            .filter(|&(_, l)| l >= skills::SKILLED)
        else {
            return;
        };
        if pupils.is_empty() {
            return;
        }
        let tick = self.tick_count;
        let elder_id = self.organisms[idx].id;
        let elder_name = self.organisms[idx].name.clone();
        let thought = format!("telling the children how {} is done", skill.name());
        self.organisms[idx].think(&thought, tick);
        for &p in pupils {
            let (before, after) = {
                let o = &mut self.organisms[p];
                let aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
                let before = o.skills.level(skill);
                o.skills.set(
                    skill,
                    before + skills::watching_gain(before, level, aptitude) * 0.5,
                );
                (before, o.skills.level(skill))
            };
            // The first telling of a kind of work is remembered, whatever the
            // child already knew of it.
            let told = format!("heard the old ways of {} from", skill.name());
            let first = !self.organisms[p]
                .life_log
                .iter()
                .any(|e| e.text.starts_with(&told));
            if after > before && first {
                self.organisms[p].log_life_rel(
                    tick,
                    "learned",
                    format!("{} {}", told, elder_name),
                    Some(elder_id.to_string()),
                    Some(elder_name.clone()),
                );
            }
        }
    }

    /// Sets a walk toward `target` when it is a reachable land tile and the person has not just been blocked on the way.
    pub(crate) fn set_outing_target(&mut self, idx: usize, target: (i32, i32)) -> bool {
        if !self.is_good_land_target(target.0, target.1)
            || self.organisms[idx].route.borrow().recently_blocked(target)
        {
            return false;
        }
        self.organisms[idx].wander_target = Some(target);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::cosmos::DAY_LENGTH;

    /// A small world of grass around (100, 100), with the first four people only,
    /// so no stranger is near the test people.
    fn open_ground() -> Simulation {
        let mut sim = Simulation::new(61);
        sim.organisms.truncate(4);
        for x in 90..=120 {
            for y in 90..=110 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim
    }

    fn place(sim: &mut Simulation, idx: usize, x: f32, y: f32) {
        let o = &mut sim.organisms[idx];
        o.alive = true;
        o.x = x;
        o.y = y;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.fear_level = 0.0;
        o.journey = None;
        o.wander_target = None;
    }

    fn make_child(sim: &mut Simulation, child: usize, mother: usize) {
        let mother_id = sim.organisms[mother].id;
        let lineage = sim.organisms[mother].lineage_id;
        let (hx, hy) = (sim.organisms[mother].x, sim.organisms[mother].y);
        let o = &mut sim.organisms[child];
        o.parent_id = mother_id.to_string();
        o.father_id = None;
        o.lineage_id = lineage;
        o.max_age = 4000;
        o.age = 400;
        o.home_x = hx;
        o.home_y = hy;
    }

    fn index_of(sim: &Simulation) -> FxHashMap<crate::intern::Sym, usize> {
        sim.organisms.iter().enumerate().map(|(i, o)| (o.id, i)).collect()
    }

    /// A tick that is in the same cadence slot as `idx` for `modulus`, near `base`.
    fn cadence_tick(base: u64, modulus: u64, idx: usize) -> u64 {
        base - base % modulus + idx as u64 % modulus
    }

    #[test]
    fn a_child_rejoins_the_nearer_parent_instead_of_chasing_an_expedition() {
        let mut sim = open_ground();
        place(&mut sim, 0, 118., 100.);
        place(&mut sim, 1, 100., 100.);
        place(&mut sim, 2, 106., 100.);
        make_child(&mut sim, 1, 0);
        sim.organisms[1].father_id = Some(sim.organisms[2].id.to_string());
        sim.organisms[0].begin_journey((230, 100), "seeking open land", 5000);
        sim.tick_count = 5000;
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);
        sim.assign_family_outing(1, &spatial, &ids);
        let target = sim.organisms[1].intent.expect("finish the last few steps").target;
        assert!(chebyshev(target, (106, 100)) <= 1);
        assert!(sim.organisms[1].wander_target.is_none());
        sim.organisms[1].intent = None;
        sim.organisms[1].home_x = 102.;
        sim.organisms[2].alive = false;
        sim.assign_family_outing(1, &spatial, &ids);
        assert!(sim.organisms[1].wander_target.is_none());
    }

    #[test]
    fn a_child_who_has_drifted_off_is_walked_back_beside_its_mother() {
        let mut sim = open_ground();
        let (mother, child) = (0, 1);
        place(&mut sim, mother, 100.0, 100.0);
        place(&mut sim, child, 112.0, 100.0);
        make_child(&mut sim, child, mother);
        sim.tick_count = 5000;
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);

        sim.assign_family_outing(child, &spatial, &ids);

        let target = sim.organisms[child]
            .wander_target
            .expect("the child is walked back");
        assert!(
            chebyshev(target, (100, 100)) <= 1,
            "target {target:?} is not beside the mother"
        );
    }

    #[test]
    fn a_child_beside_its_mother_plays_with_a_playmate_near_home() {
        let mut sim = open_ground();
        let (mother, child, mate) = (0, 1, 2);
        place(&mut sim, mother, 100.0, 100.0);
        place(&mut sim, child, 101.0, 100.0);
        place(&mut sim, mate, 103.0, 102.0);
        make_child(&mut sim, child, mother);
        make_child(&mut sim, mate, mother);
        sim.organisms[mate].lineage_id = sim.organisms[mother].lineage_id;
        sim.tick_count = cadence_tick(5000, 120, child);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);

        sim.assign_family_outing(child, &spatial, &ids);

        assert_eq!(sim.organisms[child].intent.unwrap().target, (103, 102));
        assert_eq!(sim.organisms[child].thought, "playing with friends");
    }

    #[test]
    fn an_orphan_keeps_to_the_family_home() {
        let mut sim = open_ground();
        let child = 1;
        place(&mut sim, child, 120.0, 100.0);
        make_child(&mut sim, child, 0);
        sim.organisms[child].parent_id = "gone".into();
        sim.organisms[child].home_x = 100.0;
        sim.organisms[child].home_y = 100.0;
        sim.tick_count = 5000;
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);

        sim.assign_family_outing(child, &spatial, &ids);

        let target = sim.organisms[child].wander_target.expect("walks home");
        assert!(chebyshev(target, (100, 100)) <= 1);
    }

    #[test]
    fn a_skilled_elder_by_the_fire_passes_the_old_ways_to_the_children() {
        use crate::organism::skills::Skill;
        let mut sim = open_ground();
        let (elder, child) = (0, 1);
        place(&mut sim, elder, 103.0, 100.0);
        sim.organisms[elder].age = 3000;
        sim.organisms[elder].max_age = 4000;
        sim.organisms[elder].skills = Default::default();
        sim.organisms[elder].skills.set(Skill::Fishing, 0.8);
        make_child(&mut sim, child, elder);
        sim.organisms[child].skills = Default::default();
        sim.organisms[child].x = 104.0;
        sim.organisms[child].y = 101.0;
        sim.grid.set(104, 100, Tile::Campfire);
        let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
        let told = |sim: &Simulation| {
            sim.organisms[child]
                .life_log
                .iter()
                .filter(|e| e.text.starts_with("heard the old ways of fishing from"))
                .count()
        };
        sim.teach_by_the_fire(elder, &spatial);
        assert_eq!(told(&sim), 1, "the first telling is remembered");
        for _ in 0..9 {
            sim.teach_by_the_fire(elder, &spatial);
        }
        let learned = sim.organisms[child].skills.level(Skill::Fishing);
        assert!(learned > 0.01 && learned < 0.8, "{learned}");
        assert_eq!(told(&sim), 1, "and only the first");
    }

    #[test]
    fn an_elder_who_saw_a_drowning_tells_the_children_and_they_grow_wary() {
        use crate::organism::lessons::{Lesson, HEEDED};
        let mut sim = open_ground();
        let (elder, child) = (0, 1);
        place(&mut sim, elder, 103.0, 100.0);
        sim.organisms[elder].age = 3000;
        sim.organisms[elder].max_age = 4000;
        *sim.organisms[elder].knowledge.lessons_mut() = Default::default();
        sim.organisms[elder]
            .knowledge
            .lessons_mut()
            .learn(Lesson::Water, 1.0);
        make_child(&mut sim, child, elder);
        *sim.organisms[child].knowledge.lessons_mut() = Default::default();
        sim.organisms[child].x = 104.0;
        sim.organisms[child].y = 101.0;
        sim.grid.set(104, 100, Tile::Campfire);
        let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
        sim.teach_by_the_fire(elder, &spatial);
        assert!(sim.organisms[child].knowledge.lessons().strength(Lesson::Water) >= HEEDED);
        assert_eq!(
            sim.organisms[elder].thought,
            "telling the children of the drowning"
        );
    }

    #[test]
    fn an_elder_walks_to_the_campfire_after_dark_and_children_there_learn_a_little() {
        let mut sim = open_ground();
        let (elder, child) = (0, 1);
        place(&mut sim, elder, 100.0, 100.0);
        place(&mut sim, child, 110.0, 100.0);
        sim.organisms[elder].age = 3000;
        sim.organisms[elder].max_age = 4000;
        make_child(&mut sim, child, elder);
        sim.grid.set(104, 100, Tile::Campfire);
        let night = 3 * DAY_LENGTH + DAY_LENGTH * 9 / 10;
        sim.tick_count = cadence_tick(night, 90, elder);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);

        sim.assign_family_outing(elder, &spatial, &ids);
        assert_eq!(sim.organisms[elder].wander_target, Some((104, 100)));

        // Sitting by the fire, the elder teaches the child nearby.
        sim.organisms[elder].x = 104.0;
        sim.organisms[elder].wander_target = None;
        sim.organisms[child].x = 106.0;
        sim.organisms[child].knowledge.set_literacy(0.0);
        sim.tick_count = cadence_tick(night, 30, elder);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        sim.assign_family_outing(elder, &spatial, &ids);
        assert!(sim.organisms[child].knowledge.literacy() > 0.0);
    }

    #[test]
    fn an_elder_does_not_leave_its_place_for_the_fire_by_day() {
        let mut sim = open_ground();
        let elder = 0;
        place(&mut sim, elder, 100.0, 100.0);
        sim.organisms[elder].age = 3000;
        sim.organisms[elder].max_age = 4000;
        sim.grid.set(104, 100, Tile::Campfire);
        sim.tick_count = cadence_tick(DAY_LENGTH * 3 + 10, 90, elder);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let ids = index_of(&sim);

        sim.assign_family_outing(elder, &spatial, &ids);

        assert!(sim.organisms[elder].wander_target.is_none());
    }

    #[test]
    fn tag_turns_the_chaser_into_the_runner() {
        let mut sim = open_ground();
        for idx in 0..3 {
            place(&mut sim, idx, 100.0 + idx as f32, 100.0);
        }
        make_child(&mut sim, 1, 0);
        make_child(&mut sim, 2, 0);
        sim.tick_count = cadence_tick(5000, 120, 1);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        sim.assign_family_outing(1, &spatial, &index_of(&sim));
        assert_eq!(sim.organisms[2].intent.unwrap().target, (101, 100));
        let tick = sim.tick_count + 1;
        for child in [1, 2] {
            let o = &mut sim.organisms[child];
            o.tick_inner_state(0, false, false, 0, tick, false, &sim.grid);
            assert!(matches!(
                o.pursue(&o.intent.unwrap(), &sim.grid, tick, true),
                crate::organism::mind::Pursuit::Step(_)
            ));
        }
        let escape = sim.organisms[1].intent.unwrap().target;
        assert!(chebyshev(escape, (100, 100)) <= PLAY_RANGE && chebyshev(escape, (102, 100)) >= 2);
    }

    #[test]
    fn partners_walk_abreast_without_interrupting_a_trip() {
        let mut sim = open_ground();
        for i in 0..2 {
            place(&mut sim, i, 100.0, 100.0 + i as f32);
            sim.organisms[i].partner_id = Some(sim.organisms[1 - i].id.to_string());
        }
        let ids = index_of(&sim);
        sim.organisms[1].wander_target = Some((111, 102));
        sim.walk_with_partner(0, &ids);
        assert_eq!(sim.organisms[0].wander_target, None);
        sim.organisms[1].wander_target = None;
        sim.walk_with_partner(0, &ids);
        assert_eq!(
            chebyshev(
                sim.organisms[0].intent.unwrap().target,
                sim.organisms[1].intent.unwrap().target
            ),
            1
        );
    }

    #[test]
    fn a_fire_seat_is_an_exact_night_destination() {
        let mut sim = open_ground();
        place(&mut sim, 0, 100., 100.);
        sim.tick_count = DAY_LENGTH * 3 + 450;
        sim.grid.set(104, 100, Tile::Campfire);
        sim.join_fire(0);
        let walk = sim.organisms[0].intent.unwrap();
        assert!(walk.purpose.fits_night());
        assert_eq!(walk.reach, 0);
        assert_eq!(chebyshev(walk.target, (104, 100)), 1);
    }
}
