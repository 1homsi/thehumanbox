use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::relations::Relations;
use super::warfare::War;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiplomacyStats {
    pub wars_by_reason: BTreeMap<&'static str, u32>,
    pub outcomes: BTreeMap<&'static str, u32>,
    pub allies_joined: u32,
    pub relief_shipments: u32,
    pub relief_food: u32,
    pub tribute_shipments: u32,
    pub towns_ceded: u32,
    pub raids: u32,
    pub front_battles: u32,
    pub nations_formed: u32,
    pub nations_dissolved: u32,
    pub nations_annexed: u32,
    pub unions: u32,
    pub protected: u32,
    pub secessions: u32,
    pub civil_wars: u32,
    pub successions: u32,
    pub new_dynasties: u32,
    pub royal_marriages: u32,
    pub claims_pressed: u32,
    pub succession_wars: u32,
    pub faith_converts: u32,
    pub shared_festivals: u32,
    pub role_changes: u32,
    pub role_buildings: u32,
    pub supply_sent: u32,
    pub supply_delivered: u32,
    pub supply_within: u32,
    pub supply_between: u32,
    pub supply_on_roads: u32,
    pub supply_units: [u32; 3],
    pub wars_proclaimed: u32,
    pub wars_ended_by_signing: u32,
    pub peace_talks: u32,
    /// Peace talks that failed for want of a common language.
    pub peace_talks_failed: u32,
    pub attack_allies_joined: u32,
    pub calls_refused: u32,
    pub losses: u32,
    pub vengeance: u32,
    pub vengeance_blows: u32,
    pub blood_prices: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Diplomacy {
    #[serde(skip_serializing_if = "Relations::is_empty")]
    pub relations: Relations,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub wars: Vec<War>,
    pub next_war_id: u32,
    /// Killings whose close family still hold them against someone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub losses: Vec<super::vengeance::Loss>,
    #[serde(skip)]
    pub stats: DiplomacyStats,
}

impl Diplomacy {
    pub fn is_empty(&self) -> bool {
        self.relations.is_empty() && self.wars.is_empty() && self.next_war_id == 0 && self.losses.is_empty()
    }
}

pub(crate) enum Exchange {
    Supply {
        good: usize,
        amount: u32,
        on_road: bool,
        within: bool,
    },
    Relief(u32),
    TributeShipments,
    SupplyDelivered,
    Successions,
    NewDynasties,
    ClaimsPressed,
    RoyalMarriages,
    FaithConverts,
    NationsFormed,
    NationsAnnexed,
    NationsDissolved,
    Protected,
    Unions,
    Secessions,
    CivilWars,
    RoleBuildings,
    RoleChanges,
    SharedFestivals,
}
impl super::War {
    pub(crate) fn record(&mut self, event: Exchange) {
        let stats = &mut self.diplomacy_mut().stats;
        match event {
            Exchange::Supply {
                good,
                amount,
                on_road,
                within,
            } => {
                stats.supply_sent += 1;
                stats.supply_units[good] += amount;
                if on_road {
                    stats.supply_on_roads += 1;
                }
                if within {
                    stats.supply_within += 1;
                } else {
                    stats.supply_between += 1;
                }
            }
            Exchange::Relief(sent) => {
                stats.relief_shipments += 1;
                stats.relief_food += sent;
            }
            Exchange::TributeShipments => stats.tribute_shipments += 1,
            Exchange::SupplyDelivered => stats.supply_delivered += 1,
            Exchange::Successions => stats.successions += 1,
            Exchange::NewDynasties => stats.new_dynasties += 1,
            Exchange::ClaimsPressed => stats.claims_pressed += 1,
            Exchange::RoyalMarriages => stats.royal_marriages += 1,
            Exchange::FaithConverts => stats.faith_converts += 1,
            Exchange::NationsFormed => stats.nations_formed += 1,
            Exchange::NationsAnnexed => stats.nations_annexed += 1,
            Exchange::NationsDissolved => stats.nations_dissolved += 1,
            Exchange::Protected => stats.protected += 1,
            Exchange::Unions => stats.unions += 1,
            Exchange::Secessions => stats.secessions += 1,
            Exchange::CivilWars => stats.civil_wars += 1,
            Exchange::RoleBuildings => stats.role_buildings += 1,
            Exchange::RoleChanges => stats.role_changes += 1,
            Exchange::SharedFestivals => stats.shared_festivals += 1,
        }
    }
}
