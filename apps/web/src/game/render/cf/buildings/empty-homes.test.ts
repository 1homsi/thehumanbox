import { describe, expect, it } from 'vitest'
import type { Building } from '../../../../shared/types'
import { emptyHomes } from './building-visuals'

const building = (id: number, x: number, fn: string) =>
  ({ id, x, y: 10, fw: 2, fh: 2, function: fn, kind: 'House' }) as unknown as Building

describe('emptyHomes', () => {
  it('finds the homes no living person has, and leaves other buildings alone', () => {
    const buildings = [building(1, 10, 'housing'), building(2, 20, 'housing'), building(3, 30, 'food')]
    const people = [
      { alive: true, home_x: 11.5, home_y: 11.2 },
      { alive: false, home_x: 20, home_y: 10 },
    ]
    expect([...emptyHomes(buildings, people)]).toEqual([2])
  })
})
