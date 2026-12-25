use super::ports::*;
use super::{StrategyCampaignRecord, StrategyObjective};
use crate::hashing::FxHashSet as HashSet;

pub(crate) trait Strategies: World {
    fn start_strategy_objective(&mut self, lineage_id: &str, strategy: &str, expires_tick: u64) {
        let now = self.now();
        self.resolve_strategy_objective_expirations();
        let duration = expires_tick.saturating_sub(now);
        let target = duration.div_ceil(2).clamp(30, 1_200) as u32;
        let continue_existing = self
            .tribes()
            .lineage_strategy_objectives
            .get(lineage_id)
            .is_some_and(|objective| {
                objective.strategy == strategy
                    && objective.failed_tick.is_none()
                    && objective.expires_tick > now
            });

        if continue_existing {
            if let Some(objective) = self.tribes_mut().lineage_strategy_objectives.get_mut(lineage_id) {
                objective.expires_tick = expires_tick;
                if objective.completed_tick.is_none() {
                    objective.target = objective.target.max(target);
                }
            }
            return;
        }

        let redirected = self
            .tribes()
            .lineage_strategy_objectives
            .get(lineage_id)
            .filter(|objective| {
                objective.completed_tick.is_none()
                    && objective.failed_tick.is_none()
                    && objective.expires_tick > now
            })
            .cloned();
        if let Some(objective) = redirected {
            self.archive_strategy_campaign(
                lineage_id,
                &objective,
                "redirected",
                Some("player_redirected"),
                now,
            );
            let lineage_name = self
                .tribes()
                .lineage_names
                .get(lineage_id)
                .cloned()
                .unwrap_or_else(|| "A lineage".to_string());
            self.event(
                now,
                "strategy_redirected",
                Who::Named(&lineage_name),
                &format!(
                    "redirected from {} to {} after {}/{} effort",
                    objective.strategy, strategy, objective.progress, objective.target
                ),
            );
        }

        self.tribes_mut().lineage_strategy_objectives.insert(
            lineage_id.to_string(),
            StrategyObjective {
                strategy: strategy.to_string(),
                started_tick: now,
                expires_tick,
                progress: 0,
                target,
                completed_tick: None,
                failed_tick: None,
            },
        );
    }

    fn archive_strategy_campaign(
        &mut self,
        lineage_id: &str,
        objective: &StrategyObjective,
        outcome: &str,
        reason: Option<&str>,
        ended_tick: u64,
    ) {
        let lineage_name = self
            .tribes()
            .lineage_names
            .get(lineage_id)
            .cloned()
            .unwrap_or_else(|| lineage_id.chars().take(8).collect());
        self.tribes_mut()
            .lineage_strategy_history
            .push_back(StrategyCampaignRecord {
                lineage_id: lineage_id.to_string(),
                lineage_name,
                strategy: objective.strategy.clone(),
                started_tick: objective.started_tick,
                ended_tick,
                progress: objective.progress,
                target: objective.target,
                outcome: outcome.to_string(),
                reason: reason.map(str::to_string),
            });
        while self.tribes().lineage_strategy_history.len() > 40 {
            self.tribes_mut().lineage_strategy_history.pop_front();
        }
    }

    fn record_strategy_progress(&mut self, lineage_id: &str, strategy: &str) {
        let now = self.now();
        let completed_objective = {
            let Some(objective) = self.tribes_mut().lineage_strategy_objectives.get_mut(lineage_id) else {
                return;
            };
            if objective.strategy != strategy
                || objective.expires_tick <= now
                || objective.completed_tick.is_some()
                || objective.failed_tick.is_some()
            {
                return;
            }

            objective.target = objective.target.max(1);
            objective.progress = objective.progress.min(objective.target);
            objective.progress = objective.progress.saturating_add(1).min(objective.target);
            if objective.progress < objective.target {
                None
            } else {
                objective.completed_tick = Some(now);
                Some(objective.clone())
            }
        };

        let Some(completed_objective) = completed_objective else {
            return;
        };

        let lineage_name = self
            .tribes()
            .lineage_names
            .get(lineage_id)
            .cloned()
            .unwrap_or_else(|| "A lineage".to_string());
        let reward_description = match strategy {
            "hunt" => "stockpiled food after a successful hunt",
            "explore" => "returned with trail maps and renewed curiosity",
            "settle" => "gathered a communal reserve of building materials",
            "trade" => "shared the profits of a prosperous trade campaign",
            "defend" => "rallied behind stronger health and courage",
            _ => "completed its shared objective",
        };

        for organism in self
            .people_mut()
            .iter_mut()
            .filter(|organism| organism.alive() && organism.lineage_id() == lineage_id)
        {
            organism.set_hope((organism.hope() + 0.10).min(1.0));
            organism.set_joy_ticks(organism.joy_ticks().saturating_add(180).min(1_200));
            organism.attribute(format!("campaign:{strategy}"));
            match strategy {
                "hunt" => organism.set_inv_food(organism.inv_food().saturating_add(1).min(9)),
                "explore" => {
                    organism.set_curiosity_drive((organism.curiosity_drive() + 0.12).min(1.0));
                    let maps = organism.trail_maps();
                    *maps = maps.saturating_add(1).min(3);
                }
                "settle" => {
                    organism.set_inv_wood(organism.inv_wood().saturating_add(1).min(9));
                    organism.set_inv_stone(organism.inv_stone().saturating_add(1).min(9));
                }
                "trade" => organism.set_wealth(organism.wealth().saturating_add(3)),
                "defend" => {
                    organism.set_health((organism.health() + 0.10).min(1.0));
                    organism.set_fear_level((organism.fear_level() - 0.12).max(0.0));
                }
                _ => {}
            }
        }

        self.archive_strategy_campaign(lineage_id, &completed_objective, "completed", None, now);
        let story = format!("{lineage_name} {reward_description}");
        self.event(
            now,
            "strategy_complete",
            Who::Named(&lineage_name),
            reward_description,
        );
        self.story(StoryEntry {
            tick: now,
            org_name: lineage_name,
            lineage_id: lineage_id.to_string(),
            story,
        });
        while self.story_count() > 80 {
            self.forget_story();
        }
    }

    fn resolve_strategy_objective_expirations(&mut self) {
        let now = self.now();
        let expired_lineages: Vec<String> = self
            .tribes()
            .lineage_strategy_objectives
            .iter()
            .filter(|(_, objective)| {
                objective.expires_tick <= now
                    && objective.completed_tick.is_none()
                    && objective.failed_tick.is_none()
            })
            .map(|(lineage_id, _)| lineage_id.clone())
            .collect();

        for lineage_id in expired_lineages {
            let expired_objective = {
                let Some(objective) = self.tribes_mut().lineage_strategy_objectives.get_mut(&lineage_id)
                else {
                    continue;
                };
                objective.failed_tick = Some(now);
                objective.clone()
            };

            for organism in self
                .people_mut()
                .iter_mut()
                .filter(|organism| organism.alive() && organism.lineage_id() == lineage_id)
            {
                organism.set_hope((organism.hope() - 0.04).max(0.0));
                organism.set_boredom((organism.boredom() + 0.03).min(1.0));
            }

            self.archive_strategy_campaign(&lineage_id, &expired_objective, "expired", Some("deadline"), now);
            let lineage_name = self
                .tribes()
                .lineage_names
                .get(&lineage_id)
                .cloned()
                .unwrap_or_else(|| "A lineage".to_string());
            let detail = format!(
                "fell short of the {} objective at {}/{} effort",
                expired_objective.strategy, expired_objective.progress, expired_objective.target
            );
            self.event(now, "strategy_failed", Who::Named(&lineage_name), &detail);
            self.story(StoryEntry {
                tick: now,
                org_name: lineage_name.clone(),
                lineage_id: lineage_id.clone(),
                story: format!("{lineage_name} {detail}"),
            });
            while self.story_count() > 80 {
                self.forget_story();
            }
        }

        let current_tick = now;
        self.tribes_mut()
            .lineage_strategies
            .retain(|_, (_, expires_tick)| *expires_tick > current_tick);
        self.tribes_mut()
            .lineage_strategy_objectives
            .retain(|_, objective| {
                objective.expires_tick > current_tick
                    || objective
                        .completed_tick
                        .or(objective.failed_tick)
                        .is_some_and(|ended_tick| current_tick.saturating_sub(ended_tick) <= 30)
            });
    }

    fn resolve_extinct_strategy_objectives(&mut self) {
        let now = self.now();
        let living_lineages: HashSet<String> = self
            .people()
            .iter()
            .filter(|organism| organism.alive() || organism.pending())
            .map(|organism| organism.lineage_id().to_string())
            .collect();
        let extinct_objectives: Vec<(String, StrategyObjective)> = self
            .tribes()
            .lineage_strategy_objectives
            .iter()
            .filter(|(lineage_id, _)| !living_lineages.contains(*lineage_id))
            .map(|(lineage_id, objective)| (lineage_id.clone(), objective.clone()))
            .collect();

        for (lineage_id, mut objective) in extinct_objectives {
            self.tribes_mut()
                .lineage_strategy_objectives
                .swap_remove(&lineage_id);
            self.tribes_mut().lineage_strategies.swap_remove(&lineage_id);
            if objective.completed_tick.is_some() || objective.failed_tick.is_some() {
                continue;
            }

            objective.failed_tick = Some(now);
            self.archive_strategy_campaign(&lineage_id, &objective, "failed", Some("lineage_extinct"), now);
            let lineage_name = self
                .tribes()
                .lineage_names
                .get(&lineage_id)
                .cloned()
                .unwrap_or_else(|| lineage_id.chars().take(8).collect());
            self.event(
                now,
                "strategy_failed",
                Who::Named(&lineage_name),
                &format!(
                    "the {} objective ended when the lineage vanished",
                    objective.strategy
                ),
            );
        }
    }
}
impl<T: World> Strategies for T {}
