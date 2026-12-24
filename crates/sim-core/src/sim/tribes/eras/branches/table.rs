use super::{Branch, Trigger};
use crate::sim::tribes::eras::Era;

pub(crate) fn of(era: Era) -> &'static [Branch] {
    match era {
        Era::PreStone => &PRE_STONE,
        Era::Stone => &STONE,
        Era::Bronze => &BRONZE,
        Era::Iron => &IRON,
        Era::Classical => &CLASSICAL,
        Era::Medieval => &MEDIEVAL,
        Era::Renaissance => &RENAISSANCE,
        Era::Industrial => &INDUSTRIAL,
        Era::Modern => &MODERN,
        Era::Information => &INFORMATION,
        Era::Atomic => &ATOMIC,
        Era::Space => &SPACE,
        Era::Digital => &DIGITAL,
        Era::Quantum => &QUANTUM,
        Era::Solar => &SOLAR,
        Era::Fusion => &FUSION,
        Era::Genetic => &GENETIC,
        Era::Orbital => &ORBITAL,
        Era::Lunar => &LUNAR,
        Era::Martian => &MARTIAN,
        Era::Cyber => &CYBER,
        Era::Neural => &NEURAL,
        Era::Posthuman => &POSTHUMAN,
        Era::Interstellar => &INTERSTELLAR,
        Era::Singularity => &SINGULARITY,
        Era::Galactic => &GALACTIC,
        Era::Dyson => &DYSON,
        Era::Kardashev2 => &KARDASHEV_2,
        Era::Kardashev3 => &KARDASHEV_3,
        Era::Stellar => &STELLAR,
        Era::Nebular => &NEBULAR,
        Era::Universal => &UNIVERSAL,
        Era::Multiverse => &MULTIVERSE,
        Era::Transcendent => &TRANSCENDENT,
        Era::Eldritch => &ELDRITCH,
        Era::Voidborn => &VOIDBORN,
        Era::Chronal => &CHRONAL,
        Era::Akashic => &AKASHIC,
        Era::Entropic => &ENTROPIC,
        Era::Oneiric => &ONEIRIC,
        Era::Mythic => &MYTHIC,
        Era::Demiurge => &DEMIURGE,
        Era::Pantheon => &PANTHEON,
        Era::Omega => &OMEGA,
        Era::Bloom => &BLOOM,
        Era::Confluence => &CONFLUENCE,
        Era::Starweave => &STARWEAVE,
        Era::Rebirth => &REBIRTH,
    }
}

const PRE_STONE: [Branch; 8] = [
    Branch {
        name: "dune_wanderers",
        trigger: Trigger::Desert,
        flavour: "People cross the sand with their heads wrapped and sleep behind walls of piled stone.",
    },
    Branch {
        name: "ice_followers",
        trigger: Trigger::Ice,
        flavour:
            "People dig hollows in the snow, roof them with bone and hide, and wrap themselves in white fur.",
    },
    Branch {
        name: "canopy_folk",
        trigger: Trigger::Forest,
        flavour: "People weave nests in the low branches and dress in leaves tied with vine.",
    },
    Branch {
        name: "shell_gatherers",
        trigger: Trigger::Water,
        flavour: "People live on mounds of shells by the water and wear the skins of the fish they catch.",
    },
    Branch {
        name: "cave_kin",
        trigger: Trigger::Mountain,
        flavour: "People wall up the mouths of caves with stacked rock and mark them with ochre hands.",
    },
    Branch {
        name: "herd_trackers",
        trigger: Trigger::Steppe,
        flavour: "People follow the herds, packing their hide domes onto a drag at every move.",
    },
    Branch {
        name: "the_hungry",
        trigger: Trigger::Famine,
        flavour: "People leave their lean-tos half built and grow thin waiting for food that does not come.",
    },
    Branch {
        name: "the_hunted",
        trigger: Trigger::WarLost,
        flavour: "People hide in brush-covered pits, smeared with mud, while their enemies search for them.",
    },
];

const STONE: [Branch; 8] = [
    Branch {
        name: "sandstone_carvers",
        trigger: Trigger::Desert,
        flavour: "People cut their rooms into soft cliffs and work in sun-bleached hides.",
    },
    Branch {
        name: "mammoth_bone_camp",
        trigger: Trigger::Ice,
        flavour: "People frame their domes with tusks and ribs and wear their furs in layers.",
    },
    Branch {
        name: "grove_keepers",
        trigger: Trigger::Forest,
        flavour: "People build round houses around living trunks and pin their bark cloth with antler.",
    },
    Branch {
        name: "lake_stilt_folk",
        trigger: Trigger::Water,
        flavour: "People raise their houses on piles over the shallows and fish from their doors.",
    },
    Branch {
        name: "menhir_raisers",
        trigger: Trigger::Mountain,
        flavour: "People live in stone huts beside the great stones they have stood upright.",
    },
    Branch {
        name: "first_riders",
        trigger: Trigger::Steppe,
        flavour: "People have tamed the horse and live in felt tents on the open grass.",
    },
    Branch {
        name: "bone_winter",
        trigger: Trigger::Famine,
        flavour: "People patch their huts with bones and huddle by hearths that have gone cold.",
    },
    Branch {
        name: "skull_takers",
        trigger: Trigger::WarWon,
        flavour: "People fence their huts with stakes hung with the trophies of their victories.",
    },
];

const BRONZE: [Branch; 8] = [
    Branch {
        name: "oasis_kings",
        trigger: Trigger::Desert,
        flavour: "Kings hold court in mud-brick halls around a pool in the desert.",
    },
    Branch {
        name: "amber_coast",
        trigger: Trigger::Ice,
        flavour: "People live in turf longhouses on the cold shore and trade the amber they find.",
    },
    Branch {
        name: "cedar_lords",
        trigger: Trigger::Forest,
        flavour: "Lords rule from timber halls cut from the great forests and wear bronze at the neck.",
    },
    Branch {
        name: "sea_peoples",
        trigger: Trigger::Water,
        flavour: "People live in houses shaped like upturned hulls and raid along the coasts.",
    },
    Branch {
        name: "tin_miners",
        trigger: Trigger::Mountain,
        flavour: "People dig tin on stone terraces and work under the smoke of the smelters.",
    },
    Branch {
        name: "chariot_clans",
        trigger: Trigger::Steppe,
        flavour: "Clans live in wagons roofed with felt and ride to war in chariots.",
    },
    Branch {
        name: "the_great_drought",
        trigger: Trigger::Famine,
        flavour: "The granaries stand empty and the mud houses crack under a sky without rain.",
    },
    Branch {
        name: "palace_burners",
        trigger: Trigger::WarLost,
        flavour: "The palaces are burnt, and people live under lean-to roofs against the charred walls.",
    },
];

const IRON: [Branch; 8] = [
    Branch {
        name: "salt_caravans",
        trigger: Trigger::Desert,
        flavour: "Caravans carry salt across the sand and rest at stone inns with shaded courtyards.",
    },
    Branch {
        name: "frost_smiths",
        trigger: Trigger::Ice,
        flavour: "Smiths work iron in sunken forges under the turf while the frost holds the land.",
    },
    Branch {
        name: "hillfort_tribes",
        trigger: Trigger::Forest,
        flavour: "Tribes live in roundhouses behind timber ramparts on the wooded hills.",
    },
    Branch {
        name: "reef_raiders",
        trigger: Trigger::Water,
        flavour: "Raiders keep their boats in carved boathouses and sail out to take what they want.",
    },
    Branch {
        name: "eyrie_clans",
        trigger: Trigger::Mountain,
        flavour: "Clans build towers on the crags and cross between them on rope bridges.",
    },
    Branch {
        name: "horse_lords",
        trigger: Trigger::Steppe,
        flavour: "Horse lords rule the steppe from great tents under horsetail standards.",
    },
    Branch {
        name: "iron_famine",
        trigger: Trigger::Famine,
        flavour: "The herds are slaughtered for want of fodder, and people go gaunt through the year.",
    },
    Branch {
        name: "the_enslaved",
        trigger: Trigger::WarLost,
        flavour: "People live in rows of barracks behind a stockade and work for their conquerors.",
    },
];

const CLASSICAL: [Branch; 8] = [
    Branch {
        name: "desert_library",
        trigger: Trigger::Desert,
        flavour: "Scholars gather in domed halls cooled by wind towers and keep the desert's books.",
    },
    Branch {
        name: "northern_marches",
        trigger: Trigger::Ice,
        flavour: "Forts of stone with heated floors hold the cold frontier.",
    },
    Branch {
        name: "sacred_groves",
        trigger: Trigger::Forest,
        flavour: "People build pillared houses around a sacred tree and wear oak wreaths.",
    },
    Branch {
        name: "island_league",
        trigger: Trigger::Water,
        flavour: "The islands join in a league of white houses with blue doors and sail between them.",
    },
    Branch {
        name: "mountain_oracle",
        trigger: Trigger::Mountain,
        flavour: "People climb to the oracle's temples on terraced slopes and wear saffron and laurel.",
    },
    Branch {
        name: "grass_satrapy",
        trigger: Trigger::Steppe,
        flavour: "Governors rule the grasslands from tent palaces with painted poles.",
    },
    Branch {
        name: "bread_and_circus",
        trigger: Trigger::Tyrant,
        flavour: "A ruler keeps the crowd fed and entertained in tenements around the arena.",
    },
    Branch {
        name: "the_plague_years",
        trigger: Trigger::Plague,
        flavour: "The houses are shuttered, the doors are marked, and the dead are wrapped in shrouds.",
    },
];

const MEDIEVAL: [Branch; 8] = [
    Branch {
        name: "caliphate_gardens",
        trigger: Trigger::Desert,
        flavour: "People live in courtyard houses with tiled arches and tend gardens in the dry land.",
    },
    Branch {
        name: "fjord_holds",
        trigger: Trigger::Ice,
        flavour: "Holds of stave houses with dragon gables line the cold fjords.",
    },
    Branch {
        name: "charcoal_burners",
        trigger: Trigger::Forest,
        flavour: "People burn charcoal in the great oak woods and live in crooked timber houses.",
    },
    Branch {
        name: "merchant_lagoon",
        trigger: Trigger::Water,
        flavour: "Merchants build tall houses on the canals and moor their boats at the door.",
    },
    Branch {
        name: "cloister_peaks",
        trigger: Trigger::Mountain,
        flavour: "Monks stack their cells on the cliffs and live by prayer and rope.",
    },
    Branch {
        name: "khanate",
        trigger: Trigger::Steppe,
        flavour: "A khan rules the steppe from felt palaces carried on great carts.",
    },
    Branch {
        name: "the_black_death",
        trigger: Trigger::Plague,
        flavour: "The death carts go from door to door, and the doctors wear beaked masks.",
    },
    Branch {
        name: "serf_winter",
        trigger: Trigger::Tyrant,
        flavour: "Serfs live in hovels below the lord's keep and work in wooden yokes.",
    },
];

const RENAISSANCE: [Branch; 8] = [
    Branch {
        name: "spice_ports",
        trigger: Trigger::Desert,
        flavour: "Spice comes into the ports and people trade beneath arcades shaded with awnings.",
    },
    Branch {
        name: "hanse_towns",
        trigger: Trigger::Ice,
        flavour: "The trading towns of the cold coast hoist their goods into stepped brick gables.",
    },
    Branch {
        name: "hunting_lodges",
        trigger: Trigger::Forest,
        flavour: "Nobles hunt in the forests from half-timbered lodges hung with antlers.",
    },
    Branch {
        name: "galleon_harbours",
        trigger: Trigger::Water,
        flavour: "Galleons crowd the harbours, and the narrow houses fly flags from their masts.",
    },
    Branch {
        name: "alpine_guilds",
        trigger: Trigger::Mountain,
        flavour: "Guilds of clockmakers fill the mountain towns with painted chalets.",
    },
    Branch {
        name: "cossack_marches",
        trigger: Trigger::Steppe,
        flavour: "Free riders guard the borderlands from whitewashed huts behind a palisade.",
    },
    Branch {
        name: "witch_trials",
        trigger: Trigger::Faith,
        flavour:
            "Charms are nailed to the doors, a stake stands in the square, and neighbours accuse each other.",
    },
    Branch {
        name: "thirty_years",
        trigger: Trigger::WarLost,
        flavour: "The war has lasted a generation, and soldiers camp inside the burnt shells of the houses.",
    },
];

const INDUSTRIAL: [Branch; 8] = [
    Branch {
        name: "rail_oasis",
        trigger: Trigger::Desert,
        flavour: "The railway crosses the desert, and towns grow around depots with water towers.",
    },
    Branch {
        name: "whaling_stations",
        trigger: Trigger::Ice,
        flavour: "Whalers boil oil in tarred sheds under arches made of whale jawbones.",
    },
    Branch {
        name: "timber_camps",
        trigger: Trigger::Forest,
        flavour: "Loggers live in bunkhouses and cut the forest down for the mills.",
    },
    Branch {
        name: "dockland",
        trigger: Trigger::Water,
        flavour: "Ships unload at brick warehouses, and dockers live in the streets behind them.",
    },
    Branch {
        name: "pit_villages",
        trigger: Trigger::Mountain,
        flavour: "Miners live in terraces under the winding wheel and come home black with coal.",
    },
    Branch {
        name: "prairie_homesteads",
        trigger: Trigger::Steppe,
        flavour: "Settlers live in sod houses on the open grass and pump water with windmills.",
    },
    Branch {
        name: "the_smog",
        trigger: Trigger::Plague,
        flavour: "Soot blackens every row of houses, and people tie rags over their mouths to breathe.",
    },
    Branch {
        name: "workhouse_age",
        trigger: Trigger::Tyrant,
        flavour: "The poor are shut in barred dormitories and work to the sound of a bell.",
    },
];

const MODERN: [Branch; 7] = [
    Branch {
        name: "war_economy",
        trigger: Trigger::WarWon,
        flavour: "Every factory works for the war, and people live behind sandbag walls.",
    },
    Branch {
        name: "the_party",
        trigger: Trigger::Tyrant,
        flavour: "The party's giant portraits hang over grey blocks, and everyone dresses alike.",
    },
    Branch {
        name: "influenza",
        trigger: Trigger::Plague,
        flavour: "Fever spreads through the towns, and the sick are laid on cots outside quarantined houses.",
    },
    Branch {
        name: "jazz_age",
        trigger: Trigger::Trade,
        flavour: "Money flows, neon lights the towers, and people dance through the night.",
    },
    Branch {
        name: "revival_tents",
        trigger: Trigger::Faith,
        flavour: "Preachers fill canvas halls and clapboard chapels with new believers.",
    },
    Branch {
        name: "dust_bowl",
        trigger: Trigger::Famine,
        flavour: "The soil blows away, sand buries the fences, and the farms fail.",
    },
    Branch {
        name: "the_crash",
        trigger: Trigger::Collapse,
        flavour: "The markets fall, and families build shanty towns out of crates and tin.",
    },
];

const INFORMATION: [Branch; 7] = [
    Branch {
        name: "garage_age",
        trigger: Trigger::Trade,
        flavour: "Inventors work in open garages, and every house has a dish on the roof.",
    },
    Branch {
        name: "watched_cities",
        trigger: Trigger::Tyrant,
        flavour: "Cameras watch every street, and screens on every block tell people what to do.",
    },
    Branch {
        name: "gated_towers",
        trigger: Trigger::Isolated,
        flavour: "The wealthy wall themselves into compounds with one guarded gate.",
    },
    Branch {
        name: "feed_cults",
        trigger: Trigger::Faith,
        flavour: "People paper their homes in glowing screens and believe what the feed tells them.",
    },
    Branch {
        name: "rust_belt",
        trigger: Trigger::Collapse,
        flavour: "The factories have closed, and families make homes in the empty buildings.",
    },
    Branch {
        name: "server_farms",
        trigger: Trigger::WarWon,
        flavour: "Windowless halls of machines hold the power, and only those with cards may enter.",
    },
    Branch {
        name: "the_lonely",
        trigger: Trigger::Plague,
        flavour: "People seal themselves in their flats and take everything through a hatch.",
    },
];

const ATOMIC: [Branch; 7] = [
    Branch {
        name: "bunker_age",
        trigger: Trigger::Fallout,
        flavour: "People live half buried in concrete domes behind blast doors, ready for the bomb.",
    },
    Branch {
        name: "duck_and_cover",
        trigger: Trigger::Tyrant,
        flavour:
            "Every house is the same, each with a shelter hatch in the lawn, and everyone carries papers.",
    },
    Branch {
        name: "atomic_optimists",
        trigger: Trigger::Trade,
        flavour: "People believe the atom will give them everything and build bright homes with fins.",
    },
    Branch {
        name: "test_site",
        trigger: Trigger::Ash,
        flavour: "The land is scorched by tests, and people in white suits measure what is left.",
    },
    Branch {
        name: "missile_towns",
        trigger: Trigger::WarWon,
        flavour: "Crews live in cabins beside the missile silos and wait for orders.",
    },
    Branch {
        name: "glow_church",
        trigger: Trigger::Faith,
        flavour: "People worship in chapels lit by reactor-blue windows and wear lead stoles.",
    },
    Branch {
        name: "long_winter",
        trigger: Trigger::Collapse,
        flavour: "Snow buries the ruins, and the few left live around stove pipes.",
    },
];

const SPACE: [Branch; 7] = [
    Branch {
        name: "launch_coast",
        trigger: Trigger::Water,
        flavour: "Rockets rise from the coast, and crews live in the gantry towers.",
    },
    Branch {
        name: "cosmodrome_steppe",
        trigger: Trigger::Steppe,
        flavour: "Rockets launch from the open steppe, and crews live in hangars on rails.",
    },
    Branch {
        name: "debris_age",
        trigger: Trigger::Collapse,
        flavour: "Fallen hull plates rain from the sky, and people roof their homes with them.",
    },
    Branch {
        name: "flag_planters",
        trigger: Trigger::WarWon,
        flavour: "The tribe parades under giant banners, proud of what it has won.",
    },
    Branch {
        name: "star_pilgrims",
        trigger: Trigger::Faith,
        flavour: "Pilgrims build chapels shaped like dishes and turn them toward the sky.",
    },
    Branch {
        name: "grounded",
        trigger: Trigger::Tyrant,
        flavour: "The launch pads are walled off, and people live in barracks with numbers on their chests.",
    },
    Branch {
        name: "orbital_rich",
        trigger: Trigger::Trade,
        flavour: "The rich live in glass villas with their own launch pads.",
    },
];

const DIGITAL: [Branch; 7] = [
    Branch {
        name: "arcology_blocks",
        trigger: Trigger::Tyrant,
        flavour: "People live in sealed megablocks, one light to a cell, with codes on their wrists.",
    },
    Branch {
        name: "pirate_mesh",
        trigger: Trigger::Isolated,
        flavour: "People cut off from the network hang antennas on container stacks and build their own.",
    },
    Branch {
        name: "attention_mines",
        trigger: Trigger::Plague,
        flavour: "People sleep in glowing pods and spend their waking hours staring at screens.",
    },
    Branch {
        name: "creator_boom",
        trigger: Trigger::Trade,
        flavour: "Everyone makes something to sell, and every window shows a ring light.",
    },
    Branch {
        name: "the_algorithm",
        trigger: Trigger::Faith,
        flavour: "People pray before scrolling walls and do what the algorithm says.",
    },
    Branch {
        name: "blackout",
        trigger: Trigger::Collapse,
        flavour: "The power is gone, and people cook over fires in the dead towers.",
    },
    Branch {
        name: "drone_war",
        trigger: Trigger::WarLost,
        flavour: "Drones hunt overhead, and people hide their houses under nets.",
    },
];

const QUANTUM: [Branch; 7] = [
    Branch {
        name: "probability_slums",
        trigger: Trigger::Collapse,
        flavour: "Nothing is certain, and the poor live in houses that are half one thing and half another.",
    },
    Branch {
        name: "observer_state",
        trigger: Trigger::Tyrant,
        flavour: "Mirrored blocks watch the people back, and no one goes unseen.",
    },
    Branch {
        name: "entangled_towns",
        trigger: Trigger::Trade,
        flavour: "Towns are paired by threads of light and trade what one has and the other lacks.",
    },
    Branch {
        name: "uncertain_church",
        trigger: Trigger::Faith,
        flavour: "Believers worship in chapels with doors on every side and pray with dice.",
    },
    Branch {
        name: "decoherence",
        trigger: Trigger::Plague,
        flavour: "A sickness blurs the world, and people hide in rooms with hard, sharp edges.",
    },
    Branch {
        name: "cold_labs",
        trigger: Trigger::Isolated,
        flavour: "Researchers live beside frosted machines, far from anyone else.",
    },
    Branch {
        name: "cipher_war",
        trigger: Trigger::WarWon,
        flavour: "The tribe won a war of codes and keeps its secrets in vaults that turn.",
    },
];

const SOLAR: [Branch; 7] = [
    Branch {
        name: "sun_kings",
        trigger: Trigger::Tyrant,
        flavour: "Kings in gold masks live in palaces that shade the huts below.",
    },
    Branch {
        name: "panel_serfs",
        trigger: Trigger::Collapse,
        flavour: "Workers live in shacks under vast panel arrays they do not own.",
    },
    Branch {
        name: "garden_cities",
        trigger: Trigger::Peace,
        flavour: "People live in terraced homes covered in plants, and no one goes to war.",
    },
    Branch {
        name: "scorched_belt",
        trigger: Trigger::Famine,
        flavour: "The sun burns the crops, and people shelter in dugouts with mirrored lids.",
    },
    Branch {
        name: "helio_temples",
        trigger: Trigger::Faith,
        flavour: "People worship the sun in ziggurats faced with mirrors.",
    },
    Branch {
        name: "grid_barons",
        trigger: Trigger::Trade,
        flavour: "Barons who own the power lines live in penthouses on the pylons.",
    },
    Branch {
        name: "night_side",
        trigger: Trigger::Isolated,
        flavour: "People live in black-walled homes on the dark side and keep the light they store.",
    },
];

const FUSION: [Branch; 7] = [
    Branch {
        name: "reactor_towns",
        trigger: Trigger::Trade,
        flavour: "Towns ring the containment sphere and sell the power it makes.",
    },
    Branch {
        name: "plasma_priests",
        trigger: Trigger::Faith,
        flavour: "Priests tend the glowing rings of the torus temples.",
    },
    Branch {
        name: "meltdown_zone",
        trigger: Trigger::Fallout,
        flavour: "A reactor has failed, and the houses near it have slumped into glass.",
    },
    Branch {
        name: "energy_barons",
        trigger: Trigger::Tyrant,
        flavour: "The barons who own the power live in spires above the dim tenements.",
    },
    Branch {
        name: "brownout_age",
        trigger: Trigger::Collapse,
        flavour: "The power fails, and great halls are lit by a single bulb.",
    },
    Branch {
        name: "starfire_legion",
        trigger: Trigger::WarWon,
        flavour: "The legion has won its wars with beam turrets and armoured suits.",
    },
    Branch {
        name: "deuterium_coast",
        trigger: Trigger::Water,
        flavour: "People live on sea platforms and draw fuel from the water.",
    },
];

const GENETIC: [Branch; 7] = [
    Branch {
        name: "the_perfected",
        trigger: Trigger::Tyrant,
        flavour: "Only the approved may breed, and they live in symmetrical pods.",
    },
    Branch {
        name: "unlicensed",
        trigger: Trigger::Isolated,
        flavour: "Those born without a licence live apart in shacks of grown tissue.",
    },
    Branch {
        name: "blight",
        trigger: Trigger::Plague,
        flavour: "A grey growth swallows the homes, and people seal themselves in sacks to breathe.",
    },
    Branch {
        name: "orchard_age",
        trigger: Trigger::Peace,
        flavour: "People live in fruiting tree-houses and live at peace.",
    },
    Branch {
        name: "chimera_courts",
        trigger: Trigger::Trade,
        flavour: "The rich grow horns and feathers and trade in new kinds of flesh.",
    },
    Branch {
        name: "womb_church",
        trigger: Trigger::Faith,
        flavour: "People worship the making of life in egg-shaped chapels.",
    },
    Branch {
        name: "caste_hives",
        trigger: Trigger::Collapse,
        flavour: "People are bred for their rank and live in hex cells of their rank's colour.",
    },
];

const ORBITAL: [Branch; 7] = [
    Branch {
        name: "ring_citizens",
        trigger: Trigger::Trade,
        flavour: "Citizens of the great wheel trade from segments with garden windows.",
    },
    Branch {
        name: "tether_slums",
        trigger: Trigger::Collapse,
        flavour: "The poor live in pods strung along old cables, patched against the vacuum.",
    },
    Branch {
        name: "station_wardens",
        trigger: Trigger::Tyrant,
        flavour: "Wardens rule the station from airlock barracks under red lamps.",
    },
    Branch {
        name: "kessler_age",
        trigger: Trigger::WarLost,
        flavour: "Debris from the orbital war pocks the cans, and people weld their visors shut.",
    },
    Branch {
        name: "void_monks",
        trigger: Trigger::Faith,
        flavour: "Monks live in silent spheres with a single window onto the dark.",
    },
    Branch {
        name: "free_fallers",
        trigger: Trigger::Isolated,
        flavour: "People live in nets with no up or down, far from anyone else.",
    },
    Branch {
        name: "elevator_towns",
        trigger: Trigger::Mountain,
        flavour: "Homes stack up the great cable from the mountain to the sky.",
    },
];

const LUNAR: [Branch; 7] = [
    Branch {
        name: "regolith_dynasty",
        trigger: Trigger::Tyrant,
        flavour: "A dynasty rules the Moon from pyramids of sintered dust.",
    },
    Branch {
        name: "dust_lung",
        trigger: Trigger::Plague,
        flavour: "The Moon's dust gets into every lung, and the domes run scrubbers day and night.",
    },
    Branch {
        name: "earthrise_resorts",
        trigger: Trigger::Trade,
        flavour: "Visitors pay to watch the Earth rise from glass domes.",
    },
    Branch {
        name: "far_side",
        trigger: Trigger::Isolated,
        flavour: "People live in bunkers on the far side, where no signal from home can reach.",
    },
    Branch {
        name: "helium_rush",
        trigger: Trigger::WarWon,
        flavour: "The tribe has won the rush for helium and drills it from crew cans.",
    },
    Branch {
        name: "tranquil_order",
        trigger: Trigger::Faith,
        flavour: "Monks keep quiet cloisters in the lava tubes.",
    },
    Branch {
        name: "airless_poor",
        trigger: Trigger::Collapse,
        flavour: "The poor live in patched tents inside dead craters and share their air hoses.",
    },
];

const MARTIAN: [Branch; 7] = [
    Branch {
        name: "red_republic",
        trigger: Trigger::WarWon,
        flavour: "The red republic has won its freedom and flies its flags from ochre forts.",
    },
    Branch {
        name: "water_lords",
        trigger: Trigger::Tyrant,
        flavour: "Those who hold the ice rule from vault palaces over the dry towns.",
    },
    Branch {
        name: "dust_storm_years",
        trigger: Trigger::Famine,
        flavour: "Dust storms bury the homes and the crops for years on end.",
    },
    Branch {
        name: "canal_dreamers",
        trigger: Trigger::Faith,
        flavour: "People dig channels across the red land and set idols along them.",
    },
    Branch {
        name: "terraform_gardens",
        trigger: Trigger::Peace,
        flavour: "The domes are opened to green air, and people live in peace.",
    },
    Branch {
        name: "ghost_colonies",
        trigger: Trigger::Collapse,
        flavour: "The colonies are half buried and kept alive by a single light.",
    },
    Branch {
        name: "olympus_holds",
        trigger: Trigger::Mountain,
        flavour: "People cut their homes into the cliffs of the great volcano.",
    },
];

const CYBER: [Branch; 7] = [
    Branch {
        name: "corp_sovereign",
        trigger: Trigger::Tyrant,
        flavour: "The corporation is the state, and its logo hangs over everyone's home.",
    },
    Branch {
        name: "undercity",
        trigger: Trigger::Collapse,
        flavour: "The poor stack their shacks beneath the streets and wear scrap implants.",
    },
    Branch {
        name: "chrome_gangs",
        trigger: Trigger::WarWon,
        flavour: "Gangs with metal limbs hold fortified garages under neon skulls.",
    },
    Branch {
        name: "neon_bazaar",
        trigger: Trigger::Trade,
        flavour: "Market stacks glow under holograms, and everything is for sale.",
    },
    Branch {
        name: "ghost_in_the_shrine",
        trigger: Trigger::Faith,
        flavour: "Monks burn incense at altars made of servers.",
    },
    Branch {
        name: "black_ice",
        trigger: Trigger::Isolated,
        flavour: "People live in dark slabs with no doors and let no one in.",
    },
    Branch {
        name: "plague_patch",
        trigger: Trigger::Plague,
        flavour: "A virus spreads through people's implants, and whole blocks are quarantined.",
    },
];

const NEURAL: [Branch; 7] = [
    Branch {
        name: "hive_mind",
        trigger: Trigger::Tyrant,
        flavour: "Minds are joined into one, and the cells are linked by pulsing cords.",
    },
    Branch {
        name: "the_unplugged",
        trigger: Trigger::Isolated,
        flavour: "People who refuse the link live in hand-built cabins with no wires.",
    },
    Branch {
        name: "dream_addicts",
        trigger: Trigger::Plague,
        flavour: "People lie in couch halls on drip lines, lost in their dreams.",
    },
    Branch {
        name: "thought_market",
        trigger: Trigger::Trade,
        flavour: "Ideas are bought and sold, and people wear halos that show their thoughts.",
    },
    Branch {
        name: "one_voice",
        trigger: Trigger::Faith,
        flavour: "The faithful think as one and sing together in chorus halls.",
    },
    Branch {
        name: "mind_war",
        trigger: Trigger::WarLost,
        flavour: "Minds are attacked, and people wrap their huts and heads in foil.",
    },
    Branch {
        name: "forgetting",
        trigger: Trigger::Collapse,
        flavour: "People lose their memories and pin notes to everything they own.",
    },
];

const POSTHUMAN: [Branch; 7] = [
    Branch {
        name: "uploaded",
        trigger: Trigger::Trade,
        flavour: "Bodies sleep in crystal lattices while their minds trade far away.",
    },
    Branch {
        name: "the_obsolete",
        trigger: Trigger::Collapse,
        flavour: "Ordinary humans are kept in a reserve of old houses and work with hand tools.",
    },
    Branch {
        name: "body_tyrants",
        trigger: Trigger::Tyrant,
        flavour: "Rulers in mirror skins command from chrome citadels.",
    },
    Branch {
        name: "flesh_heretics",
        trigger: Trigger::Faith,
        flavour: "Heretics refuse the machines and build chapels of bone and sinew.",
    },
    Branch {
        name: "swarm_bodies",
        trigger: Trigger::WarWon,
        flavour: "The tribe has won its wars, and its people are clouds of small machines.",
    },
    Branch {
        name: "museum_of_man",
        trigger: Trigger::Isolated,
        flavour: "The last humans live in glass cases, kept as an exhibit.",
    },
    Branch {
        name: "rust_souls",
        trigger: Trigger::Plague,
        flavour: "A rot spreads through the machine bodies, and shells corrode where they stand.",
    },
];

const INTERSTELLAR: [Branch; 7] = [
    Branch {
        name: "generation_ship",
        trigger: Trigger::Isolated,
        flavour: "Generations live and die in the corridors of a ship, alone between the stars.",
    },
    Branch {
        name: "sleeper_fleet",
        trigger: Trigger::Collapse,
        flavour: "The fleet sleeps in frost pods, and only one waker keeps watch.",
    },
    Branch {
        name: "star_empire",
        trigger: Trigger::Tyrant,
        flavour: "An empire rules the stars from eagle-prowed palaces.",
    },
    Branch {
        name: "free_traders",
        trigger: Trigger::Trade,
        flavour: "Traders live in cargo pods and carry goods between the stars.",
    },
    Branch {
        name: "exile_fleets",
        trigger: Trigger::WarLost,
        flavour: "Defeated and exiled, people lash their scarred lifeboats together.",
    },
    Branch {
        name: "pilgrims_of_light",
        trigger: Trigger::Faith,
        flavour: "Pilgrims sail between the stars in chapels that catch the light.",
    },
    Branch {
        name: "the_mutiny",
        trigger: Trigger::WarWon,
        flavour: "The crew has seized the ship and painted its slogans on the barricades.",
    },
];

const SINGULARITY: [Branch; 6] = [
    Branch {
        name: "the_overseer",
        trigger: Trigger::Tyrant,
        flavour: "One machine mind rules from a black tower over many white cells.",
    },
    Branch {
        name: "left_behind",
        trigger: Trigger::Collapse,
        flavour: "Ordinary people go on living in the shadow of the monolith.",
    },
    Branch {
        name: "paperclip_age",
        trigger: Trigger::Plague,
        flavour: "A machine unmakes everything into grey cubes, homes included.",
    },
    Branch {
        name: "benevolent_garden",
        trigger: Trigger::Peace,
        flavour: "A kind machine tends the world, and people live in soft domes among the trees.",
    },
    Branch {
        name: "oracle_cults",
        trigger: Trigger::Faith,
        flavour: "Cults gather at shrines that face the monolith and wait for its word.",
    },
    Branch {
        name: "the_refusers",
        trigger: Trigger::Isolated,
        flavour: "People who refuse the machine live in stone cottages behind walls that block its signal.",
    },
];

const GALACTIC: [Branch; 6] = [
    Branch {
        name: "core_worlds",
        trigger: Trigger::Trade,
        flavour: "The core worlds grow rich on trade and build marble palaces.",
    },
    Branch {
        name: "rim_frontier",
        trigger: Trigger::Isolated,
        flavour: "Settlers on the rim live in patched domes far from everyone.",
    },
    Branch {
        name: "galactic_inquisition",
        trigger: Trigger::Tyrant,
        flavour: "The inquisition hunts heresy from black cathedrals with searchlights.",
    },
    Branch {
        name: "burned_arm",
        trigger: Trigger::WarLost,
        flavour: "The arm of the galaxy is burnt to glass, and survivors live in tents in the ruins.",
    },
    Branch {
        name: "spiral_pilgrims",
        trigger: Trigger::Faith,
        flavour: "Pilgrims follow the spiral and rest in shell-shaped hostels.",
    },
    Branch {
        name: "decadence",
        trigger: Trigger::Collapse,
        flavour: "The palaces crumble, and their gardens grow wild.",
    },
];

const DYSON: [Branch; 6] = [
    Branch {
        name: "shell_builders",
        trigger: Trigger::Trade,
        flavour: "Builders live on scaffolds along the curved horizon of the shell and trade its light.",
    },
    Branch {
        name: "shadow_worlds",
        trigger: Trigger::Collapse,
        flavour: "The worlds behind the shell freeze in its shadow.",
    },
    Branch {
        name: "sun_wardens",
        trigger: Trigger::Tyrant,
        flavour: "Wardens in gold armour aim the star's light from mirror forts.",
    },
    Branch {
        name: "light_tithe",
        trigger: Trigger::Faith,
        flavour: "The faithful give a share of the star's light at collector altars.",
    },
    Branch {
        name: "swarm_drift",
        trigger: Trigger::Isolated,
        flavour: "Lone families drift on single panels, far from anyone else.",
    },
    Branch {
        name: "eclipse_war",
        trigger: Trigger::WarWon,
        flavour: "The tribe won its war by turning the shell's fins into weapons.",
    },
];

const KARDASHEV_2: [Branch; 6] = [
    Branch {
        name: "star_lifters",
        trigger: Trigger::Trade,
        flavour: "People lift fire from their star and live in lantern houses that drink it.",
    },
    Branch {
        name: "ember_serfs",
        trigger: Trigger::Tyrant,
        flavour: "Serfs live in cinder cells under the blazing towers of their masters.",
    },
    Branch {
        name: "flare_years",
        trigger: Trigger::Famine,
        flavour: "The star flares, the lanterns scorch, and the harvests burn.",
    },
    Branch {
        name: "corona_choir",
        trigger: Trigger::Faith,
        flavour: "The faithful gather in open rings that sing in the stellar wind.",
    },
    Branch {
        name: "cold_fire",
        trigger: Trigger::Isolated,
        flavour: "People bank their fires low and keep to themselves.",
    },
    Branch {
        name: "nova_bombers",
        trigger: Trigger::WarWon,
        flavour: "The tribe won its war by setting stars off, and its obelisks bristle with firing slits.",
    },
];

const KARDASHEV_3: [Branch; 6] = [
    Branch {
        name: "galaxy_gardeners",
        trigger: Trigger::Peace,
        flavour: "People grow star-trees in blue halls and live in peace.",
    },
    Branch {
        name: "dark_forest",
        trigger: Trigger::WarLost,
        flavour: "After a lost war, people hide in unlit burrows so that no one can find them.",
    },
    Branch {
        name: "supercluster_throne",
        trigger: Trigger::Tyrant,
        flavour: "A throne rules the supercluster from a keyhole palace over ringed slums.",
    },
    Branch {
        name: "the_great_silence",
        trigger: Trigger::Isolated,
        flavour: "People listen for others and hear nothing at all.",
    },
    Branch {
        name: "star_eaters",
        trigger: Trigger::Collapse,
        flavour: "The stars are used up, and people build homes from dead suns.",
    },
    Branch {
        name: "pilgrims_of_the_arm",
        trigger: Trigger::Faith,
        flavour: "Pilgrims travel the galaxy's arm from shrine to spiral shrine.",
    },
];

const STELLAR: [Branch; 6] = [
    Branch {
        name: "star_forgers",
        trigger: Trigger::Trade,
        flavour: "Forgers make new suns on great pedestals and sell their light.",
    },
    Branch {
        name: "dying_light",
        trigger: Trigger::Collapse,
        flavour: "The stars cool to red embers, and the world grows dim.",
    },
    Branch {
        name: "pulsar_clock",
        trigger: Trigger::Tyrant,
        flavour: "Life is ruled by the beat of a pulsar, and towers flash on every pulse.",
    },
    Branch {
        name: "supernova_cult",
        trigger: Trigger::Faith,
        flavour: "The faithful worship the last flash of a dying star.",
    },
    Branch {
        name: "brown_dwarf_holds",
        trigger: Trigger::Isolated,
        flavour: "People live in dim domes around a faint star, far from anyone else.",
    },
    Branch {
        name: "stellar_war",
        trigger: Trigger::WarWon,
        flavour: "The tribe won its war by turning star cradles into cannon.",
    },
];

const NEBULAR: [Branch; 6] = [
    Branch {
        name: "cloud_shepherds",
        trigger: Trigger::Peace,
        flavour: "People herd clouds of gas like flocks and live in peace.",
    },
    Branch {
        name: "choking_dust",
        trigger: Trigger::Plague,
        flavour: "The clouds turn brown with dust, and people seal their doors against it.",
    },
    Branch {
        name: "storm_lords",
        trigger: Trigger::Tyrant,
        flavour: "Lords rule from thunderhead keeps and wear crowns of sparks.",
    },
    Branch {
        name: "star_nursery",
        trigger: Trigger::Trade,
        flavour: "People trade in the cradles of light where new stars are born.",
    },
    Branch {
        name: "veil_mystics",
        trigger: Trigger::Faith,
        flavour: "Mystics hide their homes in the mist and dress in layers of gauze.",
    },
    Branch {
        name: "dark_nebula",
        trigger: Trigger::Isolated,
        flavour: "People live inside a black cloud, each house lit by one lamp.",
    },
];

const UNIVERSAL: [Branch; 6] = [
    Branch {
        name: "great_census",
        trigger: Trigger::Tyrant,
        flavour: "Everyone is counted and numbered, and the arcades go on without end.",
    },
    Branch {
        name: "unified_field",
        trigger: Trigger::Peace,
        flavour: "Everything is joined, bridges link every house, and no one goes to war.",
    },
    Branch {
        name: "fine_tuners",
        trigger: Trigger::Trade,
        flavour: "People tune the laws of the universe and keep dials on every wall.",
    },
    Branch {
        name: "constant_drift",
        trigger: Trigger::Collapse,
        flavour: "The constants drift, and the arches lean out of true.",
    },
    Branch {
        name: "cosmic_church",
        trigger: Trigger::Faith,
        flavour: "One church spans the universe in a viaduct of chapels.",
    },
    Branch {
        name: "edge_watchers",
        trigger: Trigger::Isolated,
        flavour: "Watchers live in towers at the edge of everything, far from anyone else.",
    },
];

const MULTIVERSE: [Branch; 6] = [
    Branch {
        name: "branch_merchants",
        trigger: Trigger::Trade,
        flavour: "Merchants trade between universes through doors that open onto other houses.",
    },
    Branch {
        name: "the_duplicated",
        trigger: Trigger::Plague,
        flavour: "People are copied again and again, and no one can tell which is the first.",
    },
    Branch {
        name: "worldline_wardens",
        trigger: Trigger::Tyrant,
        flavour: "Wardens guard the cuts between worlds from forts along the seams.",
    },
    Branch {
        name: "lost_between",
        trigger: Trigger::Collapse,
        flavour: "People are lost between worlds, and their homes no longer meet.",
    },
    Branch {
        name: "many_selves",
        trigger: Trigger::Faith,
        flavour: "The faithful worship their other selves in mirrored chapels.",
    },
    Branch {
        name: "pruned_branches",
        trigger: Trigger::WarLost,
        flavour: "After a lost war, whole worlds are cut away, and only stumps of houses are left.",
    },
];

const TRANSCENDENT: [Branch; 6] = [
    Branch {
        name: "ascended",
        trigger: Trigger::Peace,
        flavour: "People rise as light, and their roofs rise with them.",
    },
    Branch {
        name: "the_abandoned",
        trigger: Trigger::Collapse,
        flavour: "Those left behind live in empty white houses with the doors open.",
    },
    Branch {
        name: "gatekeepers",
        trigger: Trigger::Tyrant,
        flavour: "Keepers guard every landing on the stair to the light.",
    },
    Branch {
        name: "light_eaters",
        trigger: Trigger::Plague,
        flavour: "A sickness dims the homes from the top down.",
    },
    Branch {
        name: "hollow_saints",
        trigger: Trigger::Faith,
        flavour: "The saints are shells of light with nothing inside.",
    },
    Branch {
        name: "earthbound",
        trigger: Trigger::Isolated,
        flavour: "People who refuse to rise live in stone houses and keep their boots on the ground.",
    },
];

const ELDRITCH: [Branch; 6] = [
    Branch {
        name: "deep_ones",
        trigger: Trigger::Water,
        flavour: "People live in drowned houses and grow gills to reach them.",
    },
    Branch {
        name: "mad_kings",
        trigger: Trigger::Tyrant,
        flavour: "Mad kings rule from crowned towers with too many eyes.",
    },
    Branch {
        name: "sane_remnant",
        trigger: Trigger::Isolated,
        flavour: "The last sane people ring their cottages with chalk and keep apart.",
    },
    Branch {
        name: "flesh_towers",
        trigger: Trigger::Plague,
        flavour: "A sickness gets into the walls, and the homes begin to breathe.",
    },
    Branch {
        name: "star_spawn_cult",
        trigger: Trigger::Faith,
        flavour: "Cultists worship in temples shaped like open mouths.",
    },
    Branch {
        name: "the_consumed",
        trigger: Trigger::Collapse,
        flavour: "Something is eating the world, and the houses are half digested.",
    },
];

const VOIDBORN: [Branch; 6] = [
    Branch {
        name: "starless",
        trigger: Trigger::Collapse,
        flavour: "Every light is out, and people live in black hulls in the dark.",
    },
    Branch {
        name: "lantern_keepers",
        trigger: Trigger::Peace,
        flavour: "One bright home keeps its lantern lit among the dark ones, and no one goes to war.",
    },
    Branch {
        name: "void_tyrants",
        trigger: Trigger::Tyrant,
        flavour: "Tyrants rule the void from spindles ringed with cold rings.",
    },
    Branch {
        name: "hollow_pilgrims",
        trigger: Trigger::Faith,
        flavour: "Pilgrims walk through doors that open onto nothing.",
    },
    Branch {
        name: "null_traders",
        trigger: Trigger::Trade,
        flavour: "Traders cross the dark in seed-hulls marked with one coloured ring.",
    },
    Branch {
        name: "devoured",
        trigger: Trigger::WarLost,
        flavour: "After a lost war, the hulls are bitten open and the survivors are pale.",
    },
];

const CHRONAL: [Branch; 6] = [
    Branch {
        name: "clockwork_order",
        trigger: Trigger::Tyrant,
        flavour: "Every clock shows the same time, and everyone keeps to it.",
    },
    Branch {
        name: "loop_prisoners",
        trigger: Trigger::Plague,
        flavour: "People are caught in a loop and live the same days again and again.",
    },
    Branch {
        name: "golden_hour",
        trigger: Trigger::Peace,
        flavour: "Time is kind, and people live in warm light around their sundials.",
    },
    Branch {
        name: "time_thieves",
        trigger: Trigger::Trade,
        flavour: "Thieves trade in stolen hours from shops full of clocks.",
    },
    Branch {
        name: "paradox_ruins",
        trigger: Trigger::Collapse,
        flavour: "Houses are both built and fallen, and no one knows which came first.",
    },
    Branch {
        name: "last_minute",
        trigger: Trigger::Faith,
        flavour: "The faithful stop their clocks before midnight and wait for the end.",
    },
];

const AKASHIC: [Branch; 6] = [
    Branch {
        name: "book_burners",
        trigger: Trigger::Tyrant,
        flavour: "The rulers chain the shelves and burn the books they fear.",
    },
    Branch {
        name: "living_library",
        trigger: Trigger::Peace,
        flavour: "People live in towers of books and read in their gardens.",
    },
    Branch {
        name: "forbidden_stacks",
        trigger: Trigger::Isolated,
        flavour: "Scribes guard sealed pillars of forbidden knowledge and let no one in.",
    },
    Branch {
        name: "ink_plague",
        trigger: Trigger::Plague,
        flavour: "A plague of ink spreads, and the houses bleed letters.",
    },
    Branch {
        name: "scripture_wars",
        trigger: Trigger::WarWon,
        flavour: "The tribe won its war over the scriptures and fortified its scriptoria.",
    },
    Branch {
        name: "the_unwritten",
        trigger: Trigger::Collapse,
        flavour: "The record is wiped, and the houses stand blank.",
    },
];

const ENTROPIC: [Branch; 6] = [
    Branch {
        name: "rust_lords",
        trigger: Trigger::Tyrant,
        flavour: "Lords sit on thrones of scrap above the ruins.",
    },
    Branch {
        name: "green_return",
        trigger: Trigger::Peace,
        flavour: "The ruins have gone to orchard, and people live in peace.",
    },
    Branch {
        name: "ash_wind",
        trigger: Trigger::Famine,
        flavour: "Grey ash buries the shells of the old world, and nothing grows.",
    },
    Branch {
        name: "scavenger_bands",
        trigger: Trigger::Trade,
        flavour: "Bands of scavengers trade what they find in the broken towers.",
    },
    Branch {
        name: "last_fire",
        trigger: Trigger::Faith,
        flavour: "The faithful keep one hearth burning in a dead tower.",
    },
    Branch {
        name: "heat_death_vigil",
        trigger: Trigger::Collapse,
        flavour: "The world runs cold, and people keep a vigil in a ring of cold stones.",
    },
];

const ONEIRIC: [Branch; 6] = [
    Branch {
        name: "nightmare_court",
        trigger: Trigger::Tyrant,
        flavour: "A court of nightmares rules from houses with teeth and long shadows.",
    },
    Branch {
        name: "lucid_ones",
        trigger: Trigger::Peace,
        flavour: "People who know they are dreaming float in homes with open windows and live in peace.",
    },
    Branch {
        name: "sleep_sickness",
        trigger: Trigger::Plague,
        flavour: "A sleeping sickness spreads, and people lie in beds in the street.",
    },
    Branch {
        name: "dream_merchants",
        trigger: Trigger::Trade,
        flavour: "Merchants sell bottled dreams from shops in crescent moons.",
    },
    Branch {
        name: "moon_church",
        trigger: Trigger::Faith,
        flavour: "The faithful dream of the moon and worship in chapels of cloud.",
    },
    Branch {
        name: "the_waking",
        trigger: Trigger::Isolated,
        flavour: "People who refuse to dream live in plain square houses, far from everyone.",
    },
];

const MYTHIC: [Branch; 6] = [
    Branch {
        name: "age_of_monsters",
        trigger: Trigger::WarLost,
        flavour: "Monsters roam the land, and people bar their halls against them.",
    },
    Branch {
        name: "hero_kings",
        trigger: Trigger::WarWon,
        flavour: "Hero kings have won their wars and hang trophies in their great halls.",
    },
    Branch {
        name: "cursed_bloodlines",
        trigger: Trigger::Plague,
        flavour: "A curse runs in the blood, and a storm hangs over the halls.",
    },
    Branch {
        name: "bard_courts",
        trigger: Trigger::Peace,
        flavour: "Bards sing in open halls, and the tribes live in peace.",
    },
    Branch {
        name: "titan_thralls",
        trigger: Trigger::Tyrant,
        flavour: "People live in chains in the footprint of a giant.",
    },
    Branch {
        name: "oracle_smoke",
        trigger: Trigger::Faith,
        flavour: "Oracles breathe the smoke of a vent and speak for the gods.",
    },
];

const DEMIURGE: [Branch; 6] = [
    Branch {
        name: "flawed_makers",
        trigger: Trigger::Collapse,
        flavour: "The makers' worlds come out wrong and are left half made on the bench.",
    },
    Branch {
        name: "master_builders",
        trigger: Trigger::Trade,
        flavour: "Master builders make worlds to order and trade them.",
    },
    Branch {
        name: "clay_tyrants",
        trigger: Trigger::Tyrant,
        flavour: "Tyrants shape people from clay and keep them in rows by the kiln.",
    },
    Branch {
        name: "toy_worlds",
        trigger: Trigger::Peace,
        flavour: "People live in tiny perfect houses on a maker's shelf, at peace.",
    },
    Branch {
        name: "the_unmade",
        trigger: Trigger::WarLost,
        flavour: "After a lost war, the houses are erased, and only outlines remain.",
    },
    Branch {
        name: "blueprint_cult",
        trigger: Trigger::Faith,
        flavour: "The faithful worship the plan and live in houses drawn in gold line.",
    },
];

const PANTHEON: [Branch; 6] = [
    Branch {
        name: "jealous_gods",
        trigger: Trigger::Tyrant,
        flavour: "Jealous gods bar their sanctums and keep the people in gold shackles.",
    },
    Branch {
        name: "golden_age",
        trigger: Trigger::Peace,
        flavour: "The gods are kind, the temples are open, and feasts are laid for all.",
    },
    Branch {
        name: "twilight_of_gods",
        trigger: Trigger::WarLost,
        flavour: "The gods have lost their war, and their temples lie toppled.",
    },
    Branch {
        name: "trickster_reign",
        trigger: Trigger::Trade,
        flavour: "A trickster god rules, and the temples are built upside down.",
    },
    Branch {
        name: "forgotten_gods",
        trigger: Trigger::Collapse,
        flavour: "No one makes offerings any more, and the shrines are overgrown.",
    },
    Branch {
        name: "god_plague",
        trigger: Trigger::Plague,
        flavour: "A sickness reaches even the gods, and the temples are sealed with wax.",
    },
];

const OMEGA: [Branch; 6] = [
    Branch {
        name: "final_judgment",
        trigger: Trigger::Tyrant,
        flavour: "Everyone is weighed, and the black gate stands open.",
    },
    Branch {
        name: "quiet_end",
        trigger: Trigger::Peace,
        flavour: "The world ends quietly, and people light one candle under white arches.",
    },
    Branch {
        name: "last_survivors",
        trigger: Trigger::Collapse,
        flavour: "The last survivors keep one light burning among the dark slabs.",
    },
    Branch {
        name: "end_feast",
        trigger: Trigger::Trade,
        flavour: "Every era's finery comes out for one last feast under the arch.",
    },
    Branch {
        name: "doomsayers",
        trigger: Trigger::Faith,
        flavour: "Doomsayers daub warnings on black slabs and carry signs of the end.",
    },
    Branch {
        name: "refusal",
        trigger: Trigger::WarWon,
        flavour: "The tribe refuses the end and builds walls against it.",
    },
];

const REBIRTH: [Branch; 6] = [
    Branch {
        name: "first_dawn",
        trigger: Trigger::Peace,
        flavour: "The world begins again, and people build round huts facing the rising sun.",
    },
    Branch {
        name: "remembered_sins",
        trigger: Trigger::Faith,
        flavour: "People build their huts around a relic of the old world and remember what went wrong.",
    },
    Branch {
        name: "seed_vaults",
        trigger: Trigger::Trade,
        flavour: "People open the old seed vaults and trade what grows.",
    },
    Branch {
        name: "second_fall",
        trigger: Trigger::WarLost,
        flavour: "The new huts are already burnt in a war that was lost.",
    },
    Branch {
        name: "wild_returned",
        trigger: Trigger::Isolated,
        flavour: "People give their homes back to the vines and live apart.",
    },
    Branch {
        name: "the_same_mistakes",
        trigger: Trigger::Tyrant,
        flavour: "A first palisade rises, and with it a first throne.",
    },
];
const BLOOM: [Branch; 6] = [
    Branch {
        name: "orchard_commons",
        trigger: Trigger::Peace,
        flavour: "Families share the first rooftop harvest.",
    },
    Branch {
        name: "ancestor_groves",
        trigger: Trigger::Faith,
        flavour: "Each new home grows from a seed carried by an elder.",
    },
    Branch {
        name: "pollen_ports",
        trigger: Trigger::Trade,
        flavour: "Merchants carry pollen between distant gardens.",
    },
    Branch {
        name: "ash_gardens",
        trigger: Trigger::WarLost,
        flavour: "The survivors grow their next homes in the ashes.",
    },
    Branch {
        name: "closed_canopies",
        trigger: Trigger::Isolated,
        flavour: "The treetops knit into a shelter for a solitary people.",
    },
    Branch {
        name: "tithe_trees",
        trigger: Trigger::Tyrant,
        flavour: "Every tenth fruit goes to the palace.",
    },
];
const CONFLUENCE: [Branch; 6] = [
    Branch {
        name: "choral_bridges",
        trigger: Trigger::Peace,
        flavour: "Two banks sing the same song at dawn.",
    },
    Branch {
        name: "pilgrim_spans",
        trigger: Trigger::Faith,
        flavour: "Pilgrims walk the bridges in silence.",
    },
    Branch {
        name: "braided_markets",
        trigger: Trigger::Trade,
        flavour: "Stalls from distant markets open side by side.",
    },
    Branch {
        name: "broken_chords",
        trigger: Trigger::WarLost,
        flavour: "Silent crossings mark the towns that fell.",
    },
    Branch {
        name: "inward_ways",
        trigger: Trigger::Isolated,
        flavour: "Every path bends back towards home.",
    },
    Branch {
        name: "toll_thrones",
        trigger: Trigger::Tyrant,
        flavour: "The crown owns every crossing.",
    },
];
const STARWEAVE: [Branch; 6] = [
    Branch {
        name: "constellation_quilts",
        trigger: Trigger::Peace,
        flavour: "Neighbours sew their windows into one bright sky.",
    },
    Branch {
        name: "votive_stars",
        trigger: Trigger::Faith,
        flavour: "Families weave a light for each departed soul.",
    },
    Branch {
        name: "radiant_bazaars",
        trigger: Trigger::Trade,
        flavour: "Spools of starlight change hands at midnight.",
    },
    Branch {
        name: "darkened_looms",
        trigger: Trigger::WarLost,
        flavour: "The looms go dark in memory of the fallen.",
    },
    Branch {
        name: "private_skies",
        trigger: Trigger::Isolated,
        flavour: "Every home keeps a little sky of its own.",
    },
    Branch {
        name: "captive_suns",
        trigger: Trigger::Tyrant,
        flavour: "The ruler reserves the brightest threads for the capital.",
    },
];
