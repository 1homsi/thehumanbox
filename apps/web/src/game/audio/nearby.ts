import { WorldDetails } from './world-details'
import { detail } from './details'
import type { WorldState } from '../../shared/types'
import { TILE_ID, isWaterTile } from '../model/terrain-ids'
import { TILE } from '../model/palette'
import { launchProgress, LAUNCH_PERIOD } from '../render/era-traffic'
import { launchSound } from './map-effects'
import type { Mixer } from './mixer'
import { position, type Camera } from './position'
import { nearbyAnimal } from './wildlife'

type Local = ReturnType<typeof position>
type Trace = { name: string; x: number; y: number; health: number; alive: boolean; damage: number }
const surfaces: Partial<Record<number, readonly [number, number, number]>> = {
  [TILE_ID.SAND]: [158, 1560, 0.16],
  [TILE_ID.ROCK]: [360, 2600, 0.083],
  [TILE_ID.SNOW]: [115, 3300, 0.19],
  [TILE_ID.ICE]: [440, 4100, 0.088],
  [TILE_ID.WATER]: [210, 930, 0.21],
  [TILE_ID.FLOODED]: [210, 930, 0.21],
}

function step(m: Mixer, local: Local, tile: number | undefined, left: boolean) {
  const { volume, pan } = local
  const [low, high, length] = surfaces[tile ?? -1] ?? [183, 2050, 0.12]
  const variation = (left ? 0.92 : 1.05) * (0.96 + Math.random() * 0.08)
  m.tone('effects', low * variation, 0.18 * volume, 0.103, 0, low * 0.38, pan)
  m.burst('effects', high * variation, volume * 0.44, length, 0.014, pan)
  if (tile === TILE_ID.WATER || tile === TILE_ID.FLOODED) {
    m.tone('effects', 480, 0.12 * volume, 0.12, 0.07, 930, pan)
  } else if (tile === TILE_ID.SNOW || tile === TILE_ID.SAND) {
    m.burst('effects', high * 0.74, volume * 0.24, 0.085, 0.059, pan)
  }
}

function hurt(m: Mixer, { volume, pan }: Local, severity: number) {
  const v = volume * (0.63 + Math.min(0.54, severity * 2))
  const pitch = 190 + Math.random() * 85
  m.burst('effects', 580, 0.58 * v, 0.16, 0, pan)
  m.burst('effects', 1950, 0.26 * v, 0.22, 0.035, pan)
  for (const harmonic of [1, 2, 3]) {
    m.tone('effects', pitch * harmonic, (0.19 * v) / harmonic, 0.27, 0.02, pitch * 0.53 * harmonic, pan)
  }
}

// Copy just the values we compare. Delta frames may mutate an existing person.
// Keep only people in earshot; entering the window is never itself an injury.
export class NearbyAudio {
  private details?: WorldDetails
  private traces = new Map<string, Trace>()
  private nextStep = 0
  private left = false
  private nextHurt = 0
  private nextAnimal = 0
  private nextLaunch = 0
  private nextBattle = 0
  private nextLife = 0

  update(m: Mixer, w: WorldState, camera: Camera, last: number) {
    const now = m.ctx.currentTime
    if (camera.zoom < 0.8) {
      if (this.traces.size) this.traces.clear()
      this.details = undefined
      return
    }
    this.details ??= new WorldDetails()
    this.details.begin(now)
    const ox = w.grid.origin_x ?? 0,
      oy = w.grid.origin_y ?? 0
    const cx = camera.x / TILE,
      cy = camera.y / TILE
    const people = w.viewport_organisms?.length ? w.viewport_organisms : w.organisms
    const next = new Map<string, Trace>()
    let foot: (Local & { tile: number | undefined; running: boolean }) | undefined
    let pain: (Local & { severity: number }) | undefined
    let death: Local | undefined
    let birth: Local | undefined
    for (const person of people) {
      const x = person.x - ox + 0.5,
        y = person.y - oy + 0.5
      if (Math.abs(x - cx) > 16 || Math.abs(y - cy) > 16) continue
      const local = position(camera, x, y)
      if (local.volume < 0.07) continue
      const before = this.traces.get(person.id)
      const { health, alive } = person
      if (!alive) {
        if (before?.alive && local.volume > (death?.volume ?? 0)) death = local
        continue
      }
      if (person.id != null) this.details.person(person, local)
      let damage = 0
      if (before) {
        const distance = Math.hypot(x - before.x, y - before.y)
        if (
          person.mounted_vehicle == null &&
          distance >= 0.035 &&
          distance < 5 &&
          local.volume > (foot?.volume ?? 0)
        ) {
          foot = {
            ...local,
            running:
              /swim|running|fleeing|sprinting/i.test(person.thought) ||
              distance / Math.max(1, w.tick - last) > 1.2,
            tile: w.grid.tiles[Math.floor(y)]?.[Math.floor(x)],
          }
        }
        // Ignore tiny metabolic fluctuations, but catch sustained losses.
        if (health < before.health) damage = before.damage + before.health - health
        if (damage >= 0.008) {
          if (local.volume * damage > (pain ? pain.volume * pain.severity : 0))
            pain = { ...local, severity: damage }
          damage = 0
        }
      } else if (
        last >= 0 &&
        person.age <= w.tick - last &&
        w.events?.some(
          (e) => e.tick > last && e.type === 'born' && (e.actor === person.id || e.actor === person.name),
        )
      ) {
        birth = local
      }
      next.set(person.id, { name: person.name, x, y, health, alive, damage })
    }
    // Some deltas drop a dead person entirely. Only a matching event confirms death.
    if (!death && last >= 0)
      for (const e of w.events ?? []) {
        if (e.tick <= last || e.tick > w.tick || e.type !== 'died') continue
        for (const [id, prev] of this.traces) {
          if (!next.has(id) && (e.actor === id || e.actor === prev.name)) {
            const source = position(camera, prev.x, prev.y)
            if (source.volume > 0.07) death = source
            break
          }
        }
        if (death) break
      }
    this.traces = next
    this.details.update(m, w, camera, last, next)
    if (foot && now >= this.nextStep) {
      this.nextStep = now + 0.28
      this.left = !this.left
      if (isWaterTile(foot.tile) && foot.running) detail(m, 'swim', foot)
      else if (foot.running) detail(m, 'run', foot)
      else step(m, foot, foot.tile, this.left)
    }
    if (pain && now >= this.nextHurt) {
      this.nextHurt = now + 0.46
      hurt(m, pain, pain.severity)
    }
    if ((birth || death) && now >= this.nextLife) {
      this.nextLife = now + 1.4
      const local = death ?? birth!
      const notes = death ? [392, 294, 196] : [660, 880, 1320]
      notes.forEach((hz, i) => m.tone('effects', hz, 0.098 * local.volume, 0.79, i * 0.134, hz, local.pan))
    }
    if (now >= this.nextAnimal) {
      this.nextAnimal = now + 2.9 + Math.random() * 2.8
      nearbyAnimal(m, w, camera)
    }
    if (now >= this.nextBattle) {
      this.nextBattle = now + 0.56 + Math.random() * 0.56
      for (const b of w.battles ?? []) {
        if (b.ended) continue
        const { volume, pan } = position(camera, b.location[0] - ox + 0.5, b.location[1] - oy + 0.5)
        if (volume < 0.1) continue
        m.burst('effects', 470, volume * 0.47, 0.23, 0, pan)
        m.tone('effects', 1245, volume * 0.095, 0.41, 0.087, 1170, pan)
        m.burst('effects', 3420, volume * 0.26, 0.16, 0.088, pan)
        break
      }
    }
    if (now < this.nextLaunch) return
    for (const b of w.buildings ?? []) {
      if (Math.abs(b.x - ox - cx) > 20 || Math.abs(b.y - oy - cy) > 20) continue
      if (
        b.kind.toLowerCase() !== 'spaceport' ||
        b.ruined ||
        (b.construction_progress ?? b.condition ?? 1) < 1
      )
        continue
      const progress = launchProgress(b.id, w.tick)
      if (progress === null) continue
      const prev = last < 0 ? null : launchProgress(b.id, last)
      if (prev !== null && progress >= prev && w.tick - last < LAUNCH_PERIOD) continue
      const { volume, pan } = position(camera, b.x - ox + (b.fw ?? 3) * 0.6, b.y - oy + (b.fh ?? 3))
      if (volume < 0.08) continue
      launchSound(m, volume, pan)
      this.nextLaunch = now + 2
      break
    }
  }
}
