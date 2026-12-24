//! Each lesson can also run at a local workplace without specialist infrastructure.
use super::{Kind, Skill};

pub(crate) struct Lesson {
    pub skill: Skill,
    specialist: Kind,
    local: Kind,
    beginner: &'static str,
    experienced: &'static str,
}

impl Lesson {
    pub fn opening(&self, site: Kind, level: f32) -> Option<(Skill, &'static str)> {
        if site != self.specialist && site != self.local {
            return None;
        }
        Some((
            self.skill,
            if level < 0.25 {
                self.beginner
            } else {
                self.experienced
            },
        ))
    }
}

pub(crate) fn lesson(age: &str) -> Option<Lesson> {
    use Kind::*;
    use Skill::*;
    let (skill, specialist, local, beginner, experienced) = match age {
        // Universal
        "Vacuum Mills" => (
            Crafting,
            PowerPlant,
            Workshop,
            "checking vacuum mill gaskets for grit",
            "balancing the rotor under vacuum",
        ),
        "String Bridges" => (
            Building,
            Megastructure,
            Workshop,
            "marking anchor holes on bridge plates",
            "tensioning bridge strings under a test load",
        ),
        "Gravity Harbors" => (
            Building,
            Spaceport,
            Workshop,
            "gauging clearance around a docking cradle",
            "trimming harbor ballast for a heavy arrival",
        ),
        "Horizon Farms" => (
            Farming,
            Biodome,
            Granary,
            "sorting seedlings by shade tolerance",
            "timing grow lights to horizon crossings",
        ),
        "Dark Matter Maps" => (
            Crafting,
            Observatory,
            School,
            "tracing arcs around distant galaxies",
            "reconstructing hidden mass from bent starlight",
        ),
        "Cosmic Weather" => (
            Crafting,
            SatelliteDish,
            School,
            "logging bursts of static from the sky",
            "plotting storm arrival times from paired receivers",
        ),
        "Universal Commons" => (
            Crafting,
            CityHall,
            Market,
            "tallying claims on shared starlight",
            "redrawing collector schedules to protect shaded towns",
        ),
        // Multiverse
        "Mirror Gates" => (
            Building,
            Spaceport,
            Workshop,
            "leveling the mirror gate sill",
            "aligning opposing gate frames with a test beam",
        ),
        "Parallel Surveys" => (
            Crafting,
            Observatory,
            School,
            "pairing landmarks in parallel sky charts",
            "correcting survey bearings for a second pole star",
        ),
        "Twin Settlements" => (
            Building,
            CityHall,
            Workshop,
            "marking matching house plots on twin plans",
            "rerouting foundations around a fault in one world",
        ),
        "Crossworld Trade" => (
            Crafting,
            Spaceport,
            Market,
            "tagging parcels with their world of origin",
            "reconciling freight weights across different gravities",
        ),
        "Divergence Courts" => (
            Crafting,
            CityHall,
            Library,
            "dating copies of disputed deeds",
            "tracing land claims back to the split timeline",
        ),
        "Refuge Worlds" => (
            Healing,
            Hospital,
            School,
            "preparing arrival cards for displaced families",
            "planning follow-up care across refuge settlements",
        ),
        "Manyworld Treaties" => (
            Crafting,
            CityHall,
            Library,
            "indexing each world's treaty amendments",
            "resolving conflicting passage clauses between worlds",
        ),
        // Transcendent
        "Sensory Translation" => (
            Crafting,
            NeuralHub,
            Workshop,
            "matching colored lights to vibration pads",
            "tuning a tactile display for overlapping voices",
        ),
        "Body Exchanges" => (
            Healing,
            Hospital,
            Clinic,
            "checking mobility aids against body measurements",
            "guiding balance exercises after a body exchange",
        ),
        "Memory Consent" => (
            Healing,
            NeuralHub,
            School,
            "marking private passages on consent forms",
            "rehearsing how to withdraw memory sharing with a patient",
        ),
        "Patient Minds" => (
            Healing,
            Hospital,
            Clinic,
            "timing pauses between a patient's replies",
            "adapting therapy cues to a slower train of thought",
        ),
        "Distributed Homes" => (
            Building,
            Datacenter,
            Workshop,
            "labeling room links across distant homes",
            "wiring a local failover for a disconnected room",
        ),
        "Long Reunions" => (
            Healing,
            Hospital,
            School,
            "assembling family portraits in reunion order",
            "guiding relatives through conflicting recollections",
        ),
        "Embodied Councils" => (
            Crafting,
            CityHall,
            Workshop,
            "fitting grips to council voting switches",
            "adapting a ballot panel for several body shapes",
        ),
        // Eldritch
        "Signal Quarantine" => (
            Crafting,
            Datacenter,
            Workshop,
            "tagging isolated recordings by receiver",
            "testing a signal filter against a silent channel",
        ),
        "Unknown Tongues" => (
            Crafting,
            University,
            School,
            "marking pauses in an unfamiliar greeting",
            "matching shifts of pitch to changes of speaker",
        ),
        "Strange Gardens" => (
            Farming,
            Greenhouse,
            Granary,
            "counting sprouts in sealed garden trays",
            "adjusting shade for roots that grow toward light",
        ),
        "Foreign Medicines" => (
            Healing,
            Hospital,
            Clinic,
            "cataloguing unfamiliar remedies by origin",
            "reviewing patient charts for unexpected reactions",
        ),
        "First Embassies" => (
            Building,
            CityHall,
            Workshop,
            "measuring clearance for visiting delegates",
            "fitting an embassy vestibule for two atmospheres",
        ),
        "Mutual Witness" => (
            Crafting,
            University,
            Library,
            "pairing witness sketches of first contact",
            "annotating where two species read a gesture differently",
        ),
        "Alien Kinship" => (
            Crafting,
            CityHall,
            School,
            "drawing kinship symbols from guest interviews",
            "charting shared guardianship across species",
        ),
        // Voidborn
        "Blackout Shelters" => (
            Building,
            Factory,
            Workshop,
            "finding light leaks along shelter doors",
            "fitting handrails for escape in total darkness",
        ),
        "Heat Banks" => (
            Building,
            PowerPlant,
            Workshop,
            "reading temperatures along heat storage pipes",
            "balancing return flow between thermal reservoirs",
        ),
        "Silent Navigation" => (
            Crafting,
            Spaceport,
            School,
            "copying star angles into a silent flight log",
            "correcting a drifting course without radio fixes",
        ),
        "Void Orchards" => (
            Farming,
            Biodome,
            Granary,
            "checking dwarf fruit buds under lamps",
            "training orchard branches around a light well",
        ),
        "Lantern Fleets" => (
            Crafting,
            Spaceport,
            Workshop,
            "polishing fleet lantern lenses",
            "synchronizing convoy flashes for a dark crossing",
        ),
        "Distant Hearths" => (
            Building,
            PowerPlant,
            Workshop,
            "wrapping hearth pipes for remote cabins",
            "sizing heat loops for the farthest household",
        ),
        // Chronal
        "Clock Foundries" => (
            Crafting,
            Forge,
            Workshop,
            "sorting escapement wheels by tooth spacing",
            "adjusting a clock pendulum against a reference beat",
        ),
        "Time Beacons" => (
            Crafting,
            RadioTower,
            Workshop,
            "recording delays between beacon pulses",
            "compensating a beacon for transmission lag",
        ),
        "Slow Hospitals" => (
            Healing,
            Hospital,
            Clinic,
            "marking bedside charts in patient time",
            "coordinating handovers across slow wards",
        ),
        "Leap Couriers" => (
            Crafting,
            Spaceport,
            Market,
            "stamping parcels with departure times",
            "sequencing courier leaps around delivery deadlines",
        ),
        "Causal Records" => (
            Crafting,
            Datacenter,
            Library,
            "numbering entries in a chain of events",
            "tracing a receipt dated before its order",
        ),
        "Calendar Accords" => (
            Crafting,
            CityHall,
            School,
            "matching solstices across local calendars",
            "drafting leap days that preserve harvest festivals",
        ),
        // Akashic
        "Witness Houses" => (
            Crafting,
            CityHall,
            Library,
            "labeling witness statements by meeting place",
            "separating firsthand accounts from hearsay",
        ),
        "Oral Archives" => (
            Crafting,
            University,
            School,
            "checking names on spoken histories",
            "restoring missing verses from alternate recordings",
        ),
        "Memory Looms" => (
            Crafting,
            NeuralHub,
            Workshop,
            "threading colored strands through a memory loom",
            "repairing a broken pattern in a woven recollection",
        ),
        "Lost Languages" => (
            Crafting,
            University,
            Library,
            "rubbing faded letters from inscription casts",
            "deciphering place names with a bilingual tablet",
        ),
        "Ancestral Schools" => (
            Crafting,
            University,
            School,
            "copying an elder's tool diagrams",
            "reconstructing a forgotten joint from family drawings",
        ),
        "Open Libraries" => (
            Crafting,
            Datacenter,
            Library,
            "shelving donated books by language",
            "building a cross-index for readers of different scripts",
        ),
        // Entropic
        "Waste Surveys" => (
            Crafting,
            Factory,
            Market,
            "weighing discarded packaging by stall",
            "tracing reusable material lost between sorting bins",
        ),
        "Salvage Yards" => (
            Crafting,
            Factory,
            Workshop,
            "sorting salvaged bearings by bore",
            "matching worn shafts to reclaimed bearing sleeves",
        ),
        "Cold Vaults" => (
            Building,
            Cryolab,
            Workshop,
            "checking frost along vault seals",
            "locating heat leaks with a temperature probe",
        ),
        "Repair Cooperatives" => (
            Crafting,
            Factory,
            Workshop,
            "tagging broken tools for the repair queue",
            "machining a replacement gear for a shared lathe",
        ),
        "Last Light Farms" => (
            Farming,
            Greenhouse,
            Granary,
            "counting leaves under fading lamps",
            "staggering sowing to share the last hours of light",
        ),
        "Renewal Pacts" => (
            Crafting,
            CityHall,
            Market,
            "recording deposits on returnable crates",
            "balancing repair credits between lending stalls",
        ),
        // Oneiric
        "Sleep Clinics" => (
            Healing,
            Hospital,
            Clinic,
            "logging wakeups on a sleep chart",
            "matching sleep interruptions to breathing changes",
        ),
        "Dream Diaries" => (
            Crafting,
            NeuralHub,
            School,
            "sketching scenes from a morning dream diary",
            "indexing recurring images across a month of dreams",
        ),
        "Night Studios" => (
            Crafting,
            Datacenter,
            Workshop,
            "mixing pigments under dim studio lights",
            "rebuilding a dream skyline from layered silhouettes",
        ),
        "Lucid Schools" => (
            Healing,
            NeuralHub,
            School,
            "preparing reminder cards for lucid dreamers",
            "coaching a calm exit from a recurring nightmare",
        ),
        "Shared Gardens" => (
            Farming,
            Greenhouse,
            Granary,
            "sorting fragrant herbs for a dream garden",
            "timing night blooms for a shared scent trail",
        ),
        "Waking Councils" => (
            Crafting,
            CityHall,
            Library,
            "separating waking minutes from dream accounts",
            "checking proposed rules against waking testimony",
        ),
        // Mythic
        "Story Circles" => (
            Crafting,
            Library,
            School,
            "arranging story cards around a circle",
            "weaving three narrators' endings into one telling",
        ),
        "Mask Carvers" => (
            Crafting,
            Factory,
            Workshop,
            "tracing eye openings on wooden masks",
            "carving a hinged jaw for a festival mask",
        ),
        "Hero Roads" => (
            Building,
            CityHall,
            Workshop,
            "painting trail markers for a hero's route",
            "bracing a wayside arch against crosswinds",
        ),
        "Festival Houses" => (
            Building,
            CityHall,
            Workshop,
            "measuring spans for festival banners",
            "rigging a retractable roof over the dancers",
        ),
        "Living Epics" => (
            Crafting,
            University,
            School,
            "keeping the beat for an epic recitation",
            "fitting a new local tale to an ancient meter",
        ),
        "Legend Keepers" => (
            Crafting,
            University,
            Library,
            "labeling regional versions of a legend",
            "dating a tale by the river crossings it names",
        ),
        // Demiurge
        "World Sketches" => (
            Crafting,
            Observatory,
            School,
            "shading contour bands on a model world",
            "checking whether drawn rivers run downhill",
        ),
        "Ocean Seeding" => (
            Fishing,
            Biodome,
            Market,
            "sorting shellfish spat by size",
            "choosing nursery coves from tidal feeding charts",
        ),
        "Mountain Works" => (
            Quarrying,
            Quarry,
            Workshop,
            "marking bedding planes on mountain cores",
            "mapping stable cuts across a folded ridge",
        ),
        "Rain Engines" => (
            Building,
            PowerPlant,
            Workshop,
            "gauging nozzle spacing on a rain engine",
            "balancing spray pressure across a dry valley",
        ),
        "First Forests" => (
            Farming,
            Greenhouse,
            Granary,
            "testing pioneer tree seeds for germination",
            "pairing canopy trees with shade-loving saplings",
        ),
        "Habitat Trials" => (
            Farming,
            Biodome,
            School,
            "counting survivors in trial habitat plots",
            "comparing root growth across simulated climates",
        ),
        // Pantheon
        "Shrine Networks" => (
            Building,
            CityHall,
            Workshop,
            "numbering brackets for shrine waylights",
            "routing lighting circuits between hill shrines",
        ),
        "Pilgrim Inns" => (
            Crafting,
            CityHall,
            Market,
            "tagging bedrolls for arriving pilgrims",
            "planning inn turnover around procession times",
        ),
        "Sacred Kitchens" => (
            Farming,
            Granary,
            Market,
            "sorting ceremonial grain by harvest date",
            "estimating grain reserves for feast days",
        ),
        "Temple Schools" => (
            Crafting,
            University,
            School,
            "copying temple music onto lesson slates",
            "transcribing a chant for two student choirs",
        ),
        "Sanctuary Law" => (
            Crafting,
            CityHall,
            Library,
            "marking sanctuary boundaries on street maps",
            "checking asylum petitions against sanctuary precedents",
        ),
        "Council of Faiths" => (
            Crafting,
            CityHall,
            School,
            "listing observances for visiting faiths",
            "negotiating a hall calendar around holy days",
        ),
        // Omega
        "Final Surveys" => (
            Crafting,
            Observatory,
            School,
            "flagging blank squares on departure maps",
            "checking the final survey for isolated households",
        ),
        "Seed Arks" => (
            Farming,
            Biodome,
            Granary,
            "packing dry seed envelopes for an ark",
            "selecting backup seed lots by germination rate",
        ),
        "Archive Convoys" => (
            Crafting,
            Spaceport,
            Library,
            "numbering archive cases for evacuation",
            "splitting irreplaceable records across convoy ships",
        ),
        "Farewell Feasts" => (
            Farming,
            Granary,
            Market,
            "counting farewell feast portions",
            "allocating ripe produce before the final departure",
        ),
        "Last Watch" => (
            Building,
            PowerPlant,
            Workshop,
            "checking reserve lamps on the last watch",
            "isolating empty districts from emergency power",
        ),
        "Dawn Signals" => (
            Crafting,
            RadioTower,
            Workshop,
            "checking the dawn transmitter's battery",
            "aiming the first sunrise transmission at a landing site",
        ),
        // Rebirth
        "Landing Camps" => (
            Building,
            Spaceport,
            Workshop,
            "sorting landing camp tent poles by length",
            "anchoring camp shelters in loose ground",
        ),
        "Water Testing" => (
            Healing,
            ResearchLab,
            Clinic,
            "labeling water samples by landing well",
            "tracing unsafe water readings to a shared cistern",
        ),
        "Soil Recovery" => (
            Farming,
            Greenhouse,
            Granary,
            "sifting stones from trial soil samples",
            "matching cover crops to depleted soil plots",
        ),
        "First Orchards" => (
            Farming,
            Greenhouse,
            Granary,
            "wrapping young trunks against frost",
            "grafting compatible pollinizers into orchard rows",
        ),
        "Village Charters" => (
            Crafting,
            CityHall,
            School,
            "copying household marks onto a village roll",
            "drafting a charter clause for shared grazing rights",
        ),
        "New Generations" => (
            Healing,
            Hospital,
            Clinic,
            "measuring infants for a growth register",
            "reviewing childhood growth trends since landing",
        ),
        // Bloom
        "Wild Corridors" => (
            Foraging,
            Biodome,
            School,
            "pressing edible leaves from wildlife crossings",
            "mapping gaps in seasonal forage along a corridor",
        ),
        "Pollinator Towns" => (
            Farming,
            Greenhouse,
            Granary,
            "counting bee visits to sample blossoms",
            "planning overlapping bloom times across town",
        ),
        "Canopy Homes" => (
            Building,
            Factory,
            Workshop,
            "measuring branch collars for tree platforms",
            "fitting sliding supports that let canopy homes sway",
        ),
        "River Restoration" => (
            Fishing,
            ResearchLab,
            Market,
            "tallying young fish above a weir",
            "mapping spawning gravel for a restored river reach",
        ),
        "Reef Gardens" => (
            Fishing,
            Biodome,
            Market,
            "counting juvenile fish in reef surveys",
            "selecting sheltered nursery patches from current maps",
        ),
        "Seasonal Markets" => (
            Farming,
            Granary,
            Market,
            "grading early fruit for seasonal stalls",
            "rotating market stock by predicted ripening date",
        ),
        // Confluence
        "Common Measures" => (
            Crafting,
            ResearchLab,
            Market,
            "comparing stall weights with a common standard",
            "recalibrating a balance that drifts under load",
        ),
        "Language Exchanges" => (
            Crafting,
            University,
            School,
            "pairing exchange students' illustrated word cards",
            "adapting idioms for a bilingual lesson",
        ),
        "Joined Watersheds" => (
            Building,
            CityHall,
            Workshop,
            "matching upstream gauges to downstream plans",
            "sizing spillways for two merging catchments",
        ),
        "Shared Workshops" => (
            Crafting,
            Factory,
            Workshop,
            "sorting loan tools by thread standard",
            "turning adapters for mismatched workshop fittings",
        ),
        "Interwoven Schools" => (
            Crafting,
            University,
            School,
            "pairing lesson plans from neighboring schools",
            "designing a joint workshop around two curricula",
        ),
        "Starweave Assembly" => (
            Crafting,
            CityHall,
            Library,
            "grouping star delegates' proposals by route",
            "reconciling assembly votes delayed by light travel",
        ),
        _ => return None,
    };
    Some(Lesson {
        skill,
        specialist,
        local,
        beginner,
        experienced,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{tests::factory_world, Era, SpatialIndex};
    use super::*;
    use crate::sim::settlements::buildings::Building;

    #[test]
    fn every_long_age_teaches_two_distinct_tasks_at_unlocked_sites() {
        use Era::*;
        let mut s = factory_world();
        let owner = s.organisms[0].lineage_id;
        let mut tasks = std::collections::HashSet::new();
        for base in [
            Universal,
            Multiverse,
            Transcendent,
            Eldritch,
            Voidborn,
            Chronal,
            Akashic,
            Entropic,
            Oneiric,
            Mythic,
            Demiurge,
            Pantheon,
            Omega,
            Rebirth,
            Bloom,
            Confluence,
        ] {
            s.tribes.lineage_eras.insert(owner, base);
            let count = if base <= Eldritch { 7 } else { 6 };
            for index in 1..=count {
                let progress = s.tribes.historical_eras.entry(owner).or_default();
                progress.index = index;
                let age = progress.current(base).unwrap();
                let l = lesson(age.name).expect(age.name);
                assert_ne!(l.specialist, l.local);
                assert!(l.opening(Kind::Hut, 0.).is_none());
                for (level, task) in [(0., l.beginner), (0.8, l.experienced)] {
                    assert!(tasks.insert(task), "{task}");
                    for site in [l.local, l.specialist] {
                        assert!(site.era_unlock() <= base, "{}", age.name);
                        assert_eq!(l.opening(site, level), Some((l.skill, task)));
                    }
                    s.settlements.buildings.clear();
                    let mut b = Building::new(91, l.local, 108, 100, Some(owner.to_string()), 0);
                    b.condition = 1.;
                    s.settlements.buildings.push(b);
                    s.tick_count = 120;
                    s.organisms[0].skills.set(l.skill, level);
                    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
                    let intent = s.organisms[0].intent.expect(age.name);
                    assert_eq!(intent.thought, task);
                    s.organisms[0].x = intent.target.0 as f32;
                    s.organisms[0].y = intent.target.1 as f32;
                    let local = SpatialIndex::build(&s.organisms, 10);
                    s.practice_trade(0, &local);
                    assert_eq!(s.organisms[0].skills.level(l.skill), level);
                    s.tick_count += 10;
                    s.practice_trade(0, &local);
                    assert!(s.organisms[0].skills.level(l.skill) > level, "{task}");
                }
            }
        }
        assert_eq!(tasks.len(), 200);
    }

    #[test]
    fn damaged_mill_interrupts_practice_without_credit() {
        let mut s = factory_world();
        let owner = s.organisms[0].lineage_id;
        s.tribes.lineage_eras.insert(owner, Era::Universal);
        s.tribes.historical_eras.entry(owner).or_default().index = 1;
        s.settlements.buildings[0].kind = Kind::Workshop;
        s.tick_count = 120;
        let before = s.organisms[0].skills.level(Skill::Crafting);
        let wealth = s.organisms[0].wealth;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        let goal = s.organisms[0].intent.unwrap().target;
        s.organisms[0].x = goal.0 as f32;
        s.organisms[0].y = goal.1 as f32;
        let local = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &local);
        assert!(s.organisms[0].shift.unwrap().started.is_some());
        s.settlements.buildings[0].damage = 0.6;
        s.tick_count += 10;
        s.practice_trade(0, &local);
        assert!(s.organisms[0].shift.is_none());
        assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
        assert_eq!(s.organisms[0].wealth, wealth);
    }
}
