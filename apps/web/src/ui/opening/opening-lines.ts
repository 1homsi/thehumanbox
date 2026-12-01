import { formatNumber, t } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { tribeStatus } from '../../game/model/tribe-status'
import { tribeReasoning } from '../../game/model/tribe-reasoning'
import type { OpeningBeat } from '../../state/opening-guide'
import { needLine, nextLine, workLine } from '../panels/tribe-reasoning-text'

/** The tribe with the most living people: the one a new player is most likely to see do things. */
export function largestTribe(world: Pick<WorldState, 'organisms'>): string | null {
  const counts = new Map<string, number>()
  for (const o of world.organisms) {
    if (o.alive === false) continue
    counts.set(o.lineage_id, (counts.get(o.lineage_id) ?? 0) + 1)
  }
  let best: string | null = null
  let most = 0
  for (const [id, n] of counts) {
    if (n > most) {
      best = id
      most = n
    }
  }
  return best
}

function tribeCount(world: Pick<WorldState, 'organisms'>): number {
  return new Set(world.organisms.filter((o) => o.alive !== false).map((o) => o.lineage_id)).size
}

/** The tool the powers beat suggests, by name, and whether the player is holding it yet. */
export interface OpeningSuggestion {
  tool: string
  held: boolean
}

/**
 * The one line the opening shows for a beat, about the tribe it follows. With a suggestion, the powers beat names
 * that one tool and what it does instead of pointing at the whole bar.
 */
export function openingLine(
  beat: OpeningBeat,
  world: WorldState,
  tribe: string,
  suggestion?: OpeningSuggestion,
): string | null {
  const status = tribeStatus(world, tribe)
  if (!status) return null
  const name = status.name
  switch (beat) {
    case 'meet':
      return t('dialogs.opening.meet', { tribe: name })
    case 'work':
      return `${name} · ${workLine(tribeReasoning(world, status).work)}`
    case 'need': {
      const r = tribeReasoning(world, status)
      return `${name} · ${needLine(r.pressing)} · ${nextLine(r.next)}`
    }
    case 'powers':
      if (status.prayer) return t('dialogs.opening.powersPrayer', { tribe: name })
      if (!suggestion) return t('dialogs.opening.powers', { tribe: name })
      return suggestion.held
        ? t('dialogs.opening.powersHeld', { tribe: name })
        : t('dialogs.opening.powersTry', { tribe: name, tool: suggestion.tool })
    case 'history':
      return t('dialogs.opening.history')
    case 'world':
      return t('dialogs.opening.world', { tribe: name, count: formatNumber(tribeCount(world)) })
  }
}
