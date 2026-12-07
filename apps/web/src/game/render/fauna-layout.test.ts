import { describe, expect, it } from 'vitest'
import { FAUNA_RECTS, faunaRect } from './fauna-layout'

describe('animal art atlas', () => {
  it('keeps species distinct and bird variants stable', () => {
    for (const kind of ['rabbit', 'deer', 'boar', 'wolf', 'dog', 'fish']) {
      expect(faunaRect(kind, 1)).toEqual(faunaRect(kind, 100))
      expect(faunaRect(kind, 1)).not.toBeNull()
    }
    expect(faunaRect('bird', 2)).toEqual(FAUNA_RECTS.bird)
    expect(faunaRect('bird', 3)).toEqual(FAUNA_RECTS.goldBird)
    expect(faunaRect('unknown', 1)).toBeNull()
  })
})
