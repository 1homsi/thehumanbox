use super::*;
use crate::organism::insight::{Doing, How, Moment, When};
use crate::organism::skills::Skill;

/// People this close (tiles, Manhattan) see how it went.
const SEEN_WITHIN: f32 = 5.0;
const MOST_ONLOOKERS: usize = 3;
/// Family this close at the day's end talk it over.
const HEARD_WITHIN: f32 = 12.0;
/// Only what goes clearly better or worse than usual catches anyone's eye.
const CATCHES_THE_EYE: f32 = 0.05;
/// What seeing it counts for, beside doing it.
const SEEING: f32 = 0.35;
/// How often one person shows the people around them something they know, in ticks.
pub(super) const SHOWS_EVERY: u64 = 90;

impl Simulation {
    /// What someone makes of how a thing they did turned out, beyond the situation itself: they learn it about the
    /// need they felt, they may sleep on it, and people beside them learn from it too.
    pub(super) fn take_the_lesson(
        &mut self,
        p: &PendingLearn,
        outcome: f32,
        surprise: f32,
        spatial: &SpatialIndex,
    ) {
        let (Some(need), Some(doing)) = (When::of(&p.perception), Doing::of(p.action)) else {
            return;
        };
        let tick = self.tick_count;
        let mind = &mut self.organisms[p.idx].insights;
        let advantage = mind.advantage(need, p.reward);
        mind.keep_moment(surprise, || Moment {
            perception: p.perception.clone(),
            action: p.action as u16,
            outcome,
            advantage,
            surprise,
        });
        let telling = doing.bears_on(need);
        let learned = telling
            .then(|| mind.feel(need, doing, advantage, 1.0, tick, How::Tried, ""))
            .flatten();
        if let Some(told) = learned.map(|i| i.told()) {
            self.tell_insight(p.idx, need, doing, told);
        }
        if advantage.abs() < CATCHES_THE_EYE {
            return;
        }
        let actor = &self.organisms[p.idx];
        let (x, y, lineage, id) = (actor.x, actor.y, actor.lineage_id, actor.id);
        let mut near = Vec::new();
        spatial.query_into(x as i32, y as i32, SEEN_WITHIN as i32, &mut near);
        near.sort_unstable();
        near.retain(|&i| {
            let o = &self.organisms[i];
            i != p.idx
                && o.alive
                && (o.x - x).abs() + (o.y - y).abs() <= SEEN_WITHIN
                && o.age_stage() != crate::sim::people::age_stage::AgeStage::Infant
                && (o.lineage_id == lineage || o.friends.contains_key(id.as_str()))
        });
        for i in near.into_iter().take(MOST_ONLOOKERS) {
            self.people.count_onlooker();
            let actor = self.organisms[p.idx].name.clone();
            let o = &mut self.organisms[i];
            o.learn_by_watching(&p.perception, p.action, outcome);
            if !telling {
                continue;
            }
            let learned = o
                .insights
                .feel(need, doing, advantage, SEEING, tick, How::Watched, &actor);
            if let Some(told) = learned.map(|i| i.told()) {
                self.tell_insight(i, need, doing, told);
            }
        }
    }

    pub(crate) fn work_circumstances(&self) -> Vec<When> {
        let raining = matches!(self.nature.weather().kind, 1 | 2);
        crate::sim::knowledge::world_ways::circumstances(self.tick_count, raining, self.season())
    }

    /// A try at some work went better or worse than a hand like theirs should expect. They, and whoever works beside
    /// them, take note of when it was.
    pub(crate) fn learn_when_it_pays(
        &mut self,
        idx: usize,
        skill: Skill,
        now: &[When],
        advantage: f32,
        near: &[usize],
    ) {
        if !crate::sim::knowledge::world_ways::WORK.contains(&skill) {
            return;
        }
        let tick = self.tick_count;
        let favour: f32 = now
            .iter()
            .map(|&w| crate::sim::knowledge::world_ways::way_of(self.world_seed, skill, w))
            .sum();
        let informed = self.organisms[idx].insights.knows_the_ways_of(skill);
        self.people.count_timing(informed, favour);
        let actor = &self.organisms[idx];
        let (x, y, lineage) = (actor.x, actor.y, actor.lineage_id);
        let onlooker = near.iter().copied().find(|&i| {
            let o = &self.organisms[i];
            i != idx && o.alive && o.lineage_id == lineage && (o.x - x).abs() + (o.y - y).abs() <= SEEN_WITHIN
        });
        let mind = &mut self.organisms[idx].insights;
        for idea in mind.feel_work(skill, now, advantage, 1.0, tick, How::Tried, "") {
            self.tell_insight(idx, idea.when, idea.doing, idea.told());
        }
        let Some(i) = onlooker else { return };
        self.people.count_onlooker();
        let name = self.organisms[idx].name.clone();
        let mind = &mut self.organisms[i].insights;
        for idea in mind.feel_work(skill, now, advantage, SEEING, tick, How::Watched, &name) {
            self.tell_insight(i, idea.when, idea.doing, idea.told());
        }
    }

    /// Someone with a moment to spare shows whoever is beside them the best thing they know and the other does not.
    pub(super) fn show_what_they_know(&mut self, idx: usize, spatial: &SpatialIndex, near: &mut Vec<usize>) {
        let teacher = &self.organisms[idx];
        let (x, y, lineage) = (teacher.x, teacher.y, teacher.lineage_id);
        spatial.query_into(x as i32, y as i32, 3, near);
        near.sort_unstable();
        let shown = near.iter().find_map(|&i| {
            let o = &self.organisms[i];
            let beside = i != idx && o.alive && (o.x - x).abs() + (o.y - y).abs() <= 3.0;
            if !beside
                || o.lineage_id != lineage
                || o.age_stage() == crate::sim::people::age_stage::AgeStage::Infant
            {
                return None;
            }
            teacher
                .insights
                .to_show(&o.insights)
                .map(|idea| (i, idea.clone()))
        });
        let Some((pupil, idea)) = shown else { return };
        let (name, tick) = (teacher.name.clone(), self.tick_count);
        let told = self.organisms[pupil].insights.be_shown(&idea, &name, tick).told();
        self.tell_insight(pupil, idea.when, idea.doing, told);
        let pupil = self.organisms[pupil].name.clone();
        self.organisms[idx].think(&format!("showing {pupil} what I know"), tick);
    }

    /// The night's part in learning, once a day for everyone.
    pub(crate) fn sleep_on_the_day(&mut self) {
        let tick = self.tick_count;
        for idx in 0..self.organisms.len() {
            if !self.organisms[idx].alive {
                continue;
            }
            if let Some(told) = self.organisms[idx].sleep_on_it(tick) {
                self.people.count_insight();
                self.organisms[idx].take_in(&told, false, tick);
            }
        }
        self.talk_by_the_fire();
    }

    /// At the end of the day the young hear one thing they did not know from a parent, and couples from each other.
    /// This is how what one person found out outlives them.
    fn talk_by_the_fire(&mut self) {
        use crate::sim::people::age_stage::AgeStage;
        let by_id: FxHashMap<crate::intern::Sym, usize> = (self.organisms.iter().enumerate())
            .filter(|(_, o)| o.alive)
            .map(|(i, o)| (o.id, i))
            .collect();
        for idx in 0..self.organisms.len() {
            let o = &self.organisms[idx];
            if !o.alive || o.age_stage() == AgeStage::Infant {
                continue;
            }
            let family = [
                Some(o.parent_id.as_str()),
                o.father_id.as_deref(),
                o.partner_id.as_deref(),
            ];
            let heard = family.into_iter().flatten().find_map(|id| {
                let teller = &self.organisms[*by_id.get(id)?];
                let near = (teller.x - o.x).abs() + (teller.y - o.y).abs() <= HEARD_WITHIN;
                let idea = near.then(|| teller.insights.to_show(&o.insights))??;
                Some((teller.name.clone(), idea.clone()))
            });
            if let Some((name, idea)) = heard {
                let told = self.organisms[idx]
                    .insights
                    .be_shown(&idea, &name, self.tick_count)
                    .told();
                self.tell_insight(idx, idea.when, idea.doing, told);
            }
        }
    }

    fn tell_insight(&mut self, idx: usize, when: When, doing: Doing, told: String) {
        self.people.count_insight();
        let tick = self.tick_count;
        let lineage = self.organisms[idx].lineage_id;
        let first =
            !self.organisms.iter().enumerate().any(|(i, o)| {
                i != idx && o.alive && o.lineage_id == lineage && o.insights.knows(when, doing)
            });
        self.organisms[idx].take_in(&told, first, tick);
        if first {
            // The first of their people to know it: that is news.
            let name = self.organisms[idx].name.clone();
            push_event(&mut self.events, tick, "insight", &name, &told);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mother who knows two things about fishing, her grown child beside her, and a stranger to them far off.
    fn hearth() -> Simulation {
        let mut sim = Simulation::new(11);
        sim.organisms.truncate(3);
        let (mother, lineage) = (sim.organisms[0].id.to_string(), sim.organisms[0].lineage_id);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            (o.x, o.y, o.age, o.max_age, o.alive) = (100.0 + i as f32, 100.0, 5_000, 9_000, true);
            o.lineage_id = lineage;
            o.insights.forget_all();
            (o.parent_id, o.father_id, o.partner_id) = (String::new(), None, None);
        }
        sim.organisms[1].parent_id = mother;
        sim.organisms[2].x = 160.0;
        for tick in 0..60 {
            for (when, went) in [(When::Morning, 0.4), (When::Rain, -0.4)] {
                let mind = &mut sim.organisms[0].insights;
                mind.feel_work(Skill::Fishing, &[when], went, 1.0, tick, How::Tried, "");
            }
        }
        sim
    }

    #[test]
    fn what_a_mother_found_out_outlives_her() {
        let mut sim = hearth();
        sim.sleep_on_the_day();
        assert_eq!(sim.organisms[1].insights.known().len(), 1, "one thing an evening");
        sim.sleep_on_the_day();
        let known = sim.organisms[1].insights.known();
        assert_eq!(known.len(), 2);
        assert!(known
            .iter()
            .all(|i| i.how == How::Taught && i.from == sim.organisms[0].name));
        assert!(
            sim.organisms[2].insights.is_empty(),
            "nobody told the one who was away"
        );
        sim.organisms[0].alive = false;
        sim.sleep_on_the_day();
        assert_eq!(sim.organisms[1].insights.known().len(), 2);
    }

    #[test]
    fn what_is_known_survives_saving_and_shows_on_the_card() {
        let mut sim = hearth();
        sim.sleep_on_the_day();
        let back = Simulation::from_save(11, sim.to_save_state());
        assert_eq!(back.organisms[1].insights, sim.organisms[1].insights);
        let card = serde_json::to_value(sim.organisms[1].to_detail_json()).unwrap();
        assert_eq!(card["insights"][0]["do"], "fishing");
        assert_eq!(card["insights"][0]["how"], "taught");
    }
}
