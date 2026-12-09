// Legends: the notable events of the world, told as titled stories. They are the
// events the sim marks as news (game/model/news.ts), newest first. Each kind has
// a title; the event's own detail says what happened.

import { formatNumber, t, type MessageKey } from '../../i18n'
import { calendarAt } from './calendar'
import { isNewsEvent } from './news'

export interface Legend {
  tick: number
  /** When it happened, e.g. "Year 3, Winter". */
  when: string
  title: string
  text: string
  count: number
}

/** The title of each kind of news event, as a key read with t() where it is shown. */
const TITLES = new Map<string, MessageKey>([
  ['meteor', 'model.legends.titles.meteor'],
  ['eruption', 'model.legends.titles.eruption'],
  ['battle', 'model.legends.titles.battle'],
  ['war_declared', 'model.legends.titles.warDeclared'],
  ['treaty', 'model.legends.titles.treaty'],
  ['era', 'model.legends.titles.era'],
  ['era_advance', 'model.legends.titles.eraAdvance'],
  ['era_branch', 'model.legends.titles.eraBranch'],
  ['milestone', 'model.legends.titles.milestone'],
  ['smite', 'model.legends.titles.smite'],
  ['answered', 'model.legends.titles.answered'],
  ['forsaken', 'model.legends.titles.forsaken'],
  ['prayer', 'model.legends.titles.prayer'],
  ['outbreak', 'model.legends.titles.outbreak'],
  ['disease_death', 'model.legends.titles.diseaseDeath'],
  ['building_ruined', 'model.legends.titles.buildingRuined'],
  ['weather', 'model.legends.titles.weather'],
  ['drought', 'model.legends.titles.drought'],
  ['danger', 'model.legends.titles.danger'],
])

const ROUTINE = new Set([
  'era_branch',
  'answered',
  'forsaken',
  'prayer',
  'smite',
  'outbreak',
  'disease_death',
  'building_ruined',
  'weather',
  'drought',
  'danger',
])

/** The panel's name for each season the calendar counts (see calendarAt). */
const SEASON_KEY: Record<string, MessageKey> = {
  Spring: 'panels.calendar.seasonName.spring',
  Summer: 'panels.calendar.seasonName.summer',
  Autumn: 'panels.calendar.seasonName.autumn',
  Winter: 'panels.calendar.seasonName.winter',
}

/** The latest legends, newest first. Events that are not news are left out. */
export function legendsOf(
  events: ReadonlyArray<{ tick: number; type: string; detail: string; news?: boolean }>,
  limit = 12,
): Legend[] {
  const newest = events
    .filter((e) => isNewsEvent({ type: e.type, news: e.news }))
    .slice()
    .sort((a, b) => b.tick - a.tick)
  const told: Array<{ event: (typeof newest)[number]; count: number }> = []
  const byKind = new Map<string, { count: number }>()
  for (const e of newest) {
    const seen = ROUTINE.has(e.type) ? byKind.get(e.type) : undefined
    if (seen) {
      seen.count += 1
      continue
    }
    const entry = { event: e, count: 1 }
    told.push(entry)
    if (ROUTINE.has(e.type)) byKind.set(e.type, entry)
  }
  return told.slice(0, limit).map(({ event: e, count }) => {
    const d = calendarAt(e.tick)
    const seasonKey = SEASON_KEY[d.season]
    const titleKey = TITLES.get(e.type)
    const title = titleKey ? t(titleKey) : t('model.legends.notable')
    return {
      tick: e.tick,
      when: t('model.legends.when', { year: d.year, season: seasonKey ? t(seasonKey) : d.season }),
      title: count > 1 ? t('model.legends.repeated', { title, count: formatNumber(count) }) : title,
      text: e.detail,
      count,
    }
  })
}
