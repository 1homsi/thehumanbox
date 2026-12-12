import { describe, it, expect } from 'vitest'
import { visibleScenery } from './scenery'

describe('town scenery', () => {
  it('keeps entrances open and graves visible regardless of the order of props and houses', () => {
    const cart = { id: 1, kind: 'cart', x: 3, y: 3, fw: 1, fh: 1, condition: 1, decorative: true }
    const town = [
      cart,
      { ...cart, id: 2, x: 4, kind: 'house', decorative: false },
      { ...cart, id: 3, x: 10 },
      { ...cart, id: 4, x: 12 },
      { ...cart, id: 5, kind: 'gravestone', x: 5 },
    ]
    expect(visibleScenery(town, 'overview')).toEqual(new Set([5]))
    expect(visibleScenery(town, 'standard')).toEqual(new Set([3, 5]))
    expect(visibleScenery(town, 'detail')).toEqual(new Set([3, 4, 5]))
  })
})
