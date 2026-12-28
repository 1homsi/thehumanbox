// What people have come to know, in words. The simulation sends each insight
// as tags (sim `organism/insight.rs`): a need and what helps with it, or a
// kind of work and the hour, weather or season it goes well in.
import { hasMessage, t, type MessageKey } from '../../i18n'
import type { Insight } from '../../shared/types'
import { wayLine } from './tribe-customs'

const WORK_TIMES = ['morning', 'afternoon', 'rain', 'abundance', 'decline', 'scarcity', 'recovery']

export function isAboutWork(insight: Pick<Insight, 'when'>): boolean {
  return WORK_TIMES.includes(insight.when)
}

/** "fishing goes well in the morning", or "hungry: dig for roots". */
export function insightLine(insight: Pick<Insight, 'when' | 'do' | 'good'>): string {
  if (!isAboutWork(insight)) return wayLine({ when: [insight.when], do: insight.do })
  const key = `person.skills.name.${insight.do}`
  const work = hasMessage(key) ? t(key as MessageKey) : insight.do
  const when = t(`person.insights.when.${insight.when}` as MessageKey)
  return t(insight.good ? 'person.insights.goesWell' : 'person.insights.goesBadly', { work, when })
}

/** How they came to know it. */
export function insightSource(insight: Insight): string {
  if (insight.how === 'taught' && insight.from) return t('person.insights.taught', { name: insight.from })
  if (insight.how === 'watched' && insight.from) return t('person.insights.watched', { name: insight.from })
  if (insight.how === 'slept') return t('person.insights.slept')
  return t('person.insights.tried')
}

/** The surest `count` of them, with at most two about the same need or time while there are others to tell. */
export function insightMix(insights: Insight[], count: number): Insight[] {
  const about = new Map<string, number>()
  const first: Insight[] = []
  const rest: Insight[] = []
  for (const insight of insights) {
    const told = about.get(insight.when) ?? 0
    about.set(insight.when, told + 1)
    ;(told < 2 ? first : rest).push(insight)
  }
  return [...first, ...rest].slice(0, count)
}
