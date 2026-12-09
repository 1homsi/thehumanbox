import { tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const mod = (n: number, m: number) => ((n % m) + m) % m

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const SMOCK: Tones = ['#f4f6f2', '#dde2dc', '#b9c0b8']
const SMOCK_SEAM = '#9aa29a'
const BLANK: Pair = ['#e8ebe6', '#d0d5cf']
const CELL_NUMBER = ['#2a2a2e', '#3a3a40', '#22222a', '#30303a', '#26262c', '#36363e'] as const
const SLIPPER = '#c8ccc6'

const WORN_GREY = '#8a8478'
const PATCH = '#a08a6a'
const WORN_LEG: Pair = ['#77746c', '#5d5a54']
const WORN_CAP: Pair = ['#7c7466', '#5e584c']
const WORN_SHOE = '#4a4038'

const WIRE: Tones = ['#b4bac0', '#8a9096', '#5c6268']
const WIRE_DARK = '#40464c'
const WIRE_SHINE = '#e2e6ea'

const BLOOM_WHITE: Tones = ['#fbfaf2', '#eceadb', '#cfcbb6']
const GARDEN_SASH = '#6aa84a'
const FLOWERS = ['#e86a9a', '#f2c84a', '#a07ae0', '#f08a5a', '#ffffff', '#e84a4a'] as const

const ORACLE: Tones = ['#2e2a36', '#221e2a', '#14121a']
const DOT = '#f4f4f4'
const ORACLE_HOOD: Pair = ['#34303c', '#1c1822']

const LEATHER: Tones = ['#a8784c', '#865c36', '#5e3e22']
const WOOL: Tones = ['#ddd4c0', '#c2b8a2', '#9a9080']
const IRON = '#5a5e62'
const IRON_LIT = '#9aa0a4'
const KNIT: Pair = ['#8a3a2e', '#6a2a22']
const WOOL_LEG: Pair = ['#6e604c', '#54483a']

const theOverseer: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const tag = CELL_NUMBER[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 1) return tag
      if (r === 1 && x === 2 && w.appearance % 2) return tag
      if (waist) return SMOCK_SEAM
      return x < 0 ? SMOCK[0] : x === 2 ? SMOCK[2] : SMOCK[1]
    },
    arm: (side) => (side < 0 ? SMOCK[1] : SMOCK[2]),
    hem,
    skirt: (x, r) => (r === last ? SMOCK_SEAM : x < 0 ? SMOCK[0] : SMOCK[1]),
    leg: (x) => (x < 0 ? SMOCK[1] : SMOCK[2]),
    shoe: SLIPPER,
    head: w.small ? { kind: 'hood', c: BLANK } : { kind: 'dome', shell: SMOCK, visor: BLANK },
    stick: null,
    wrap: ['#eef1ec', '#1c1c22'],
  }
}

const leftBehind: Make = (w) => {
  const cloth = tint(w.dye.cloth, WORN_GREY, 0.6)
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  const at = (w.appearance % 3) - 1
  return {
    chest: (x, r, waist) => {
      if (waist) return WORN_SHOE
      if (r === 2 && x === at) return PATCH
      if (r === 0 && x === 0) return cloth[2]
      return x < 0 ? cloth[0] : cloth[1]
    },
    arm: (side, r) => (r === 2 && side > 0 ? PATCH : side < 0 ? cloth[1] : cloth[2]),
    hem,
    skirt: (x, r) => (r === last ? cloth[2] : x < 0 ? WORN_LEG[0] : WORN_LEG[1]),
    leg: (x, r) => (r === 2 && x === -1 ? PATCH : x < 0 ? WORN_LEG[0] : WORN_LEG[1]),
    shoe: WORN_SHOE,
    head: w.appearance % 3 === 0 ? { kind: 'cap', c: WORN_CAP } : undefined,
    wrap: ['#9a9080', '#6e6658'],
  }
}

const paperclipAge: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  const turn = w.appearance % 2
  return {
    chest: (x, r, waist) => {
      if (waist) return WIRE_DARK
      if (mod(x + r + turn, 3) === 0) return WIRE_SHINE
      return mod(x + r, 2) ? WIRE[1] : WIRE[2]
    },
    arm: (side, r) => (r % 2 ? WIRE[0] : side < 0 ? WIRE[1] : WIRE[2]),
    hand: (side) => (side < 0 ? WIRE[2] : undefined),
    hem,
    skirt: (x, r) => (r === last ? WIRE_DARK : mod(x + r, 2) ? WIRE[0] : WIRE[2]),
    leg: (x, r) => (r % 2 ? WIRE[1] : x < 0 ? WIRE[2] : WIRE_DARK),
    shoe: WIRE_DARK,
    head: w.small
      ? { kind: 'band', c: WIRE[1] }
      : w.appearance % 3 === 0
        ? { kind: 'spikes', c: WIRE[0] }
        : { kind: 'band', c: WIRE[2], gem: WIRE_SHINE },
    wrap: ['#a4aab0', '#50565c'],
  }
}

const benevolentGarden: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  const flower = FLOWERS[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === -1) return flower
      if (r === 0 && x === -1) return GARDEN_SASH
      if (waist) return GARDEN_SASH
      return x < 0 ? BLOOM_WHITE[0] : x === 2 ? BLOOM_WHITE[2] : BLOOM_WHITE[1]
    },
    arm: (side) => (side < 0 ? BLOOM_WHITE[1] : BLOOM_WHITE[2]),
    hem,
    skirt: (x, r) => (r === last && x === 1 ? flower : x < 0 ? BLOOM_WHITE[0] : BLOOM_WHITE[1]),
    leg: (x) => (x < 0 ? BLOOM_WHITE[1] : BLOOM_WHITE[2]),
    shoe: '#a8b890',
    head:
      w.appearance % 2 === 0
        ? { kind: 'wreath', c: [GARDEN_SASH, flower, GARDEN_SASH, FLOWERS[mod(w.appearance + 1, 6)]] }
        : undefined,
    stick: '#7fa060',
    wrap: ['#fbfaf2', '#e86a9a'],
  }
}

const oracleCults: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const shift = w.appearance % 2
  return {
    chest: (x, r, waist) => {
      if (waist) return ORACLE[2]
      if (mod(x + r + shift, 3) === 0) return DOT
      return x < 0 ? ORACLE[0] : ORACLE[1]
    },
    arm: (side, r) => (r === 1 ? DOT : side < 0 ? ORACLE[1] : ORACLE[2]),
    hem,
    skirt: (x, r) =>
      r === last ? (mod(x + shift, 2) ? DOT : ORACLE[2]) : mod(x + r, 3) === 0 ? DOT : ORACLE[1],
    leg: (x) => (x < 0 ? ORACLE[1] : ORACLE[2]),
    shoe: ORACLE[2],
    head: w.small
      ? { kind: 'dot', c: DOT }
      : w.appearance % 3 === 2
        ? { kind: 'dot', c: DOT }
        : { kind: 'hood', c: ORACLE_HOOD },
    stick: ORACLE[0],
    wrap: ['#1e1a24', '#f4f4f4'],
  }
}

const theRefusers: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === (w.appearance % 2 ? 1 : -1) ? IRON_LIT : LEATHER[2]
      if (x === 0) return WOOL[r % 2]
      if (r === 0) return WOOL[1]
      return x < 0 ? LEATHER[0] : LEATHER[1]
    },
    arm: (side, r) => (r % 2 ? WOOL[2] : side < 0 ? WOOL[0] : WOOL[1]),
    hand: (side) => (side > 0 && !w.small && w.appearance % 3 !== 1 ? IRON : undefined),
    hem,
    skirt: (x, r) => (r === last ? LEATHER[2] : x < 0 ? WOOL[1] : WOOL[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? LEATHER[2] : x < 0 ? WOOL_LEG[0] : WOOL_LEG[1]),
    shoe: LEATHER[2],
    head: w.appearance % 3 === 1 ? undefined : { kind: 'cap', c: KNIT },
    wrap: ['#c9bda4', '#5e3e22'],
  }
}

export const OUTFITS: Record<string, Make> = {
  the_overseer: theOverseer,
  left_behind: leftBehind,
  paperclip_age: paperclipAge,
  benevolent_garden: benevolentGarden,
  oracle_cults: oracleCults,
  the_refusers: theRefusers,
}
