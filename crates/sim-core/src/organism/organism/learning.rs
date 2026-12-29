use super::*;

/// A surprise this large doubles how much is learned from it.
const STARTLING: f32 = 0.3;
/// How much of a lesson goes to the general row once it holds something about that action.
const GENERAL_SHARE: f32 = 0.35;
const WATCHING_RATE: f32 = 0.08;
const REPLAY_RATE: f32 = 0.15;

impl Organism {
    pub fn learn(&mut self, perception: &str, action: usize, reward: f32, next_perception: &str) {
        self.learn_with_available_actions(perception, action, reward, next_perception, None);
    }

    pub fn learn_with_available_actions(
        &mut self,
        perception: &str,
        action: usize,
        reward: f32,
        next_perception: &str,
        next_available: Option<&[usize]>,
    ) {
        self.learn_transition(
            perception,
            action,
            reward,
            next_perception,
            next_available,
            None,
            false,
        );
    }

    /// Q-learning with a bounded, replacing trace for recent decisions.
    /// The trace gives earlier actions part of the current temporal-difference
    /// error without allocating another Q table or changing action eligibility.
    #[allow(clippy::too_many_arguments)]
    pub fn learn_transition(
        &mut self,
        perception: &str,
        action: usize,
        reward: f32,
        next_perception: &str,
        next_available: Option<&[usize]>,
        action_succeeded: Option<bool>,
        terminal: bool,
    ) {
        let best_next = if terminal {
            0.0
        } else {
            self.q_table
                .get(next_perception)
                .map(|r| match next_available {
                    Some(actions) => r.max_q_for_actions(actions),
                    None => r.max_q(),
                })
                .unwrap_or(0.0)
        };
        self.learn_from_best_next(perception, action, reward, best_next, action_succeeded, terminal);
    }

    pub fn learn_from_best_next(
        &mut self,
        perception: &str,
        action: usize,
        reward: f32,
        best_next: f32,
        action_succeeded: Option<bool>,
        terminal: bool,
    ) -> f32 {
        let alpha = (0.08 + self.traits.memory_strength.clamp(0.0, 1.0) * 0.14).clamp(0.08, 0.22);
        let gamma = (0.82 + self.traits.curiosity.clamp(0.0, 1.0) * 0.12).clamp(0.82, 0.94);
        let action_u16 = action as u16;
        let first_attempt = !self
            .q_table
            .get(perception)
            .is_some_and(|row| row.iter().any(|&(known, _)| known == action_u16));

        // Novel choices carry a small intrinsic reward. Curious organisms
        // value that first attempt more, while repeating an unrewarding
        // choice still receives the normal inactivity penalty.
        let novelty_reward = if first_attempt && reward >= 0.0 {
            0.004 + self.traits.curiosity.clamp(0.0, 1.0) * 0.008
        } else {
            0.0
        };
        let observed_reward = reward + novelty_reward;
        let effective_reward = if observed_reward < 0.0 {
            let fear_weight = 1.0 + self.traits.fear.clamp(0.0, 1.0) * 0.45;
            let resilience_softening = 1.0 - self.traits.resilience.clamp(0.0, 1.0) * 0.20;
            observed_reward * fear_weight * resilience_softening
        } else if observed_reward < 0.006 && !(action_succeeded == Some(true) && reward > 0.0) {
            // NOTE: the 0.006 threshold is calibrated, not arbitrary. The
            // first-attempt novelty bonus is `0.004 + curiosity * 0.008`, so
            // a cautious organism (curiosity 0.1) gets 0.0048 — *below* the
            // threshold and therefore penalised — while a curious one
            // (0.9) gets 0.0112 and is not. `organism_tests.rs::
            // curious_organisms_value_genuinely_new_choices` pins exactly
            // that split. Do not "fix" this into a plain `== 0.0` test
            // without re-tuning: it would make every organism's first
            // attempt net-positive and collapse the curiosity gradient.
            //
            // A known successful action with a positive reward is exempt.
            observed_reward - 0.006
        } else {
            observed_reward
        };

        // The first time something is done in just this situation, what they know of situations like it is the
        // best guess to start from, not nothing at all.
        let general_key = generalization_key(perception);
        let general = general_key.as_ref().and_then(|key| self.q_table.get(key));
        let expected = general.and_then(|row| {
            row.iter()
                .find(|&&(known, _)| known == action_u16)
                .map(|&(_, value)| value)
        });
        let old = match self.q_table.get(perception) {
            Some(row) if !first_attempt => row.get_q(action_u16),
            _ => expected.unwrap_or(0.0),
        };
        let td_error = effective_reward + gamma * best_next - old;
        // What comes as a surprise is learned from the most.
        let alpha = (alpha * (1.0 + (td_error.abs() / STARTLING).min(1.0))).min(0.45);
        if let Some(row) = self.q_table.get_mut(perception) {
            row.set_q(action_u16, old + alpha * td_error);
        } else {
            let mut row = QRow::default();
            row.set_q(action_u16, old + alpha * td_error);
            self.q_table.insert(perception.to_string(), row);
        }

        // Share experience between similar perceptions. These coarse rows use
        // the existing sparse table and save format, and learn more slowly
        // than the exact row so contradictory situations can remain distinct.
        // The first word on something weighs more: there is nothing yet to unlearn.
        if let Some(key) = general_key {
            let target = effective_reward + gamma * best_next;
            let share = if expected.is_some() { GENERAL_SHARE } else { 1.0 };
            self.nudge_general(key, action_u16, target, alpha * share);
        }

        // Replacing traces: each state/action receives the error only for its
        // most recent occurrence. Capped to four updates per tick and never
        // creates a new Q row if old experience has already been pruned.
        let mut weight = gamma * 0.45;
        for (state, previous_action) in self.learning_trace.iter().rev() {
            if state == perception && *previous_action == action_u16 {
                continue;
            }
            if let Some(row) = self.q_table.get_mut(state) {
                let old = row.get_q(*previous_action);
                row.set_q(*previous_action, old + alpha * td_error * weight);
            }
            weight *= gamma * 0.45;
        }
        if terminal {
            self.learning_trace.clear();
        } else {
            self.learning_trace
                .retain(|(s, a)| s != perception || *a != action_u16);
            if self.learning_trace.len() >= 4 {
                self.learning_trace.remove(0);
            }
            self.learning_trace.push((perception.to_string(), action_u16));
        }
        td_error
    }

    /// Moves what they make of `action` in situations like `key` towards `target`.
    fn nudge_general(&mut self, key: String, action: u16, target: f32, rate: f32) {
        let row = self.q_table.entry(key).or_default();
        let prior = row.get_q(action);
        row.set_q(action, prior + rate * (target - prior));
    }

    /// Learns from how it went for someone else in a situation like one they may meet themselves.
    pub fn learn_by_watching(&mut self, perception: &str, action: usize, outcome: f32) {
        if let (Some(key), Ok(action)) = (generalization_key(perception), u16::try_from(action)) {
            self.nudge_general(key, action, outcome, WATCHING_RATE);
        }
    }

    /// Goes over the day's surprises again in the night, so each teaches more than it did in passing. Returns what
    /// they wake up knowing that they did not know before.
    pub fn sleep_on_it(&mut self, tick: u64) -> Option<String> {
        use crate::organism::insight::{Doing, How, When};
        let mut woke_knowing = None;
        for m in self.insights.take_day() {
            if let Some(key) = generalization_key(&m.perception) {
                self.nudge_general(key, m.action, m.outcome, REPLAY_RATE);
            }
            let (Some(need), Some(doing)) = (When::of(&m.perception), Doing::of(usize::from(m.action)))
            else {
                continue;
            };
            if !doing.bears_on(need) {
                continue;
            }
            let idea = self
                .insights
                .feel(need, doing, m.advantage, 1.0, tick, How::Slept, "");
            if let Some(idea) = idea {
                woke_knowing.get_or_insert(idea.told());
            }
        }
        woke_knowing
    }

    /// A new insight shows on their face and in their thoughts, and in the story of their life when it is their first
    /// or `new` to their people. The story is short, and the rest of what they know is on their card.
    pub(crate) fn take_in(&mut self, told: &str, new: bool, tick: u64) {
        self.joy_ticks = (self.joy_ticks + 60).min(1200);
        if new || self.insights.known().len() == 1 {
            self.log_life(tick, "insight", told.to_string());
        }
        self.think(&format!("now I know: {told}"), tick);
    }
}
