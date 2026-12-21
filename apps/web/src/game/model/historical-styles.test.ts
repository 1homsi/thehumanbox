import { it, expect } from 'vitest'
import { historicalStyles } from './historical-styles'
import { eraLife } from './era-life'
import { ERA_ORDER, eraIndex, eraRank, eraTier } from './era-tier'
import { lookIndex, lookStep, lookOfName } from './era-branches'
import { lineageDress, lineageLife } from '../../shared/lineageEras'
import type { WorldState } from '../../shared/types'
import { walkingTempo } from '../render/cf/people/people-motion'
import { workActivity } from '../render/activity-visuals'

it('routes all historical steps to the same wardrobe in town and indoors', () => {
  const styles = new Set<number>()
  for (const s of historicalStyles) {
    const w = {
      lineage_eras: { a: s.base },
      lineage_branches: { a: 'alternate' },
      lineage_era_progress: [{ lineage_id: 'a', era_name: s.base, historical_era: s.name }],
    } as unknown as WorldState
    const id = lookOfName(lineageDress(w).a)
    expect(id).toBe(lookIndex(lineageLife(w).a))
    expect(lookStep(id)).toBe(s.step)
    expect(eraIndex(s.name)).toBe(s.step)
    expect(eraTier(s.name)).toBe(eraTier(s.base))
    expect(eraLife(s.name)).toMatchObject({
      station: s.station,
      material: s.material,
      accent: s.trim,
      panel: s.cloth,
    })
    styles.add(id)
  }
  expect(styles.size).toBe(183)
})

it('ranks each pair immediately after its base from Space through Nebular', () => {
  const additions = historicalStyles.slice(43, 83)
  expect(additions).toHaveLength(40)
  for (const [i, style] of additions.entries()) {
    const base = ERA_ORDER[eraIndex('space') + Math.floor(i / 2)]
    expect(style.base).toBe(base)
    expect(eraRank(style.name)).toBe(eraRank(base) + 1 + (i % 2))
    const key = style.name.toLowerCase().replaceAll(' ', '_')
    expect(lookIndex(key)).toBe(411 + i)
    expect(eraLife(key)).toBe(eraLife(style.name))
  }
  expect(eraRank('Mass Transit')).toBe(eraRank('industrial') + 5)
})
it('appends the long ages in simulation order within eight-rank blocks', () => {
  const additions = historicalStyles.slice(83)
  expect(additions).toHaveLength(100)
  let index = 0
  for (let step = eraIndex('universal'); step < eraIndex('starweave'); step++) {
    const base = ERA_ORDER[step]
    expect(eraRank(base)).toBe(step * 8)
    const count = step <= eraIndex('eldritch') ? 7 : 6
    for (let progress = 1; progress <= count; progress++, index++) {
      const style = additions[index]
      expect(style.base).toBe(base)
      expect(eraRank(style.name)).toBe(step * 8 + progress)
      expect(lookIndex(style.name.toLowerCase().replaceAll(' ', '_'))).toBe(451 + index)
    }
  }
  expect(lookOfName('Vacuum Mills')).toBe(451)
  expect(lookOfName('Starweave Assembly')).toBe(550)
})

it('lets emergencies override a heavy load, and slows a grieving walker', () => {
  const loaded = { health: 1, carrying: 2 }
  expect(walkingTempo(loaded)).toBeLessThan(1)
  expect(walkingTempo({ ...loaded, fear_level: 0.9 })).toBeGreaterThan(1)
  expect(walkingTempo({ health: 1, grief_ticks: 42, joy_ticks: 4 })).toBeLessThan(1)
  expect(workActivity('comforting a friend', false)).toBe('talk')
  expect(workActivity('fitting gears', false)).toBe('craft')
  expect(workActivity('walking to my shift', true)).toBeNull()
})
