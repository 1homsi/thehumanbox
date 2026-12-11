import { expect, it } from 'vitest'
import { lowQuota } from './quota-warning'
it('handles missing, low and exhausted quotas', () => {
  const mb = 1048576
  expect(lowQuota({})).toBeNull()
  expect(lowQuota({ quota: 0, usage: 0 })).toBeNull()
  expect(lowQuota({ quota: 100 * mb, usage: 10 * mb })).toBeNull()
  expect(lowQuota({ quota: 100 * mb, usage: 94 * mb })).toBe(6)
  expect(lowQuota({ quota: 100 * mb, usage: 104 * mb })).toBe(0)
})
