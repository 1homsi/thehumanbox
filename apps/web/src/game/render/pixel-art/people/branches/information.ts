import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const HOODIES: readonly Tones[] = [
  ['#a4a6ac', '#8a8c92', '#6a6c72'],
  ['#4c5a7c', '#3a4664', '#2a3348'],
  ['#9a4a52', '#7c3840', '#5a282e'],
  ['#5a7a56', '#466042', '#344830'],
  ['#4a4a50', '#38383e', '#28282c'],
  ['#d8884a', '#b86c34', '#8a5026'],
]
const LANYARD = '#3a6ad0'
const BADGE = '#f4f4f4'
const JEANS: Pair = ['#5a7aa8', '#465f86']
const SNEAKER = '#e8e8e8'

const JACKET: Tones = ['#8a8676', '#6e6a5c', '#524f44']
const SCANNER = '#6ff0e0'
const PLAIN_LEGS: Pair = ['#4a4c52', '#3a3c42']

const PRESSED: Pair = ['#f4f2ea', '#dcd8cc']
const POLOS: readonly Tones[] = [
  ['#f4c8d4', '#e4a8b8', '#bc8494'],
  ['#c4e4f0', '#a0cce0', '#7aa6ba'],
  ['#f4e4b0', '#e4cc88', '#bca464'],
  ['#c8ecd0', '#a4d4b0', '#7eac8a'],
  ['#dcd0f4', '#c0b0e4', '#988abc'],
  ['#f8d4b8', '#ecb490', '#c08c6c'],
]
const LOAFER = '#8a5a3a'
const POLO_BELT = '#b08a5a'

const SLOGAN_SHIRTS: readonly Tones[] = [
  ['#f0e040', '#d0c020', '#a09018'],
  ['#40d0f0', '#20b0d0', '#1888a0'],
  ['#f060a0', '#d04080', '#a03060'],
  ['#f0f0f0', '#d0d0d4', '#a0a0a8'],
  ['#80f060', '#60d040', '#48a030'],
  ['#f08040', '#d06020', '#a04818'],
]
const VISORS = ['#e050d0', '#40e8f0'] as const
const SLOGAN_LEGS: Pair = ['#3a3a48', '#2c2c38']

const CANVAS: Tones = ['#a8987a', '#8a7c60', '#6a5e48']
const FLANNEL: Pair = ['#a85a4a', '#7a3e34']
const BEANIE: Pair = ['#5a6a7a', '#44525e']
const FADED_DENIM: Pair = ['#7a8a9a', '#5e6c7a']
const WORK_BOOT = '#5a4030'

const FLEECE: Tones = ['#3a3c42', '#2c2e33', '#1f2024']
const ZIP = '#6a6c72'
const CARD = '#f0f4f8'
const CARD_STRIPE = '#4a8ae0'

const PYJAMAS: readonly Pair[] = [
  ['#9ab8e0', '#e8eef8'],
  ['#e0a0b8', '#f8e8ee'],
  ['#a0d8b8', '#e8f8ee'],
]
const SLIPPER = '#c89a7a'
const SURGICAL: Pair = ['#d8e4ee', '#b4c4d2']
const HEADSET = '#2a2a30'
const MIC = '#60e0a0'

const garageAge: Make = (w) => {
  const hood = HOODIES[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (x === 0 && r >= 1 && r <= 2) return LANYARD
      if (x === 0 && r === 3) return BADGE
      if (r === 0) return x === 0 ? hood[2] : x < 0 ? hood[1] : hood[2]
      if (waist) return Math.abs(x) <= 1 ? hood[2] : hood[1]
      return x < 0 ? hood[0] : hood[1]
    },
    arm: (side) => (side < 0 ? hood[1] : hood[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? JEANS[0] : JEANS[1]),
    leg: (x) => (x < 0 ? JEANS[0] : JEANS[1]),
    shoe: SNEAKER,
    head: w.appearance % 3 === 0 ? { kind: 'hood', c: [hood[0], hood[1]] } : undefined,
    wrap: [HOODIES[0][1], LANYARD],
  }
}

const watchedCities: Make = (w) => ({
  chest: (x, r, waist) => {
    if (r === 0 && x === 1) return SCANNER
    if (r === 0) return JACKET[2]
    if (x === 0) return waist ? JACKET[2] : JACKET[1]
    return x < 0 ? JACKET[0] : JACKET[1]
  },
  arm: (side) => (side < 0 ? JACKET[1] : JACKET[2]),
  hem: w.female && !w.small ? 1 : 0,
  skirt: (x) => (x < 0 ? JACKET[1] : JACKET[2]),
  leg: (x) => (x < 0 ? PLAIN_LEGS[0] : PLAIN_LEGS[1]),
  shoe: '#2a2a2e',
  wrap: [JACKET[0], SCANNER],
})

const gatedTowers: Make = (w) => {
  const polo = POLOS[w.appearance]
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === -1 || x === 1 ? PRESSED[0] : x === 0 ? polo[2] : x < 0 ? polo[0] : polo[1]
      if (waist) return POLO_BELT
      return x < 0 ? polo[0] : polo[1]
    },
    arm: (side, r) => (r === 1 ? (side < 0 ? polo[1] : polo[2]) : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x) => (x < 0 ? PRESSED[0] : PRESSED[1]),
    leg: (x) => (hem ? (x < 0 ? w.skin[0] : w.skin[1]) : x < 0 ? PRESSED[0] : PRESSED[1]),
    shoe: LOAFER,
    head: w.appearance % 3 === 2 && !w.small ? { kind: 'cap', c: PRESSED } : undefined,
    wrap: [PRESSED[0], '#e9b8c8'],
  }
}

const feedCults: Make = (w) => {
  const shirt = SLOGAN_SHIRTS[w.appearance]
  const ink = w.appearance === 3 ? '#202020' : '#ffffff'
  return {
    chest: (x, r, waist) => {
      if (waist) return x < 0 ? shirt[1] : shirt[2]
      if ((r === 1 || r === 2) && (x + r) % 2 === 0) return ink
      return x < 0 ? shirt[0] : shirt[1]
    },
    arm: (side, r) => (r === 1 ? shirt[1] : side < 0 ? w.skin[0] : w.skin[1]),
    hem: 0,
    skirt: (x) => (x < 0 ? SLOGAN_LEGS[0] : SLOGAN_LEGS[1]),
    leg: (x) => (x < 0 ? SLOGAN_LEGS[0] : SLOGAN_LEGS[1]),
    shoe: '#f0f0f0',
    head: w.small ? { kind: 'dot', c: VISORS[0] } : { kind: 'visor', c: VISORS[w.appearance % 2] },
    wrap: ['#f0e040', VISORS[0]],
  }
}

const rustBelt: Make = (w) => ({
  chest: (x, r, waist) => {
    if (Math.abs(x) <= 1 && !(waist && x !== 0)) return (x + r) & 1 ? FLANNEL[1] : FLANNEL[0]
    return x < 0 ? CANVAS[0] : CANVAS[1]
  },
  arm: (side, r) => (r >= 3 ? FLANNEL[0] : side < 0 ? CANVAS[1] : CANVAS[2]),
  hem: w.small ? 0 : 1,
  skirt: (x) => (Math.abs(x) <= 1 ? FADED_DENIM[x < 0 ? 0 : 1] : x < 0 ? CANVAS[1] : CANVAS[2]),
  leg: (x) => (x < 0 ? FADED_DENIM[0] : FADED_DENIM[1]),
  shoe: WORK_BOOT,
  head: w.appearance % 2 === 0 ? { kind: 'cap', c: BEANIE } : undefined,
  wrap: [CANVAS[0], FLANNEL[0]],
})

const serverFarms: Make = (w) => ({
  chest: (x, r, waist) => {
    if (x === 0 && !waist) return ZIP
    if (x === 1 && r === 2) return CARD
    if (x === 1 && r === 3) return CARD_STRIPE
    if (r === 0) return FLEECE[1]
    return x < 0 ? FLEECE[0] : FLEECE[1]
  },
  arm: (side) => (side < 0 ? FLEECE[1] : FLEECE[2]),
  hem: w.female && !w.small ? 2 : 0,
  skirt: (x) => (x < 0 ? FLEECE[1] : FLEECE[2]),
  leg: (x) => (x < 0 ? '#2a2b30' : '#1e1f22'),
  shoe: '#4a4a4e',
  wrap: [FLEECE[1], CARD_STRIPE],
})

const theLonely: Make = (w) => {
  const [stripe, ground] = PYJAMAS[w.appearance % 3]
  const band = (r: number) => (r % 2 ? stripe : ground)
  return {
    chest: (x, r) => (x === 0 && r === 0 ? stripe : band(r)),
    arm: (_side, r) => band(r + 1),
    hem: 0,
    skirt: (_x, r) => band(r),
    leg: (_x, r) => band(r),
    shoe: SLIPPER,
    head: w.small
      ? { kind: 'band', c: HEADSET, gem: MIC }
      : w.appearance % 2 === 0
        ? { kind: 'mask', c: SURGICAL }
        : { kind: 'band', c: HEADSET, gem: MIC },
    wrap: [PYJAMAS[0][1], PYJAMAS[0][0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  garage_age: garageAge,
  watched_cities: watchedCities,
  gated_towers: gatedTowers,
  feed_cults: feedCults,
  rust_belt: rustBelt,
  server_farms: serverFarms,
  the_lonely: theLonely,
}
