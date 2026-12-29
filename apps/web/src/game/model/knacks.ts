// What the words on a person's card do for them. These mirror the simulation's own tables (`organism/attributes.rs`,
// `sim/cosmos.rs` and `sim/knowledge/learning.rs`); knacks.test.ts reads those and fails when the two part ways.
import { hasMessage, t, type MessageKey } from '../../i18n'

type Trait = 'curiosity' | 'aggression' | 'fear' | 'memory' | 'social' | 'resilience'
/** What it adds to and what it takes from: skills and traits by id. */
type Effect = Partial<Record<Trait | Skill, 1 | -1>>
type Skill =
  | 'woodcutting'
  | 'quarrying'
  | 'foraging'
  | 'fishing'
  | 'hunting'
  | 'farming'
  | 'building'
  | 'crafting'
  | 'healing'

export const TAG_EFFECTS: Record<string, Effect | undefined> = {
  strong: { quarrying: 1, woodcutting: 1 },
  'broad-shouldered': { quarrying: 1, building: 1 },
  sturdy: { building: 1, farming: 1 },
  stocky: { quarrying: 1 },
  tall: { building: 1 },
  'long-limbed': { fishing: 1 },
  'keen-eyed': { hunting: 1, foraging: 1 },
  'sharp-eared': { hunting: 1 },
  'keen-nosed': { foraging: 1 },
  swift: { hunting: 1 },
  wiry: { woodcutting: 1 },
  nimble: { crafting: 1, fishing: 1 },
  graceful: { crafting: 1 },
  methodical: { crafting: 1, farming: 1, curiosity: -1 },
  patient: { fishing: 1, healing: 1 },
  tender: { healing: 1, aggression: -1 },
  'heavy-set': { hunting: -1 },
  'short-statured': { building: -1 },
  restless: { fishing: -1 },
  delicate: { quarrying: -1, woodcutting: -1 },
  cheerful: { social: 1, fear: -1 },
  'open-hearted': { social: 1, fear: -1 },
  'warm-hearted': { social: 1 },
  brooding: { social: -1, resilience: -1 },
  secretive: { social: -1 },
  suspicious: { social: -1, fear: 1 },
  'cold-hearted': { social: -1 },
  headstrong: { aggression: 1 },
  fiery: { aggression: 1 },
  'even-tempered': { aggression: -1 },
  dreamful: { curiosity: 1, memory: -1 },
  stubborn: { resilience: 1 },
  mercurial: { resilience: -1 },
  watchful: { fear: 1 },
  intuitive: { memory: 1 },
}

const TAG_LINES: Record<string, MessageKey | undefined> = {
  'frost-born': 'person.knack.cold',
  'night-walker': 'person.knack.night',
  handsome: 'person.knack.looks',
  beautiful: 'person.knack.looks',
}

export const SIGN_EFFECTS: Record<string, Effect | undefined> = {
  ember: { aggression: 1, social: 1, memory: -1 },
  wave: { memory: 1, aggression: -1 },
  stone: { resilience: 1, aggression: -1, curiosity: -1 },
  root: { social: 1, curiosity: -1 },
  bough: { curiosity: 1, memory: -1 },
  crane: { memory: 1, fear: 1, social: -1 },
  wolf: { aggression: 1, fear: -1 },
  dawn: { curiosity: 1, social: -1 },
  hearth: { social: 1, aggression: -1, curiosity: -1 },
  veil: { fear: 1, social: -1 },
  spear: { aggression: 1, fear: -1 },
  seed: { curiosity: 1, resilience: -1 },
}

export const DEGREE_CRAFTS: Record<string, Skill | undefined> = {
  medicine: 'healing',
  architecture: 'building',
  engineering: 'building',
  arts: 'crafting',
  science: 'farming',
}
export const STATECRAFT = ['law', 'history', 'philosophy', 'economics', 'theology', 'literature']

function word(id: string): string {
  const skill = `person.skills.name.${id}`
  return t((hasMessage(skill) ? skill : `person.traits.label.${id}`) as MessageKey)
}

/** "+ hunting, − fishing": signs and names, so it reads the same in every language. */
function effectLine(effect: Effect | undefined): string {
  return Object.entries(effect ?? {})
    .map(([id, by]) => `${by > 0 ? '+' : '−'} ${word(id)}`)
    .join(', ')
}

const own = <T>(table: Record<string, T | undefined>, id: string) =>
  Object.hasOwn(table, id) ? table[id] : undefined

/** What a word on the card does for them, or '' when it only describes them. */
export function tagEffect(tag: string): string {
  const line = own(TAG_LINES, tag)
  return line ? t(line) : effectLine(own(TAG_EFFECTS, tag))
}

export function signEffect(sign: string): string {
  return effectLine(own(SIGN_EFFECTS, sign))
}

/** Every degree helps the search for new knowledge; most do something more. */
export function degreeEffect(subject: string): string {
  const craft = own(DEGREE_CRAFTS, subject)
  return [
    craft && `+ ${word(craft)}`,
    `+ ${t('person.knack.discovery')}`,
    STATECRAFT.includes(subject) && `+ ${t('person.knack.standing')}`,
    subject === 'economics' && `+ ${t('person.knack.pay')}`,
  ]
    .filter(Boolean)
    .join(', ')
}
