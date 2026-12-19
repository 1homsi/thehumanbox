import { describe, expect, it } from 'vitest'
import { ERA_BRANCHES, LOOK_COUNT, branchOf, lookIndex, lookOfName, lookStep, lookTier } from './era-branches'
import { ERA_INDEX_TIER, ERA_ORDER } from './era-tier'

describe('branch eras', () => {
  it('adds 320 branch eras with names of their own', () => {
    expect(ERA_BRANCHES).toHaveLength(320)
    expect(LOOK_COUNT).toBe(451)
    const names = new Set([...ERA_ORDER, ...ERA_BRANCHES.map((b) => b.name)])
    expect(names.size).toBe(368)
  })

  it('appends intermediate looks after every existing sprite slot', () => {
    expect(['Bloom', 'Confluence', 'Starweave'].map(lookOfName)).toEqual([45, 46, 47])
    expect(lookOfName('dune_wanderers')).toBe(48)
    expect(lookOfName('the_same_mistakes')).toBe(349)
    expect(lookOfName('captive_suns')).toBe(367)
    expect(lookOfName('Cultivation')).toBe(368)
    expect(lookOfName('Mission Control')).toBe(410)
    expect(lookOfName('relay_stations')).toBe(411)
    expect(lookOfName('cloud-habitats')).toBe(450)
    expect(lookOfName('generation_ship')).not.toBe(lookOfName('Generation Ships'))
  })

  it('gives every step at least six branches', () => {
    for (let step = 0; step < ERA_ORDER.length; step++)
      expect(ERA_BRANCHES.filter((b) => b.step === step).length).toBeGreaterThanOrEqual(6)
  })

  it('finds a branch by the step and branch the simulation sends', () => {
    const look = lookIndex('bronze', 'the_great_drought')
    expect(branchOf(look)).toEqual({ name: 'the_great_drought', step: 2 })
    expect(lookStep(look)).toBe(2)
    expect(lookTier(look)).toBe(ERA_INDEX_TIER[2])
    expect(lookOfName('the-great-drought')).toBe(look)
  })

  it('stays on the main line without a branch, with an unknown one or with one of another step', () => {
    expect(lookIndex('bronze')).toBe(2)
    expect(lookIndex('bronze', 'no_such_branch')).toBe(2)
    expect(lookIndex('iron', 'the_great_drought')).toBe(3)
    expect(branchOf(2)).toBeUndefined()
    expect(lookStep(2)).toBe(2)
    expect(lookOfName('kardashev-2')).toBe(ERA_ORDER.indexOf('kardashev_2'))
  })
})
