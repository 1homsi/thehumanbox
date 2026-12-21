// A readable life story for the person card: a few plain sentences built from
// what the client already knows about someone (their parents, partner,
// children, trade, how they died) and their most telling life events. Nothing
// here is a new fact; it only puts the existing ones into words.

import { formatNumber, hasMessage, t, type MessageKey } from '../../i18n'
import { deathCauseWord } from './death'
import { lifeEntryText } from './life-entry'

/** A day in ticks, the same as DAY_LENGTH in ui/panels/org-detail/format.ts. */
const DAY_TICKS = 600

export interface StoryPerson {
  id: string
  name: string
  custom_name?: string | null
  alive: boolean
  age: number
  sex?: string
  generation: number
  parent_id?: string | null
  father_id?: string | null
  partner_id?: string | null
  children_count?: number
  specialty?: string
  death_cause?: string
  is_leader?: boolean
}

export interface StoryEvent {
  category: string
  text: string
  related_name?: string
}

/** Life-log categories that make a story's major events (the death itself is its own line). */
const MAJOR = new Set(['inheritance', 'friendship', 'loss', 'apprenticeship'])
const MAX_EVENTS = 3

function nameOf(p: StoryPerson): string {
  return p.custom_name?.trim() || p.name
}

/** A trade in the player's language; one the locale does not name is shown as it is. */
function tradeWord(trade: string): string {
  const key = `person.status.specialty.${trade}`
  return hasMessage(key) ? t(key as MessageKey) : trade.replace(/_/g, ' ')
}

type StoryPart = 'parents' | 'trade' | 'chief' | 'partner' | 'children' | 'event' | 'end'

interface StoryLine {
  part: StoryPart
  text: string
}

/** The story as a list of sentences, in the order they read. */
export function lifeStory(
  org: StoryPerson,
  others: ReadonlyArray<StoryPerson>,
  events: ReadonlyArray<StoryEvent> = [],
): string[] {
  return storyLines(org, others, events).map((line) => line.text)
}

/** What a farewell mentions first when there is only room for a little of the story. */
const TELLING: readonly StoryPart[] = ['chief', 'children', 'trade', 'parents', 'event']

/** The most telling lines of a finished life, in story order. How it ended is worded elsewhere. */
export function shortLifeStory(
  org: StoryPerson,
  others: ReadonlyArray<StoryPerson>,
  events: ReadonlyArray<StoryEvent> = [],
  max = 2,
): string[] {
  const lines = storyLines(org, others, events)
  const kept = new Set(TELLING.flatMap((part) => lines.filter((line) => line.part === part)).slice(0, max))
  return lines.filter((line) => kept.has(line)).map((line) => line.text)
}

function storyLines(
  org: StoryPerson,
  others: ReadonlyArray<StoryPerson>,
  events: ReadonlyArray<StoryEvent>,
): StoryLine[] {
  const byId = new Map(others.map((o) => [o.id, o]))
  const lines: StoryLine[] = []
  const add = (part: StoryPart, text: string) => lines.push({ part, text })
  const days = Math.floor(org.age / DAY_TICKS)

  const mother = org.parent_id ? byId.get(org.parent_id) : undefined
  const father = org.father_id ? byId.get(org.father_id) : undefined
  if (mother && father) {
    add('parents', t('model.life.childOfBoth', { mother: nameOf(mother), father: nameOf(father) }))
  } else if (mother || father) {
    add('parents', t('model.life.childOfOne', { parent: nameOf((mother ?? father) as StoryPerson) }))
  }

  if (org.specialty) add('trade', t('model.life.trade', { trade: tradeWord(org.specialty) }))
  if (org.is_leader) add('chief', t(org.alive ? 'model.life.chief' : 'model.life.chiefPast'))

  if (org.partner_id) {
    const partner = byId.get(org.partner_id)
    add(
      'partner',
      partner ? t('model.life.partnered', { name: nameOf(partner) }) : t('model.life.hasPartner'),
    )
  }

  const children = org.children_count ?? 0
  if (children > 0) {
    add('children', t(org.alive ? 'model.life.children' : 'model.life.childrenPast', { count: children }))
  }

  for (const e of events.filter((e) => MAJOR.has(e.category)).slice(-MAX_EVENTS)) {
    const text = lifeEntryText(e)
    add('event', t('model.life.event', { text: `${text.charAt(0).toUpperCase()}${text.slice(1)}` }))
  }

  if (org.alive) {
    add('end', t('model.life.living', { count: formatNumber(days) }))
  } else if (org.death_cause) {
    add('end', t('model.life.diedOf', { cause: deathCauseWord(org.death_cause), count: formatNumber(days) }))
  } else {
    add('end', t('model.life.died', { count: formatNumber(days) }))
  }
  return lines
}
