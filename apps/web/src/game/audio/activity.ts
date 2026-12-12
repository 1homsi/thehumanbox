import type { WorldState } from '../../shared/types'
import { normalizeLineageEras } from '../../shared/lineageEras'
import { eraLife } from '../model/era-life'
import { NearbyAudio } from './nearby'
import { workActivity, type WorkActivity } from '../render/activity-visuals'
import { TILE_ID } from '../model/terrain-ids'
import { TILE } from '../model/palette'
import type { Mixer } from './mixer'
import { position, type Camera } from './position'

const timbres = {
  chop: [240, 105, 650],
  build: [520, 290, 1500],
  study: [490, 610, 3100],
  craft: [830, 680, 2400],
  mine: [1250, 1130, 3100],
  fish: [550, 185, 2200],
  cook: [310, 200, 3500],
  talk: [190, 240, 460],
  farm: [170, 106, 1100],
  dig: [156, 85, 750],
  till: [148, 82, 1250],
  gather: [302, 201, 3600],
  hunt: [520, 130, 930],
  eat: [325, 188, 2870],
  drink: [442, 815, 830],
  dance: [294, 392, 690],
  fight: [1100, 944, 2930],
  rest: [129, 103, 570],
} as const satisfies Record<NonNullable<WorkActivity>, readonly [number, number, number]>

export class ActivityAudio {
  private nearby = new NearbyAudio()
  private tick = -1
  private nextWork = 0
  private nextFire = 0
  private nextBell = 0
  update(m: Mixer, world: WorldState, camera: Camera) {
    const now = m.ctx.currentTime
    const last = this.tick
    this.tick = world.tick
    if (last === world.tick) return
    if (last > world.tick) this.nearby = new NearbyAudio()
    this.nearby.update(m, world, camera, last > world.tick ? -1 : last)
    if (
      last >= 0 &&
      last < world.tick &&
      now >= this.nextBell &&
      world.events?.some((e) => e.type === 'era' && e.tick > last)
    ) {
      this.nextBell = now + 6
      for (const [i, note] of [392, 587.33, 784].entries()) m.tone('effects', note, 0.09, 1.4, i * 0.16)
    }
    if (camera.zoom < 0.45) return
    const { grid } = world
    const cx = camera.x / TILE,
      cy = camera.y / TILE
    if (now >= this.nextFire) {
      this.nextFire = now + 0.3 + Math.random() * 0.6
      let fire = { volume: 0, pan: 0 }
      for (let y = Math.floor(cy) - 8; y <= cy + 8; y++) {
        for (let x = Math.floor(cx) - 8; x <= cx + 8; x++) {
          const tile = grid.tiles[y]?.[x]
          if (tile !== TILE_ID.CAMPFIRE && tile !== TILE_ID.FIRE) continue
          const loc = position(camera, x + 0.5, y + 0.5)
          if (loc.volume > fire.volume) fire = loc
        }
      }
      if (fire.volume > 0)
        m.burst(
          'effects',
          900 + Math.random() * 2400,
          fire.volume * 0.22,
          0.055 + Math.random() * 0.1,
          0,
          fire.pan,
        )
    }
    // One nearby action per beat, regardless of population or simulation speed.
    if (now < this.nextWork) return
    this.nextWork = now + 0.62 + Math.random() * 0.48
    const people = world.viewport_organisms?.length ? world.viewport_organisms : world.organisms
    const start = Math.floor(Math.random() * people.length)
    for (let i = 0; i < people.length; i++) {
      const p = people[(start + i) % people.length]
      if (!p.alive) continue
      const x = p.x - (grid.origin_x ?? 0) + 0.5,
        y = p.y - (grid.origin_y ?? 0) + 0.5
      if (Math.abs(x - cx) > 16 || Math.abs(y - cy) > 16) continue
      const { volume, pan } = position(camera, x, y)
      if (volume < 0.06) continue
      const action = workActivity(p.thought ?? '', false)
      if (!action) continue
      const { material } = eraLife(
        normalizeLineageEras(world.lineage_eras)[p.lineage_id] ?? world.current_era,
      )
      const ratio = ['build', 'study', 'craft', 'mine', 'till', 'farm', 'cook'].includes(action)
        ? { wood: 0.7, copper: 1.18, steel: 1.4, motor: 0.51, laser: 1.76, crystal: 2.1 }[material]
        : 1
      const [hz, end, noise] = timbres[action].map((value) => value * ratio)
      if (action === 'rest') {
        m.sweep(470, 670, volume * 0.12, 0.85, 0.34, 0, pan)
        break
      }
      m.burst('effects', noise, volume * 0.26, 0.125, 0, pan)
      m.tone('effects', hz, volume * 0.15, 0.24, 0, end, pan)
      if (action === 'dance' || action === 'drink' || action === 'eat') {
        m.burst('effects', noise * 0.83, volume * 0.19, 0.12, 0.18, pan)
        m.tone('effects', end, volume * 0.093, 0.19, 0.21, end * 1.25, pan)
      }
      if (action === 'build' || action === 'talk') m.tone('effects', end, volume * 0.09, 0.18, 0.23, hz, pan)
      break
    }
  }
}
