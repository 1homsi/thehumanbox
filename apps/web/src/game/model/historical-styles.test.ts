import { it, expect } from 'vitest'
import { historicalStyles } from './historical-styles'
import { eraLife } from './era-life'
import { lookIndex, lookStep, lookOfName } from './era-branches'
import { lineageDress, lineageLife } from '../../shared/lineageEras'
import type { WorldState } from '../../shared/types'
import { walkingTempo } from '../render/cf/people/people-motion'
import { workActivity } from '../render/activity-visuals'

it('routes all 33 historical steps to the same wardrobe in town and indoors', () => {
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
    expect(eraLife(s.name).station).toBe(s.station)
    styles.add(id)
  }
  expect(styles.size).toBe(33)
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
