import { describe, expect, it } from 'vitest'
import type { OrganismState, OrgDetail, WorldState } from '../../shared/types'
import { FarewellWatch, heirOf, joinQueue, rememberedPerson, type Bond, type Farewell } from './farewell'

const person = (id: string, more: Partial<OrganismState> = {}) =>
  ({ id, name: id, alive: true, age: 6000, generation: 1, ...more }) as unknown as OrganismState
const world = (tick: number, living: OrganismState[], cached = living) =>
  ({ tick, organisms: cached, viewport_organisms: living }) as unknown as WorldState
const none = { followed: null, selected: null, starred: [] }
const [ada, bo, cy] = ['ada', 'bo', 'cy'].map((id) => person(id))

describe('FarewellWatch', () => {
  it('misses someone as soon as a frame leaves them out, even while the cached list still has them', () => {
    const watch = new FarewellWatch()
    const picks = { ...none, followed: 'ada' }
    expect(watch.look(world(1, [ada, bo]), 's', picks).missing).toEqual([])
    expect(watch.look(world(2, [bo], [ada, bo]), 's', picks).missing).toEqual([
      { id: 'ada', bond: 'followed', person: ada },
    ])
  })

  it('takes the closest bond, and keeps it when the app clears the selection of the dead', () => {
    const watch = new FarewellWatch()
    watch.look(world(1, [ada, bo]), 's', { followed: 'ada', selected: 'ada', starred: ['ada'] })
    const { missing } = watch.look(world(2, [bo]), 's', { ...none, starred: ['ada'] })
    expect(missing.map((m) => m.bond)).toEqual(['followed'])
  })

  it('forgets someone the player let go of while they lived', () => {
    const watch = new FarewellWatch()
    const first = world(1, [ada, bo])
    watch.look(first, 's', { ...none, selected: 'ada' })
    watch.look(first, 's', none)
    expect(watch.look(world(2, [bo]), 's', none).missing).toEqual([])
  })

  it('only learns who is there at first: a star already gone when the world opens is not a death', () => {
    const watch = new FarewellWatch()
    expect(watch.look(world(1, [bo]), 's', { ...none, starred: ['ada'] })).toEqual({
      restarted: false,
      missing: [],
    })
  })

  it.each([
    ['its tick goes back', world(5, [bo]), 's'],
    ['it has another seed', world(20, [bo]), 'other'],
    ['it shares nobody with the last look', world(20, [cy]), 's'],
  ])('misses nobody in a world that was swapped in: %s', (_, next, seed) => {
    const watch = new FarewellWatch()
    watch.look(world(10, [ada, bo]), 's', { ...none, followed: 'ada' })
    expect(watch.look(next, seed, { ...none, followed: 'ada' })).toEqual({ restarted: true, missing: [] })
  })

  it('still notices the death of the last person alive', () => {
    const watch = new FarewellWatch()
    watch.look(world(1, [ada]), 's', { ...none, followed: 'ada' })
    expect(watch.look(world(2, []), 's', none).missing).toHaveLength(1)
  })
})

describe('joinQueue', () => {
  const card = (id: string, bond: Bond): Farewell => ({
    id,
    bond,
    person: person(id),
    events: [],
    life: null,
    at: 0,
  })
  const ids = (queue: Farewell[]) => queue.map((f) => f.id)

  it('puts followed before selected before starred, and first come first within a bond', () => {
    const all = [
      card('s1', 'starred'),
      card('s2', 'starred'),
      card('sel', 'selected'),
      card('fol', 'followed'),
    ]
    expect(ids(all.reduce<Farewell[]>((q, f) => joinQueue(q, f, false), []))).toEqual(['fol', 'sel', 's1'])
  })

  it('keeps a single card while the world races, the closest one', () => {
    const queue = joinQueue([], card('s1', 'starred'), true)
    expect(ids(joinQueue(queue, card('s2', 'starred'), true))).toEqual(['s1'])
    expect(ids(joinQueue(queue, card('fol', 'followed'), true))).toEqual(['fol'])
  })
})

describe('heirOf', () => {
  const dead = person('dead', { alive: false, partner_id: 'mate' })
  const mate = person('mate')

  it('is the eldest living child of either parent, else the living partner, else nobody', () => {
    const young = person('young', { parent_id: 'dead', age: 10 })
    const old = person('old', { father_id: 'dead', age: 900 })
    expect(heirOf(dead, [mate, young, old])).toEqual({ kind: 'child', person: old })
    expect(heirOf(dead, [bo, mate])).toEqual({ kind: 'partner', person: mate })
    expect(heirOf(dead, [bo])).toBeNull()
  })
})

describe('rememberedPerson', () => {
  it('adds the cause of death without losing what the simulation has since cleared', () => {
    const snapshot = person('ada', { custom_name: 'Queen', partner_id: 'mate' })
    const detail = { id: 'ada', alive: false, age: 6100, death_cause: 'war', partner_id: null }
    expect(rememberedPerson(snapshot, detail as unknown as OrgDetail)).toMatchObject({
      alive: false,
      age: 6100,
      death_cause: 'war',
      partner_id: 'mate',
      custom_name: 'Queen',
    })
    expect(rememberedPerson(snapshot, null)).toMatchObject({ alive: false, custom_name: 'Queen' })
  })
})
