import type { WorldState } from '../../shared/types'
import { strikeAt } from '../render/cf/overlays/weather-fx'
import type { Mixer } from './mixer'

export function weatherMix({ weather, season }: Pick<WorldState, 'season' | 'weather'>) {
  const storm = weather?.kind === 'storm'
  const winter = season === 'scarcity'
  const snow = weather?.kind === 'snow' || (winter && weather?.kind === 'rain')
  const intensity = Math.max(0, Math.min(1, weather?.intensity ?? 0))
  const wind = Math.min(1, Math.hypot(weather?.wind_x ?? 0, weather?.wind_y ?? 0))
  const rain = storm ? 1 : weather?.kind === 'rain' && !snow ? (season === 'abundance' ? 0.42 : 0.75) : 0
  return {
    rain: rain * intensity,
    storm,
    snow,
    wind: 0.05 + wind * 0.14 + (winter ? 0.09 : 0) + (storm ? 0.28 * intensity : 0),
    intensity,
  }
}

export class WeatherAudio {
  private lastStrike = -1
  update(m: Mixer, world: WorldState, now: number) {
    const { rain, storm, snow, wind, intensity } = weatherMix(world)
    m.bed('wind', 195, wind * (0.85 + 0.15 * Math.sin(m.ctx.currentTime * 0.9)))
    m.bed('rain', 3200, rain * 0.19)
    m.bed('snow', 880, snow ? intensity * 0.065 : 0)
    if (storm) {
      // Use the renderer's wall clock and strike slots, independent of simulation speed.
      const flash = strikeAt(now, intensity, { cx: 0, cy: 0, hw: 1, hh: 1 })
      if (flash && flash.slot !== this.lastStrike) {
        this.lastStrike = flash.slot
        const delay = 0.25 + Math.abs(flash.x) * 0.75
        m.burst('ambience', 110, 0.95 * intensity, 2.8, delay, flash.x)
        m.burst('ambience', 62, 0.8 * intensity, 2, delay + 0.44, flash.x * 0.5)
      }
    }
    return !storm && !snow && world.season !== 'scarcity'
  }
}
