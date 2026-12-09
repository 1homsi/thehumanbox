import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const GRIME: Tones = ['#a8a08a', '#8c846e', '#6c6452']
const SMOCK_STAIN = '#4e3c2a'
const OILY: Pair = ['#5a4c3c', '#463a2c']
const CRACKED = '#7e9488'

const HIDE: Tones = ['#c48a52', '#9e6c3a', '#704c28']
const RIVET = '#f0cc5a'
const WORK_SHIRT: Pair = ['#4a7a76', '#365c58']
const BUILDER_CAP: Pair = ['#8a5a30', '#6a4222']
const TROUSER: Pair = ['#5a5248', '#443e36']

const CLAY_SMOCK: Tones = ['#bcb8b0', '#9e9a92', '#7a766e']
const SEAL = '#b63a2c'
const CLAY_CAP: Pair = ['#aaa69e', '#8a867e']

const PAINT = ['#e63a3a', '#2a5ce8', '#2eae4e', '#f2c42a', '#e8702a', '#8a4ad2'] as const
const PAINT_WHITE = '#fafaf4'
const VARNISH = '#1c1a2c'
const DOLL_BLUE: Pair = ['#2a3e8a', '#1e2e6e']

const SHEET: Pair = ['#f2f0ea', '#e2e0da']
const PENCIL = '#8c8c94'
const RUBBED = '#cac8c2'

const BLUEPRINT: Tones = ['#3c68b4', '#2c5096', '#1f3c78']
const GRID = '#6e96d8'
const GOLD_RULE = '#f2ca4c'

const flawedMakers: Make = (w) => {
  const hem = w.small ? 0 : 2
  const last = lastOf(w, hem)
  const stain = (x: number, r: number) => wrap(x * 3 + r * 2 + w.appearance, 7) === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return OILY[0]
      if (r === 0) return x === 0 ? w.skin[1] : GRIME[2]
      if (x >= -1 && x <= 1) return stain(x, r) ? SMOCK_STAIN : x < 0 ? GRIME[0] : GRIME[1]
      return x < 0 ? OILY[0] : OILY[1]
    },
    arm: (side, r) => (r === 1 ? GRIME[2] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) =>
      x < -1 || x > 1 ? OILY[1] : r === last ? SMOCK_STAIN : stain(x, r + 5) ? SMOCK_STAIN : GRIME[1],
    leg: (x) => (x < 0 ? OILY[0] : OILY[1]),
    shoe: '#2e2620',
    head: { kind: 'visor', c: CRACKED },
    stick: '#6a5a46',
    wrap: ['#a8a08b', '#4e3c2b'],
  }
}

const masterBuilders: Make = (w) => {
  const hem = w.small ? 0 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if ((r === 1 && x === 0) || (r === 2 && (x === -1 || x === 1))) return RIVET
      if (r === 3 && w.appearance >= 3 && (x === -1 || x === 1)) return RIVET
      if (waist) return HIDE[2]
      if (r === 0) return x === 0 ? w.skin[1] : WORK_SHIRT[0]
      return x < 0 ? HIDE[0] : x === 0 ? HIDE[1] : HIDE[2]
    },
    arm: (side) => WORK_SHIRT[side < 0 ? 0 : 1],
    hand: (side) => (side > 0 ? RIVET : undefined),
    hem,
    skirt: (x, r) => (x < -1 || x > 1 ? TROUSER[1] : r === last ? HIDE[2] : HIDE[1]),
    leg: (x) => (x < 0 ? TROUSER[0] : TROUSER[1]),
    shoe: HIDE[2],
    head: w.appearance % 2 === 0 ? { kind: 'cap', c: BUILDER_CAP } : undefined,
    stick: RIVET,
    wrap: ['#c48a53', '#f0cc5b'],
  }
}

const clayTyrants: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  const mx = wrap(w.appearance, 3) - 1
  const mr = 1 + (w.appearance >> 2)
  return {
    chest: (x, r, waist) => {
      if (x === mx && r === mr) return SEAL
      if (waist) return CLAY_SMOCK[2]
      return x < 0 ? CLAY_SMOCK[0] : x === 0 ? CLAY_SMOCK[1] : CLAY_SMOCK[2]
    },
    arm: (side) => (side < 0 ? CLAY_SMOCK[1] : CLAY_SMOCK[2]),
    hand: () => CLAY_CAP[1],
    hem,
    skirt: (x, r) => (r === last ? CLAY_SMOCK[2] : x < 0 ? CLAY_SMOCK[0] : CLAY_SMOCK[1]),
    leg: (x) => (x < 0 ? CLAY_CAP[1] : CLAY_SMOCK[2]),
    shoe: '#5e5a54',
    head: w.appearance % 2 === 0 ? { kind: 'cap', c: CLAY_CAP } : { kind: 'dot', c: SEAL },
    stick: CLAY_CAP[0],
    wrap: ['#bcb8b1', '#b63a2d'],
  }
}

const toyWorlds: Make = (w) => {
  const coat = PAINT[w.appearance]
  const trim = PAINT[wrap(w.appearance + 3, PAINT.length)]
  const hem = w.small ? 1 : w.female ? 3 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (x === 0 && (r === 1 || r === 3)) return PAINT_WHITE
      if (waist) return PAINT[3]
      return coat
    },
    arm: (_side, r) => (r === 0 ? trim : coat),
    hand: () => PAINT_WHITE,
    hem,
    skirt: (x, r) => (r === last ? PAINT_WHITE : x === 0 ? coat : trim),
    leg: (x) => DOLL_BLUE[x < 0 ? 0 : 1],
    shoe: VARNISH,
    head: w.female ? { kind: 'band', c: trim } : { kind: 'cap', c: [trim, trim] },
    stick: PAINT[0],
    wrap: ['#e63a3b', '#2a5ce9'],
  }
}

const theUnmade: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 2 : 0
  const last = lastOf(w, hem)
  const gone = (x: number, r: number) => x > 0 && wrap(x + r + w.appearance, 3) !== 0
  return {
    chest: (x, r, waist) => {
      if (gone(x, r)) return RUBBED
      if (waist || x === -2 || r === 0) return PENCIL
      return SHEET[x < 0 ? 0 : 1]
    },
    arm: (side, r) => (side > 0 ? RUBBED : r === 0 ? PENCIL : SHEET[0]),
    hem,
    skirt: (x, r) => (gone(x, r + 1) ? RUBBED : r === last || x === -2 ? PENCIL : SHEET[0]),
    leg: (x, r) => (x > 0 ? (wrap(r, 2) ? RUBBED : SHEET[1]) : PENCIL),
    shoe: PENCIL,
    stick: PENCIL,
    wrap: ['#f2f0eb', '#8c8c95'],
  }
}

const blueprintCult: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const rule = 1 + (w.appearance % 3)
  return {
    chest: (x, r, waist) => {
      if (waist || r === rule) return GOLD_RULE
      if (x === 0) return w.appearance >= 3 ? GOLD_RULE : BLUEPRINT[1]
      if (wrap(x + r, 2) === 0) return GRID
      return x < 0 ? BLUEPRINT[0] : BLUEPRINT[2]
    },
    arm: (side) => (side < 0 ? BLUEPRINT[1] : BLUEPRINT[2]),
    hand: (side) => (side > 0 ? GOLD_RULE : undefined),
    hem,
    skirt: (x, r) =>
      r === last ? GOLD_RULE : wrap(x + r, 2) === 0 ? GRID : x < 0 ? BLUEPRINT[1] : BLUEPRINT[2],
    leg: (x) => (x < 0 ? BLUEPRINT[1] : BLUEPRINT[2]),
    shoe: BLUEPRINT[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: [BLUEPRINT[0], BLUEPRINT[2]] }
        : { kind: 'band', c: GOLD_RULE },
    stick: GOLD_RULE,
    wrap: ['#2c5097', '#f2ca4d'],
  }
}

export const OUTFITS: Record<string, Make> = {
  flawed_makers: flawedMakers,
  master_builders: masterBuilders,
  clay_tyrants: clayTyrants,
  toy_worlds: toyWorlds,
  the_unmade: theUnmade,
  blueprint_cult: blueprintCult,
}
