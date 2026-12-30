import type { WorldState } from '../../shared/types'
import type { SandboxCommand } from '../../simulation/sandbox'
import { TILE } from '../model/palette'
import { FX_SPECS, fxForCommand, type FxKind } from '../render/action-fx/fx-kinds'
import type { Mixer } from './mixer'
import type { MapCue } from './map-events'
import { detail } from './details'
import { position } from './position'
import type { Camera } from './position'
import { animalVoice } from './wildlife'

// Each motif uses a different contour and rhythm. The attacks are short, with
// a second partial on the opening note like a small struck bell.
const motifs = {
  heal: [659, 988, 1318],
  bless: [392, 494, 587, 784],
  inspire: [523, 784, 1047, 1568],
  hearts: [587, 740, 880, 740],
  peace: [784, 659, 523, 392],
  spawn: [392, 587],
  sky_sun: [330, 494, 659, 988],
  sky_snow: [1568, 1175, 1318, 784],
  bless_river: [440, 554, 659],
  revive: [196, 294, 392, 587, 784],
  trade_gift: [988, 1318, 988],
  gift: [880, 1175],
  tribe_gift: [440, 659, 880],
  choose_gift: [349, 523, 698, 1047],
  marry: [523, 659, 784, 1047, 784],
  make_leader: [294, 440, 587, 740],
  teach_nearby: [523, 659, 1047],
  ward: [330, 494, 392],
  family: [392, 494, 587],
  long_life: [262, 392, 494, 659],
  teleport: [1175, 587, 294, 1175],
  mutate: [440, 466, 932],
  cure: [740, 988, 1480],
  cure_tribe: [370, 494, 740, 988],
  heal_one: [880, 1320],
  aurora: [440, 659, 880, 1109, 1318],
  eclipse: [392, 294, 196, 147],
  time_of_day: [330, 440, 659],
  merge_tribes: [392, 330, 523],
  split_tribe: [523, 392, 330],
  tame: [698, 523, 698],
  guardian: [247, 370, 494],
  bounty: [494, 587, 740],
  set_difficulty: [247, 330],
  set_world_mods: [311, 466],
  follow: [440, 660],
  guide: [523, 392, 784],
  rename_person: [698, 880],
  rename_tribe: [349, 440, 523],
  talent: [988, 1175, 1568],
  era_tribe: [196, 294, 392, 494, 587],
  banish: [587, 294, 147],
  arm: [330, 494],
  courage: [294, 370, 440],
  migrate_tribe: [392, 440, 523, 659],
  bountiful_hunt: [220, 330, 440],
  sunshine: [494, 740, 988, 1480],
  restore: [294, 440, 587],
  bless_forest: [330, 392, 494, 659],
  bless_soil: [247, 330, 392],
  inspireTribe: [440, 554, 880],
} as const

function bell(m: Mixer, notes: readonly number[], gain: number, pan: number) {
  notes.forEach((hz, i) => m.tone('effects', hz, gain * 0.115, 0.62, i * 0.086, hz, pan))
  m.tone('effects', notes[0] * 2.01, gain * 0.04, 0.22, 0, notes[0] * 2, pan)
}

function impact(m: Mixer, gain: number, pan: number, delay: number, large = false) {
  const tail = large ? 3.7 : 1.45
  m.burst('effects', 2200, gain * 0.55, 0.19, delay, pan)
  m.tone('effects', large ? 135 : 190, gain * 0.43, tail * 0.58, delay, large ? 34 : 49, pan)
  m.sweep(650, 65, 1.65 * gain, tail, 0.047, delay, pan)
  m.sweep(175, 50, 1.35 * gain, tail, 0.12, delay + 0.09, pan, -pan * 0.3)
}

export function launchSound(m: Mixer, gain: number, pan: number) {
  m.burst('effects', 290, gain * 0.95, 0.48, 0, pan)
  m.sweep(105, 570, gain * 1.18, 2.8, 0.55, 0, pan, pan * 0.5)
  m.sweep(520, 3500, gain * 0.32, 2.5, 0.84, 0.13, pan, pan * 0.4)
  m.tone('effects', 65, gain * 0.13, 1.6, 0, 240, pan)
}

function toolMotif(cmd: SandboxCommand) {
  const key = cmd.cmd === 'teach' ? 'inspireTribe' : cmd.cmd
  return Object.hasOwn(motifs, key) ? motifs[key as keyof typeof motifs] : undefined
}

export function playEffect(m: Mixer, kind: FxKind, v: number, p: number) {
  const noise = (hz: number, g: number, d: number, at = 0) => m.burst('effects', hz, g * v, d, at, p)
  const note = (hz: number, end: number, g: number, d: number, at = 0) =>
    m.tone('effects', hz, g * v, d, at, end, p)
  const sweep = (a: number, b: number, g: number, d: number, rise: number, at = 0) =>
    m.sweep(a, b, g * v, d, rise, at, p)
  switch (kind) {
    case 'meteor':
    case 'meteor_shower': {
      const shower = kind === 'meteor_shower'
      const duration = FX_SPECS[kind].ms / 1000
      const fall = duration * 0.22 * (shower ? 0.6 : 1)
      for (let i = 0; i < (shower ? 5 : 1); i++) {
        const at = i * duration * 0.12
        const target = Math.max(-1, Math.min(1, p + (shower ? (i % 2 ? 0.23 : -0.23) : 0)))
        const level = v * (shower ? 0.46 : 0.91)
        m.sweep(4100, 460, level * 0.8, fall, fall * 0.87, at, Math.max(-1, target - 0.65), target)
        note(1360 - i * 95, 200, 0.055, fall, at)
        impact(m, level, target, at + fall)
      }
      break
    }
    case 'nuke': {
      const at = (FX_SPECS.nuke.shakeDelay ?? 0) / 1000
      impact(m, v, p, at, true)
      sweep(2600, 130, 0.74, 3.9, 0.42, at + 0.22)
      noise(90, 1.4, 2.9, 0.85)
      break
    }
    case 'quake':
      sweep(85, 160, 1.8, 2.2, 0.28)
      noise(410, 0.7, 0.52, 0.18)
      noise(270, 0.75, 0.85, 0.49)
      break
    case 'eruption':
      impact(m, v * 0.72, p, 0)
      sweep(195, 1500, 0.58, 2.6, 0.7)
      noise(380, 0.68, 1.1, 0.58)
      break
    case 'bolt':
      noise(4400, 0.68, 0.14)
      noise(1600, 0.45, 0.25, 0.045)
      sweep(430, 80, 1.3, 1.5, 0.055, 0.11)
      break
    case 'storm_bolts':
    case 'sky_storm': {
      const delay = kind === 'sky_storm' ? 0.5 : 0
      for (const t of [delay, delay + 0.29, delay + 0.73]) {
        noise(2600, 0.47, 0.18, t)
        sweep(440, 72, 0.78, 1.4, 0.08, t + 0.08)
      }
      break
    }
    case 'sinkhole':
      sweep(1250, 65, 0.86, 1.6, 0.22)
      note(210, 41, 0.24, 1.4)
      break
    case 'black_hole':
      sweep(170, 2400, 0.63, 2, 1.8)
      note(54, 450, 0.21, 2)
      note(590, 38, 0.32, 0.66, 1.8)
      break
    case 'comet':
      m.sweep(470, 4800, 0.33, 1.6, 0.66, 0, -0.85, 0.85)
      note(950, 210, 0.08, 1.6)
      break
    case 'fire':
      sweep(420, 2600, 0.43, 0.9, 0.13)
      for (let i = 0; i < 5; i++) noise(1200 + i * 430, 0.27, 0.075, i * 0.17)
      break
    case 'tornado':
      m.sweep(125, 850, 0.92, 2, 0.65, 0, -0.65, 0.65)
      sweep(390, 110, 0.8, 1.7, 0.47, 0.45)
      break
    case 'wave':
      sweep(140, 1300, 0.84, 2, 0.38)
      noise(2400, 0.24, 1.4, 0.39)
      break
    case 'water':
      sweep(280, 2300, 0.48, 0.52, 0.09)
      note(345, 930, 0.12, 0.2, 0.1)
      break
    case 'rain':
    case 'sky_rain':
      sweep(1100, 3700, 0.2, kind === 'rain' ? 0.8 : 2, 0.21)
      note(720, 1350, 0.067, 0.13)
      break
    case 'acid':
      sweep(5800, 1800, 0.28, 1.9, 0.24)
      note(810, 227, 0.08, 0.25, 0.11)
      break
    case 'hail':
      for (let i = 0; i < 9; i++) noise(1240 + (i % 4) * 420, 0.34, 0.09, i * 0.093)
      break
    case 'frost':
      sweep(770, 4900, 0.24, 1.18, 0.34)
      note(2300, 2650, 0.045, 0.52, 0.2)
      break
    case 'sky_wind':
      m.sweep(260, 1700, 0.45, 1.7, 0.57, 0, -0.85, 0.85)
      break
    case 'sky_heat':
      sweep(900, 3300, 0.19, 1.4, 0.4)
      note(196, 208, 0.067, 1.4)
      break
    case 'sky_fog':
      sweep(290, 135, 0.6, 1.9, 0.55)
      note(147, 139, 0.09, 1.7)
      break
    case 'swarm':
      for (const hz of [159, 197, 225, 257]) note(hz, hz * 1.55, 0.045, 1.3)
      noise(2500, 0.15, 1)
      break
    case 'plague':
      note(330, 98, 0.14, 0.85)
      note(311, 90, 0.1, 1.15, 0.04)
      break
    case 'blight':
      sweep(3300, 245, 0.38, 0.86, 0.12)
      note(147, 73, 0.11, 0.68)
      break
    case 'summon':
      note(98, 49, 0.28, 1.38)
      sweep(750, 95, 0.85, 1.26, 0.24)
      break
    case 'war':
      note(147, 139, 0.18, 0.8)
      note(220, 208, 0.13, 0.8)
      noise(980, 0.38, 0.2)
      break
    case 'grow':
      noise(2400, 0.21, 0.29)
      note(330, 770, 0.095, 0.29)
      break
    case 'paint':
      noise(890, 0.22, 0.14)
      note(240, 130, 0.08, 0.12)
      break
    case 'dust':
      noise(340, 0.67, 0.45)
      noise(1500, 0.16, 0.31, 0.07)
      break
    default:
      bell(m, motifs[kind], v, p)
  }
}

export class MapEffects {
  private gesture = 0
  private traffic = new Map<string, number>()
  private next = 0
  private heavy = 0
  play(m: Mixer, cue: MapCue, world: WorldState, camera: Camera) {
    const t = m.ctx.currentTime
    if ('traffic' in cue) {
      if (camera.zoom < 0.8 || t < (this.traffic.get(cue.traffic) ?? 0)) return
      const l = position(camera, cue.x, cue.y)
      if (l.volume < 0.25) return
      this.traffic.set(cue.traffic, t + (cue.traffic === 'plane' ? 4 : 1.8))
      detail(m, cue.traffic, l, cue.direction)
      return
    }
    if ('gesture' in cue) {
      if (t < this.gesture) return
      this.gesture = t + 0.36
      if (cue.gesture === 'pan') m.burst('effects', 820, 0.09, 0.15)
      else if (cue.gesture === 'hover') m.tone('effects', 830, 0.024, 0.065)
      else if (cue.gesture === 'target') m.tone('effects', 410, 0.065, 0.09, 0, 560)
      else {
        const up = cue.gesture === 'zoom-in'
        m.sweep(up ? 510 : 1200, up ? 1200 : 510, 0.12, 0.21, 0.06, 0, 0)
      }
      return
    }
    if (t < this.next) return
    if ('click' in cue) {
      this.next = t + 0.055
      if (cue.click === 'prayer') bell(m, [587, 880], 0.68, 0)
      else if (cue.click === 'enter-home') detail(m, 'door', { volume: 1, pan: 0 })
      else {
        const hz = { select: 625, clear: 320, territory: 465 }[cue.click]
        m.tone('effects', hz, 0.071, 0.13, 0, hz * 0.73)
      }
      return
    }
    const cmd = cue.command
    if (cmd.cmd === 'composite') {
      const heard = new Set<string>()
      for (const step of cmd.steps) {
        if (step.cmd === 'composite' || heard.has(step.cmd)) continue
        const fx = fxForCommand(step)
        if (!fx && !toolMotif(step)) continue
        heard.add(step.cmd)
        this.next = t
        this.play(m, { command: step, fx }, world, camera)
        if (heard.size === 3) break
      }
      return
    }
    const fx = cue.fx
    const notes = toolMotif(cmd)
    if (!fx && !notes) {
      this.next = t + 0.085
      if (cmd.cmd === 'outbreak') return detail(m, 'outbreak', { volume: 1, pan: 0 })
      bell(m, [440, 554], 0.65, 0)
      return
    }
    const dx = fx?.x == null ? 0 : (fx.x - (world.grid.origin_x ?? 0) + 0.5) * TILE - camera.x
    // Player gestures remain audible across the screen even at overview zoom.
    const pan = Math.max(-0.85, Math.min(0.85, (dx * camera.zoom) / 450))
    const heavy =
      fx && ['nuke', 'meteor', 'meteor_shower', 'eruption', 'quake', 'storm_bolts'].includes(fx.kind)
    if (heavy && t < this.heavy) return
    if (heavy) this.heavy = t + 0.55
    this.next = t + 0.085
    if (cmd.cmd === 'time_of_day') {
      const phases = {
        dawn: [392, 523, 659],
        noon: [523, 784, 1047],
        dusk: [494, 370, 294],
        midnight: [330, 247, 165],
      }
      return bell(m, phases[cmd.phase] ?? motifs.time_of_day, 0.86, pan)
    }
    if (notes) return bell(m, notes, 0.95, pan)
    if (!fx) return
    if (cmd.cmd === 'spawn_animal' && cmd.kind && animalVoice(m, cmd.kind, 0.95, pan)) return
    if (cmd.cmd === 'place_boat') return detail(m, 'boat', { volume: 1, pan })
    if (cmd.cmd === 'repair') return detail(m, 'repair', { volume: 1, pan })
    if (cmd.cmd === 'road' && cmd.kind === 'erase') return playEffect(m, 'dust', 0.61, pan)
    if (cmd.cmd === 'road' && cmd.kind === 'bridge') detail(m, 'build', { volume: 0.63, pan })
    if (cmd.cmd === 'paint' && cmd.tile === 'fire') return detail(m, 'fire', { volume: 1, pan })
    if (cmd.cmd === 'paint' && cmd.tile === 'water') return playEffect(m, 'water', 0.75, pan)
    // Keep a recognizable family sound while giving each material its own attack.
    const material =
      cmd.cmd === 'plant' || cmd.cmd === 'place_building'
        ? cmd.kind
        : cmd.cmd === 'paint'
          ? cmd.tile
          : cmd.cmd === 'paint_biome'
            ? cmd.biome
            : undefined
    if (material) {
      let seed = 0
      for (const ch of material) seed = (seed * 31 + ch.charCodeAt(0)) % 4093
      m.burst('effects', 430 + seed, 0.24, 0.09 + (seed % 11) * 0.008, 0, pan)
    }
    if (cmd.cmd === 'place_building' || cmd.cmd === 'road') {
      m.burst('effects', 570, 0.44, 0.19, 0, pan)
      m.tone('effects', cmd.cmd === 'road' ? 190 : 395, 0.15, 0.23, 0, 118, pan)
      if (cmd.cmd !== 'road') m.burst('effects', 1220, 0.31, 0.16, 0.14, pan)
      return
    }
    // Add a material or motion accent when tools share an animation.
    switch (cmd.cmd) {
      case 'drought':
        detail(m, cmd.active ? 'drought' : 'river', { volume: 0.9, pan })
        break
      case 'weather':
        if (cmd.kind === 'monsoon') m.sweep(240, 1100, 0.43, 1.85, 0.32, 0, pan)
        if (cmd.kind === 'cold_snap') playEffect(m, 'frost', 0.55, pan)
        break
      case 'demolish':
        impact(m, 0.38, pan, 0.08)
        break
      case 'shape_land':
        m.sweep(130, 680, 0.53, 0.39, 0.2, 0, pan)
        break
      case 'wildfire':
        m.sweep(420, 2400, 0.65, 1.1, 0.37, 0, pan)
        break
      case 'flood':
        m.sweep(150, 820, 0.82, 1.64, 0.45, 0, pan)
        break
      case 'spring':
        m.tone('effects', 420, 0.12, 0.26, 0.12, 1320, pan)
        break
      case 'blizzard':
        m.sweep(350, 1800, 0.49, 1.9, 0.7, 0, pan)
        break
      case 'curse':
        m.tone('effects', 294, 0.15, 0.84, 0, 73, pan)
        break
      case 'outbreak':
        m.sweep(210, 830, 0.42, 0.88, 0.33, 0, pan)
        break
      case 'frenzy':
        m.burst('effects', 320, 0.85, 0.27, 0.14, pan)
        break
      case 'harvest':
        m.burst('effects', 3600, 0.41, 0.22, 0.1, pan)
        break
      case 'paint_biome':
        m.sweep(700, 2800, 0.31, 0.26, 0.08, 0, pan)
        break
    }
    playEffect(m, fx.kind, 1, pan)
  }
}
