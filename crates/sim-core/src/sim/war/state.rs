use super::{ports::*, warfare::BattleInstitutions};
use crate::hashing::FxHashMap as HashMap;

/// Battles, treaties and how tribes stand towards each other.
pub struct War {
    /// How weary of war each tribe is, and how many of its people have fallen.
    lineage_war_weariness: HashMap<String, super::war_weariness::WarWeariness>,
    battles: Vec<super::warfare::Battle>,
    next_battle_id: u32,
    treaties: Vec<super::warfare::Treaty>,
    diplomacy: super::diplomacy::Diplomacy,
    field_fortifications: Vec<super::warfare::FieldFortification>,
}

impl Default for War {
    fn default() -> Self {
        Self {
            lineage_war_weariness: HashMap::default(),
            battles: Vec::new(),
            next_battle_id: 1,
            treaties: Vec::new(),
            diplomacy: Default::default(),
            field_fortifications: Vec::new(),
        }
    }
}

use super::{
    diplomacy::Diplomacy,
    war_weariness::WarWeariness,
    warfare::{Battle, FieldFortification, Treaty},
};
impl War {
    pub(crate) fn from_saved(
        lineage_war_weariness: HashMap<String, WarWeariness>,
        field_fortifications: Vec<FieldFortification>,
        battles: Vec<Battle>,
        next_battle_id: u32,
        treaties: Vec<Treaty>,
        diplomacy: Diplomacy,
    ) -> Self {
        Self {
            lineage_war_weariness,
            field_fortifications,
            battles,
            next_battle_id,
            treaties,
            diplomacy,
        }
    }
    pub fn battles(&self) -> &[Battle] {
        &self.battles
    }
    pub fn treaties(&self) -> &[Treaty] {
        &self.treaties
    }
    pub fn diplomacy(&self) -> &Diplomacy {
        &self.diplomacy
    }
    pub(crate) fn fortifications(&self) -> &[FieldFortification] {
        &self.field_fortifications
    }
    pub(crate) fn fortify(&mut self, position: FieldFortification) {
        if let Some(f) = self
            .field_fortifications
            .iter_mut()
            .find(|f| f.x == position.x && f.y == position.y)
        {
            f.lineage_id = position.lineage_id;
        } else {
            self.field_fortifications.push(position);
        }
    }
    pub fn weariness(&self) -> &HashMap<String, WarWeariness> {
        &self.lineage_war_weariness
    }
    pub(crate) fn next_battle_id(&self) -> u32 {
        self.next_battle_id
    }
    pub(crate) fn mobilize(&mut self, battles: Vec<Battle>) {
        self.battles.extend(battles);
    }
    pub(crate) fn record_treaty(&mut self, treaty: Treaty) {
        self.treaties.push(treaty);
    }
    pub(crate) fn remove_forts(&mut self, removed: impl Fn((i32, i32)) -> bool) {
        self.field_fortifications.retain(|f| !removed((f.x, f.y)));
    }
    /// Stops every battle still being fought between the two, with nobody the winner.
    pub(super) fn call_off_battles(&mut self, a: &str, b: &str, now: u64) {
        let fights = |side: &[String], who: &str| side.iter().any(|l| l == who);
        for battle in self.battles.iter_mut().filter(|x| x.ended_tick.is_none()) {
            let (att, def) = (&battle.attackers, &battle.defenders);
            if (fights(att, a) && fights(def, b)) || (fights(att, b) && fights(def, a)) {
                battle.ended_tick = Some(now);
                battle.outcome = Some(super::warfare::BattleOutcome::Stalemate);
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn replace_treaties(&mut self, treaties: Vec<Treaty>) {
        self.treaties = treaties;
    }
    #[cfg(test)]
    pub(crate) fn staged_battles(&mut self) -> &mut [Battle] {
        &mut self.battles
    }
    pub(crate) fn resolve_battles(
        &mut self,
        tick: u64,
        rng: &mut rand_chacha::ChaCha8Rng,
        people: &mut [impl Combatant],
        events: &mut impl Dispatches,
        history: &mut impl Casualties,
        armies: BattleInstitutions<'_, impl Arms + Copy, impl Military, impl Defence, impl Earthworks>,
    ) {
        super::warfare::tick_battles(
            tick,
            rng,
            &mut self.battles,
            &mut self.treaties,
            people,
            events,
            history,
            armies,
            &self.field_fortifications,
        );
    }
    pub(super) fn diplomacy_mut(&mut self) -> &mut Diplomacy {
        &mut self.diplomacy
    }
    pub(super) fn weariness_mut(&mut self) -> &mut HashMap<String, WarWeariness> {
        &mut self.lineage_war_weariness
    }
    pub(super) fn treaties_mut(&mut self) -> &mut Vec<Treaty> {
        &mut self.treaties
    }
    #[cfg(test)]
    pub(crate) fn clear_forts(&mut self) {
        self.field_fortifications.clear();
    }
    #[cfg(test)]
    pub(crate) fn scenario(&mut self) -> &mut Diplomacy {
        &mut self.diplomacy
    }
    #[cfg(test)]
    pub(crate) fn clear_treaties(&mut self) {
        self.treaties.clear();
    }
    #[cfg(test)]
    pub(crate) fn clear_battles(&mut self) {
        self.battles.clear();
    }
    #[cfg(test)]
    pub(crate) fn clear_weariness(&mut self) {
        self.lineage_war_weariness.clear();
    }
}
#[cfg(test)]
impl War {
    pub(crate) fn staged_weariness(&mut self) -> &mut HashMap<String, WarWeariness> {
        &mut self.lineage_war_weariness
    }
}
