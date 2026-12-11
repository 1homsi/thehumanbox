import { expect, it } from 'vitest'
import { habitat } from './soundscape'
import { BIOME_ID, TILE_ID } from '../model/terrain-ids'
import { TILE } from '../model/palette'
import type { WorldState } from '../../shared/types'
export function coast() {
  return {
    tiles: Array.from({ length: 20 }, () =>
      Array.from({ length: 50 }, (_, x) => (x < 24 ? TILE_ID.WATER : TILE_ID.GRASS)),
    ),
    biomes: Array.from({ length: 20 }, () => Array(50).fill(BIOME_ID.FOREST)),
  } as unknown as WorldState['grid']
}
it('mixes waves only where land meets water and birds only on wooded land', () => {
  const sample = (x: number) => habitat(coast(), { x: x * TILE, y: 10 * TILE, zoom: 1 })
  expect(sample(10)).toMatchObject({ surf: 0, trees: 0 })
  expect(sample(24).surf).toBe(1)
  expect(sample(40)).toMatchObject({ surf: 0, trees: 1 })
  expect(sample(-20).land).toBe(0)
})

it('places the ocean and forest on opposite sides of the listener', () => {
  const view = { x: 24 * TILE, y: 10 * TILE, zoom: 2 }
  const near = habitat(coast(), view)
  expect(near.wavePan).toBeLessThan(0)
  expect(near.treePan).toBeGreaterThan(0)
  expect(habitat(coast(), { ...view, zoom: 0.2 }).treePan).toBeLessThan(near.treePan)
})
