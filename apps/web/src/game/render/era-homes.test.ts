import { describe, expect, it } from 'vitest'
import { eraTier } from './building-sprites'
import { ERA_INDEX_TIER, ERA_ORDER, TIER_FIRST_ERA, eraIndex } from '../model/era-tier'

describe('era tiers', () => {
  it('reads the sim’s era names, hyphens included', () => {
    expect(eraTier('pre-stone')).toBe(0)
    expect(eraTier('stone')).toBe(0)
    expect(eraTier('Medieval')).toBe(3)
    expect(eraTier('industrial')).toBe(5)
    expect(eraTier('atomic')).toBe(6)
    expect(eraTier('space')).toBe(7)
    expect(eraTier('kardashev-2')).toBe(8)
    for (const far of ['eldritch', 'voidborn', 'chronal', 'rebirth']) expect(eraTier(far)).toBe(8)
    expect(eraTier(undefined)).toBe(0)
  })
})

describe('era indexes', () => {
  it('lists the 45 eras of the sim in order', () => {
    expect(ERA_ORDER.length).toBe(45)
    expect(new Set(ERA_ORDER).size).toBe(45)
    expect(ERA_ORDER[0]).toBe('pre_stone')
    expect(ERA_ORDER[44]).toBe('rebirth')
  })

  it('reads the sim’s era names, hyphens and capitals included', () => {
    expect(eraIndex('pre-stone')).toBe(0)
    expect(eraIndex('Stone')).toBe(1)
    expect(eraIndex('kardashev-2')).toBe(27)
    expect(eraIndex('kardashev-3')).toBe(28)
    expect(eraIndex('rebirth')).toBe(44)
    expect(eraIndex(undefined)).toBe(0)
    expect(eraIndex('')).toBe(0)
    expect(eraIndex('an era from a newer sim')).toBe(44)
  })

  it('agrees with the tiers', () => {
    ERA_ORDER.forEach((name, i) => expect(ERA_INDEX_TIER[i]).toBe(eraTier(name)))
    TIER_FIRST_ERA.forEach((era, tier) => {
      expect(ERA_INDEX_TIER[era]).toBe(tier)
      if (era > 0) expect(ERA_INDEX_TIER[era - 1]).toBeLessThan(tier)
    })
  })
})
