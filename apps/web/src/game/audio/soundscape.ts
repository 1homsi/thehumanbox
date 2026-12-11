import { WeatherAudio } from './weather'
import type { WorldState } from '../../shared/types'
import { BIOME_ID, TILE_ID } from '../model/terrain-ids'
import { TILE } from '../model/palette'
import type { Mixer } from './mixer'
export type Camera = { x: number; y: number; zoom: number }

// Camera pixels are local to the grid, even for worlds with a nonzero origin.
export function habitat(grid: WorldState['grid'], camera: Camera) {
  const cx = Math.floor(camera.x / TILE),
    cy = Math.floor(camera.y / TILE)
  let water = 0,
    woods = 0,
    land = 0
  for (let y = cy - 8; y <= cy + 8; y += 2) {
    for (let x = cx - 8; x <= cx + 8; x += 2) {
      const tile = grid.tiles[y]?.[x]
      if (tile === undefined || tile === TILE_ID.VOID) continue
      if (tile === TILE_ID.WATER) {
        water++
        continue
      }
      land++
      const b = grid.biomes?.[y]?.[x]
      if (b === BIOME_ID.FOREST || b === BIOME_ID.JUNGLE || b === BIOME_ID.TAIGA) woods++
    }
  }
  return {
    surf: Math.min(1, water / 14, land / 14),
    trees: Math.min(1, woods / 24),
    land: Math.min(1, land / 20),
  }
}

export class Soundscape {
  private mixer: Mixer
  private weather = new WeatherAudio()
  private nextCall = 0
  constructor(mixer: Mixer) {
    this.mixer = mixer
  }
  update(world: WorldState, camera: Camera) {
    const m = this.mixer
    const t = m.ctx.currentTime
    const local = habitat(world.grid, camera)
    m.bed('shore', 440, local.surf * (0.26 + 0.12 * Math.sin(t * 1.15) + 0.04 * Math.sin(t * 2.4)))
    m.bed('leaves', 1850, local.trees * (0.044 + 0.016 * Math.sin(t * 0.74)))
    const wildlife = this.weather.update(m, world, Date.now())
    if (wildlife && t >= this.nextCall) {
      this.nextCall = t + 2.6 + Math.random() * 4
      if (world.is_day && local.trees > 0) {
        const pitch = 1800 + Math.random() * 650
        m.tone('ambience', pitch, 0.035 * local.trees, 0.19, 0, pitch * 1.45)
        m.tone('ambience', pitch * 1.24, 0.026 * local.trees, 0.22, 0.22, pitch * 0.89)
      } else if (!world.is_day && local.land > 0) {
        for (let i = 0; i < 5; i++) m.tone('ambience', 3850, 0.014 * local.land, 0.075, i * 0.107, 4070)
      }
    }
  }
}
