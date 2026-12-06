import type { GoalStatus, PerilCause, WorldState } from '../../shared/types'
import { goalFraction } from './goals'
import { PERIL_HELP } from './tribe-peril'
import { objectiveOf, type Objective } from './tribe-reasoning'
import { isTribeId, tribeStatus } from './tribe-status'

/**
 * The one thing worth telling a player who comes back to their world: what is going wrong, what they left
 * running, or what they could aim for next (issue #1255). Most urgent first.
 */
export type ReturnHint =
  | { kind: 'empty' }
  | { kind: 'peril'; tribe: string; name: string; cause: PerilCause; population: number; tool: string }
  | { kind: 'campaign'; tribe: string; name: string; objective: Extract<Objective, { kind: 'guided' }> }
  | { kind: 'goal'; goal: GoalStatus }
  | { kind: 'age'; tribe: string; name: string; era: string; secret: string }
  | { kind: 'tribe'; tribe: string; name: string }

const nameOf = (world: WorldState, id: string) => world.lineage_names?.[id] ?? id.slice(0, 6)

/** Living people per tribe, most first (ties by id, so the pick is stable). */
function tribesBySize(world: WorldState): string[] {
  const counts = new Map<string, number>()
  for (const o of world.organisms) {
    if (o.alive === false || !isTribeId(o.lineage_id)) continue
    counts.set(o.lineage_id, (counts.get(o.lineage_id) ?? 0) + 1)
  }
  return [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([id]) => id)
}

/**
 * Picks the hint, in this order:
 * - nobody is alive: say so, since the world will not move on its own;
 * - a tribe on the brink (the smallest first), with the power that helps it;
 * - a campaign the player guided a tribe to that is still running;
 * - the unmet goal closest to done;
 * - the tribe nearest its next age, and the secret it needs next;
 * - otherwise the largest tribe.
 */
export function returnHint(world: WorldState): ReturnHint | null {
  const tribes = tribesBySize(world)
  if (tribes.length === 0) return world.organisms.some((o) => o.alive !== false) ? null : { kind: 'empty' }
  const alive = new Set(tribes)

  const peril = [...(world.tribes_in_peril ?? [])]
    .filter((p) => alive.has(p.lineage_id) && PERIL_HELP[p.cause])
    .sort((a, b) => a.population - b.population || a.lineage_id.localeCompare(b.lineage_id))[0]
  if (peril) {
    return {
      kind: 'peril',
      tribe: peril.lineage_id,
      name: peril.tribe || nameOf(world, peril.lineage_id),
      cause: peril.cause,
      population: peril.population,
      tool: PERIL_HELP[peril.cause].tool,
    }
  }

  for (const id of tribes) {
    const objective = objectiveOf(world, id)
    if (objective.kind === 'guided')
      return { kind: 'campaign', tribe: id, name: nameOf(world, id), objective }
  }

  const goal = (world.goals ?? []).filter((g) => !g.done).sort((a, b) => goalFraction(b) - goalFraction(a))[0]
  if (goal) return { kind: 'goal', goal }

  let age: { id: string; era: string; secret: string; missing: number } | null = null
  for (const id of tribes) {
    const next = tribeStatus(world, id)?.nextAge
    const secret = next?.missing[0]
    if (!next || !secret) continue
    if (!age || next.missing.length < age.missing) {
      age = { id, era: next.era, secret, missing: next.missing.length }
    }
  }
  if (age)
    return { kind: 'age', tribe: age.id, name: nameOf(world, age.id), era: age.era, secret: age.secret }

  return { kind: 'tribe', tribe: tribes[0], name: nameOf(world, tribes[0]) }
}
