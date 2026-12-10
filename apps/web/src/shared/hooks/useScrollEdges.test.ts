import { describe, expect, it } from 'vitest'
import { scrollEdgeClasses, scrollEdges } from './useScrollEdges'

describe('scrollEdges', () => {
  it('sees nothing past either edge when the row fits', () => {
    expect(scrollEdges({ scrollLeft: 0, clientWidth: 300, scrollWidth: 300 })).toEqual({
      before: false,
      after: false,
    })
  })

  it('sees more after the end of a row that starts at the left', () => {
    expect(scrollEdges({ scrollLeft: 0, clientWidth: 300, scrollWidth: 900 })).toEqual({
      before: false,
      after: true,
    })
  })

  it('sees more on both sides of a row scrolled to the middle', () => {
    expect(scrollEdges({ scrollLeft: 200, clientWidth: 300, scrollWidth: 900 })).toEqual({
      before: true,
      after: true,
    })
  })

  it('sees only what is before a row scrolled to its end, allowing a rounding pixel', () => {
    expect(scrollEdges({ scrollLeft: 599.5, clientWidth: 300, scrollWidth: 900 })).toEqual({
      before: true,
      after: false,
    })
  })
})

describe('scrollEdgeClasses', () => {
  it('names the edges that have more past them', () => {
    expect(scrollEdgeClasses({ before: false, after: false })).toBe('scroll-edges')
    expect(scrollEdgeClasses({ before: false, after: true })).toBe('scroll-edges more-after')
    expect(scrollEdgeClasses({ before: true, after: true })).toBe('scroll-edges more-before more-after')
  })
})
