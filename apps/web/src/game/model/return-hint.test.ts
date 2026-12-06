import { describe, expect, it } from 'vitest'
import type { WorldState } from '../../shared/types'
import { returnHint } from './return-hint'

function person(id: string, lineage: string, alive = true) {
  return { id, lineage_id: lineage, alive, x: 5, y: 5, energy: 0.8, hydration: 0.8, health: 1, infection: 0 }
}

/** Tribe a has three people, b has two. */
function world(extra: Record<string, unknown> = {}): WorldState {
  return {
    tick: 100,
    lineage_names: { a: 'Ash', b: 'Bren' },
    organisms: [person('1', 'a'), person('2', 'a'), person('3', 'a'), person('4', 'b'), person('5', 'b')],
    settlements: [],
    ...extra,
  } as unknown as WorldState
}

const progress = (lineage: string, missing: string[]) => ({
  lineage_id: lineage,
  next_era: 'bronze_age',
  known: [],
  required: missing,
  missing,
})

describe('people with no tribe id', () => {
  const stray = (id: string) => person(id, undefined as unknown as string)

  it('picks the real tribe when strays tie it in number, and never offers the strays as a tribe', () => {
    const w = world({
      organisms: [person('1', 'a'), person('2', 'a'), stray('3'), stray('4')],
      tribe_era_progress: [],
    })
    expect(returnHint(w)).toEqual({ kind: 'tribe', tribe: 'a', name: 'Ash' })
  })

  it('still puts the usual hints first with strays about', () => {
    const w = world({
      organisms: [person('1', 'a'), person('2', 'b'), stray('3'), stray('4'), stray('5')],
      tribes_in_peril: [{ lineage_id: 'b', tribe: 'Bren', cause: 'hunger', population: 1 }],
    })
    expect(returnHint(w)).toMatchObject({ kind: 'peril', tribe: 'b' })
  })

  it('gives no hint, and does not say everyone died, when only strays are alive', () => {
    const w = world({ organisms: [stray('1'), stray('2'), person('3', 'a', false)] })
    expect(returnHint(w)).toBeNull()
  })

  it('treats an empty tribe id the same way', () => {
    const w = world({ organisms: [person('1', ''), person('2', 'b')] })
    expect(returnHint(w)).toEqual({ kind: 'tribe', tribe: 'b', name: 'Bren' })
  })
})

describe('returnHint', () => {
  it('says so when nobody is left alive', () => {
    const w = world({ organisms: [person('1', 'a', false)] })
    expect(returnHint(w)).toEqual({ kind: 'empty' })
  })

  it('puts a tribe on the brink first, the smallest one, with the power that helps it', () => {
    const w = world({
      tribes_in_peril: [
        { lineage_id: 'a', tribe: 'Ash', cause: 'sickness', population: 3 },
        { lineage_id: 'b', tribe: 'Bren', cause: 'hunger', population: 2 },
      ],
      lineage_strategies: { a: { strategy: 'expand', expires_tick: 500, progress: 1, target: 4 } },
    })
    expect(returnHint(w)).toMatchObject({
      kind: 'peril',
      tribe: 'b',
      name: 'Bren',
      cause: 'hunger',
      tool: 'harvest',
    })
  })

  it('skips a peril reported for a tribe that has since died out', () => {
    const w = world({ tribes_in_peril: [{ lineage_id: 'gone', tribe: 'Gone', cause: 'war', population: 1 }] })
    expect(returnHint(w)).toEqual({ kind: 'tribe', tribe: 'a', name: 'Ash' })
  })

  it('reminds the player of a campaign they started that is still running', () => {
    const w = world({
      lineage_strategies: { b: { strategy: 'expand', expires_tick: 500, progress: 1, target: 4 } },
      goals: [{ id: 'g', title: 'Reach 50 people', progress: 5, target: 50, done: false }],
    })
    expect(returnHint(w)).toMatchObject({
      kind: 'campaign',
      tribe: 'b',
      objective: { strategy: 'expand', progress: 1, target: 4 },
    })
  })

  it('ignores a campaign that has run out or been reached', () => {
    const w = world({
      lineage_strategies: {
        a: { strategy: 'expand', expires_tick: 50 },
        b: { strategy: 'expand', expires_tick: 500, status: 'completed' },
      },
    })
    expect(returnHint(w)?.kind).toBe('tribe')
  })

  it('offers the unmet goal closest to done', () => {
    const w = world({
      goals: [
        { id: 'done', title: 'Done one', progress: 1, target: 1, done: true },
        { id: 'far', title: 'Far one', progress: 1, target: 10, done: false },
        { id: 'near', title: 'Near one', progress: 8, target: 10, done: false },
      ],
      lineage_era_progress: [progress('a', ['pottery'])],
    })
    expect(returnHint(w)).toMatchObject({ kind: 'goal', goal: { id: 'near' } })
  })

  it('names the tribe nearest its next age and the secret it needs next', () => {
    const w = world({
      lineage_era_progress: [progress('a', ['pottery', 'weaving']), progress('b', ['bronze_working'])],
    })
    expect(returnHint(w)).toMatchObject({ kind: 'age', tribe: 'b', name: 'Bren', secret: 'bronze working' })
  })

  it('falls back to the largest tribe', () => {
    expect(returnHint(world())).toEqual({ kind: 'tribe', tribe: 'a', name: 'Ash' })
  })
})
