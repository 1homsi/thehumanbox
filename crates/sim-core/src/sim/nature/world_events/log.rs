use serde::{Deserialize, Serialize};
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub tick: u64,
    #[serde(rename = "type")]
    pub etype: String,
    pub actor: String,
    pub detail: String,
    /// Worth the player's attention (see `world_events::is_news`). The log's
    /// "important" view shows exactly these, so the sim and the client never
    /// disagree about what matters.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub news: bool,
}

pub(crate) const MAX_RECENT_EVENTS: usize = 600;

pub fn is_news(etype: &str) -> bool {
    matches!(
        etype,
        "prayer"
            | "answered"
            | "forsaken"
            | "outbreak"
            | "building_ruined"
            | "meteor"
            | "era"
            | "era_advance"
            | "era_branch"
            | "disease_death"
            | "smite"
            | "war_declared"
            | "battle"
            | "treaty"
            | "weather"
            | "drought"
            | "milestone"
            | "eruption"
            | "omen"
            | "earthquake"
            | "danger"
            | "theft"
            | "murder"
            | "trade_route"
    )
}

pub fn push_event(
    events: &mut std::collections::VecDeque<Event>,
    tick: u64,
    etype: &str,
    actor: &str,
    detail: &str,
) {
    events.push_back(Event {
        tick,
        etype: etype.to_string(),
        actor: actor.to_string(),
        detail: detail.to_string(),
        news: is_news(etype),
    });
    if events.len() > MAX_RECENT_EVENTS {
        // Everyday chatter makes room first, so prayers, ruins, plagues and
        // new ages stay in the log long after the small talk has scrolled
        // away. If the log is all news, the oldest goes.
        let chatter = events.iter().take(MAX_RECENT_EVENTS / 2).position(|e| !e.news);
        match chatter {
            Some(i) => {
                events.remove(i);
            }
            None => {
                events.pop_front();
            }
        }
    }
}
