import { expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import type { Mixer } from './mixer'
import { WeatherAudio, weatherMix } from './weather'

it('softens summer showers and replaces winter rain with snow', () => {
  const rain = (season: string) => weatherMix({ season, weather: { kind: 'rain', intensity: 1 } })
  expect(rain('abundance').rain).toBeLessThan(rain('recovery').rain)
  expect(rain('scarcity')).toMatchObject({ rain: 0, snow: true })
})
it('plays one rumble per lightning flash, even over repeated frames', () => {
  const audio = new WeatherAudio()
  const burst = vi.fn()
  const m = { ctx: { currentTime: 0 }, bed: vi.fn(), burst } as unknown as Mixer
  const w = { weather: { kind: 'storm', intensity: 1 } } as WorldState
  for (let t = 0; t < 60000; t += 100) {
    audio.update(m, w, t)
    if (burst.mock.calls.length) {
      audio.update(m, w, t)
      break
    }
  }
  expect(burst).toHaveBeenCalledTimes(2)
})
