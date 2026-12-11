import type { OrganismState } from '../../shared/types'
type Relative = Pick<OrganismState, 'id' | 'parent_id' | 'father_id' | 'partner_id'>
export function closeFamily<T extends Relative>(people: T[], id: string): T[] {
  const me = people.find((p) => p.id === id)
  if (!me) return people
  const parents = new Set([me.parent_id, me.father_id].filter(Boolean))
  return people.filter(
    (p) =>
      p.id === id ||
      p.id === me.partner_id ||
      parents.has(p.id) ||
      p.parent_id === id ||
      p.father_id === id ||
      (p.parent_id && parents.has(p.parent_id)) ||
      (p.father_id && parents.has(p.father_id)),
  )
}
