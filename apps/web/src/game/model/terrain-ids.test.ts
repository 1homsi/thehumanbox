import { describe, expect, it } from 'vitest'
import { TILE_ID, isPermanentWaterTile, isWaterTile } from './terrain-ids'

describe('terrain wire IDs', () => {
  it('treats standing and flood water as water', () => {
    expect(isWaterTile(TILE_ID.WATER)).toBe(true)
    expect(isWaterTile(TILE_ID.FLOODED)).toBe(true)
    expect(isWaterTile(TILE_ID.GRASS)).toBe(false)
    expect(isWaterTile(undefined)).toBe(false)
  })

  it('keeps permanent coast water distinct from temporary floods', () => {
    expect(isPermanentWaterTile(TILE_ID.WATER)).toBe(true)
    expect(isPermanentWaterTile(TILE_ID.FLOODED)).toBe(false)
    expect(isPermanentWaterTile(TILE_ID.GRASS)).toBe(false)
  })
})
