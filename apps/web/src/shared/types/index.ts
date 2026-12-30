interface ThoughtEntry {
  tick: number
  text: string
}

export interface ConversationEntry {
  tick: number
  with_name: string
  with_id: string
  kind: 'courtship' | 'bonded' | 'farewell' | 'chat' | 'argue' | 'excited'
  lines: [string, string][]
  meanings?: string[]
  id?: string
}

export interface Traits {
  curiosity: number
  aggression: number
  fear: number
  memory_strength: number
  social_tendency: number
  resilience: number
}

interface ExtendedEmotions {
  hope?: number
  awe?: number
  gratitude?: number
  jealousy?: number
  anger?: number
  regret?: number
  curiosity_drive?: number
  spiritual?: number
}

export interface OrganismState extends ExtendedEmotions {
  id: string
  name: string
  x: number
  y: number
  energy: number
  hydration: number
  health: number
  age: number
  alive: boolean
  death_cause?: string
  thought: string
  generation: number
  parent_id: string
  lineage_id: string
  max_age: number
  memory_count?: { food: number; water: number; danger: number }
  learning?: {
    states: number
    tried_actions: number
    promising_states: number
    confidence: number
  }
  attitudes?: Record<string, number>
  org_trust?: Record<string, number>
  traits: Traits
  infection: number
  carrying: number
  carrying_type: number
  home_x: number
  home_y: number
  discoveries: string[]
  is_elder: boolean
  /** Rules their tribe, alone or on its council (see `isChief`). */
  is_leader?: boolean
  tools?: Record<string, number>
  loneliness?: number
  boredom?: number
  fear_level?: number
  comfort?: number
  grief_ticks?: number
  joy_ticks?: number
  aspiration?: string
  sleep_debt?: number
  vx?: number
  vy?: number
  // `null` means "the server cleared this" (a -32768 wander-target
  // sentinel). `undefined` means "not in this frame" and leaves the cached
  // value alone. Collapsing the two — as the type previously implied — is
  // what let a stale destination or partner persist indefinitely.
  target_x?: number | null
  target_y?: number | null
  partner_id?: string | null
  father_id?: string | null
  /** Family name: inherited from the father, else the mother. */
  surname?: string
  /** A name the player gave this person; shown in place of `name` when set. */
  custom_name?: string
  children_count?: number
  sex?: 'male' | 'female'
  pregnant?: boolean
  age_stage?: 'infant' | 'child' | 'teen' | 'adult' | 'elder'
  era?: string
  lineage_era?: string
  attracted_to?: string | null
  vocabulary?: Record<string, string>
  conversation_count?: number
  friends?: Record<string, string>
  attributes?: string[]
  inventory?: Record<string, number>
  home_furniture?: string[]
  home_style_seed?: number
  literacy?: number
  degrees?: string[]
  wealth?: number
  specialty?: string
  /** One word for how the person feels now (calm, content, hungry, grieving, ...). */
  mood?: string
  /** Personality words from the person's traits (brave, shy, curious, fierce, kind). */
  personality?: string[]
  /** How practised the person is at their specialty, 0 to 1. */
  skill?: number
  religion_id?: string | null
  piety?: number
  diseases?: Array<{ kind: string; started_tick: number }>
  mounted_vehicle?: number | null
  zodiac?: string
  birth_tick?: number
}

interface CosmosState {
  moon_phase:
    | 'new_moon'
    | 'waxing_crescent'
    | 'first_quarter'
    | 'waxing_gibbous'
    | 'full_moon'
    | 'waning_gibbous'
    | 'last_quarter'
    | 'waning_crescent'
  moon_illum: number
  year: number
  day_of_year: number
}

export interface ReligionInfo {
  id: string
  name: string
  adherents?: number
  deity?: string
  lineage_id?: string
  kind?: string
  founder_lineage?: string
}

interface BookInfo {
  id?: string
  title: string
  author_id?: string
  author_name?: string
  topic?: string
  tick?: number
  lineage_id?: string
  copies?: number
}

export interface HeadlineInfo {
  tick: number
  text: string
}

export interface BattleInfo {
  id: string
  attackers: string[]
  defenders: string[]
  scale: string
  location: [number, number]
  started_tick: number
  ended: boolean
  ended_tick?: number | null
  outcome?: string | null
  casualties_a: number
  casualties_d: number
  initial_a: number
  initial_d: number
}

interface TreatyInfo {
  tick: number
  a_lineage: string
  b_lineage: string
  kind?: string
}

interface TradeInfo {
  tick: number
  buyer_id: string
  seller_id: string
  good: string
  amount: number
  price: number
}

export interface TradeRouteInfo {
  id: number
  lineage_a: string
  lineage_b: string
  a_center: [number, number]
  b_center: [number, number]
  established_tick: number
  last_dispatch_tick: number
  deliveries: number
  volume: number
  /** A trade or alliance treaty holds between the two tribes. */
  agreement?: boolean
  /** The two tribes are at war, so no caravan passes. */
  embargoed?: boolean
  way?: [number, boolean][]
}

export interface CaravanInfo {
  id: number
  route_id: number
  sender_lineage: string
  receiver_lineage: string
  sender_org_id: string
  cargo: string
  amount: number
  unit_price: number
  departed_tick: number
  arrives_tick: number
  from: [number, number]
  to: [number, number]
  way?: [number, boolean][]
  kind?: 'trade' | 'relief' | 'tribute' | 'supply'
}

export interface NetEdgeInfo {
  id: number
  kind: 'road' | 'power'
  owner: string
  dest: string
  grade: number
  complete: boolean
  from_town: number
  to_town?: number | null
  path: number[]
}

interface GovernmentInfo {
  lineage_id: string
  kind: string
  leader_id?: string | null
  treasury?: number
  tax_rate?: number
  laws?: string[]
}

interface ArtworkInfo {
  id: number
  kind: string
  title: string
  creator_name: string
  x?: number
  y?: number
}

interface OutbreakInfo {
  kind: string
  started?: number
  /** Where it broke out, in tiles. */
  x?: number
  y?: number
  /** People who have caught it, and died of it, so far. */
  affected?: number
  deaths?: number
}

export interface FarmInfo {
  id: number
  x: number
  y: number
  crop?: string
  yield?: number
  lineage_id?: string
  planted_tick?: number
  ready_tick?: number
  harvested?: boolean
  /** Ruined by a blight, locusts, a flood or a dry spell: it stands dead until it is brought in. */
  withered?: boolean
  /** The plough that broke a village field while it grows: an ox or a tractor, by the owner's era. */
  plough?: string | null
  stage?: 'fallow' | 'seeded' | 'growing' | 'mature' | 'harvested'
  progress?: number
}

/** One line of a tribe's history: what happened, when, and where (tiles; null when the sim has no place). */
export interface TribeChronicleRow {
  tick: number
  kind: 'raid' | 'war' | 'era' | 'famine' | 'arrival' | 'split' | 'craft' | 'leader_died' | 'extinct'
  /** The other tribe in a raid, war or split. */
  other: string | null
  /** An era, craft or leader's name, where the kind has one. For `extinct`, the death cause of its last member. */
  word: string | null
  x: number | null
  y: number | null
}

export interface SettlementInfo {
  lineage_id: string
  name: string
  tier: number
  tier_name: string
  center: [number, number]
  population: number
  building_count: number
  capacity: number
  score: number
  town_center?: [number, number] | null
}

export type TownRole = 'mixed' | 'farming' | 'harbour' | 'mining' | 'timber' | 'trade' | 'capital'

export interface TownInfo {
  id: number
  lineage_id: string
  center: [number, number]
  planned: boolean
  role?: TownRole
  short?: string[]
  spare?: string[]
}

export interface RuinInfo {
  id: number
  name: string
  center: [number, number]
  stage: 'empty' | 'ruined' | 'foundations' | 'overgrown'
  abandoned_tick: number
}

export interface MigrationInfo {
  id: number
  lineage_id: string
  host: string
  cause: 'famine' | 'war' | 'settlement' | 'work'
  people: number
  members: string[]
  from: [number, number]
  to: [number, number]
  path: number[]
  departed_tick: number
}

export interface SovereignInfo {
  title?: 'king' | 'queen' | ''
  predecessors?: {
    title?: 'king' | 'queen' | ''
    name: string
    house: string
    since: number
    until: number
  }[]
  name: string
  house: string
  generation: number
  since: number
  traits: ('warlike' | 'peaceful' | 'diplomat' | 'builder' | 'pious')[]
}

export interface ClaimInfo {
  on: string
  pressed: boolean
}

export interface NationRelationInfo {
  with: string
  name: string
  opinion: number
  status: '' | 'war' | 'allied' | 'vassal' | 'overlord' | 'peace'
}

export interface NationInfo {
  id: number
  name: string
  colour: number
  capital: number
  capital_at: [number, number] | null
  ruler: string
  members: string[]
  towns: number[]
  founded_tick: number
  cohesion: number
  relations: NationRelationInfo[]
  sovereign?: SovereignInfo | null
  claims?: ClaimInfo[]
}

interface CarcassInfo {
  x: number
  y: number
  /** The prey's kind (`deer`, `rabbit`, ...). */
  kind: string
  /** Ticks since the kill. */
  age: number
  /** Bird-ticks spent feeding on it so far. */
  picked: number
}

/** A vehicle that floats: a boat, or a ship (a sailing ship or a steamship). */
export const isFloatingKind = (kind: string): boolean => kind === 'boat' || kind === 'ship'

export interface VehicleInfo {
  building?: boolean
  /** The owner's era name (`pre-stone`, `bronze`, ...): picks the boat's hull. */
  era?: string
  /** Goods on deck. */
  cargo?: number
  id: number
  kind: string
  x: number
  y: number
  rider_id?: string | null
  /** Everyone aboard after the rider (a ferry carries several). */
  passenger_ids?: string[]
  /** A ferry's two landings: the water tile it is moored at and the way to the dry shore beside it. */
  ferry?: { at: [number, number]; shore: [number, number] | null }[] | null
  /** A boat with a voyage to make (its wake shows). */
  sailing?: boolean
  /** The harbour of a fishing boat, where it is moored at night. */
  harbour?: [number, number] | null
  /** The way (a cardinal step) from the harbour to the dry land beside it: a pier runs that way. */
  shore?: [number, number] | null
  /** The piers at the harbour (its berths): more of them as the town grows (see `tech/ports.rs`). */
  piers?: number | null
  /** A train's next track cell (its heading is the step from here to there, see `tech/railways.rs`). */
  next?: [number, number] | null
}

export interface FestivalInfo {
  name: string
  kind?: string
  lineage_id?: string
  started?: number
  ends?: number
  /** Where it is held, in tiles. */
  x?: number
  y?: number
}

export interface LifeEvent {
  tick: number
  category: string
  text: string
  related_id?: string
  related_name?: string
}

interface MemoryEntry {
  kind: 'core' | 'episode' | 'fact' | 'bond' | 'place' | 'dream'
  text: string
  salience: number
  emotion: number
  tick: number
  related_id?: string
  recalls: number
}

export interface OrgDetail extends OrganismState {
  thought_history: ThoughtEntry[]
  vocabulary: Record<string, string>
  life_log: LifeEvent[]
  conversations: ConversationEntry[]
  memories: MemoryEntry[]
  /** What this person knows how to do, 0 to 1, best first. */
  skills?: { name: string; level: number; feeling?: number }[]
  lessons?: string[]
  /** Parents and grandparents, with their words for common things (see the sim's `family_words`). */
  family_words?: FamilyWords[]
  /** Family of theirs who were killed, and by whom. They may still avenge them. */
  /** What they have worked out, been shown or slept on, surest first. */
  insights?: Insight[]
  /** Diseases they have had and cannot catch again for now. */
  immune_to?: string[]
  mourns?: { dead: string; lineage_id: string; killer?: string; tick: number }[]
}

/** A parent or grandparent of a person, and the words they knew for common things. */
export interface FamilyWords {
  id: string
  /** Empty when `remembered` is false. */
  name: string
  /** Only meaningful when `remembered` is true. */
  alive: boolean
  relation:
    | 'mother'
    | 'father'
    | 'maternal_grandmother'
    | 'maternal_grandfather'
    | 'paternal_grandmother'
    | 'paternal_grandfather'
  /** False when their record is gone, so there are no words to show. */
  remembered: boolean
  vocabulary: Record<string, string>
}

export interface OrgLife {
  id: string
  name: string
  age_ticks: number
  generation: number
  lineage_id: string
  sex: string
  alive: boolean
  is_elder: boolean
  partner_id?: string | null
  children_count: number
  friends: string[]
  discoveries: string[]
  emotional_state: string
  events: LifeEvent[]
  thought_history: ThoughtEntry[]
  memories: MemoryEntry[]
  zodiac?: string
  aspiration?: string
}

export interface AnimalState {
  id: number
  x: number
  y: number
  kind:
    | 'rabbit'
    | 'deer'
    | 'boar'
    | 'bird'
    | 'fish'
    | 'wolf'
    | 'dog'
    | 'bear'
    | 'sheep'
    | 'cow'
    | 'horse'
    | 'chicken'
    | 'fox'
    | 'cat'
    | 'penguin'
    | 'camel'
    | 'frog'
    | 'whale'
    | 'duck'
    | 'bee'
    | 'owl'
    | 'eagle'
    | 'snake'
    | 'crocodile'
    | 'monkey'
    | 'goat'
    | 'elephant'
    | 'lion'
    | 'zebra'
    | 'polar_bear'
    | 'kangaroo'
    | 'zombie'
    | 'demon'
    | 'dragon'
    | 'alien'
    | 'ufo'
  name?: string
  /** Asleep for the winter (wild bears). */
  sleeping?: boolean
  /** Flown south for the winter (wild birds); not drawn. */
  away?: boolean
  /** Born recently (a newborn is drawn smaller); see `YOUNG_ANIMAL_TICKS` in the sim. */
  young?: boolean
  /** Kept as livestock or bonded to a person: no longer wild. */
  tame?: boolean
  /** Low on energy and looking for food. */
  hungry?: boolean
  /** A predator out after prey or people. */
  hunting?: boolean
}

export interface WardInfo {
  x: number
  y: number
  radius: number
  cast: number
  until: number
}

/** Ground a bomb poisoned: it sickens whoever stands in it until `until`, weakening as it settles. */
export interface FalloutInfo {
  x: number
  y: number
  radius: number
  cast: number
  until: number
}

/** A chimney fouling the air; `s` is how thick its smoke is. */
export interface SmogInfo {
  x: number
  y: number
  s: number
}

export type PerilCause =
  | 'sickness'
  | 'hunger'
  | 'thirst'
  | 'no_children'
  | 'old_age'
  | 'dwindling'
  | 'war'
  | 'beasts'
  | 'drowning'
  | 'fire'
  | 'disaster'

export interface TribePeril {
  lineage_id: string
  tribe: string
  population: number
  peak: number
  cause: PerilCause
  since: number
}

export interface PrayerInfo {
  id: number
  lineage_id: string
  tribe: string
  kind: string
  x: number
  y: number
  created: number
  expires: number
}

/** A disaster on its way, where it will strike (radius 0: everywhere) and when. */
export interface OmenInfo {
  kind: 'drought' | 'sickness' | 'earthquake' | 'meteor'
  x: number
  y: number
  radius: number
  since: number
  at: number
}

export type GiftName =
  | 'healers'
  | 'big_families'
  | 'hardy'
  | 'lore_keepers'
  | 'seafarers'
  | 'farmers'
  | 'hunters'
  | 'builders'
  | 'feared'
  | 'peacemakers'
  | 'traders'
  | 'devout'

/** Three gifts a tribe that entered a new age may be given one of. */
export interface GiftOffer {
  lineage_id: string
  age: string
  options: GiftName[]
  made: number
  expires: number
}

export interface FaithInfo {
  /** What each miracle costs the tribe it is worked on, by command. */
  costs?: Record<string, number>
  encounters?: Record<string, [number, 'answered' | 'gift' | 'harm' | 'forsaken' | 'revived'][]>

  by_lineage: Record<string, number>
  answered: number
  forsaken: number
  blessed: string[]
  despairing: string[]
}

export interface SimEvent {
  tick: number
  type:
    | 'born'
    | 'died'
    | 'signal'
    | 'alarm'
    | 'challenge'
    | 'gift'
    | 'treaty'
    | 'dawn'
    | 'dusk'
    | 'season'
    | 'drought'
    | 'outbreak'
    | 'omen'
    | 'earthquake'
    | 'build'
    | 'weather'
    | 'era'
    | 'strategy_complete'
    | 'strategy_failed'
    | 'strategy_redirected'
  actor: string
  detail: string
  /** Set by the sim on events worth the player's attention. */
  news?: boolean
}

export interface TribalRelation {
  a: string
  b: string
  attitude: number
  status: 'ally' | 'neutral' | 'rivals'
}

/** One kind of memory behind how two tribes stand: a code to word, above 0 for goodwill and below for a grudge. */
export interface RelationReason {
  kind: string
  weight: number
  /** Times it happened, only for kinds the world tallies event by event. */
  count?: number
}

/** The strongest living memories between two tribes. */
export interface RelationReasons {
  a: string
  b: string
  reasons: RelationReason[]
}

/** A war between two tribes, being fought or lately over. */
export interface WarInfo {
  id: number
  attacker: string
  defender: string
  /** Tribes that joined on the defender's side. */
  allies: string[]
  reason: string
  started_tick: number
  /** Above 0 the attacker is ahead, below 0 the defender. */
  score: number
  /** Only once the war is over, with the fields below. */
  ended_tick?: number
  outcome?: string | null
  /** Null when both sides made peace. */
  winner?: string | null
  towns_ceded?: number
  tiles_ceded?: number
}

/** How near a tribe's poor are to rising up. */
export interface TribeUnrest {
  lineage_id: string
  state: 'restless' | 'protest' | 'brink'
}

export interface WorldHistory {
  births: number
  /** Births and deaths in each calendar year from year 0 (see sim History). */
  births_by_year?: number[]
  deaths_by_year?: number[]
  /** The average tribe wealth gap (Gini) sampled at the start of each year. */
  wealth_gap_by_year?: number[]
  /** Everyone who ever died of old age, also those no longer sent. Ages in ticks. */
  long_lives?: { deaths: number; total_age: number; longest: number; name: string; lineage_id: string }
  deaths_old_age: number
  deaths_starvation: number
  deaths_dehydration: number
  deaths_sickness: number
  deaths_combat: number
  deaths_beasts?: number
  deaths_drowning?: number
  deaths_fire?: number
  deaths_disaster?: number
  sickness_events: number
  alliances_formed: number
  challenges_total: number
  gifts_total: number
  droughts: number
  outbreaks: number
  era_history?: { tick: number; era: string }[]
}

export interface StoryEntry {
  tick: number
  org_name: string
  lineage_id: string
  story: string
}

export interface GridState {
  width: number
  height: number
  origin_x: number
  origin_y: number
  tiles: ArrayLike<number>[]
  fire_intensity: number[][]
  /**
   * The cells listed in this frame's fire layer, as flattened `row, col` pairs in row-major order, so
   * the renderer looks at the burning cells instead of the whole grid. Absent when the grid was not
   * built from a wire.
   */
  fire_hot?: Int32Array
  structure: number[][]
  /** Bumped when a frame carried a new `structure` layer, so the renderer re-reads it only then. */
  structure_revision?: number
  biomes?: ArrayLike<number>[]
  depth_map?: ArrayLike<number>[]
  food_trail?: number[][]
  water_trail?: number[][]
  path_trail?: number[][]
  /**
   * Cells whose `path_trail` is at least `PATH_TRAIL_HOT` (a superset: re-check the value),
   * as flattened `row, col` pairs in row-major order. Lets the renderer skip scanning the
   * whole grid for the handful of busy paths. Absent when the grid was not built from a wire.
   */
  path_trail_hot?: Int32Array
  fertility?: number[][]
  hazard?: number[][]
  /** Road kind per cell (0 none, see `ROAD_TRACK` in the simulation); absent before the first static frame. */
  roads?: number[][]
  road_grades?: number[][]
  /** Bumped when the road cells change, so the renderer re-reads them only then. */
  road_revision?: number
}

/** Path traffic at or above this is drawn as a worn track on the map. */
export const PATH_TRAIL_HOT = 0.55

export interface GridWire {
  width: number
  height: number
  origin_x: number
  origin_y: number
  /**
   * Tile ids, row-major, one per cell: raw bytes (each id's `i8` bit pattern) in a binary frame,
   * numbers in a JSON one. Absent when the frame carries no tile layer or the tiles are unchanged.
   */
  tiles?: ArrayLike<number>
  fire: [number, number, number][]
  /** Absent on a hot frame whose structure layer is unchanged: keep the one already held. */
  structure?: [number, number, number][]
  /** Cell updates on hot frames; value 0 clears a previous structure mark. */
  structure_delta?: [number, number, number][]
  /** Biome ids, row-major, one per cell (raw bytes in a binary frame). */
  biomes?: ArrayLike<number>
  /** Sea depth, row-major, one per cell: `(1 - depth) * 200` on water, 255 on land. */
  depth_map?: ArrayLike<number>
  trails?: [number, number, number, number, number][]
  fertility?: [number, number, number][]
  fertility_dense?: ArrayLike<number>
  hazard?: [number, number, number][]
  roads?: [number, number, number][]
}

/** One of a tribe's customs, as the simulation tells it (sim `tribes/customs_summary.rs`). */
export interface CustomWay {
  /** What the situation holds, as tags: `hungry`, `food_here`, `danger`; `calm` when nothing presses. */
  when: string[]
  /** The kind of thing the tribe's people do there: `eat`, `walk_north`, `explore`. */
  do: string
}

/** Something a person has come to know (sim `organism/insight.rs`). */
export interface Insight {
  /** A need (`hungry`), or the hour, weather or season of work (`morning`, `rain`, `scarcity`). */
  when: string
  /** The kind of thing done, or the skill of the work. */
  do: string
  good: boolean
  how: 'tried' | 'watched' | 'taught' | 'slept'
  /** Whoever they learned it from. */
  from?: string
  tick: number
}

/** A belief about work shared in a tribe, and the percentage of its people who hold it. */
export type TribeBelief = Pick<Insight, 'when' | 'do' | 'good'> & { share: number }

export interface CustomWays {
  readily: CustomWay[]
  avoided: CustomWay[]
}

export type Difficulty = 'calm' | 'normal' | 'harsh'

/** One goal as the Goals panel shows it (sim/goals.rs). */
export interface GoalStatus {
  id: string
  title: string
  progress: number
  target: number
  done: boolean
  /** The closest the world ever came, and what would have been enough. */
  best?: number
  best_target?: number
}

export interface WorldState {
  frame_id: number
  server_sent_at_ms: number
  frame_kind: 'delta' | 'full'
  tick: number
  population_limit?: number
  grid: GridState
  organisms: OrganismState[]
  organisms_complete?: boolean
  viewport_organisms?: OrganismState[]
  animals: AnimalState[]
  animals_complete?: boolean
  viewport_animals?: AnimalState[]
  events: SimEvent[]
  is_day: boolean
  day_progress: number
  season: string
  season_progress: number
  drought: boolean
  weather: {
    kind: 'clear' | 'rain' | 'storm' | 'snow' | 'fog' | 'wet'
    intensity: number
    // Wind vector - drifts slowly each tick on the server. The 2D
    // canvas slants rain streaks along (wind_x, wind_y); 3D uses it
    // to rotate cloud motion.
    wind_x?: number
    wind_y?: number
  }
  history: WorldHistory
  story_history: StoryEntry[]
  pop_history: [number, number][]
  tribal_relations: TribalRelation[]
  /** Missing, with `wars` and `lineage_unrest`, from worlds and servers older than these. */
  relation_reasons?: RelationReasons[]
  wars?: WarInfo[]
  lineage_unrest?: TribeUnrest[]
  lineage_sizes: { id: string; count: number }[]
  lineage_names?: Record<string, string>
  /** Most common vocabulary words by lineage, included in cold/full frames. */
  lineage_words?: Record<string, Record<string, string>>
  lineage_centroid_history?: Record<string, [number, number, number][]>
  /** The player's goals and how far they have got (sim/goals.rs). */
  goals?: GoalStatus[]
  difficulty?: Difficulty
  /** The tick the last person died, once the world is lost. */
  lost_tick?: number | null
  lineage_homes?: Record<string, [number, number, number]>
  /** What each tribe has learned as a people: the craft it is known for, the hungry winter it remembers. */
  lineage_lore?: Record<
    string,
    {
      craft?: string
      hungry_winter?: number
      war_weary?: number
      customs?: number
      favours?: string
      shuns?: string
      /** A few of the ways the tribe meets the world most readily, and the ones it has learned to avoid. */
      ways?: CustomWays
      /** When work goes well here, by what its people have found out, the most shared first. */
      beliefs?: TribeBelief[]
    }
  >
  /** Each tribe's own history, oldest first, dead tribes included (sim `tribe_chronicle.rs`). Sent with the cold frames. */
  tribe_chronicle?: Record<string, TribeChronicleRow[]>
  /** What each tribe's people are at work on right now, counted by trade: `{lineage: {skill: people}}`. */
  tribe_work?: Record<string, Record<string, number>>
  current_era?: string
  featured_org_id?: string
  sex_words?: [string, string]
  territory?: {
    claimed: { lid: string; tiles: [number, number][] }[]
    contested: [number, number][]
  }
  buildings?: Building[]
  religions?: ReligionInfo[]
  books?: BookInfo[]
  headlines?: HeadlineInfo[]
  battles?: BattleInfo[]
  treaties?: TreatyInfo[]
  trades?: TradeInfo[]
  trade_routes?: TradeRouteInfo[]
  caravans?: CaravanInfo[]
  /** The land goods each tribe holds, by lineage then good (clay, salt, ...). */
  land_goods?: Record<string, Record<string, number>>
  /** Coin each tribe has earned by selling goods to other tribes, by lineage. */
  trade_income?: Record<string, number>
  /** Units a tribe has taken in kind before money (the Stone age), by lineage. */
  trade_barter?: Record<string, number>
  /** The land good each tribe is known for ("ore", "salt"...), by lineage. */
  specialties?: Record<string, string>
  governments?: GovernmentInfo[]
  artworks?: ArtworkInfo[]
  farms?: FarmInfo[]
  /** Player plantings as flat [x, y, kind, stage, ...]. */
  plantings?: number[]
  prayers?: PrayerInfo[]
  /** This winter is a hard one. */
  hard_winter?: boolean
  /** Autumn's forecast that the coming winter will be hard. */
  hard_winter_ahead?: boolean
  faith?: FaithInfo
  /** Disasters that have shown their sign and not struck yet. */
  omens?: OmenInfo[]
  /** The gods' gifts: tribes waiting for a choice, and what each tribe holds. */
  gifts?: { offers: GiftOffer[]; held: Record<string, GiftName[]> }
  /** Each tribe's dead of the last few seasons, by cause. */
  tribe_losses?: Record<string, Record<string, number>>
  /** The gods' wards over the land. */
  wards?: WardInfo[]
  /** Fallout a bomb left on the land. */
  fallout?: FalloutInfo[]
  /** Smoke from industry. */
  smog?: SmogInfo[]
  /** Water that sickens who drinks it, as [x, y, percent] in tiles. */
  foul_water?: [number, number, number][]
  /** How much industry has warmed the world, in hundredths of a degree. */
  warming?: number
  /** Volcano cones as [x, y, radius] in tiles: world generation's, then those raised with the god tool. */
  volcanoes?: [number, number, number][]
  /** Tribes on the brink, and what is killing them. */
  tribes_in_peril?: TribePeril[]
  settlements?: SettlementInfo[]
  towns?: TownInfo[]
  ruins?: RuinInfo[]
  migrations?: MigrationInfo[]
  nations?: NationInfo[]
  net_edges?: NetEdgeInfo[]
  vehicles?: VehicleInfo[]
  /** Prey a predator killed, where birds gather: how long ago, and how much is picked over (0 to 40). */
  carcasses?: CarcassInfo[]
  festivals?: FestivalInfo[]
  lineage_eras?: Array<{ lineage_id: string; era_name: string }> | Record<string, string>
  lineage_branches?: Record<string, string>
  /** Wealth Gini per tribe (0 even to 1 stark), for tribes of four or more. */
  labor?: Record<
    string,
    {
      workers: number
      seeking: number
      broke: number
      sales: number[]
      days: number
      receipts: number
      recession: boolean
      rebound: number
      normal_sales: number
    }
  >
  lineage_inequality?: Array<{ lineage_id: string; gini: number; people: number }>
  /** Grain in each tribe's granaries (measures), for the tribe card and the trade agent. */
  lineage_food_stores?: Array<{ lineage_id: string; stock: number }>
  /** Loaves in each tribe's bakeries, for the tribe card. */
  lineage_bread_stores?: Array<{ lineage_id: string; loaves: number }>
  /** Livestock kept in each tribe's pens (head), for the tribe card. */
  lineage_livestock?: Array<{ lineage_id: string; head: number }>
  lineage_crime?: Array<{ lineage_id: string; thefts: number; murders: number; punished: number }>
  /** Generations per tribe: the oldest living one and how many have been reached. */
  lineage_generations?: Array<{ lineage_id: string; oldest: number; lived: number }>
  lineage_strategies?: Record<
    string,
    {
      strategy: string
      expires_tick: number
      started_tick?: number
      progress?: number
      target?: number
      completed?: boolean
      completed_tick?: number | null
      status?: 'active' | 'completed'
    }
  >
  lineage_strategy_history?: StrategyCampaignInfo[]
  lineage_era_progress?: LineageEraProgress[]
  lineage_currencies?: Record<string, string>
  active_outbreaks?: OutbreakInfo[]
  cosmos?: CosmosState
}

interface StrategyCampaignInfo {
  lineage_id: string
  lineage_name: string
  strategy: string
  started_tick: number
  ended_tick: number
  progress: number
  target: number
  outcome: 'completed' | 'expired' | 'redirected' | 'failed'
  reason?: 'deadline' | 'player_redirected' | 'lineage_extinct' | null
}

interface LineageEraProgress {
  supported_era?: string
  era_rank?: number
  historical_era?: string | null
  next_historical_era?: string | null
  next_discovery?: string | null
  lineage_id: string
  era_name: string
  next_era?: string | null
  pop: number
  pop_required: number
  pop_ready: boolean
  lineage_population?: number
  world_population?: number
  world_population_required?: number
  world_population_ready?: boolean
  infrastructure_missing?: string[]
  stay_remaining?: number
  required: string[]
  known: string[]
  missing: string[]
  discovery_ready: boolean
  ready: boolean
}

/** What a building is for, in the lower-case names the simulation sends (`BuildingFunction::label`). */
type BuildingFunction =
  | 'housing'
  | 'education'
  | 'worship'
  | 'trade'
  | 'industry'
  | 'healthcare'
  | 'military'
  | 'civic'
  | 'infrastructure'
  | 'recreation'

export interface Building {
  supper_closed?: boolean
  id: number
  kind: string
  function?: BuildingFunction
  x: number
  y: number
  footprint?: [number, number]
  fw?: number
  fh?: number
  condition?: number
  construction_progress?: number
  /** Structural damage, kept separate from construction progress. */
  damage?: number
  /** Ambient scenery rather than a working building (props, graves). */
  decorative?: boolean
  town?: number
  /** Remaining structural integrity (`1 - damage`). */
  integrity?: number
  /** Destroyed buildings remain non-operational until rebuilt. */
  ruined?: boolean
  /** True while workers are actively repairing or rebuilding the structure. */
  repairing?: boolean
  ruined_at_tick?: number | null
  last_damage_tick?: number | null
  last_repair_tick?: number | null
  occupants?: string[]
  owner_lineage?: string | null
  lineage_id?: string | null
  /** A shipyard's hull on the slip: 1 a keel, 2 its ribs, 3 planked. Absent when the slip is empty. */
  slip?: number
}
