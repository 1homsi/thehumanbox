use super::*;
use crate::organism::people_index::PeopleIndex;
use rand::Rng;

impl Simulation {
    /// A round (to a snare, a weir or the granary) is walked a step a turn and kept nowhere, so between two
    /// raced turns it would be forgotten: walk it to its end here. A round that breaks off on the way (at food
    /// underfoot, say) leaves the choice behind at the tile it was made from, so they choose again.
    pub(super) fn finish_round(&mut self, idx: usize, choice: &mut Choice) {
        const LONGEST: usize = 24;
        let night = self.is_night();
        for _ in 0..LONGEST {
            let next = match choice.origin {
                "snare" => self.snare_round(idx, night),
                "weir" => self.weir_round(idx, night),
                "winter_ration" => self.winter_ration_step(idx).map(|(_, action)| action),
                _ => return,
            };
            let Some(next) = next else {
                return;
            };
            let Some(&(dx, dy)) = DIRECTIONS.get(next) else {
                choice.action = next;
                let o = &self.organisms[idx];
                choice.at = (o.x as i32, o.y as i32);
                return;
            };
            let o = &mut self.organisms[idx];
            o.x += dx as f32;
            o.y += dy as f32;
        }
    }

    fn snare_round(&self, idx: usize, night: bool) -> Option<usize> {
        let org = &self.organisms[idx];
        let site = crate::sim::actions::exploration::check_trap::due(org, self.tick_count)?;
        let (x, y) = (org.x as i32, org.y as i32);
        let distance = x.abs_diff(site.0) + y.abs_diff(site.1);
        if distance > 8
            || night
            || self.nature.weather().kind >= 2
            || org.intent.is_some()
            || org.journey.is_some()
            || org.work.is_some()
            || org.water_ticks != 0
            || org.directive_until > self.tick_count
            || org.energy <= 0.5
            || org.hydration <= 0.5
            || org.health <= 0.6
            || org.fear_level >= 0.4
            || !self.is_good_land_target(site.0, site.1)
            || !dry_line(&self.grid, (org.x, org.y), (site.0 as f32, site.1 as f32))
        {
            return None;
        }
        if distance <= 1 {
            return Some(123);
        }
        let action = org.toward_preview(site, &self.grid);
        let &(dx, dy) = DIRECTIONS.get(action)?;
        let (x, y) = (x + dx, y + dy);
        (x.abs_diff(site.0) + y.abs_diff(site.1) < distance
            && dry_tile(&self.grid, x, y)
            && self.grid.hazard_at(x, y) < 0.45)
            .then_some(action)
    }

    fn weir_round(&self, idx: usize, night: bool) -> Option<usize> {
        use crate::organism::organism::Carried;
        use crate::sim::config::DAY_LENGTH;
        let o = &self.organisms[idx];
        let (x, y, set, last) = o.water.weir()?;
        if night
            || self.nature.weather().kind >= 2
            || self.tick_count.saturating_sub(set) >= 3 * DAY_LENGTH
            || self.tick_count.saturating_sub(last) < DAY_LENGTH / 4
            || o.intent.is_some()
            || o.journey.is_some()
            || o.work.is_some()
            || o.directive_until > self.tick_count
            || o.travel.mounted_vehicle().is_some()
            || o.water_ticks > 0
            || o.energy < 0.55
            || o.hydration < 0.55
            || o.health < 0.65
            || o.fear_level >= 0.4
            || o.room_for(Carried::Food) == 0
        {
            return None;
        }
        let (a, b) = (o.x as i32, o.y as i32);
        let d = a.abs_diff(x).saturating_add(b.abs_diff(y));
        if !(1..=6).contains(&d)
            || self.grid.get(x, y) != Tile::Water
            || self.grid.depth_at(x, y) > 0.35
            || self.grid.hazard_at(x, y) >= 0.45
        {
            return None;
        }
        // Only take a short, unobstructed walk. Check the entire bank approach
        // before leaving, and stop one tile short of the channel.
        let safe = |i, j| {
            self.grid.get(i, j).road_ground()
                && dry_tile(&self.grid, i, j)
                && self.grid.hazard_at(i, j) < 0.45
        };
        if !safe(a, b) {
            return None;
        }
        if d == 1 {
            return Some(2183);
        }
        for horizontal in [true, false] {
            let (mut i, mut j) = (a, b);
            let mut first = None;
            for _ in 1..d {
                let step = if i != x && (horizontal || j == y) {
                    ((x - i).signum(), 0)
                } else {
                    (0, (y - j).signum())
                };
                i += step.0;
                j += step.1;
                if !safe(i, j) {
                    first = None;
                    break;
                }
                first.get_or_insert(step);
            }
            if let Some(step) = first {
                return DIRECTIONS.iter().position(|&s| s == step);
            }
        }
        None
    }
}

#[cfg(test)]
pub(super) fn choice_of(origin: &'static str, action: usize) -> Choice {
    Choice {
        action,
        thought: None,
        origin,
        at: (0, 0),
        rng: choice_rng(1, 0),
        flight: None,
        plan: None,
        mind: crate::organism::mind::IntentOp::Keep,
    }
}

#[test]
fn weir_round_reaches_a_dry_bank_and_respects_interruptions() {
    let mut s = Simulation::new(81);
    s.tick_count = 300;
    s.nature.weather_mut().kind = 0;
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.energy = 0.8;
    o.hydration = 0.8;
    o.health = 1.;
    o.fear_level = 0.;
    o.belongings.set_food(0);
    o.water.set_weir(Some((103, 101, 60, 60)));
    for i in 100..=103 {
        for j in 100..=101 {
            s.grid.set(i, j, Tile::Grass);
        }
    }
    s.grid.set(103, 101, Tile::Water);
    s.grid.depth[WorldGrid::idx(103, 101)] = 0.1;
    assert_eq!(s.weir_round(0, true), None);
    s.organisms[0].hydration = 0.3;
    assert_eq!(s.weir_round(0, false), None);
    s.organisms[0].hydration = 0.8;
    s.organisms[0].fear_level = 0.7;
    assert_eq!(s.weir_round(0, false), None);
    s.organisms[0].fear_level = 0.;
    s.organisms[0].directive_until = 301;
    assert_eq!(s.weir_round(0, false), None);
    s.organisms[0].directive_until = 0;
    s.grid.set(102, 100, Tile::Fire);
    s.grid.set(100, 101, Tile::Water);
    assert_eq!(s.weir_round(0, false), None);
    s.grid.set(100, 101, Tile::Grass);
    let mut raced = choice_of("weir", s.weir_round(0, false).unwrap());
    s.finish_round(0, &mut raced);
    assert_eq!((raced.action, raced.at), (2183, (102, 101)));
    (s.organisms[0].x, s.organisms[0].y) = (100., 100.);
    s.organisms[0].hunting.set_snare(Some(((100, 101), 0, 0)));
    assert_eq!(s.snare_round(0, false), Some(123));
    s.organisms[0].hunting.set_snare(Some(((103, 100), 0, 0)));
    s.grid.set(102, 100, Tile::Grass);
    let mut raced = choice_of("snare", s.snare_round(0, false).unwrap());
    s.finish_round(0, &mut raced);
    assert_eq!((raced.action, raced.at), (123, (102, 100)));
    s.grid.set(102, 100, Tile::Fire);
    (s.organisms[0].x, s.organisms[0].y) = (100., 100.);
    for expected in [(0, 1), (1, 0), (1, 0)] {
        let step = DIRECTIONS[s.weir_round(0, false).unwrap()];
        assert_eq!(step, expected);
        s.organisms[0].x += step.0 as f32;
        s.organisms[0].y += step.1 as f32;
    }
    assert_eq!(s.weir_round(0, false), Some(2183));
    s.grid.set(103, 101, Tile::Ice);
    assert_eq!(s.weir_round(0, false), None);
}

/// What a person chose this tick, worked out from the world as the choosing began (see
/// [`Simulation::org_choose`]); their turn applies it in order with everyone else's.
pub(crate) struct Choice {
    pub(super) action: usize,
    pub(super) thought: Option<String>,
    pub(super) origin: &'static str,
    /// The tile they chose from, and their random numbers after choosing: someone moved off it before
    /// their turn (pushed, or carried) chooses again from where they are, so a step aimed from the old tile
    /// cannot walk them into water.
    pub(super) at: (i32, i32),
    pub(super) rng: ChoiceRng,
    /// Fleeing a threat: where to keep running, and the fear it put them in.
    pub(super) flight: Option<(Option<(i32, i32)>, f32)>,
    pub(super) plan: Option<super::DormantPlan>,
    pub(super) mind: crate::organism::mind::IntentOp,
}

/// An action, its thought, where the choice came from, and a flight's course and fear.
type ChoiceParts = (
    usize,
    Option<String>,
    &'static str,
    Option<(Option<(i32, i32)>, f32)>,
    crate::organism::mind::IntentOp,
);

/// The random numbers one person's choice draws on, from the tick's seed and their place in the list: the
/// same whichever core works it out, and whatever order the cores take people in. A SplitMix64 stream:
/// seeding a full ChaCha generator for every person every tick cost more than the choice it served.
#[derive(Clone)]
pub(crate) struct ChoiceRng(u64);

pub(super) fn choice_rng(tick_seed: u64, idx: usize) -> ChoiceRng {
    ChoiceRng(tick_seed ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// Everyone's place in line this tick, `0..n` in an order drawn from `seed`. Turns are taken one at a time, so
/// whoever goes first has first pick of what there is not enough of, such as a place in a full tribe. Going down
/// the list gave that to the oldest families every tick.
pub(crate) fn turn_order(seed: u64, n: usize) -> Vec<usize> {
    let mut draw = ChoiceRng(seed ^ 0x6F72_6465_725F_6F66);
    let mut line: Vec<(u64, usize)> = (0..n).map(|i| (draw.next_u64(), i)).collect();
    line.sort_unstable();
    line.into_iter().map(|(_, i)| i).collect()
}

/// The random numbers one person's turn draws on once they have chosen. Their own, so what they roll does not
/// depend on who went before them or on how much those people rolled.
pub(crate) fn turn_rng(tick_seed: u64, idx: usize) -> rand_chacha::ChaCha8Rng {
    use rand::SeedableRng;
    let mut mixed = ChoiceRng(choice_rng(tick_seed, idx).0 ^ 0x7475_726E_5F72_6E67);
    rand_chacha::ChaCha8Rng::seed_from_u64(mixed.next_u64())
}

impl rand::TryRng for ChoiceRng {
    type Error = std::convert::Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok((self.try_next_u64()? >> 32) as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Ok(z ^ (z >> 31))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        for chunk in dst.chunks_mut(8) {
            let bytes = self.try_next_u64()?.to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Ok(())
    }
}

impl Simulation {
    /// Ready a person to choose: run down their memory of failed goals and, when nothing forces their hand,
    /// take up their tribe's current guidance. Runs in the in-order sensing pass, as it writes to them.
    pub(super) fn org_ready_to_choose(&mut self, s: &Sensed) {
        let idx = s.idx;
        self.organisms[idx].route.get_mut().decay_blocked();
        if s.storm_build.is_none() && self.flight(s).is_none() {
            self.refresh_lineage_guidance(idx);
        }
    }

    /// The threat a person runs from this tick, unless they are already home and sheltered from a pack.
    fn flight(&self, s: &Sensed) -> Option<((f32, f32, f32), bool)> {
        let home = (self.organisms[s.idx].home_x, self.organisms[s.idx].home_y);
        flight_threat(s.wolf_threat, s.threat_summoned, s.summoned_threat).filter(|&(_, from_pack)| {
            !(from_pack && (home.0 - s.ox).abs() < 1.0 && (home.1 - s.oy).abs() < 1.0)
        })
    }

    /// Choose this tick's action (storm needs, flight from a threat, else the learned policy and
    /// directives). Only reads the world: everyone chooses at once, on all cores (see `sim::par`), and
    /// [`Simulation::org_apply_choice`] makes the choice count in the person's turn.
    pub(super) fn org_choose(
        &self,
        s: &Sensed,
        spatial: &SpatialIndex,
        available_buf: &mut Vec<usize>,
        spatial_buf: &mut Vec<usize>,
        mut rng: ChoiceRng,
        people: Option<&PeopleIndex>,
    ) -> Choice {
        let o = &self.organisms[s.idx];
        let at = (o.x as i32, o.y as i32);
        let (action, thought, origin, flight, mind) =
            self.choose_from(s, spatial, available_buf, spatial_buf, &mut rng, people);
        Choice {
            action,
            thought,
            origin,
            at,
            rng,
            flight,
            plan: None,
            mind,
        }
    }

    fn choose_from(
        &self,
        s: &Sensed,
        spatial: &SpatialIndex,
        available_buf: &mut Vec<usize>,
        spatial_buf: &mut Vec<usize>,
        rng: &mut ChoiceRng,
        people: Option<&PeopleIndex>,
    ) -> ChoiceParts {
        let idx = s.idx;
        let (ox, oy) = (s.ox, s.oy);
        if self.flight(s).is_none() {
            if let Some(action) = self.flood_step(idx) {
                return (
                    action,
                    Some("making for dry ground".into()),
                    "emergency_reflex",
                    None,
                    crate::organism::mind::IntentOp::Done,
                );
            }
        }
        if let Some((action, thought)) = s.storm_build.clone() {
            return (
                action,
                thought,
                "emergency_reflex",
                None,
                crate::organism::mind::IntentOp::Done,
            );
        }
        if let Some(((dist, wx, wy), from_pack)) = self.flight(s) {
            let fdx = (ox - wx).signum();
            let fdy = (oy - wy).signum();
            // Set a distant flee target so they keep running after the wolf leaves range.
            // When home is near and lies on the far side from the threat, they run for home.
            let flee_dist = 20.0 + s.fear_trait * 30.0;
            let (hx, hy) = (self.organisms[idx].home_x, self.organisms[idx].home_y);
            // A summoned pack sends people home to shelter when home is within reach and the way there
            // is dry land (running home across water is how people drowned in the sweeps); otherwise
            // they run as they do from any beast.
            let shelter_near = (hx - ox).abs() + (hy - oy).abs() <= SHELTER_REACH;
            let shelter_dry = dry_line(&self.grid, (ox, oy), (hx, hy));
            let run_home = if from_pack {
                shelter_near && shelter_dry
            } else {
                home_is_the_way_out((hx, hy), (ox, oy), (wx, wy))
            };
            let (tx, ty) = if run_home {
                (hx.round() as i32, hy.round() as i32)
            } else {
                // A pack's direction uses sign_of: f32::signum would call a zero offset 1.
                let (pdx, pdy) = if from_pack {
                    (sign_of(ox - wx), sign_of(oy - wy))
                } else {
                    (fdx, fdy)
                };
                safe_flee_target(&self.grid, ox, oy, pdx, pdy, flee_dist)
            };
            // The step follows the way it is going: towards home when running there, else away.
            let (sx, sy) = if from_pack {
                if run_home {
                    (sign_of(hx - ox), sign_of(hy - oy))
                } else {
                    (sign_of(ox - wx), sign_of(oy - wy))
                }
            } else {
                (fdx, fdy)
            };
            let mut dir = match (sx as i32, sy as i32) {
                (0, -1) => 0,
                (0, 1) => 1,
                (-1, 0) => 2,
                (1, 0) => 3,
                (-1, -1) => 4,
                (1, -1) => 5,
                (-1, 1) => 6,
                (1, 1) => 7,
                _ => 0,
            };
            // A pack flight's immediate step never enters water: it takes the dry neighbour nearest
            // its target instead, or keeps the step if there is none.
            if from_pack && step_is_wet(&self.grid, ox, oy, dir) {
                dir = dry_step_towards(&self.grid, ox, oy, tx, ty).unwrap_or(dir);
            }
            // A pack flight never aims at water; with no dry target it keeps its old course.
            let wet_target = from_pack && self.grid.is_wet(self.grid.get(tx, ty), tx, ty);
            // The fear grows with closeness; a threat beyond the close range adds nothing.
            let fear = (self.organisms[idx].fear_level + 0.07 + ((2.5 - dist) * 0.02).max(0.0)).min(1.0);
            return (
                dir,
                Some(format!("{}! run!", s.threat_kind.name())),
                "emergency_reflex",
                Some(((!wet_target).then_some((tx, ty)), fear)),
                crate::organism::mind::IntentOp::Done,
            );
        }
        let org = &self.organisms[idx];
        let (oa_ix, oa_iy) = (org.x as i32, org.y as i32);
        // Short daylight inspection after escape reflexes, never instead of
        // an existing commitment. Leave distant snares until the owner returns.
        if let Some(action) = self.snare_round(idx, s.night) {
            return (
                action,
                Some("checking the traps".into()),
                "snare",
                None,
                crate::organism::mind::IntentOp::Keep,
            );
        }
        if org.water.weir().is_some() {
            if let Some(action) = self.weir_round(idx, s.night) {
                return (
                    action,
                    Some("checking the fish basket".into()),
                    "weir",
                    None,
                    crate::organism::mind::IntentOp::Keep,
                );
            }
        }
        if org.energy < 0.28 && org.belongings.food() == 0 {
            if let Some((_, action)) = self.winter_ration_step(idx) {
                return (
                    action,
                    Some("going for winter grain".into()),
                    "winter_ration",
                    None,
                    crate::organism::mind::IntentOp::Keep,
                );
            }
        }
        crate::sim::actions::available_actions_into(
            self,
            idx,
            oa_ix,
            oa_iy,
            spatial,
            available_buf,
            spatial_buf,
        );
        let q_seen = org.q_table.contains_key(&s.perception);
        let active_directive = (self.tick_count < org.directive_until && !org.directive.is_empty())
            .then(|| org.directive.clone());
        // Only labels the decision below, so it must not plan a route or touch the route memory.
        let active_wander_action = org
            .wander_target
            .map(|target| org.toward_preview(target, &self.grid));
        spatial.query_into(oa_ix, oa_iy, 16, spatial_buf);
        // Preserve population order for tie-breaking and resource followers.
        spatial_buf.sort_unstable();
        let mut mind = crate::organism::mind::IntentOp::Keep;
        let chosen = org.decide(
            &self.grid,
            self.settlements.buildings(),
            self.tick_count,
            s.epsilon,
            &self.organisms,
            s.night,
            self.nature.weather().kind,
            rng,
            s.animal_near,
            &s.perception,
            available_buf,
            Some(spatial_buf),
            people,
            &mut mind,
            self.customs_of(org.lineage_id.as_str()),
        );
        let origin = if matches!(mind, crate::organism::mind::IntentOp::Set(_))
            || (org.intent.is_some() && mind == crate::organism::mind::IntentOp::Keep)
        {
            "intent"
        } else if active_wander_action == Some(chosen.0) {
            "soft_wander"
        } else if active_directive
            .as_deref()
            .is_some_and(|directive| directive_aligns_action(directive, chosen.0))
        {
            "soft_directive"
        } else if q_seen {
            "learned_q"
        } else {
            "seed_or_explore"
        };
        (chosen.0, chosen.1, origin, None, mind)
    }

    pub(super) fn apply_mind(&mut self, idx: usize, op: crate::organism::mind::IntentOp, dormant: bool) {
        use crate::organism::mind::IntentOp;
        if op != IntentOp::Keep {
            self.learn_from_a_spent_intent(idx);
        }
        let o = &mut self.organisms[idx];
        if !dormant {
            o.rethink = false;
        }
        if o.journey.is_none() && o.is_rooted() {
            let here = (o.x as i32, o.y as i32);
            if o.wander_target
                .is_some_and(|t| crate::organism::mind::chebyshev(here, t) <= 3)
            {
                o.wander_target = None;
            }
        }
        match op {
            IntentOp::Keep => {}
            IntentOp::Set(intent) => o.intent = Some(intent),
            IntentOp::Done => o.intent = None,
            IntentOp::Rethink => {
                o.intent = None;
                o.rethink = true;
            }
        }
    }

    fn learn_from_a_spent_intent(&mut self, idx: usize) {
        use crate::organism::mind::{chebyshev, Purpose, SIGHT};
        let Some(intent) = self.organisms[idx].intent else {
            return;
        };
        let o = &mut self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        if intent.purpose != Purpose::Food || chebyshev(here, intent.target) > SIGHT {
            return;
        }
        if self.grid.get(intent.target.0, intent.target.1) != Tile::Food && o.energy < 0.95 {
            if let Some(v) = o.food_memory.get_mut(&intent.target) {
                *v *= 0.15;
            }
        }
    }

    /// Make a person's choice count, in their turn: a ferry or a boat takes precedence, a flight sets their
    /// course and fear, goals walled off by terrain are dropped, and a retreat from danger is committed to.
    pub(super) fn org_apply_choice(&mut self, f: &mut OrgFrame<'_>, choice: Choice) {
        let idx = f.idx;
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let choice = if here == choice.at {
            choice
        } else {
            // Choose from where they stand now: a flight's dry step is judged from this tile, not the old one.
            f.ox = self.organisms[idx].x;
            f.oy = self.organisms[idx].y;
            let sensed = f.sensed_copy();
            let (mut available, mut nearby) = (Vec::new(), Vec::new());
            self.org_choose(&sensed, f.spatial, &mut available, &mut nearby, choice.rng, None)
        };
        self.apply_mind(idx, choice.mind, f.dormant);
        let (action, new_thought, decision_origin) = if let Some(boat_action) = self.boat_action(idx) {
            // Paddling over a river is a step on the way to what they were doing.
            if boat_action.2 != crate::sim::transport::own_boats::ORIGIN {
                self.organisms[idx].intent = None;
            }
            boat_action
        } else {
            if let Some((target, fear)) = choice.flight {
                if target.is_some() {
                    self.organisms[idx].wander_target = target;
                }
                self.organisms[idx].fear_level = fear;
            }
            (choice.action, choice.thought, choice.origin)
        };
        *self.decision_counts.entry(decision_origin).or_insert(0) += 1;
        self.organisms[idx].last_action = u16::try_from(action).ok();
        if let Some(ref t) = new_thought {
            self.organisms[idx].think(t, self.tick_count);
        }
        // A goal walled off by mountains or water is given up rather than
        // paced at forever.
        {
            let o = &mut self.organisms[idx];
            let blocked = o.route.get_mut().unreachable.take();
            if let Some(goal) = blocked {
                let mut gave_up = false;
                if o.journey.as_ref().is_some_and(|j| j.target == goal) {
                    o.journey = None;
                    gave_up = true;
                }
                if o.wander_target == Some(goal) {
                    o.wander_target = None;
                    gave_up = true;
                }
                if gave_up {
                    o.think("the way is blocked", self.tick_count);
                }
            }
        }
        // A single step away from remembered danger or fire was undone by the
        // next tick's routine, so people flip-flopped on the spot. Commit to the
        // retreat by aiming the wander target further along the flee step.
        if action < 8 && retreating(new_thought.as_deref()) {
            let (dx, dy) = DIRECTIONS[action];
            let o = &mut self.organisms[idx];
            let (ox, oy) = (o.x as i32, o.y as i32);
            // A journey that leads back toward the danger is abandoned, or it
            // walks them straight back on the next tick.
            if o.journey
                .as_ref()
                .is_some_and(|j| (j.target.0 - ox) * dx + (j.target.1 - oy) * dy < 0)
            {
                o.journey = None;
            }
            if o.journey.is_none() {
                o.wander_target = Some((
                    (ox + dx * 8).clamp(1, WIDTH as i32 - 2),
                    (oy + dy * 8).clamp(1, HEIGHT as i32 - 2),
                ));
            }
        }

        f.action = action;
        f.decision_origin = decision_origin;
        f.new_thought = new_thought;
    }
}

/// Whether this is what someone thinks as they back away from fire or a place they remember as dangerous.
pub(super) fn retreating(thought: Option<&str>) -> bool {
    matches!(thought, Some("avoiding danger" | "heat dangerous"))
}

/// True when home is within 40 tiles and lies on the far side of the threat from the person, so running for home is running away.
/// How far (Manhattan tiles) home may be for people to run there from a summoned pack.
const SHELTER_REACH: f32 = 30.0;

/// The threat a person runs from this tick, and whether it is a summoned pack. A wild wolf counts when it is
/// within 2.5 tiles, as it always has; otherwise the nearest summoned wolf within the alarm radius does.
fn flight_threat(
    wild: Option<(f32, f32, f32)>,
    wild_is_summoned: bool,
    pack: Option<(f32, f32, f32)>,
) -> Option<((f32, f32, f32), bool)> {
    match wild {
        Some(w) if w.0 <= 2.5 && !wild_is_summoned => Some((w, false)),
        _ => pack.map(|p| (p, true)),
    }
}

/// The sign of an offset: -1, 0 or 1. Unlike `f32::signum`, a zero offset gives 0.
fn sign_of(d: f32) -> f32 {
    if d > 0.0 {
        1.0
    } else if d < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// The eight steps a person can take, in the order their action numbers use (see `decide`).
const STEPS: [(i32, i32); 8] = [
    (0, -1),
    (0, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];

/// True when a step onto this tile keeps a person out of water and fire.
fn dry_tile(grid: &WorldGrid, x: i32, y: i32) -> bool {
    let tile = grid.get(x, y);
    tile.walkable() && tile != Tile::Fire && !grid.is_wet(tile, x, y)
}

/// True when the step in direction `dir` from (ox, oy) lands in water.
fn step_is_wet(grid: &WorldGrid, ox: f32, oy: f32, dir: usize) -> bool {
    let (dx, dy) = STEPS[dir];
    let (x, y) = (ox as i32 + dx, oy as i32 + dy);
    grid.is_wet(grid.get(x, y), x, y)
}

/// The action number of the dry neighbour nearest (tx, ty), or None when every neighbour is wet.
fn dry_step_towards(grid: &WorldGrid, ox: f32, oy: f32, tx: i32, ty: i32) -> Option<usize> {
    let (ix, iy) = (ox as i32, oy as i32);
    (0..8)
        .filter(|&d| {
            let (dx, dy) = STEPS[d];
            dry_tile(grid, ix + dx, iy + dy)
        })
        .min_by_key(|&d| {
            let (dx, dy) = STEPS[d];
            (tx - (ix + dx)).abs() + (ty - (iy + dy)).abs()
        })
}

/// True when every tile on the straight line from `from` to `to` is dry ground a person can walk on.
/// A hut at the end is allowed: it is the shelter itself, and people walk up to its doorstep.
fn dry_line(grid: &WorldGrid, from: (f32, f32), to: (f32, f32)) -> bool {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).ceil().max(1.0) as i32;
    (0..=steps).all(|s| {
        let t = s as f32 / steps as f32;
        let x = (from.0 + (to.0 - from.0) * t).round() as i32;
        let y = (from.1 + (to.1 - from.1) * t).round() as i32;
        let end_hut = s == steps && grid.get(x, y) == Tile::Hut;
        end_hut || dry_tile(grid, x, y)
    })
}

pub(super) fn home_is_the_way_out(home: (f32, f32), me: (f32, f32), threat: (f32, f32)) -> bool {
    let (hx, hy) = home;
    let (ox, oy) = me;
    let (wx, wy) = threat;
    (hx - ox).abs().max((hy - oy).abs()) <= 40.0 && (hx - ox) * (ox - wx) + (hy - oy) * (oy - wy) > 0.0
}

#[cfg(test)]
mod tests {
    use super::home_is_the_way_out;

    #[test]
    fn home_behind_you_is_the_way_out_and_home_past_the_wolf_is_not() {
        // A wolf to the west: home to the east is away from it.
        assert!(home_is_the_way_out((30.0, 10.0), (20.0, 10.0), (15.0, 10.0)));
        // Home to the west is past the wolf.
        assert!(!home_is_the_way_out((12.0, 10.0), (20.0, 10.0), (15.0, 10.0)));
        // Home far away is not an escape, even on the far side.
        assert!(!home_is_the_way_out((90.0, 10.0), (20.0, 10.0), (15.0, 10.0)));
    }
}

#[cfg(test)]
mod choice_rng_tests {
    use super::*;
    use rand::RngExt;

    #[test]
    fn a_person_draws_the_same_numbers_for_the_same_tick_and_different_ones_from_their_neighbour() {
        let draw = |idx| {
            let mut rng = choice_rng(42, idx);
            (0..4).map(|_| rng.random::<u64>()).collect::<Vec<_>>()
        };
        assert_eq!(draw(3), draw(3));
        assert_ne!(draw(3), draw(4));
    }

    #[test]
    fn a_turn_draws_on_other_numbers_than_the_choice_before_it() {
        let turn = |idx| turn_rng(42, idx).random::<u64>();
        assert_eq!(turn(3), turn(3));
        assert_ne!(turn(3), turn(4));
        assert_ne!(turn(3), choice_rng(42, 3).random::<u64>());
    }

    #[test]
    fn everyone_takes_one_turn_and_each_is_first_as_often_as_the_rest() {
        let mut line = turn_order(7, 500);
        line.sort_unstable();
        assert!(line.into_iter().eq(0..500));
        let mut first = [0u32; 10];
        for seed in 0..20_000 {
            first[turn_order(seed, 10)[0]] += 1;
        }
        // 2,000 each, give or take five standard deviations.
        assert!(first.iter().all(|n| (1_790..=2_210).contains(n)), "{first:?}");
    }
}
