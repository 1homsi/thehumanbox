import { expect, it } from 'vitest'
import { defaults, levelsFrom } from './settings'
it('starts silent and bounds stored levels', () => {
  expect(levelsFrom(null)).toEqual(defaults)
  expect(levelsFrom({ enabled: 'yes', master: -1, ambience: 120, music: NaN, effects: 0 })).toEqual({
    ...defaults,
    master: 0,
    ambience: 100,
    effects: 0,
  })
  expect(levelsFrom({ enabled: true }).enabled).toBe(true)
})
