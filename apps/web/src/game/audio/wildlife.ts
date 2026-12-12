import type { AnimalState, WorldState } from '../../shared/types'
import type { Mixer } from './mixer'
import { position, type Camera } from './position'
import { TILE } from '../model/palette'

// Vocal contour, pulse length and repetition count. A lower, quieter second
// component adds chest resonance to mammal calls.
const voices = {
  dog: [320, 165, 0.19, 2],
  wolf: [365, 520, 1.4, 1],
  cat: [720, 385, 0.49, 1],
  cow: [145, 99, 1.2, 1],
  sheep: [310, 215, 0.42, 2],
  goat: [410, 275, 0.3, 2],
  horse: [650, 280, 0.7, 1],
  zebra: [540, 330, 0.22, 3],
  fox: [970, 610, 0.21, 2],
  deer: [475, 375, 0.32, 1],
  boar: [162, 97, 0.18, 2],
  rabbit: [2400, 1680, 0.065, 1],
  chicken: [605, 370, 0.14, 3],
  duck: [480, 310, 0.18, 2],
  owl: [410, 365, 0.37, 2],
  bird: [2140, 3340, 0.15, 3],
  eagle: [2010, 1050, 0.53, 1],
  frog: [245, 115, 0.19, 2],
  monkey: [550, 930, 0.22, 3],
  penguin: [720, 475, 0.28, 2],
  whale: [230, 106, 1.64, 1],
  camel: [214, 117, 0.49, 1],
  elephant: [440, 770, 0.78, 1],
  kangaroo: [162, 115, 0.16, 2],
  lion: [135, 65, 0.99, 1],
  bear: [120, 79, 0.8, 1],
  polar_bear: [105, 66, 0.85, 1],
  crocodile: [85, 55, 0.59, 2],
  zombie: [146, 75, 0.74, 1],
  demon: [98, 49, 0.74, 2],
  dragon: [108, 51, 1.36, 1],
  alien: [1230, 450, 0.14, 4],
  ufo: [390, 1510, 1.1, 1],
  fish: [490, 1210, 0.14, 2],
  bee: [182, 212, 0.53, 1],
  snake: [5200, 2600, 0.53, 1],
} satisfies Record<AnimalState['kind'], number[]>

export function animalVoice(m: Mixer, kind: string, gain: number, pan: number) {
  if (!Object.hasOwn(voices, kind)) return false
  const [from, to, length, count] = voices[kind as keyof typeof voices]
  if (kind === 'snake' || kind === 'fish') m.sweep(from, to, 0.21 * gain, length, 0.04, 0, pan)
  if (kind === 'snake') return true
  for (let i = 0; i < count; i++) {
    const delay = i * (length + 0.055)
    const pitch = from * (1 + 0.055 * Math.sin(i * 4))
    const v = gain * (from > 1000 ? 0.047 : 0.116)
    m.tone('effects', pitch, v, length, delay, to, pan)
    if (from < 1000 && kind !== 'fish') {
      m.tone('effects', pitch * 2.02, v * 0.46, length * 0.83, delay, to * 2, pan)
      if (from < 350) m.burst('effects', from * 3, gain * 0.29, length, delay, pan)
    }
  }
  return true
}

export function nearbyAnimal(m: Mixer, world: WorldState, camera: Camera) {
  const animals = world.viewport_animals?.length ? world.viewport_animals : world.animals
  if (!animals?.length) return
  const start = Math.floor(Math.random() * animals.length)
  for (let i = 0; i < animals.length; i++) {
    const animal = animals[(i + start) % animals.length]
    if (animal.away || animal.sleeping || animal.kind === 'rabbit') continue
    const x = animal.x - (world.grid.origin_x ?? 0) + 0.5
    if (Math.abs(x - camera.x / TILE) > 16) continue
    const y = animal.y - (world.grid.origin_y ?? 0) + 0.5
    const { volume, pan } = position(camera, x, y)
    if (volume < 0.22) continue
    if (animalVoice(m, animal.kind, 0.65 * volume, pan)) return
  }
}
