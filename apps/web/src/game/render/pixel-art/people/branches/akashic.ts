import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const ASH_COAT: Tones = ['#8d8a85', '#6f6c68', '#55524e']
const SOOT = '#1c1a18'
const SMUDGE = '#3a3734'
const LEAF_PAGE: Tones = ['#f2e6c4', '#dccb9e', '#b8a576']
const RIBBONS = ['#d04848', '#3a78c8', '#3aa060', '#d8a020', '#9a4ab0', '#e07a30']
const SCRIBE: Tones = ['#3c4060', '#2e3150', '#22243c']
const KEY = '#e0b040'
const SHROUD: Tones = ['#e4e0d4', '#c8c4b8', '#a8a498']
const INK = '#1a1c2e'
const PLATE: Tones = ['#c8ccd2', '#9aa0a8', '#6e747c']
const BANNER: Pair = ['#f4ecd0', '#6a6a7a']
const BANNER_EDGE = '#b83a3a'
const BLANK: Tones = ['#fbfbf9', '#efefeb', '#dcdcd6']

const wrap = (n: number, m: number) => ((n % m) + m) % m

const bookBurners: Make = (w) => {
  const hem = w.small ? 1 : 2
  const smudge = (x: number, r: number) => wrap(x * 3 + r * 2 + w.appearance, 5) === 0
  return {
    chest: (x, r, waist) => {
      if (smudge(x, r)) return SMUDGE
      if (waist) return SOOT
      if (x === 0) return ASH_COAT[2]
      return x < 0 ? ASH_COAT[0] : ASH_COAT[1]
    },
    arm: (s, r) => (r >= 2 ? SOOT : s < 0 ? ASH_COAT[1] : ASH_COAT[2]),
    hand: () => SOOT,
    hem,
    skirt: (x, r) => (r === hem - 1 && wrap(x, 2) ? SMUDGE : x < 0 ? ASH_COAT[1] : ASH_COAT[2]),
    leg: (x) => (x < 0 ? '#45423e' : '#353330'),
    shoe: SOOT,
    head: w.small
      ? { kind: 'band', c: ASH_COAT[2], gem: SOOT }
      : w.appearance % 2
        ? { kind: 'cap', c: [ASH_COAT[1], ASH_COAT[2]] }
        : { kind: 'mask', c: [SMUDGE, SOOT] },
    stick: '#4a4744',
    wrap: [ASH_COAT[1], SOOT],
  }
}

const livingLibrary: Make = (w) => {
  const hem = w.small ? 1 : 3
  const ribbon = RIBBONS[w.appearance]
  const rx = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (x === rx && r >= 1) return ribbon
      if (waist) return LEAF_PAGE[2]
      return x < 0 ? LEAF_PAGE[0] : x === 0 ? LEAF_PAGE[1] : LEAF_PAGE[2]
    },
    arm: (s) => (s < 0 ? LEAF_PAGE[1] : LEAF_PAGE[2]),
    hem,
    skirt: (x, r) =>
      x === rx && r < hem - 1 ? ribbon : x < 0 ? LEAF_PAGE[0] : x > 0 ? LEAF_PAGE[2] : LEAF_PAGE[1],
    leg: () => LEAF_PAGE[2],
    shoe: '#7a5a34',
    head: { kind: 'wreath', c: ['#7fb04f', '#a9d27a', ribbon] },
    stick: '#7fb04f',
    wrap: [LEAF_PAGE[0], ribbon],
  }
}

const forbiddenStacks: Make = (w) => {
  const hem = w.small ? 1 : 3
  const kx = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (waist && x === kx) return KEY
      if (waist) return SCRIBE[2]
      if (r === 0 && x === 0) return SCRIBE[2]
      return x < 0 ? SCRIBE[0] : SCRIBE[1]
    },
    arm: (s) => (s < 0 ? SCRIBE[1] : SCRIBE[2]),
    hand: (s) => (s === kx ? KEY : undefined),
    hem,
    skirt: (x, r) => {
      if (x === kx && r === 0) return KEY
      if (x === kx && r === 1 && w.appearance % 3 !== 0) return '#a88020'
      return x < 0 ? SCRIBE[0] : x > 0 ? SCRIBE[2] : SCRIBE[1]
    },
    leg: () => SCRIBE[2],
    shoe: '#16182a',
    head: { kind: 'hood', c: [SCRIBE[0], SCRIBE[2]] },
    stick: '#5a4a30',
    wrap: [SCRIBE[0], KEY],
  }
}

const inkPlague: Make = (w) => {
  const hem = w.small ? 1 : 3
  const stain = (x: number, r: number) => wrap(x * 2 + r * 3 + w.appearance, 5) === 0
  return {
    chest: (x, r, waist) => {
      if (stain(x, r)) return INK
      if (waist) return SHROUD[2]
      return x < 0 ? SHROUD[0] : SHROUD[1]
    },
    arm: (s, r) => (r === 2 ? INK : s < 0 ? SHROUD[1] : SHROUD[2]),
    hand: () => INK,
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? (wrap(x, 2) ? INK : SHROUD[2]) : stain(x, r + 5) ? INK : x < 0 ? SHROUD[0] : SHROUD[1],
    leg: () => SHROUD[2],
    shoe: INK,
    head: { kind: 'hood', c: [SHROUD[0], w.appearance % 2 ? INK : SHROUD[2]] },
    stick: '#2a2c40',
    wrap: [SHROUD[0], INK],
  }
}

const scriptureWars: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return Math.abs(x) <= 1 ? BANNER_EDGE : PLATE[2]
    if (Math.abs(x) <= 1 && r >= 1) return r % 2 === 0 && x !== 1 ? BANNER[1] : BANNER[0]
    if (r === 0) return PLATE[0]
    return x < 0 ? PLATE[1] : PLATE[2]
  },
  arm: (s, r) => (r === 1 ? PLATE[0] : s < 0 ? PLATE[1] : PLATE[2]),
  hand: () => PLATE[2],
  hem: 0,
  skirt: (x) => (x < 0 ? PLATE[1] : PLATE[2]),
  leg: (x, r) => (r === 1 ? PLATE[0] : x < 0 ? PLATE[1] : PLATE[2]),
  shoe: '#4a4e56',
  head: w.small
    ? { kind: 'band', c: BANNER_EDGE, gem: BANNER[0] }
    : w.appearance % 2
      ? { kind: 'crest', shell: [PLATE[0], PLATE[2]], c: BANNER_EDGE }
      : { kind: 'helmet', shell: PLATE, glass: BANNER[0] },
  stick: null,
  wrap: [PLATE[1], BANNER_EDGE],
})

const theUnwritten: Make = (w) => {
  const hem = w.small ? 0 : 2
  return {
    chest: (x, _r, waist) => (waist ? BLANK[1] : x < 0 ? BLANK[0] : x > 0 ? BLANK[2] : BLANK[1]),
    arm: (s) => (s < 0 ? BLANK[1] : BLANK[2]),
    hand: (s) => (w.appearance % 2 && s > 0 ? BLANK[0] : undefined),
    hem,
    skirt: (x) => (x < 0 ? BLANK[0] : x > 0 ? BLANK[2] : BLANK[1]),
    leg: (x) => (x < 0 ? BLANK[1] : BLANK[2]),
    shoe: BLANK[2],
    stick: BLANK[1],
    wrap: [BLANK[0], BLANK[1]],
  }
}

export const OUTFITS: Record<string, Make> = {
  book_burners: bookBurners,
  living_library: livingLibrary,
  forbidden_stacks: forbiddenStacks,
  ink_plague: inkPlague,
  scripture_wars: scriptureWars,
  the_unwritten: theUnwritten,
}
