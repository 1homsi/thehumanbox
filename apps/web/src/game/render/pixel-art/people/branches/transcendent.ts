import { mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const SUN: Tones = ['#ffe680', '#f0c040', '#c8922a']
const ROBE_WHITE: Tones = ['#ffffff', '#f2f0ea', '#d6d2c6']
const HALO_WHITE = '#fffbe6'
const SASHES = ['#f0c040', '#f4a840', '#e8d060', '#f0b060', '#ffd878', '#e0b050'] as const

const SHIFT: readonly Tones[] = [
  ['#a8a8a4', '#90908c', '#727270'],
  ['#b0aca6', '#96928c', '#78746e'],
  ['#a2a6aa', '#8a8e92', '#6e7276'],
]

const NIGHT_ROBE: Tones = ['#3a3050', '#2a2240', '#1c162c']
const MASK_GOLD: Pair = ['#ffd860', '#d0a030']
const KEY = '#f0c850'
const KEY_SHADE = '#b08a28'

const FADE = ['#2e2538', '#4c4258', '#6e6678', '#9a94a2', '#c4c0c8', '#e2e0e4'] as const
const FADE_TINT = ['#40304a', '#2e3448', '#3a3a30', '#48302e', '#2e4040', '#3c2e48'] as const

const SHELL: Tones = ['#fff6c8', '#f6dc80', '#d8b450']
const HOLLOW = '#1a1422'
const HOLLOW_GLOW = ['#fff0a0', '#ffe0c0', '#e8f4ff', '#fff8e0', '#f0e8ff', '#e8ffe8'] as const

const WOOL: readonly Tones[] = [
  ['#8a6440', '#6e4e30', '#523822'],
  ['#7a5a3c', '#60462c', '#46321e'],
  ['#966e48', '#785636', '#5a3e26'],
]
const BOOT: Pair = ['#3a2a1c', '#2a1e14']
const STITCH = '#b89a70'

const ascended: Make = (w) => {
  const sash = SASHES[w.appearance]
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return SUN[1]
      if (x === r - 2 || x === r - 1) return sash
      return x < 0 ? ROBE_WHITE[0] : x === 0 ? ROBE_WHITE[1] : ROBE_WHITE[2]
    },
    arm: (side, r) => (r === 1 ? HALO_WHITE : side < 0 ? SUN[0] : SUN[1]),
    hand: () => HALO_WHITE,
    hem,
    skirt: (x, r) => (r === last ? SUN[0] : x < 0 ? ROBE_WHITE[1] : ROBE_WHITE[2]),
    leg: (_x, _r, fromFoot) => (fromFoot <= 1 ? SUN[0] : HALO_WHITE),
    shoe: SUN[0],
    head: { kind: 'halo', c: HALO_WHITE },
    stick: null,
    wrap: ['#fffffe', '#f0c041'],
  }
}

const theAbandoned: Make = (w) => {
  const s = SHIFT[w.appearance % 3]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x === 0) return w.skin[1]
      if (waist) return s[1]
      return x < 0 ? s[0] : x > 0 ? s[2] : s[1]
    },
    arm: (side) => (side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r > 0 && wrap(x + w.appearance, 3) === 0 ? s[2] : x < 0 ? s[0] : s[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    stick: '#8a8680',
    wrap: ['#a8a8a5', '#727271'],
  }
}

const gatekeepers: Make = (w) => {
  const keys = 1 + (w.appearance % 3)
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? KEY : MASK_GOLD[1]
      if (x === 0 && r >= 1 && r <= keys) return r === keys ? KEY : KEY_SHADE
      return x < 0 ? NIGHT_ROBE[0] : NIGHT_ROBE[1]
    },
    arm: (side) => (side < 0 ? NIGHT_ROBE[1] : NIGHT_ROBE[2]),
    hand: (side) => (side > 0 ? KEY : w.appearance % 2 ? KEY_SHADE : undefined),
    hem,
    skirt: (x, r) => (r === last ? MASK_GOLD[1] : x < 0 ? NIGHT_ROBE[1] : NIGHT_ROBE[2]),
    leg: (x) => (x < 0 ? NIGHT_ROBE[1] : NIGHT_ROBE[2]),
    shoe: MASK_GOLD[1],
    head: { kind: 'mask', c: MASK_GOLD },
    stick: KEY,
    wrap: ['#2a2241', '#ffd861'],
  }
}

const lightEaters: Make = (w) => {
  const tint = FADE_TINT[w.appearance]
  const tone = (k: number) => mix(FADE[Math.min(FADE.length - 1, k)], tint, 0.25)
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r) => tone(Math.max(0, r - (x < 0 ? 1 : 0))),
    arm: (_side, r) => tone(r),
    hem,
    skirt: (x, r) => tone(w.rows - 1 + r + (x > 0 ? 1 : 0)),
    leg: (_x, r) => tone(w.rows + r),
    shoe: FADE[5],
    head: { kind: 'hood', c: [FADE[0], tint] },
    stick: FADE[3],
    wrap: ['#2e2539', '#c4c0c9'],
  }
}

const hollowSaints: Make = (w) => {
  const glow = HOLLOW_GLOW[w.appearance]
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (x === 0 && !waist) return r === 0 ? glow : HOLLOW
      if (waist) return SHELL[1]
      return x < 0 ? SHELL[0] : SHELL[x === 2 ? 2 : 1]
    },
    arm: (side) => (side < 0 ? SHELL[1] : SHELL[2]),
    hand: () => glow,
    hem,
    skirt: (x, r) => (x === 0 && r < last ? HOLLOW : r === last ? glow : x < 0 ? SHELL[0] : SHELL[2]),
    leg: () => HOLLOW,
    shoe: SHELL[2],
    head: { kind: 'dome', shell: SHELL, visor: [glow, HOLLOW] },
    stick: SHELL[1],
    wrap: ['#fff6c9', '#1a1423'],
  }
}

const earthbound: Make = (w) => {
  const wool = WOOL[w.appearance % 3]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  const knit = (x: number, r: number) => (wrap(x + r, 2) === 0 ? wool[0] : wool[1])
  return {
    chest: (x, r, waist) => {
      if (waist) return BOOT[0]
      if (r === 0) return wool[2]
      if (x === 0 && r === 2 && w.appearance >= 3) return STITCH
      return x === 2 ? wool[2] : knit(x, r)
    },
    arm: (side, r) => (r % 2 ? wool[2] : side < 0 ? wool[0] : wool[1]),
    hem,
    skirt: (x, r) => (r === last ? wool[2] : knit(x, r)),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? BOOT[x < 0 ? 0 : 1] : x < 0 ? '#5a4a3a' : '#4a3c2e'),
    shoe: BOOT[1],
    head: w.appearance % 2 === 0 ? { kind: 'cap', c: [wool[0], wool[2]] } : undefined,
    wrap: ['#8a6441', '#3a2a1d'],
  }
}

export const OUTFITS: Record<string, Make> = {
  ascended,
  the_abandoned: theAbandoned,
  gatekeepers,
  light_eaters: lightEaters,
  hollow_saints: hollowSaints,
  earthbound,
}
