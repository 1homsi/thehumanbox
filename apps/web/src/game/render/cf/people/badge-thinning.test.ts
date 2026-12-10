import { describe, expect, it } from 'vitest'
import { addBadge, badgeCandidates, thinBadges } from './badge-thinning'

describe('thinBadges', () => {
  it('keeps one badge in a tight group and every badge that stands apart', () => {
    const b = badgeCandidates()
    for (let i = 0; i < 9; i++) addBadge(b, 10 + (i % 3) * 0.5, 10 + Math.floor(i / 3) * 0.5, 3, false)
    addBadge(b, 20, 10, 3, false)
    addBadge(b, 10, 20, 3, false)
    const keep = thinBadges(b, 2)
    expect(keep.slice(0, 9).filter(Boolean)).toHaveLength(1)
    expect(keep[0]).toBe(true)
    expect(keep[9]).toBe(true)
    expect(keep[10]).toBe(true)
  })

  it('the most urgent badge in a group wins over the first one', () => {
    const b = badgeCandidates()
    addBadge(b, 5, 5, 6, false)
    addBadge(b, 5.5, 5, 0, false)
    addBadge(b, 6, 5.5, 4, false)
    expect(thinBadges(b, 2)).toEqual([false, true, false])
  })

  it('a pinned badge always shows and the group around it gives way', () => {
    const b = badgeCandidates()
    addBadge(b, 5, 5, 0, false)
    addBadge(b, 5.5, 5, 9, true)
    addBadge(b, 5.2, 5.4, 9, true)
    expect(thinBadges(b, 2)).toEqual([false, true, true])
  })

  it('badges exactly a spacing apart both show, and negative positions work', () => {
    const b = badgeCandidates()
    addBadge(b, -3, -3, 1, false)
    addBadge(b, -1, -3, 1, false)
    addBadge(b, -2.5, -2.5, 1, false)
    expect(thinBadges(b, 2)).toEqual([true, true, false])
    expect(thinBadges(badgeCandidates(), 2)).toEqual([])
  })
})
