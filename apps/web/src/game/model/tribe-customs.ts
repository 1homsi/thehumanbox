// A tribe's customs as plain sentences for its card. The simulation sends a
// few of the ways a tribe meets the world (sim `agents/customs_summary.rs`):
// the situation as tags (`hungry`, `food_here`) and the kind of thing its
// people do there (`eat`, `explore`). This turns them into words.
import { hasMessage, t, type MessageKey } from '../../i18n'
import type { CustomWay, CustomWays } from '../../shared/types'

const PREFIX = 'panels.tribe.lore.ways'

/** A tag or action as words, or the id's own words when no table names it yet. */
function word(table: 'when' | 'do', id: string): string {
  const key = `${PREFIX}.${table}.${id}`
  return hasMessage(key) ? t(key as MessageKey) : id.replace(/_/g, ' ')
}

/** One custom as a line: "hungry, food underfoot: eat". */
export function wayLine(way: CustomWay): string {
  const when = way.when.length > 0 ? way.when : ['calm']
  return t('panels.tribe.lore.ways.line', {
    when: when.map((tag) => word('when', tag)).join(t('panels.tribe.lore.ways.and')),
    action: word('do', way.do),
  })
}

/** The lines a tribe card shows, or null when the tribe has nothing to tell yet. */
export function customLines(ways: CustomWays | undefined): { readily: string[]; avoided: string[] } | null {
  const readily = (ways?.readily ?? []).map(wayLine)
  const avoided = (ways?.avoided ?? []).map(wayLine)
  return readily.length > 0 || avoided.length > 0 ? { readily, avoided } : null
}
