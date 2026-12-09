import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const BLACK: Tones = ['#17171b', '#0f0f12', '#08080a']
const STITCH = ['#1f1f26', '#22201c', '#1c2220', '#241c22', '#1e1e1e', '#20202a']
const COAT: Tones = ['#2c3040', '#22252f', '#181a22']
const BRASS = '#d8a840'
const LAMP: Pair = ['#ffe070', '#f0a830']
const ARMOUR: Tones = ['#232a4a', '#161c34', '#0c1022']
const COLD = '#bfefff'
const FROST = '#7ac8e8'
const PILGRIM: Tones = ['#c4bcae', '#a49c8e', '#827a6e']
const HOLLOW = '#050407'
const DUSK = ['#c8a0d8', '#a0b8d8', '#d8c0a0', '#a8d0b8', '#d8a8b0', '#b8b8b8']
const NULL: Tones = ['#27252f', '#1d1b23', '#131117']
const CUFFS = ['#ff4fa0', '#ffb020', '#40e0a0', '#40a0ff', '#e8ff40', '#ff6040']
const TORN: Pair = ['#1b1a1f', '#111013']
const PALE: Tones = ['#e2ded6', '#c8c4bc', '#a6a29a']

const starless: Make = (w) => {
  const seam = STITCH[w.appearance]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, _r, waist) => {
      if (x === 0 && !waist) return seam
      if (waist) return BLACK[2]
      return x < 0 ? BLACK[0] : BLACK[1]
    },
    arm: (side) => (side < 0 ? BLACK[1] : BLACK[2]),
    hand: () => BLACK[2],
    hem,
    skirt: (x) => (x === 0 ? seam : x < 0 ? BLACK[0] : BLACK[1]),
    leg: (x) => (x < 0 ? BLACK[1] : BLACK[2]),
    shoe: '#050506',
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: [BLACK[0], BLACK[2]] }
        : { kind: 'mask', c: [BLACK[1], BLACK[2]] },
    stick: BLACK[1],
    wrap: ['#121216', '#1e1e26'],
  }
}

const lanternKeepers: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const lampSide = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (x === 0 && r % 2 === 1 && !waist) return BRASS
      if (waist) return COAT[2]
      return x < 0 ? COAT[0] : x === 0 ? COAT[1] : COAT[2]
    },
    arm: (side) => (side < 0 ? COAT[1] : COAT[2]),
    hand: (side) => (side === lampSide ? LAMP[0] : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 && x === 0 ? BRASS : x < 0 ? COAT[0] : COAT[1]),
    leg: (x) => (x < 0 ? '#1e2028' : '#14161c'),
    shoe: '#0e0f14',
    head: w.small
      ? { kind: 'band', c: COAT[1], gem: LAMP[1] }
      : { kind: 'hat', c: [COAT[1], COAT[2]], plume: LAMP[1] },
    stick: LAMP[1],
    wrap: ['#2a2e3e', LAMP[0]],
  }
}

const voidTyrants: Make = (w) => ({
  chest: (x, r, waist) => {
    if (r === 0 && Math.abs(x) === 2) return FROST
    if (waist) return x === 0 ? COLD : ARMOUR[2]
    if (r === 1 && x === 0) return FROST
    return x < 0 ? ARMOUR[0] : x === 0 ? ARMOUR[1] : ARMOUR[2]
  },
  arm: (side, r) => (r === 1 ? FROST : side < 0 ? ARMOUR[1] : ARMOUR[2]),
  hand: () => ARMOUR[2],
  hem: 0,
  skirt: (x) => (x < 0 ? ARMOUR[1] : ARMOUR[2]),
  leg: (x, r) => (r === 1 ? ARMOUR[0] : x < 0 ? ARMOUR[1] : ARMOUR[2]),
  shoe: '#06080f',
  head:
    w.appearance % 2 === 0 || w.small
      ? { kind: 'halo', c: w.appearance % 3 === 0 ? COLD : FROST }
      : { kind: 'crest', shell: [ARMOUR[0], ARMOUR[2]], c: COLD },
  stick: FROST,
  wrap: [ARMOUR[1], COLD],
})

const hollowPilgrims: Make = (w) => {
  const hem = w.small ? 1 : 3
  const mark = DUSK[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 0) return mark
      if (r === 0) return PILGRIM[0]
      if (waist) return PILGRIM[2]
      return x < 0 ? PILGRIM[0] : PILGRIM[1]
    },
    arm: (side) => (side < 0 ? PILGRIM[1] : PILGRIM[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? PILGRIM[2] : x < 0 ? PILGRIM[0] : PILGRIM[1]),
    leg: (x) => (x < 0 ? '#5e5850' : '#4a4640'),
    shoe: '#2e2a24',
    head: w.small ? { kind: 'hood', c: [PILGRIM[0], PILGRIM[2]] } : { kind: 'visor', c: HOLLOW },
    stick: '#8a8274',
    wrap: [PILGRIM[0], HOLLOW],
  }
}

const nullTraders: Make = (w) => {
  const cuff = CUFFS[w.appearance]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, _r, waist) => {
      if (waist) return NULL[2]
      return x < 0 ? NULL[0] : x === 0 ? NULL[1] : NULL[2]
    },
    arm: (side, r) => (r >= 2 ? cuff : side < 0 ? NULL[1] : NULL[2]),
    hand: () => cuff,
    hem,
    skirt: (x) => (x < 0 ? NULL[0] : NULL[1]),
    leg: (x) => (x < 0 ? NULL[1] : NULL[2]),
    shoe: '#0a090c',
    head: { kind: 'hood', c: [NULL[0], NULL[2]] },
    stick: cuff,
    wrap: [NULL[1], cuff],
  }
}

const devoured: Make = (w) => {
  const hem = w.small ? 0 : 1
  const tear = w.appearance % 4
  return {
    chest: (x, r, waist) => {
      if (x + 2 === tear && (r === 1 || r === 2)) return PALE[1]
      if (waist) return TORN[1]
      return x < 0 ? TORN[0] : TORN[1]
    },
    arm: (side, r) => (r === 1 ? TORN[0] : side < 0 ? PALE[0] : PALE[1]),
    hand: (side) => (side < 0 ? PALE[0] : PALE[1]),
    hem,
    skirt: (x) => ((x & 1) === 0 ? TORN[1] : PALE[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? PALE[x < 0 ? 1 : 2] : TORN[1]),
    shoe: PALE[2],
    head: w.appearance >= 4 ? { kind: 'hood', c: [TORN[0], TORN[1]] } : undefined,
    stick: '#3a3836',
    wrap: ['#161618', PALE[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  starless,
  lantern_keepers: lanternKeepers,
  void_tyrants: voidTyrants,
  hollow_pilgrims: hollowPilgrims,
  null_traders: nullTraders,
  devoured,
}
