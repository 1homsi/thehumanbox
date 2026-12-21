import type { OrganismState, WorldState } from '../../shared/types'
import { personName } from '../../shared/personName'
import { governmentWord } from '../../shared/government-words'

export interface Leadership {
  government: string
  leader: { id: string; name: string } | null
}

/**
 * Whether this person heads their tribe. `is_leader` also marks a republic's or company's council, who
 * share the rule but are not its chief; the government names the one who is.
 */
export function isChief(
  org: Pick<OrganismState, 'id' | 'lineage_id' | 'is_leader'>,
  governments: WorldState['governments'],
): boolean {
  if (!org.is_leader) return false
  const head = governments?.find((g) => g.lineage_id === org.lineage_id)?.leader_id
  return !head || head === org.id
}

/** How a tribe is ruled and by whom, if it has a government at all. */
export function leadershipOf(
  world: Pick<WorldState, 'governments' | 'organisms'>,
  lineage: string,
): Leadership | null {
  const gov = world.governments?.find((g) => g.lineage_id === lineage)
  if (!gov) return null
  const leader = gov.leader_id
    ? world.organisms.find((o) => o.id === gov.leader_id && o.alive !== false)
    : undefined
  return {
    government: governmentWord(gov.kind),
    leader: leader ? { id: leader.id, name: personName(leader) } : null,
  }
}
