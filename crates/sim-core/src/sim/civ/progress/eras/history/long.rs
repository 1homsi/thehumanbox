//! Each pair develops one of the next tier's three discoveries. Larger
//! settlement projects and agreements take longer than initial surveys.
use super::{Age, Era};

pub(super) fn stages(base: Era) -> &'static [Age] {
    match base {
        Era::Universal => UNIVERSAL,
        Era::Multiverse => MULTIVERSE,
        Era::Transcendent => TRANSCENDENT,
        Era::Eldritch => ELDRITCH,
        Era::Voidborn => VOIDBORN,
        Era::Chronal => CHRONAL,
        Era::Akashic => AKASHIC,
        Era::Entropic => ENTROPIC,
        Era::Oneiric => ONEIRIC,
        Era::Mythic => MYTHIC,
        Era::Demiurge => DEMIURGE,
        Era::Pantheon => PANTHEON,
        Era::Omega => OMEGA,
        Era::Rebirth => REBIRTH,
        Era::Bloom => BLOOM,
        Era::Confluence => CONFLUENCE,
        _ => &[],
    }
}

const fn stage(name: &'static str, discovery: &'static str, service: &'static str, days: u64) -> Age {
    Age {
        name,
        discovery,
        service: Some(service),
        days,
    }
}

const UNIVERSAL: &[Age] = &[
    stage("Vacuum Mills", "branch_travel", "workshop", 42),
    stage("String Bridges", "branch_travel", "workshop", 48),
    stage("Gravity Harbors", "timelines", "spaceport", 52),
    stage("Horizon Farms", "timelines", "power_plant", 54),
    stage("Dark Matter Maps", "parallel_consensus", "datacenter", 46),
    stage("Cosmic Weather", "parallel_consensus", "datacenter", 50),
    stage(
        "Universal Commons",
        "parallel_consensus",
        "two_inhabited_towns",
        60,
    ),
];

const MULTIVERSE: &[Age] = &[
    stage("Mirror Gates", "ascension", "spaceport", 44),
    stage("Parallel Surveys", "ascension", "datacenter", 46),
    stage("Twin Settlements", "boundary_break", "two_inhabited_towns", 58),
    stage("Crossworld Trade", "boundary_break", "market", 48),
    stage("Divergence Courts", "unbeing", "school", 50),
    stage("Refuge Worlds", "unbeing", "hospital", 56),
    stage("Manyworld Treaties", "unbeing", "two_inhabited_towns", 60),
];

const TRANSCENDENT: &[Age] = &[
    stage("Sensory Translation", "deep_lore", "datacenter", 42),
    stage("Body Exchanges", "deep_lore", "hospital", 48),
    stage("Memory Consent", "outer_pact", "school", 46),
    stage("Patient Minds", "outer_pact", "hospital", 54),
    stage("Distributed Homes", "abyssal_geometry", "two_inhabited_towns", 56),
    stage("Long Reunions", "abyssal_geometry", "airport", 50),
    stage("Embodied Councils", "abyssal_geometry", "two_inhabited_towns", 58),
];

const ELDRITCH: &[Age] = &[
    stage("Signal Quarantine", "void_walking", "datacenter", 40),
    stage("Unknown Tongues", "void_walking", "school", 48),
    stage("Strange Gardens", "hollow_stars", "workshop", 54),
    stage("Foreign Medicines", "hollow_stars", "hospital", 52),
    stage("First Embassies", "null_tongue", "airport", 50),
    stage("Mutual Witness", "null_tongue", "two_inhabited_towns", 56),
    stage("Alien Kinship", "null_tongue", "two_inhabited_towns", 60),
];

const VOIDBORN: &[Age] = &[
    stage("Blackout Shelters", "time_loom", "workshop", 42),
    stage("Heat Banks", "time_loom", "power_plant", 46),
    stage("Silent Navigation", "causal_weaving", "datacenter", 50),
    stage("Void Orchards", "causal_weaving", "workshop", 58),
    stage("Lantern Fleets", "paradox_engine", "spaceport", 52),
    stage("Distant Hearths", "paradox_engine", "two_inhabited_towns", 60),
];

const CHRONAL: &[Age] = &[
    stage("Clock Foundries", "akashic_index", "workshop", 44),
    stage("Time Beacons", "akashic_index", "datacenter", 46),
    stage("Slow Hospitals", "memory_of_stars", "hospital", 56),
    stage("Leap Couriers", "memory_of_stars", "airport", 48),
    stage("Causal Records", "living_archive", "datacenter", 52),
    stage("Calendar Accords", "living_archive", "two_inhabited_towns", 58),
];

const AKASHIC: &[Age] = &[
    stage("Witness Houses", "entropy_mastery", "school", 42),
    stage("Oral Archives", "entropy_mastery", "school", 46),
    stage("Memory Looms", "heat_death_ward", "datacenter", 50),
    stage("Lost Languages", "heat_death_ward", "school", 54),
    stage("Ancestral Schools", "order_from_decay", "school", 56),
    stage("Open Libraries", "order_from_decay", "two_inhabited_towns", 60),
];

const ENTROPIC: &[Age] = &[
    stage("Waste Surveys", "dream_architecture", "datacenter", 40),
    stage("Salvage Yards", "dream_architecture", "workshop", 46),
    stage("Cold Vaults", "lucid_cosmos", "power_plant", 52),
    stage("Repair Cooperatives", "lucid_cosmos", "workshop", 50),
    stage("Last Light Farms", "sleeper_awakening", "power_plant", 58),
    stage("Renewal Pacts", "sleeper_awakening", "two_inhabited_towns", 56),
];

const ONEIRIC: &[Age] = &[
    stage("Sleep Clinics", "myth_forging", "hospital", 44),
    stage("Dream Diaries", "myth_forging", "datacenter", 40),
    stage("Night Studios", "belief_engine", "workshop", 48),
    stage("Lucid Schools", "belief_engine", "school", 54),
    stage("Shared Gardens", "living_legends", "two_inhabited_towns", 56),
    stage("Waking Councils", "living_legends", "two_inhabited_towns", 60),
];

const MYTHIC: &[Age] = &[
    stage("Story Circles", "world_shaping", "school", 40),
    stage("Mask Carvers", "world_shaping", "workshop", 46),
    stage("Hero Roads", "genesis_forge", "paved_road", 52),
    stage("Festival Houses", "genesis_forge", "market", 50),
    stage("Living Epics", "first_law", "school", 58),
    stage("Legend Keepers", "first_law", "datacenter", 56),
];

const DEMIURGE: &[Age] = &[
    stage("World Sketches", "godhood_rites", "datacenter", 42),
    stage("Ocean Seeding", "godhood_rites", "spaceport", 56),
    stage("Mountain Works", "divine_council", "workshop", 58),
    stage("Rain Engines", "divine_council", "power_plant", 52),
    stage("First Forests", "sacred_mathematics", "two_inhabited_towns", 60),
    stage("Habitat Trials", "sacred_mathematics", "hospital", 54),
];

const PANTHEON: &[Age] = &[
    stage("Shrine Networks", "omega_point", "two_inhabited_towns", 48),
    stage("Pilgrim Inns", "omega_point", "paved_road", 44),
    stage("Sacred Kitchens", "final_theory", "market", 46),
    stage("Temple Schools", "final_theory", "school", 54),
    stage("Sanctuary Law", "closing_loop", "school", 52),
    stage("Council of Faiths", "closing_loop", "two_inhabited_towns", 60),
];

const OMEGA: &[Age] = &[
    stage("Final Surveys", "new_big_bang", "datacenter", 42),
    stage("Seed Arks", "new_big_bang", "spaceport", 58),
    stage("Archive Convoys", "seed_universe", "airport", 54),
    stage("Farewell Feasts", "seed_universe", "market", 46),
    stage("Last Watch", "the_next_box", "datacenter", 50),
    stage("Dawn Signals", "the_next_box", "two_inhabited_towns", 60),
];

const REBIRTH: &[Age] = &[
    stage("Landing Camps", "root_memory", "spaceport", 40),
    stage("Water Testing", "root_memory", "hospital", 44),
    stage("Soil Recovery", "living_masonry", "workshop", 56),
    stage("First Orchards", "living_masonry", "market", 58),
    stage("Village Charters", "canopy_cities", "two_inhabited_towns", 50),
    stage("New Generations", "canopy_cities", "school", 60),
];

const BLOOM: &[Age] = &[
    stage("Wild Corridors", "resonant_paths", "paved_road", 48),
    stage("Pollinator Towns", "resonant_paths", "two_inhabited_towns", 54),
    stage("Canopy Homes", "shared_horizons", "workshop", 56),
    stage("River Restoration", "shared_horizons", "power_plant", 58),
    stage("Reef Gardens", "braided_cities", "hospital", 60),
    stage("Seasonal Markets", "braided_cities", "market", 46),
];

const CONFLUENCE: &[Age] = &[
    stage("Common Measures", "stellar_fibres", "datacenter", 42),
    stage("Language Exchanges", "stellar_fibres", "school", 46),
    stage("Joined Watersheds", "sky_looms", "power_plant", 56),
    stage("Shared Workshops", "sky_looms", "workshop", 50),
    stage("Interwoven Schools", "woven_suns", "school", 54),
    stage("Starweave Assembly", "woven_suns", "two_inhabited_towns", 60),
];
