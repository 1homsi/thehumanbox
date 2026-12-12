import type { Mixer } from './mixer'
import type { position } from './position'

// Each syllable has a falling or rising fundamental, a quieter harmonic and breath.
const voices = {
  laugh: [330, 405, 345],
  cry: [490, 365],
  argue: [183, 260, 170, 320],
  cheer: [290, 355, 425],
  panic: [470, 630, 385],
  love: [265, 310],
  teach: [208, 246, 196],
  market: [214, 284, 256, 192],
} as const
const chimes = {
  pray: [330, 494],
  idea: [660, 988, 1568],
  invent: [523, 659, 784, 1047],
  treaty: [392, 494, 587, 784],
  gift: [1175, 1568],
  trade: [1660, 2217],
  finish: [440, 554, 659],
  signal: [740, 988],
  alarm: [740, 554, 740],
  dawn: [392, 523, 659],
  dusk: [494, 370, 294],
  season: [523, 784, 1047, 988],
  strategy_complete: [659, 784, 988],
  strategy_failed: [392, 311, 196],
  strategy_redirected: [392, 330, 494],
} as const
export type Detail =
  | keyof typeof voices
  | keyof typeof chimes
  | 'cough'
  | 'sleep'
  | 'door'
  | 'run'
  | 'swim'
  | 'tree'
  | 'leaves'
  | 'river'
  | 'spread'
  | 'collapse'
  | 'debris'
  | 'paws'
  | 'feed'
  | 'hunt'
  | 'clash'
  | 'wings'
  | 'festival'
  | 'revolt'
  | 'workshop'
  | 'build'
  | 'repair'
  | 'boat'
  | 'train'
  | 'cart'
  | 'car'
  | 'plane'
  | 'truck'
  | 'drought'
  | 'weather'
  | 'outbreak'
  | 'challenge'
  | 'fire'
type Local = ReturnType<typeof position>
export function detail(m: Mixer, key: Detail, { volume: v, pan: p }: Local, direction = 1) {
  const pitch = 0.94 + Math.random() * 0.12
  const tone = (a: number, b: number, length: number, delay = 0, g = 0.1) =>
    m.tone('effects', a * pitch, v * g, length, delay, b * pitch, p)
  const hit = (f: number, d: number, at = 0, g = 0.35) => m.burst('effects', f * pitch, g * v, d, at, p)
  const air = (a: number, b: number, d: number, g = 0.37, at = 0, travel = 0) =>
    m.sweep(a, b, v * g, d, d * 0.3, at, p, Math.max(-1, Math.min(1, p + direction * travel)))
  if (Object.hasOwn(voices, key)) {
    const slow = key === 'cry',
      up = key === 'cheer' || key === 'love'
    voices[key as keyof typeof voices].forEach((hz, i) => {
      const at = i * (slow ? 0.42 : 0.145),
        len = slow ? 0.52 : 0.17,
        end = hz * (up ? 1.35 : slow ? 0.52 : 0.76)
      tone(hz, end, len, at, 0.092)
      tone(hz * 2, end * 2, len * 0.9, at, 0.048)
      hit(hz * 3, len, at, 0.15)
    })
    return
  }
  if (Object.hasOwn(chimes, key)) {
    chimes[key as keyof typeof chimes].forEach((hz, i) =>
      m.tone('effects', hz, 0.09 * v, 0.56, i * 0.115, hz, p),
    )
    return
  }
  switch (key) {
    case 'outbreak':
    case 'cough':
      hit(640, 0.18)
      hit(1540, 0.14, 0.045)
      hit(880, 0.21, 0.23)
      tone(160, 85, 0.14)
      break
    case 'sleep':
      air(260, 520, 1.2, 0.18)
      air(510, 250, 0.86, 0.115, 1.24)
      tone(109, 121, 0.86, 0.13, 0.047)
      break
    case 'door':
      tone(410, 635, 0.28, 0, 0.053)
      hit(530, 0.24, 0.24)
      tone(172, 72, 0.19, 0.25)
      break
    case 'run':
      for (const at of [0, 0.15]) {
        hit(1350, 0.095, at)
        tone(205, 79, 0.09, at)
      }
      break
    case 'swim':
      air(800, 2800, 0.4)
      tone(350, 860, 0.18, 0.12)
      hit(1300, 0.23, 0.26)
      break
    case 'tree':
      tone(540, 105, 0.77)
      air(2850, 280, 0.91, 0.46)
      hit(138, 0.69, 0.65, 1.15)
      hit(2200, 0.39, 0.71)
      break
    case 'leaves':
      air(2200, 4800, 0.84, 0.13)
      air(3800, 1850, 0.66, 0.12, 0.39)
      break
    case 'river':
      air(440, 1100, 1.65, 0.21)
      for (let i = 0; i < 4; i++) tone(400 + Math.random() * 300, 1050, 0.09, i * 0.24, 0.031)
      break
    case 'spread':
    case 'fire':
      air(275, 2200, 0.65, 0.49)
      hit(3100, 0.11, 0.15)
      hit(1600, 0.08, 0.36)
      break
    case 'collapse':
      air(290, 61, 1.54, 1.21)
      tone(145, 36, 0.91, 0, 0.22)
      hit(410, 0.6, 0.3, 0.8)
      detail(m, 'debris', { volume: v, pan: p })
      break
    case 'debris':
      for (let i = 0; i < 5; i++) hit(430 + Math.random() * 1550, 0.18, i * 0.094, 0.48 - i * 0.05)
      break
    case 'paws':
      for (const at of [0, 0.093, 0.27, 0.365]) hit(850, 0.083, at, 0.26)
      break
    case 'feed':
      hit(2800, 0.13)
      hit(1850, 0.15, 0.17)
      tone(178, 98, 0.11, 0.18, 0.065)
      break
    case 'hunt':
      air(250, 115, 0.57, 0.64)
      tone(162, 74, 0.49)
      break
    case 'clash':
      hit(710, 0.17)
      tone(490, 142, 0.32, 0.04)
      hit(2700, 0.22, 0.15)
      break
    case 'wings':
      for (let i = 0; i < 3; i++) air(1600, 510, 0.14, 0.24, i * 0.165)
      break
    case 'festival':
    case 'revolt':
    case 'challenge':
      for (const t of [0, 0.27, 0.41, 0.67]) tone(key === 'festival' ? 196 : 119, 54, 0.21, t, 0.18)
      if (key !== 'challenge') detail(m, key === 'festival' ? 'cheer' : 'argue', { volume: v * 0.74, pan: p })
      break
    case 'workshop':
    case 'build':
    case 'repair':
      for (const at of [0, 0.24]) {
        hit(1650, 0.12, at)
        tone(
          key === 'workshop' ? 1380 : key === 'build' ? 320 : 730,
          key === 'workshop' ? 1270 : 180,
          0.28,
          at,
        )
      }
      break
    case 'boat':
      air(510, 1900, 0.89, 0.3)
      hit(710, 0.44, 0.25)
      tone(360, 810, 0.12, 0.38, 0.065)
      break
    case 'train':
      for (const at of [0, 0.11, 0.42, 0.53]) {
        hit(1850, 0.13, at)
        tone(194, 102, 0.15, at)
      }
      air(145, 410, 1, 0.55, 0, 0.3)
      break
    case 'cart':
      hit(310, 0.22)
      hit(590, 0.17, 0.27)
      tone(560, 425, 0.22, 0.12, 0.05)
      break
    case 'plane':
      air(440, 130, 2.4, 0.78, 0, 0.82)
      air(1800, 600, 2, 0.25, 0.12, 0.7)
      tone(183, 95, 2, 0.22, 0.09)
      break
    case 'truck':
    case 'car':
      air(670, 210, 0.99, 0.46, 0, 0.56)
      tone(key === 'car' ? 198 : 117, 73, 0.88, 0.06)
      break
    case 'drought':
      air(1800, 400, 1.3, 0.19)
      break
    case 'weather':
      air(510, 1290, 0.94, 0.2)
      break
  }
}
