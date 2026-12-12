import { expect, it } from 'vitest'
import { presets, defaults, levelsFrom } from './settings'
it('defaults to sound on, respects saved mute and bounds stored levels', () => {
  expect(levelsFrom(null)).toEqual(defaults)
  expect(levelsFrom(null).enabled).toBe(true)
  expect(levelsFrom({ enabled: false }).enabled).toBe(false)
  expect(levelsFrom({ enabled: 'yes', master: -1, ambience: 120, music: NaN, effects: 0 })).toEqual({
    ...defaults,
    master: 0,
    ambience: 100,
    effects: 0,
  })
  expect(levelsFrom({ enabled: true }).enabled).toBe(true)
})
it('changes only the three channels', () => {
  for (const preset of Object.values(presets))
    expect(Object.keys(preset).sort()).toEqual(['ambience', 'effects', 'music'])
  expect(presets.natureOnly).toMatchObject({ effects: 0, music: 0 })
  expect(presets.musicOnly).toMatchObject({ effects: 0, ambience: 0 })
})
