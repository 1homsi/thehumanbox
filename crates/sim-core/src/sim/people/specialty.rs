use crate::sim::tribes::eras::Era;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Specialty {
    Farmer,
    Smith,
    Hunter,
    Healer,
    Scholar,
    Merchant,
    Soldier,
    Builder,
    Priest,
    Artist,
    Engineer,
    Sailor,
    Miner,
    Weaver,
    Baker,
    Brewer,
    Carpenter,
    Mason,
    Scribe,
    Banker,
    Doctor,
    Teacher,
    Lawyer,
    Officer,
    Pilot,
    Programmer,
    Journalist,
    Actor,
    Athlete,
    Politician,
}

impl Specialty {
    pub fn name(self) -> &'static str {
        match self {
            Specialty::Farmer => "farmer",
            Specialty::Smith => "smith",
            Specialty::Hunter => "hunter",
            Specialty::Healer => "healer",
            Specialty::Scholar => "scholar",
            Specialty::Merchant => "merchant",
            Specialty::Soldier => "soldier",
            Specialty::Builder => "builder",
            Specialty::Priest => "priest",
            Specialty::Artist => "artist",
            Specialty::Engineer => "engineer",
            Specialty::Sailor => "sailor",
            Specialty::Miner => "miner",
            Specialty::Weaver => "weaver",
            Specialty::Baker => "baker",
            Specialty::Brewer => "brewer",
            Specialty::Carpenter => "carpenter",
            Specialty::Mason => "mason",
            Specialty::Scribe => "scribe",
            Specialty::Banker => "banker",
            Specialty::Doctor => "doctor",
            Specialty::Teacher => "teacher",
            Specialty::Lawyer => "lawyer",
            Specialty::Officer => "officer",
            Specialty::Pilot => "pilot",
            Specialty::Programmer => "programmer",
            Specialty::Journalist => "journalist",
            Specialty::Actor => "actor",
            Specialty::Athlete => "athlete",
            Specialty::Politician => "politician",
        }
    }

    pub fn era_unlock(self) -> Era {
        match self {
            Specialty::Farmer
            | Specialty::Hunter
            | Specialty::Healer
            | Specialty::Builder
            | Specialty::Priest
            | Specialty::Artist => Era::Stone,
            Specialty::Smith
            | Specialty::Merchant
            | Specialty::Soldier
            | Specialty::Sailor
            | Specialty::Miner
            | Specialty::Weaver
            | Specialty::Baker
            | Specialty::Brewer
            | Specialty::Carpenter
            | Specialty::Mason => Era::Bronze,
            Specialty::Scholar | Specialty::Scribe | Specialty::Engineer => Era::Iron,
            Specialty::Banker
            | Specialty::Doctor
            | Specialty::Teacher
            | Specialty::Lawyer
            | Specialty::Officer => Era::Renaissance,
            Specialty::Pilot
            | Specialty::Journalist
            | Specialty::Actor
            | Specialty::Athlete
            | Specialty::Politician => Era::Modern,
            Specialty::Programmer => Era::Information,
        }
    }
}
