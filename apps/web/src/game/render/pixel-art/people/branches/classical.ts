import { LEATHER, SANDAL, mix, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const ROBE_CREAM: Tones = ['#efe4c6', '#d8c9a2', '#b0a07a']
const ROBE_STRIPE: Tones = ['#b8662e', '#97501f', '#703a16']
const SCROLL: Pair = ['#c9a05a', '#8a6232']
const LEGION: Tones = ['#b63a2c', '#922c22', '#6a2019']
const WOLF: Tones = ['#bfb3a0', '#978b78', '#6d6456']
const WRAPS: Pair = ['#d6caa8', '#8d826a']
const TOGA: Tones = ['#f7f5ec', '#e0ddcf', '#b9b5a4']
const GROVE: Pair = ['#3c8a3e', '#2a6a2e']
const OAK = ['#4e7a2c', '#6f9c3c', '#8a6a2a'] as const
const CHITON: Tones = ['#fdfdf8', '#e7eaea', '#c2c8cc']
const AEGEAN: Pair = ['#2f86c8', '#1f5f98']
const SAFFRON: Tones = ['#f2a330', '#d8851c', '#a95f14']
const LAUREL = ['#86b04e', '#5e8c36'] as const
const SATRAP_TROUSER: Pair = ['#c8483a', '#2e4f9a']
const SATRAP_HAT: Pair = ['#e3c25a', '#b8952e']
const PLEB: Tones = ['#9c9b93', '#7f7e78', '#63625e']
const LEAD: Pair = ['#5b626c', '#3d4249']
const CORD = '#3a3733'
const SHROUD: Tones = ['#dbd7c6', '#bcb6a3', '#8f8a7a']
const HERB: Pair = ['#7d8d4b', '#5b6a35']

const desertLibrary: Make = (w) => {
  const stripe = tint(ROBE_STRIPE, w.dye.cloth, 0.15)
  const hem = w.small ? 1 : 4
  const band = (x: number) =>
    (x + 2) % 2 === 0 ? (x < 0 ? ROBE_CREAM[0] : ROBE_CREAM[1]) : stripe[x < 0 ? 0 : 1]
  return {
    chest: (x, r, waist) => {
      if (!w.small && x === 2 - r && r < 3) return LEATHER[2]
      if (waist) return x === 2 ? SCROLL[0] : stripe[2]
      return band(x)
    },
    arm: (side) => (side < 0 ? ROBE_CREAM[1] : stripe[1]),
    hand: (side) => (side > 0 && !w.small ? SCROLL[0] : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 ? stripe[2] : band(x)),
    leg: (x) => (x < 0 ? ROBE_CREAM[2] : stripe[2]),
    shoe: SANDAL,
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'hood', c: [ROBE_CREAM[0], ROBE_CREAM[2]] }
        : { kind: 'band', c: stripe[0] },
    wrap: [ROBE_CREAM[0], ROBE_STRIPE[0]],
  }
}

const northernMarches: Make = (w) => {
  const tunic = tint(LEGION, w.dye.cloth, 0.1)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? WOLF[0] : WOLF[1]
      if (r === 1 && (x === -2 || x === 2)) return WOLF[x < 0 ? 1 : 2]
      if (waist) return x === 0 ? '#c9a84a' : LEATHER[2]
      return x < 0 ? tunic[0] : tunic[1]
    },
    arm: (side, r) => (r <= 1 ? WOLF[side < 0 ? 1 : 2] : side < 0 ? tunic[1] : tunic[2]),
    hem: w.small ? 0 : 1,
    skirt: (x) => (x < 0 ? tunic[1] : tunic[2]),
    leg: (x, r) => (r % 2 ? WRAPS[1] : x < 0 ? WRAPS[0] : mix(WRAPS[0], WRAPS[1], 0.4)),
    shoe: LEATHER[2],
    head: w.small
      ? { kind: 'hood', c: [WOLF[0], WOLF[1]] }
      : w.appearance % 2
        ? { kind: 'hat', c: [WOLF[0], WOLF[2]] }
        : { kind: 'hood', c: [WOLF[0], WOLF[2]] },
    wrap: [LEGION[0], WOLF[0]],
  }
}

const sacredGroves: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === r - 2 || (waist && x <= 0)) return GROVE[0]
      if (x > r - 2 && x > 0 && r < 2) return w.skin[x === 2 ? 2 : 1]
      return x < 0 ? TOGA[0] : x === 0 ? TOGA[1] : TOGA[2]
    },
    arm: (side) => (side < 0 ? TOGA[1] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 || x === -2 ? GROVE[r === hem - 1 ? 1 : 0] : x < 0 ? TOGA[0] : TOGA[2]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: LEATHER[0],
    head: { kind: 'wreath', c: OAK },
    wrap: [TOGA[0], GROVE[0]],
  }
}

const islandLeague: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 2 : 1
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === -2 || x === 2 ? w.skin[x < 0 ? 0 : 2] : AEGEAN[0]
      if (waist) return AEGEAN[1]
      return x < 0 ? CHITON[0] : x === 2 ? CHITON[2] : CHITON[1]
    },
    arm: (side) => (side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? (x & 1 ? AEGEAN[0] : CHITON[0]) : x < 0 ? CHITON[0] : CHITON[2]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: AEGEAN[1],
    head:
      w.female || w.small
        ? { kind: 'band', c: AEGEAN[0] }
        : w.appearance % 2
          ? { kind: 'cap', c: [CHITON[0], CHITON[2]] }
          : undefined,
    wrap: [CHITON[0], AEGEAN[0]],
  }
}

const mountainOracle: Make = (w) => {
  const robe = tint(SAFFRON, w.dye.accent, 0.08)
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x >= 1) return w.skin[x === 2 ? 2 : 1]
      if (waist) return robe[2]
      if (x === 1 - r) return robe[2]
      return x < 0 ? robe[0] : robe[1]
    },
    arm: (side, r) => (side > 0 && r < 2 ? w.skin[1] : side < 0 ? robe[1] : robe[2]),
    hem,
    skirt: (x, r) => (x === 1 - (r % 2) ? robe[2] : x < 0 ? robe[0] : robe[1]),
    leg: (x) => (x < 0 ? robe[1] : robe[2]),
    shoe: SANDAL,
    head: { kind: 'wreath', c: LAUREL },
    wrap: [SAFFRON[0], LAUREL[0]],
  }
}

const grassSatrapy: Make = (w) => {
  const robe = w.dye.cloth
  const hem = w.small ? 0 : 2
  return {
    chest: (x, _r, waist) => {
      if (waist) return SATRAP_HAT[1]
      if (x === 0) return SATRAP_HAT[0]
      return x < 0 ? robe[0] : robe[1]
    },
    arm: (side, r) => (r === 3 ? SATRAP_HAT[0] : side < 0 ? robe[1] : robe[2]),
    hem,
    skirt: (x) => (x === 0 ? SATRAP_HAT[0] : x < 0 ? robe[0] : robe[2]),
    leg: (_x, r) => SATRAP_TROUSER[r % 2],
    shoe: '#5a3a22',
    head: w.small
      ? { kind: 'band', c: SATRAP_HAT[0] }
      : { kind: 'hat', c: SATRAP_HAT, tall: true, plume: SATRAP_TROUSER[0] },
    wrap: [SATRAP_TROUSER[0], SATRAP_HAT[0]],
  }
}

const breadAndCircus: Make = (w) => {
  const hem = w.small ? 0 : w.female ? 2 : 1
  return {
    chest: (x, r, waist) => {
      if (r === 0 && (x === -1 || x === 1)) return CORD
      if (r === 1 && x === 0) return LEAD[0]
      if (r === 2 && x === 0) return LEAD[1]
      if (waist) return PLEB[2]
      return x < 0 ? PLEB[0] : PLEB[1]
    },
    arm: (side) => (side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 && x % 2 ? PLEB[2] : x < 0 ? PLEB[0] : PLEB[1]),
    leg: (x) => (x < 0 ? w.skin[1] : w.skin[2]),
    shoe: '#4a463f',
    head: w.appearance % 3 === 0 ? { kind: 'cap', c: [PLEB[1], PLEB[2]] } : undefined,
    wrap: [PLEB[0], LEAD[0]],
  }
}

const thePlagueYears: Make = (w) => {
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (waist) return SHROUD[2]
      if ((x + r) % 4 === 0) return SHROUD[2]
      return x < 0 ? SHROUD[0] : SHROUD[1]
    },
    arm: (side) => (side < 0 ? SHROUD[1] : SHROUD[2]),
    hand: () => SHROUD[2],
    hem,
    skirt: (x, r) => (r === hem - 1 && x % 2 ? SHROUD[2] : x < 0 ? SHROUD[0] : SHROUD[1]),
    leg: (x) => (x < 0 ? SHROUD[1] : SHROUD[2]),
    shoe: '#6a6456',
    head: w.small ? { kind: 'hood', c: [SHROUD[0], SHROUD[2]] } : { kind: 'mask', c: HERB },
    wrap: [SHROUD[0], HERB[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  desert_library: desertLibrary,
  northern_marches: northernMarches,
  sacred_groves: sacredGroves,
  island_league: islandLeague,
  mountain_oracle: mountainOracle,
  grass_satrapy: grassSatrapy,
  bread_and_circus: breadAndCircus,
  the_plague_years: thePlagueYears,
}
