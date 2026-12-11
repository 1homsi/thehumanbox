import { it, expect } from 'vitest'
import { exportName } from './export-name'
it('preserves seed precision and uses the calendar year', () => {
  expect(exportName('18446744073709551615', 12000, true)).toBe(
    'thehumanbox-world-18446744073709551615-year-2-tick-12000-recovery.world.save',
  )
  expect(exportName('../bad', 11999, false)).toBe('thehumanbox-my-world-year-1-tick-11999.world.save')
})
