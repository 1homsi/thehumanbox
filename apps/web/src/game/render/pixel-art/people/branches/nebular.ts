import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const PINK_FLEECE: Tones = ['#f7b8d2', '#e693b8', '#c4709a']
const BLUE_FLEECE: Tones = ['#b6dcf4', '#8fc0e4', '#6a9cc6']
const CURL = '#fff4fa'
const CROOK = '#8c5c38'
const DUSTY: Tones = ['#a88c66', '#8a704e', '#6a5440']
const SPECK = '#c8b088'
const FILTER: Pair = ['#5f5b52', '#38352f']
const VEIL: Pair = ['#b89c74', '#7e6648']
const VIOLET: Tones = ['#7a44b0', '#5a2e88', '#3c1c62']
const SPARK = '#f8e44c'
const SPARK_DEEP = '#d8a828'
const PASTELS = ['#f8d4e0', '#cff0de', '#f8f0b8', '#ded2f4', '#d0e6f8']
const SWADDLE_TIE = '#e8b4c8'
const GAUZE: Tones = ['#8ad4cc', '#56aab0', '#357c8c']
const GAUZE_SKIN = '#d4f4ee'
const MURK: Tones = ['#3c3452', '#2a2440', '#1c182c']
const MOTE = '#6c5c92'
const LAMP: Pair = ['#f6c848', '#c89028']

const cloudShepherds: Make = (w) => {
  const main = w.appearance % 2 ? BLUE_FLEECE : PINK_FLEECE
  const other = w.appearance % 2 ? PINK_FLEECE : BLUE_FLEECE
  const hem = w.small ? 1 : w.female ? 3 : 1
  const curl = (x: number, r: number) => (x * 3 + r * 2 + w.appearance) % 4 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return CROOK
      if (curl(x, r)) return CURL
      if (Math.abs(x) === 2) return other[1]
      return x < 0 ? main[0] : main[1]
    },
    arm: (side, r) => (r % 2 ? CURL : side < 0 ? other[0] : other[1]),
    hem,
    skirt: (x, r) => (curl(x, r + 1) ? CURL : r === hem - 1 ? other[2] : x < 0 ? main[0] : main[2]),
    leg: (x) => (x < 0 ? '#9a7a5c' : '#7c5e44'),
    shoe: '#4e3a2a',
    head:
      w.appearance % 3 === 0 || w.small
        ? { kind: 'hood', c: [main[0], CURL] }
        : { kind: 'hat', c: [other[0], other[2]] },
    stick: CROOK,
    wrap: ['#f4b0ce', '#9cc8e8'],
  }
}

const chokingDust: Make = (w) => {
  const hem = w.small ? 1 : 2
  const torn = (x: number, r: number) => (x * 5 + r * 3 + w.appearance) % 5 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return FILTER[1]
      if (torn(x, r)) return SPECK
      if (r === 0) return VEIL[0]
      return x < 0 ? DUSTY[0] : x > 0 ? DUSTY[2] : DUSTY[1]
    },
    arm: (side, r) => (r === 0 ? VEIL[0] : side < 0 ? DUSTY[1] : DUSTY[2]),
    hand: () => FILTER[0],
    hem,
    skirt: (x, r) => (r === hem - 1 && x & 1 ? '#4e4234' : torn(x, r + 2) ? SPECK : DUSTY[1]),
    leg: (x, r) => (r % 2 ? FILTER[1] : x < 0 ? DUSTY[1] : DUSTY[2]),
    shoe: '#3e352a',
    head: w.small || w.appearance % 2 ? { kind: 'hood', c: VEIL } : { kind: 'mask', c: FILTER },
    stick: '#5a4a38',
    wrap: ['#9e845e', '#5a5044'],
  }
}

const stormLords: Make = (w) => {
  const hem = w.small ? 1 : 3
  const bolt = (x: number, r: number) => x === (r % 2 ? 0 : r % 4 === 0 ? -1 : 1)
  return {
    chest: (x, r, waist) => {
      if (waist) return SPARK_DEEP
      if (bolt(x, r)) return SPARK
      if (Math.abs(x) === 2) return VIOLET[2]
      return x < 0 ? VIOLET[0] : VIOLET[1]
    },
    arm: (side) => (side < 0 ? VIOLET[1] : VIOLET[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? (x & 1 ? SPARK : VIOLET[2]) : x < 0 ? VIOLET[1] : VIOLET[2]),
    leg: (x) => (x < 0 ? '#4a4458' : '#34303e'),
    shoe: '#221e2a',
    head: w.small ? { kind: 'band', c: SPARK, gem: VIOLET[0] } : { kind: 'spikes', c: SPARK },
    stick: '#4a3a64',
    wrap: ['#6c3c9c', '#f2da42'],
  }
}

const starNursery: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const band = (x: number, r: number) => PASTELS[(((x + r + w.appearance) % 5) + 5) % 5]
  return {
    chest: (x, r, waist) => (waist ? SWADDLE_TIE : x === 0 && r === 1 ? '#fffbe6' : band(x, r)),
    arm: (side, r) => band(side * 2, r + 1),
    hem,
    skirt: (x, r) => (r === hem - 1 ? SWADDLE_TIE : band(x, r + 3)),
    leg: (x) => (x < 0 ? '#e8dcc8' : '#d2c4ae'),
    shoe: '#c0a888',
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'band', c: '#f8eaa8', gem: '#fffbe6' }
        : { kind: 'nightcap', c: ['#f8d4e0', '#e8b4c8'], tip: '#f8f0b8' },
    stick: '#d8c8a8',
    wrap: ['#f6d6e2', '#d4f2e2'],
  }
}

const veilMystics: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return GAUZE[2]
      if (r % 2 === 1) return (x + r) % 2 ? GAUZE[0] : GAUZE_SKIN
      return x < 0 ? GAUZE[0] : GAUZE[1]
    },
    arm: (side, r) => (r % 2 ? GAUZE[0] : side < 0 ? GAUZE[1] : GAUZE[2]),
    hand: (side) => (side > 0 ? GAUZE[1] : undefined),
    hem,
    skirt: (x, r) => ((x + r) % 2 ? GAUZE[0] : r === hem - 1 ? GAUZE[2] : GAUZE[1]),
    leg: (x) => (x < 0 ? GAUZE[1] : GAUZE[2]),
    shoe: '#2a5c68',
    head: { kind: 'hood', c: [GAUZE[0], GAUZE[2]] },
    stick: '#c6ccdc',
    wrap: [GAUZE[0], GAUZE_SKIN],
  }
}

const darkNebula: Make = (w) => {
  const hem = w.small ? 1 : 3
  const lampSide = w.appearance % 2 ? 1 : -1
  const mote = (x: number, r: number) => (x * 3 + r * 5 + w.appearance * 2) % 7 === 0
  return {
    chest: (x, r, waist) => (waist ? MURK[2] : mote(x, r) ? MOTE : x < 0 ? MURK[0] : MURK[1]),
    arm: (side) => (side < 0 ? MURK[1] : MURK[2]),
    hand: (side) => (side === lampSide ? LAMP[0] : undefined),
    hem,
    skirt: (x, r) => (mote(x, r + 4) ? MOTE : x < 0 ? MURK[1] : MURK[2]),
    leg: (x) => (x < 0 ? MURK[1] : MURK[2]),
    shoe: '#141020',
    head: { kind: 'hood', c: [MURK[0], MURK[2]] },
    stick: LAMP[1],
    wrap: ['#28223c', '#4c426c'],
  }
}

export const OUTFITS: Record<string, Make> = {
  cloud_shepherds: cloudShepherds,
  choking_dust: chokingDust,
  storm_lords: stormLords,
  star_nursery: starNursery,
  veil_mystics: veilMystics,
  dark_nebula: darkNebula,
}
