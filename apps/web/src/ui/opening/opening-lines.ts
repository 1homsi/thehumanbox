import { formatNumber, t } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { tribeStatus } from '../../game/model/tribe-status'
import { tribeReasoning } from '../../game/model/tribe-reasoning'
import type { OpeningBeat, OpeningResult } from '../../state/opening-guide'
import { needLine, nextLine, objectiveLine, workLine } from '../panels/tribe-reasoning-text'
import { goalProgressText } from '../../game/model/goals'
import type { ReturnHint } from '../../game/model/return-hint'
import { PERIL_HELP, remainingLine } from '../../game/model/tribe-peril'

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
 * that one tool and what it does instead of pointing at the whole bar. Once the player's power has changed the
 * world, the powers beat says what it did.
 */
export function openingLine(
  beat: OpeningBeat,
  world: WorldState,
  tribe: string,
  suggestion?: OpeningSuggestion,
  result?: OpeningResult | null,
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
      if (result) {
        return result.code === 'gifted_food' && result.name
          ? t('dialogs.opening.powersFed', { name: result.name })
          : t('dialogs.opening.powersDone')
      }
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

/** The sentence a returning player's hint says (see ReturnHint). */
export function returnPeopleLine(world: Pick<WorldState, 'organisms'>): string | null {
  const alive = world.organisms.filter((o) => o.alive !== false).length
  return alive > 0 ? t('dialogs.returning.people', { count: formatNumber(alive) }) : null
}

export function returnHintLine(hint: ReturnHint): string {
  switch (hint.kind) {
    case 'empty':
      return t('dialogs.returning.empty')
    case 'peril':
      return t('dialogs.returning.peril', {
        tribe: hint.name,
        remaining: remainingLine(hint.population),
        reason: t(PERIL_HELP[hint.cause].reason),
        action: t(PERIL_HELP[hint.cause].action),
      })
    case 'campaign':
      return t('dialogs.returning.campaign', { tribe: hint.name, progress: objectiveLine(hint.objective) })
    case 'goal':
      return t('dialogs.returning.goal', { goal: hint.goal.title, progress: goalProgressText(hint.goal) })
    case 'age':
      return t('dialogs.returning.age', { tribe: hint.name, era: hint.era, secret: hint.secret })
    case 'tribe':
      return t('dialogs.returning.tribe', { tribe: hint.name })
  }
}
