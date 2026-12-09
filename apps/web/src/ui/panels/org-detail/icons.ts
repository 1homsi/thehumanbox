import { hasMessage, t, type MessageKey } from '../../../i18n'

/**
 * The entry for an id the simulation sent, or undefined. Only the table's own keys count, so an id such as
 * `constructor` or `toString` misses instead of finding a function every object inherits.
 */
export function ownEntry<T>(table: Readonly<Record<string, T>>, id: string): T | undefined {
  return Object.prototype.hasOwnProperty.call(table, id) ? table[id] : undefined
}

export const AGE_STAGE_ICON: Record<string, string> = {
  infant: '👶',
  child: '🧒',
  teen: '🧑',
  adult: '🧔',
  elder: '🧓',
}

export const ERA_ICON: Record<string, string> = {
  PreStone: '🪨',
  Stone: '🛖',
  Bronze: '⚒️',
  Iron: '⚔️',
  Classical: '🏛️',
  Medieval: '🏰',
  Renaissance: '🎨',
  Industrial: '🏭',
  Modern: '⚙️',
  Information: '💻',
}

export const ASPIRATION_EMOJI: Record<string, string> = {
  seeker: '🔍',
  wanderer: '🧭',
  warrior: '⚔️',
  connector: '🤝',
  builder: '🔨',
  devout: '🕯️',
  sage: '📜',
  provider: '🌾',
  artist: '🎨',
  healer: '🌿',
}

/** Every aspiration the simulation hands out (crates/sim-core civ_tick/people.rs), in the order the search lists them. */
export const ASPIRATIONS = [
  'seeker',
  'wanderer',
  'warrior',
  'connector',
  'builder',
  'devout',
  'sage',
  'provider',
  'artist',
  'healer',
] as const

/** Every mood word the simulation sends (crates/sim-core organism/mood.rs). */
export const MOODS = [
  'grieving',
  'afraid',
  'hungry',
  'thirsty',
  'angry',
  'joyful',
  'content',
  'calm',
] as const

// Maps, not plain objects: an id from the simulation such as `constructor` must miss, not find Object's own.
const ASPIRATION_LABEL_KEY = new Map<string, MessageKey>(
  ASPIRATIONS.map((id) => [id, `person.aspiration.label.${id}` as MessageKey]),
)

const MOOD_LABEL_KEY = new Map<string, MessageKey>(MOODS.map((id) => [id, `person.mood.${id}` as MessageKey]))

/** An aspiration's name in the player's language; an id the panel does not know is shown as sent. */
export function aspirationLabel(id: string): string {
  const key = ASPIRATION_LABEL_KEY.get(id)
  return key ? t(key) : id
}

/** A mood word in the player's language; a word the panel does not know is shown as sent. */
export function moodLabel(id: string): string {
  const key = MOOD_LABEL_KEY.get(id)
  return key ? t(key) : id
}

const ASPIRATION_TIP_KEY: Record<string, MessageKey | undefined> = {
  seeker: 'person.aspiration.tip.seeker',
  wanderer: 'person.aspiration.tip.wanderer',
  warrior: 'person.aspiration.tip.warrior',
  connector: 'person.aspiration.tip.connector',
  builder: 'person.aspiration.tip.builder',
  devout: 'person.aspiration.tip.devout',
  sage: 'person.aspiration.tip.sage',
  provider: 'person.aspiration.tip.provider',
  artist: 'person.aspiration.tip.artist',
  healer: 'person.aspiration.tip.healer',
}

export const ZODIAC_GLYPH: Record<string, string> = {
  ember: '🜂',
  wave: '🜄',
  stone: '🜃',
  root: '꙰',
  bough: 'ᛉ',
  crane: 'ᛯ',
  wolf: 'ᛯ',
  dawn: '☼',
  hearth: 'ᚦ',
  veil: 'ᛏ',
  spear: 'ᛇ',
  seed: '᛫',
}

const ZODIAC_FLAVOR_KEY: Record<string, MessageKey | undefined> = {
  ember: 'person.zodiac.flavor.ember',
  wave: 'person.zodiac.flavor.wave',
  stone: 'person.zodiac.flavor.stone',
  root: 'person.zodiac.flavor.root',
  bough: 'person.zodiac.flavor.bough',
  crane: 'person.zodiac.flavor.crane',
  wolf: 'person.zodiac.flavor.wolf',
  dawn: 'person.zodiac.flavor.dawn',
  hearth: 'person.zodiac.flavor.hearth',
  veil: 'person.zodiac.flavor.veil',
  spear: 'person.zodiac.flavor.spear',
  seed: 'person.zodiac.flavor.seed',
}

/** The tip for an aspiration, or '' when the simulation sends one the panel does not know. */
export function aspirationTip(id: string): string {
  const key = ownEntry(ASPIRATION_TIP_KEY, id)
  return key ? t(key) : ''
}

export function zodiacName(sign: string): string {
  const key = `person.zodiac.sign.${sign}`
  return hasMessage(key) ? t(key as MessageKey) : sign
}

/** The flavour line for a zodiac sign, or '' when the sign is unknown. */
export function zodiacFlavor(sign: string): string {
  const key = ownEntry(ZODIAC_FLAVOR_KEY, sign)
  return key ? t(key) : ''
}

export const TOOL_ICON: Record<string, string> = {
  StoneAxe: '🪓',
  BronzeSpear: '🔱',
  IronSword: '⚔️',
  Plow: '🚜',
  Musket: '🔫',
  Rifle: '🎯',
  Book: '📕',
  Computer: '💻',
  Bow: '🏹',
  Hammer: '🔨',
  Wheel: '☸️',
  stone_axe: '🪓',
  bronze_spear: '🔱',
  iron_sword: '⚔️',
  plow: '🚜',
  musket: '🔫',
  rifle: '🎯',
  book: '📕',
  computer: '💻',
  bow: '🏹',
  hammer: '🔨',
  wheel: '☸️',
  mash: '🌾',
  wash: '🫙',
  spirit: '🥃',
  aged_spirit: '🛢️',
  blended_spirit: '🍷',
  bottled_spirit: '🍾',
  bottle: '🍶',
  meat: '🥩',
  cuts: '🔪',
  ground: '🍖',
  sausage: '🌭',
  preserved: '🧂',
  preserved_meat: '🧂',
  pattern: '📐',
  piece: '🧵',
  garment: '👕',
  lead: '🔎',
  quote: '💬',
  herb: '🌿',
  potion: '🧪',
  salve: '🧴',
  bandage: '🩹',
  candle: '🕯️',
  basket: '🧺',
  rope: '🪢',
  net: '🥅',
  pot: '🪴',
  bread: '🍞',
  cheese: '🧀',
  fish: '🐟',
  egg: '🥚',
  honey: '🍯',
  wine: '🍷',
  ale: '🍺',
  paint: '🎨',
  scroll: '📜',
  draft: '📝',
  article: '📰',
  coffee: '☕',
  milk: '🥛',
  drink: '🍵',
  pastry: '🥐',
  stock: '📦',
  incident: '🚨',
}
