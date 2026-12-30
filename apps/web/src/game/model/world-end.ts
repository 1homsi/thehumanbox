import type { WorldState } from '../../shared/types'
import { eraWord } from '../../shared/era-words'
import { calendarAt } from './calendar'
import { eraTier } from './era-tier'

export interface WorldEpitaph {
  years: number
  peak: number
  tribes: number
  era: string | null
  answered: number
  forsaken: number
}

export function livingCount(world: WorldState): number {
  let n = 0
  for (const o of world.organisms) if (o.alive) n++
  return n
}

/** True once anyone has ever lived here, so a fresh empty world isn't mourned. */
export function everLived(world: WorldState): boolean {
  return (
    (world.pop_history ?? []).some(([, pop]) => pop > 0) || Object.keys(world.lineage_names ?? {}).length > 0
  )
}

/** The furthest age any tribe reached, by its untranslated name. */
export function highestEra(world: WorldState): string | null {
  const eras = world.lineage_eras
  const names = Array.isArray(eras) ? eras.map((e) => e.era_name) : Object.values(eras ?? {})
  let best: string | null = null
  for (const name of names) if (!best || eraTier(name) > eraTier(best)) best = name
  if (best) return best
  return world.current_era && world.current_era !== 'genesis' ? world.current_era : null
}

/** The year the last person died in. The calendar runs on over an empty land, so it can't be asked. */
function lastYear(world: WorldState): number {
  const history = world.pop_history ?? []
  // Seeding new people after an ending gives a world a second one, so the newest sign of life comes first.
  for (let i = history.length - 1; i > 0; i--) {
    if (history[i]![1] > 0) return calendarAt(history[Math.min(i + 1, history.length - 1)]![0]).year
  }
  if (world.lost_tick != null) return calendarAt(world.lost_tick).year
  return (world.cosmos?.year ?? 0) + 1
}

/** What the world achieved before it fell silent. */
export function worldEpitaph(world: WorldState): WorldEpitaph {
  const era = highestEra(world)
  return {
    years: lastYear(world),
    peak: Math.max(0, ...(world.pop_history ?? []).map(([, pop]) => pop)),
    tribes: Object.keys(world.lineage_names ?? {}).length,
    era: era ? eraWord(era) : null,
    answered: world.faith?.answered ?? 0,
    forsaken: world.faith?.forsaken ?? 0,
  }
}
