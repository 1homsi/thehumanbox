import { describe, expect, it } from 'vitest'
import { roofTintFor, tribeTintIndex } from './tribe-palette'

describe('tribe roof palette', () => {
  it('spreads tribes over all four roof colours', () => {
    const ids = Array.from({ length: 200 }, (_, i) => `tribe${i}`)
    const used = new Set(ids.map((id) => tribeTintIndex(id)))
    expect([...used].sort()).toEqual([0, 1, 2, 3])
  })

  it('tints only the homes with their own roofs', () => {
    expect(roofTintFor('Hut', 'a')).toBeDefined()
    expect(roofTintFor('TownHouse', 'a')).toBeDefined()
    expect(roofTintFor('Tent', 'a')).toBeUndefined()
    expect(roofTintFor('Shrine', 'a')).toBeUndefined()
    // A building with no tribe (ruins of a dead tribe, world buildings) keeps its colours.
    expect(roofTintFor('House', '')).toBeUndefined()
  })
})
