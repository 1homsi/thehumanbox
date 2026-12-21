import { describe, expect, it } from 'vitest'
import { isChief, leadershipOf } from './leadership'

const world = {
  governments: [
    { lineage_id: 'a', kind: 'chiefdom', leader_id: 'p1' },
    { lineage_id: 'b', kind: 'city_state', leader_id: 'dead' },
    { lineage_id: 'c', kind: 'tribal', leader_id: null },
  ],
  organisms: [
    { id: 'p1', name: 'Zuhe', alive: true },
    { id: 'dead', name: 'Old', alive: false },
  ],
} as never

describe('isChief', () => {
  const governments = [{ lineage_id: 'a', kind: 'republic', leader_id: 'p1' }] as never
  const person = (id: string, is_leader?: boolean) => ({ id, lineage_id: 'a', is_leader })

  it('is the head of the government, not the council beside them', () => {
    expect(isChief(person('p1', true), governments)).toBe(true)
    expect(isChief(person('p2', true), governments)).toBe(false)
    expect(isChief(person('p1'), governments)).toBe(false)
  })

  it('takes the flag at its word while the government is unknown', () => {
    expect(isChief(person('p2', true), undefined)).toBe(true)
  })
})

describe('leadership', () => {
  it('names the government and its living leader', () => {
    expect(leadershipOf(world, 'a')).toEqual({ government: 'chiefdom', leader: { id: 'p1', name: 'Zuhe' } })
  })

  it('names the leader as the player named them', () => {
    const renamed = {
      governments: [{ lineage_id: 'a', kind: 'chiefdom', leader_id: 'p1' }],
      organisms: [{ id: 'p1', name: 'Zuhe', custom_name: 'Mara', alive: true }],
    } as never
    expect(leadershipOf(renamed, 'a')?.leader).toEqual({ id: 'p1', name: 'Mara' })
  })

  it('has no leader when the leader is dead or there is none', () => {
    expect(leadershipOf(world, 'b')).toEqual({ government: 'city state', leader: null })
    expect(leadershipOf(world, 'c')?.leader).toBeNull()
  })

  it('has nothing for a tribe without a government', () => {
    expect(leadershipOf(world, 'z')).toBeNull()
    expect(leadershipOf({ organisms: [] } as never, 'a')).toBeNull()
  })
})
