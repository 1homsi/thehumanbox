import { describe, expect, it } from 'vitest'
import { wealthGapOf } from './inequality'

describe('wealthGapOf', () => {
  const rows = [{ lineage_id: 'lin-a', gini: 0.55, people: 9 }]

  it('finds a reported tribe and says nothing for an unreported one', () => {
    expect(wealthGapOf(rows, 'lin-a')).toBe('stark')
    expect(wealthGapOf(rows, 'lin-b')).toBeNull()
    expect(wealthGapOf(undefined, 'lin-a')).toBeNull()
  })
})
