import { expect, it } from 'vitest'
import { presets, defaults, levelsFrom, toggleSound, useAudioSettings } from './settings'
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
it('mutes and unmutes without touching the volume levels', () => {
  const levels = { enabled: true, master: 20, ambience: 0, effects: 90, music: 5 }
  useAudioSettings.setState(levels)
  expect(toggleSound()).toBe(false)
  expect(useAudioSettings.getState()).toEqual({ ...levels, enabled: false })
  expect(toggleSound()).toBe(true)
  expect(useAudioSettings.getState()).toEqual(levels)
  useAudioSettings.setState(defaults)
})
it('changes only the three channels', () => {
  for (const preset of Object.values(presets))
    expect(Object.keys(preset).sort()).toEqual(['ambience', 'effects', 'music'])
  expect(presets.natureOnly).toMatchObject({ effects: 0, music: 0 })
  expect(presets.musicOnly).toMatchObject({ effects: 0, ambience: 0 })
})
