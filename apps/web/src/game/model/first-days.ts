import type { OrganismState, WorldState } from '../../shared/types'
import { YEAR_TICKS } from './calendar'

type Person = Pick<OrganismState, 'id' | 'alive' | 'generation' | 'age'>

export interface FirstDays<P extends Person> {
  born: number
  eldest: P | null
  newest: P | null
}

export function firstDays<P extends Person>(world: {
  tick?: number
  history?: Pick<WorldState['history'], 'births'>
  organisms: readonly P[]
}): FirstDays<P> | null {
  if (world.tick === undefined || world.tick >= YEAR_TICKS) return null
  let eldest: P | null = null
  let newest: P | null = null
  for (const o of world.organisms) {
    if (!o.alive || !(o.generation >= 1)) continue
    if (!eldest || o.age > eldest.age) eldest = o
    if (!newest || o.age < newest.age) newest = o
  }
  return { born: world.history?.births ?? 0, eldest, newest: newest === eldest ? null : newest }
}
