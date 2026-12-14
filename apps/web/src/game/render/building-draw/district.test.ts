import { it, expect } from 'vitest'
import type { WorldState } from '../../../shared/types'
import { districtLook } from './district'
it('reads median household cash in the correct neighborhood', () => {
  const rows = [0, 1, 900, 12, 15, 60].map((wealth, i) => ({
    alive: true,
    home_x: i < 3 ? 1 : 19,
    home_y: 1,
    lineage_id: 'a',
    wealth,
  })) as WorldState['organisms']
  const at = districtLook(rows)
  expect(at('a', 2, 2)).toBe('patched')
  expect(at('a', 16, 2)).toBe('garden')
  expect(at('b', 2, 2)).toBeUndefined()
  expect(districtLook(rows.slice(0, 2))('a', 1, 1)).toBeUndefined()
})
