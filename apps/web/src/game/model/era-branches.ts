import { historicalStyles, historicalIndex } from './historical-styles.ts'
import { ERA_INDEX_TIER, ERA_ORDER, eraIndex } from './era-tier.ts'

export const ERA_BRANCH_NAMES: Record<string, readonly string[]> = {
  pre_stone: [
    'dune_wanderers',
    'ice_followers',
    'canopy_folk',
    'shell_gatherers',
    'cave_kin',
    'herd_trackers',
    'the_hungry',
    'the_hunted',
  ],
  stone: [
    'sandstone_carvers',
    'mammoth_bone_camp',
    'grove_keepers',
    'lake_stilt_folk',
    'menhir_raisers',
    'first_riders',
    'bone_winter',
    'skull_takers',
  ],
  bronze: [
    'oasis_kings',
    'amber_coast',
    'cedar_lords',
    'sea_peoples',
    'tin_miners',
    'chariot_clans',
    'the_great_drought',
    'palace_burners',
  ],
  iron: [
    'salt_caravans',
    'frost_smiths',
    'hillfort_tribes',
    'reef_raiders',
    'eyrie_clans',
    'horse_lords',
    'iron_famine',
    'the_enslaved',
  ],
  classical: [
    'desert_library',
    'northern_marches',
    'sacred_groves',
    'island_league',
    'mountain_oracle',
    'grass_satrapy',
    'bread_and_circus',
    'the_plague_years',
  ],
  medieval: [
    'caliphate_gardens',
    'fjord_holds',
    'charcoal_burners',
    'merchant_lagoon',
    'cloister_peaks',
    'khanate',
    'the_black_death',
    'serf_winter',
  ],
  renaissance: [
    'spice_ports',
    'hanse_towns',
    'hunting_lodges',
    'galleon_harbours',
    'alpine_guilds',
    'cossack_marches',
    'witch_trials',
    'thirty_years',
  ],
  industrial: [
    'rail_oasis',
    'whaling_stations',
    'timber_camps',
    'dockland',
    'pit_villages',
    'prairie_homesteads',
    'the_smog',
    'workhouse_age',
  ],
  modern: ['war_economy', 'the_party', 'influenza', 'jazz_age', 'revival_tents', 'dust_bowl', 'the_crash'],
  information: [
    'garage_age',
    'watched_cities',
    'gated_towers',
    'feed_cults',
    'rust_belt',
    'server_farms',
    'the_lonely',
  ],
  atomic: [
    'bunker_age',
    'duck_and_cover',
    'atomic_optimists',
    'test_site',
    'missile_towns',
    'glow_church',
    'long_winter',
  ],
  space: [
    'launch_coast',
    'cosmodrome_steppe',
    'debris_age',
    'flag_planters',
    'star_pilgrims',
    'grounded',
    'orbital_rich',
  ],
  digital: [
    'arcology_blocks',
    'pirate_mesh',
    'attention_mines',
    'creator_boom',
    'the_algorithm',
    'blackout',
    'drone_war',
  ],
  quantum: [
    'probability_slums',
    'observer_state',
    'entangled_towns',
    'uncertain_church',
    'decoherence',
    'cold_labs',
    'cipher_war',
  ],
  solar: [
    'sun_kings',
    'panel_serfs',
    'garden_cities',
    'scorched_belt',
    'helio_temples',
    'grid_barons',
    'night_side',
  ],
  fusion: [
    'reactor_towns',
    'plasma_priests',
    'meltdown_zone',
    'energy_barons',
    'brownout_age',
    'starfire_legion',
    'deuterium_coast',
  ],
  genetic: [
    'the_perfected',
    'unlicensed',
    'blight',
    'orchard_age',
    'chimera_courts',
    'womb_church',
    'caste_hives',
  ],
  orbital: [
    'ring_citizens',
    'tether_slums',
    'station_wardens',
    'kessler_age',
    'void_monks',
    'free_fallers',
    'elevator_towns',
  ],
  lunar: [
    'regolith_dynasty',
    'dust_lung',
    'earthrise_resorts',
    'far_side',
    'helium_rush',
    'tranquil_order',
    'airless_poor',
  ],
  martian: [
    'red_republic',
    'water_lords',
    'dust_storm_years',
    'canal_dreamers',
    'terraform_gardens',
    'ghost_colonies',
    'olympus_holds',
  ],
  cyber: [
    'corp_sovereign',
    'undercity',
    'chrome_gangs',
    'neon_bazaar',
    'ghost_in_the_shrine',
    'black_ice',
    'plague_patch',
  ],
  neural: [
    'hive_mind',
    'the_unplugged',
    'dream_addicts',
    'thought_market',
    'one_voice',
    'mind_war',
    'forgetting',
  ],
  posthuman: [
    'uploaded',
    'the_obsolete',
    'body_tyrants',
    'flesh_heretics',
    'swarm_bodies',
    'museum_of_man',
    'rust_souls',
  ],
  interstellar: [
    'generation_ship',
    'sleeper_fleet',
    'star_empire',
    'free_traders',
    'exile_fleets',
    'pilgrims_of_light',
    'the_mutiny',
  ],
  singularity: [
    'the_overseer',
    'left_behind',
    'paperclip_age',
    'benevolent_garden',
    'oracle_cults',
    'the_refusers',
  ],
  galactic: [
    'core_worlds',
    'rim_frontier',
    'galactic_inquisition',
    'burned_arm',
    'spiral_pilgrims',
    'decadence',
  ],
  dyson: ['shell_builders', 'shadow_worlds', 'sun_wardens', 'light_tithe', 'swarm_drift', 'eclipse_war'],
  kardashev_2: ['star_lifters', 'ember_serfs', 'flare_years', 'corona_choir', 'cold_fire', 'nova_bombers'],
  kardashev_3: [
    'galaxy_gardeners',
    'dark_forest',
    'supercluster_throne',
    'the_great_silence',
    'star_eaters',
    'pilgrims_of_the_arm',
  ],
  stellar: [
    'star_forgers',
    'dying_light',
    'pulsar_clock',
    'supernova_cult',
    'brown_dwarf_holds',
    'stellar_war',
  ],
  nebular: ['cloud_shepherds', 'choking_dust', 'storm_lords', 'star_nursery', 'veil_mystics', 'dark_nebula'],
  universal: [
    'great_census',
    'unified_field',
    'fine_tuners',
    'constant_drift',
    'cosmic_church',
    'edge_watchers',
  ],
  multiverse: [
    'branch_merchants',
    'the_duplicated',
    'worldline_wardens',
    'lost_between',
    'many_selves',
    'pruned_branches',
  ],
  transcendent: ['ascended', 'the_abandoned', 'gatekeepers', 'light_eaters', 'hollow_saints', 'earthbound'],
  eldritch: ['deep_ones', 'mad_kings', 'sane_remnant', 'flesh_towers', 'star_spawn_cult', 'the_consumed'],
  voidborn: ['starless', 'lantern_keepers', 'void_tyrants', 'hollow_pilgrims', 'null_traders', 'devoured'],
  chronal: [
    'clockwork_order',
    'loop_prisoners',
    'golden_hour',
    'time_thieves',
    'paradox_ruins',
    'last_minute',
  ],
  akashic: [
    'book_burners',
    'living_library',
    'forbidden_stacks',
    'ink_plague',
    'scripture_wars',
    'the_unwritten',
  ],
  entropic: ['rust_lords', 'green_return', 'ash_wind', 'scavenger_bands', 'last_fire', 'heat_death_vigil'],
  oneiric: [
    'nightmare_court',
    'lucid_ones',
    'sleep_sickness',
    'dream_merchants',
    'moon_church',
    'the_waking',
  ],
  mythic: [
    'age_of_monsters',
    'hero_kings',
    'cursed_bloodlines',
    'bard_courts',
    'titan_thralls',
    'oracle_smoke',
  ],
  demiurge: [
    'flawed_makers',
    'master_builders',
    'clay_tyrants',
    'toy_worlds',
    'the_unmade',
    'blueprint_cult',
  ],
  pantheon: [
    'jealous_gods',
    'golden_age',
    'twilight_of_gods',
    'trickster_reign',
    'forgotten_gods',
    'god_plague',
  ],
  omega: ['final_judgment', 'quiet_end', 'last_survivors', 'end_feast', 'doomsayers', 'refusal'],
  bloom: [
    'orchard_commons',
    'ancestor_groves',
    'pollen_ports',
    'ash_gardens',
    'closed_canopies',
    'tithe_trees',
  ],
  confluence: [
    'choral_bridges',
    'pilgrim_spans',
    'braided_markets',
    'broken_chords',
    'inward_ways',
    'toll_thrones',
  ],
  starweave: [
    'constellation_quilts',
    'votive_stars',
    'radiant_bazaars',
    'darkened_looms',
    'private_skies',
    'captive_suns',
  ],
  rebirth: [
    'first_dawn',
    'remembered_sins',
    'seed_vaults',
    'second_fall',
    'wild_returned',
    'the_same_mistakes',
  ],
}

export interface EraBranch {
  name: string
  step: number
}

export const ERA_BRANCHES: readonly EraBranch[] = ERA_ORDER.flatMap((era, step) =>
  (ERA_BRANCH_NAMES[era] ?? []).map((name) => ({ name, step })),
)

const firstHistorical = ERA_ORDER.length + ERA_BRANCHES.length
export const LOOK_COUNT = firstHistorical + historicalStyles.length
export function historicalLook(look: number) {
  return historicalStyles[look - firstHistorical]
}

const BRANCH_LOOK: Record<string, number> = Object.fromEntries(
  ERA_BRANCHES.map((branch, i) => [branch.name, ERA_ORDER.length + i]),
)

const normal = (name: string) => name.toLowerCase().replace(/[-\s]/g, '_')

export function branchOf(look: number): EraBranch | undefined {
  return ERA_BRANCHES[look - ERA_ORDER.length]
}

export function lookStep(look: number): number {
  return (
    historicalLook(look)?.step ?? branchOf(look)?.step ?? Math.min(ERA_ORDER.length - 1, Math.max(0, look))
  )
}

export function lookIndex(era: string | undefined | null, branch?: string | null): number {
  const historical = historicalIndex.get(era ?? '')
  if (historical != null) return firstHistorical + historical
  const step = eraIndex(era)
  if (!branch) return step
  const look = BRANCH_LOOK[normal(branch)]
  return look !== undefined && ERA_BRANCHES[look - ERA_ORDER.length].step === step ? look : step
}

export function lookOfName(name: string | undefined | null): number {
  if (!name) return 0
  const i = historicalIndex.get(name)
  if (i != null) return firstHistorical + i
  return BRANCH_LOOK[normal(name)] ?? eraIndex(name)
}

export function lookTier(look: number): number {
  return ERA_INDEX_TIER[lookStep(look)] ?? 0
}
