import { describe, expect, it } from 'vitest'
import {
  CREATURE_ATLAS,
  CUSTOM_PIXEL_ANIMAL_KINDS,
  pickAnimalTile,
  SPRITE,
  type AtlasAnimalSpriteKind,
  type Tile,
} from './sprite-layout'

const animalEntries = Object.entries(SPRITE.animals) as [AtlasAnimalSpriteKind, readonly Tile[]][]

describe('Tiny Creatures sprite layout', () => {
  it('keeps every animal tile inside the atlas', () => {
    for (const [species, tiles] of animalEntries) {
      expect(tiles.length, `${species} has no sprite variants`).toBeGreaterThan(0)
      for (const [column, row] of tiles) {
        expect(column, `${species} column`).toBeGreaterThanOrEqual(0)
        expect(column, `${species} column`).toBeLessThan(CREATURE_ATLAS.columns)
        expect(row, `${species} row`).toBeGreaterThanOrEqual(0)
        expect(row, `${species} row`).toBeLessThan(CREATURE_ATLAS.rows)
      }
    }
  })

  it('does not accidentally reuse another species sprite', () => {
    const owners = new Map<string, AtlasAnimalSpriteKind>()
    for (const [species, tiles] of animalEntries) {
      for (const tile of tiles) {
        const key = tile.join(',')
        expect(owners.get(key), `${key} is shared by ${owners.get(key)} and ${species}`).toBeUndefined()
        owners.set(key, species)
      }
    }
  })

  it('reserves wolves and dogs for purpose-built pixel art', () => {
    expect(CUSTOM_PIXEL_ANIMAL_KINDS).toEqual(['wolf', 'dog'])
    expect(pickAnimalTile('wolf', 1)).toBeNull()
    expect(pickAnimalTile('dog', 1)).toBeNull()
    expect('wolf' in SPRITE.animals).toBe(false)
    expect('dog' in SPRITE.animals).toBe(false)
  })

  it('selects variants deterministically and falls back to a rabbit', () => {
    const firstPass = Array.from({ length: 12 }, (_, id) => pickAnimalTile('fish', id))
    const secondPass = Array.from({ length: 12 }, (_, id) => pickAnimalTile('fish', id))

    expect(secondPass).toEqual(firstPass)
    expect(new Set(firstPass.map((tile) => tile?.join(','))).size).toBeGreaterThan(1)
    expect(pickAnimalTile('unknown-species', 42)).toEqual([7, 17])
    expect(pickAnimalTile('deer', -19)).toEqual(pickAnimalTile('deer', -19))
  })
})
