import { deepen, mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const ROYAL_LINEN: Tones = ['#fdfbf3', '#ece6d4', '#c4bca6']
const GOLD_MASK: Pair = ['#ffd659', '#d49a1c']
const GOLD_TRIM = '#e8b42a'
const SANDAL = '#c89a52'

const RAGS: readonly Tones[] = [
  ['#e2dccb', '#c4bca6', '#9a927e'],
  ['#d8d0bc', '#b6ac94', '#8c836e'],
  ['#e6d8c0', '#c8b898', '#9e8e70'],
]
const PATCH = ['#b8a88a', '#a89878', '#c6b49a', '#9c9480', '#b0a48c', '#a49c88'] as const
const WIDE_HAT: Pair = ['#f2ecd8', '#cfc6aa']

const GARDEN: readonly Tones[] = [
  ['#a8d48c', '#84b868', '#5c8c48'],
  ['#9cd0a8', '#74b284', '#4e8a60'],
  ['#c0dc8c', '#9cbe66', '#728e44'],
]
const STRAW_HAT: Pair = ['#f0d878', '#cfae4c']
const FLOWERS = ['#f07a9a', '#f6e04a', '#e0f0ff', '#f49a5a', '#c89af0', '#ff6a6a'] as const

const MIRROR_CLOAK: Tones = ['#f4f8fb', '#c6d2dc', '#8a9cac']
const GOGGLE = '#1c2630'
const DUST_LEG: Pair = ['#b49a78', '#927a5a']

const SAFFRON: Tones = ['#ffb84a', '#f0962a', '#c06e1c']
const DISC = '#fff2a0'
const DISC_RIM = '#e0b030'

const AMBER: Tones = ['#f2b23e', '#d48e22', '#9e6418']
const CABLE = '#2a2c34'
const COPPER = '#d0763e'
const AMBER_TIE: readonly string[] = ['#2a2c34', '#6a2c20', '#3a4c7a', '#2c5a40', '#5a2c5a', '#7a5a20']

const QUILT: Tones = ['#343a5a', '#262a44', '#1a1d30']
const QUILT_STITCH = '#4a5078'
const LANTERN = '#ffe68a'
const LANTERN_SHADE = '#f0b84a'

const sunKings: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  const sash = w.dye.accent
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? GOLD_TRIM : x < 0 ? GOLD_MASK[0] : GOLD_MASK[1]
      if (waist) return x === 0 ? GOLD_TRIM : sash
      return x < 0 ? ROYAL_LINEN[0] : x === 2 ? ROYAL_LINEN[2] : ROYAL_LINEN[1]
    },
    arm: (side, r) => (r === 3 ? GOLD_TRIM : side < 0 ? ROYAL_LINEN[1] : ROYAL_LINEN[2]),
    hem,
    skirt: (x, r) =>
      r === last ? GOLD_TRIM : x < 0 ? ROYAL_LINEN[0] : x > 0 ? ROYAL_LINEN[2] : ROYAL_LINEN[1],
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: SANDAL,
    head: w.small ? { kind: 'band', c: GOLD_TRIM } : { kind: 'mask', c: GOLD_MASK },
    wrap: [ROYAL_LINEN[0], GOLD_MASK[1]],
  }
}

const panelSerfs: Make = (w) => {
  const rag = RAGS[w.appearance % 3]
  const patch = PATCH[w.appearance]
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return (x & 1) === 0 ? rag[2] : rag[1]
      if ((x + r * 2 + w.appearance) % 5 === 0) return patch
      if (r === 0 && x === 0) return w.skin[1]
      return x < 0 ? rag[0] : rag[1]
    },
    arm: (side, r) => (r >= 2 ? (side < 0 ? w.skin[0] : w.skin[1]) : side < 0 ? rag[1] : rag[2]),
    hem,
    skirt: (x, r) => (r === last ? ((x & 1) === 0 ? rag[2] : patch) : x < 0 ? rag[0] : rag[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: deepen(w.skin[2]),
    head: w.small ? { kind: 'dot', c: WIDE_HAT[1] } : { kind: 'hat', c: WIDE_HAT },
    wrap: [RAGS[1][1], PATCH[3]],
  }
}

const gardenCities: Make = (w) => {
  const green = GARDEN[w.appearance % 3]
  const flower = FLOWERS[w.appearance]
  const hem = w.small ? 0 : w.female ? 3 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return STRAW_HAT[1]
      if (r === 0) return x === 0 ? w.skin[1] : green[0]
      if (r === 1 && x === 1) return flower
      return x < 0 ? green[0] : x === 2 ? green[2] : green[1]
    },
    arm: (side, r) => (r === 3 ? green[2] : side < 0 ? green[1] : green[2]),
    hem,
    skirt: (x, r) => (r === last ? green[2] : x < 0 ? green[0] : green[1]),
    leg: (x, _r, fromFoot) =>
      fromFoot === 1 ? STRAW_HAT[1] : x < 0 ? mix(green[1], '#6a5a3a', 0.4) : mix(green[2], '#4a3a2a', 0.4),
    shoe: '#8a6a3a',
    head: w.small
      ? { kind: 'wreath', c: [green[0], flower, green[1]] }
      : { kind: 'hat', c: STRAW_HAT, plume: flower },
    wrap: [GARDEN[0][0], STRAW_HAT[0]],
  }
}

const scorchedBelt: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const tie = w.dye.accent
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? MIRROR_CLOAK[0] : MIRROR_CLOAK[1]
      if (waist) return x === 0 ? tie : MIRROR_CLOAK[2]
      if ((x + r) % 3 === 0) return MIRROR_CLOAK[0]
      return x < 0 ? MIRROR_CLOAK[1] : MIRROR_CLOAK[2]
    },
    arm: (side) => (side < 0 ? MIRROR_CLOAK[1] : MIRROR_CLOAK[2]),
    hand: () => '#6a6460',
    hem,
    skirt: (x, r) =>
      r === last
        ? MIRROR_CLOAK[2]
        : (x + r) % 3 === 0
          ? MIRROR_CLOAK[0]
          : x < 0
            ? MIRROR_CLOAK[1]
            : MIRROR_CLOAK[2],
    leg: (x) => (x < 0 ? DUST_LEG[0] : DUST_LEG[1]),
    shoe: '#5a4a38',
    head: w.small ? { kind: 'hood', c: [MIRROR_CLOAK[0], MIRROR_CLOAK[2]] } : { kind: 'visor', c: GOGGLE },
    wrap: [MIRROR_CLOAK[0], GOGGLE],
  }
}

const helioTemples: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? DISC_RIM : x < 0 ? SAFFRON[0] : SAFFRON[1]
      if (r === 1 && x === 0) return DISC
      if (r === 1 && Math.abs(x) === 1) return DISC_RIM
      if (r === 2 && x === 0) return DISC_RIM
      if (waist) return SAFFRON[2]
      if (x === 2 && !w.female) return w.skin[2]
      return x < 0 ? SAFFRON[0] : SAFFRON[1]
    },
    arm: (side) => (side < 0 ? SAFFRON[1] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === last ? SAFFRON[2] : x < 0 ? SAFFRON[0] : x > 0 ? SAFFRON[2] : SAFFRON[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#c08a40',
    head:
      w.appearance % 2 === 0
        ? { kind: 'band', c: SAFFRON[2], gem: DISC }
        : w.small
          ? undefined
          : { kind: 'halo', c: DISC_RIM },
    wrap: [SAFFRON[0], DISC],
  }
}

const gridBarons: Make = (w) => {
  const tie = AMBER_TIE[w.appearance]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return Math.abs(x) === 2 ? COPPER : x === 0 ? '#f4eee0' : CABLE
      if (x === 0) return waist ? CABLE : tie
      if (waist) return CABLE
      return x < 0 ? AMBER[0] : AMBER[1]
    },
    arm: (side, r) => (r === 1 ? (side < 0 ? COPPER : CABLE) : side < 0 ? AMBER[1] : AMBER[2]),
    hem,
    skirt: (x, r) => (r === last ? AMBER[2] : x < 0 ? AMBER[0] : AMBER[1]),
    leg: (x) => (x < 0 ? AMBER[1] : AMBER[2]),
    shoe: CABLE,
    head: w.appearance % 3 === 0 ? { kind: 'hat', c: [CABLE, '#1a1c22'], tall: true } : undefined,
    wrap: [AMBER[0], CABLE],
  }
}

const nightSide: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  const quilt = (x: number, r: number) => ((x + r) & 1 ? QUILT_STITCH : x < 0 ? QUILT[0] : QUILT[1])
  return {
    chest: (x, r, waist) => {
      if (r === 0) return Math.abs(x) <= 1 ? (x === 0 ? LANTERN : LANTERN_SHADE) : QUILT[2]
      if (waist) return QUILT[2]
      return quilt(x, r)
    },
    arm: (side, r) => (r === 3 ? QUILT_STITCH : side < 0 ? QUILT[1] : QUILT[2]),
    hem,
    skirt: (x, r) => (r === last ? LANTERN_SHADE : quilt(x, r + 1)),
    leg: (x) => (x < 0 ? QUILT[1] : QUILT[2]),
    shoe: '#12131c',
    head: { kind: 'hood', c: [QUILT[0], QUILT[2]] },
    wrap: [QUILT[0], LANTERN],
  }
}

export const OUTFITS: Record<string, Make> = {
  sun_kings: sunKings,
  panel_serfs: panelSerfs,
  garden_cities: gardenCities,
  scorched_belt: scorchedBelt,
  helio_temples: helioTemples,
  grid_barons: gridBarons,
  night_side: nightSide,
}
