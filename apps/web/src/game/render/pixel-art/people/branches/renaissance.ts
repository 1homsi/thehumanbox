import { LEATHER, deepen, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const SILKS: readonly Tones[] = [
  ['#e8577a', '#c63b5e', '#8f2844'],
  ['#f2b63a', '#d08f22', '#9a6516'],
  ['#3fb08a', '#2a8a6a', '#1c624c'],
  ['#4f8fd8', '#3768b4', '#264a84'],
  ['#a95cc8', '#8640a6', '#5f2c78'],
  ['#f07c4a', '#cf5a30', '#983e22'],
]
const TURBAN: Pair = ['#fbf3dc', '#e2d2a6']
const JEWEL = '#f3d64e'
const GEM_RED = '#e0304a'

const WOOL_COATS: readonly Tones[] = [
  ['#7a3434', '#5e2626', '#421a1a'],
  ['#3d5a48', '#2e4638', '#203228'],
  ['#414b6a', '#313a54', '#222a3e'],
  ['#6a4c34', '#523a27', '#3a291c'],
]
const PELT = '#e9dcc0'
const PELT_SHADE = '#c7b694'
const VELVET: Pair = ['#3a3440', '#26222c']

const DOUBLET: Tones = ['#5f9a46', '#477c34', '#325a25']
const SLASH = '#ead47e'
const BREECH_GREEN: Pair = ['#5a6a3a', '#45522c']
const BOOT = '#4e3524'

const NAVY_COAT: Tones = ['#3e5584', '#2d4068', '#1f2d4c']
const BRASS = '#e6bd4c'
const SAILCLOTH: Tones = ['#e4dcc4', '#c4b99a', '#9a8f72']
const SEA_HAT: Pair = ['#2e2a2a', '#1c1919']

const LODEN: Pair = ['#5f7048', '#4a5838']
const EDELWEISS = '#f6f2e8'
const VESTS: readonly Tones[] = [
  ['#c94040', '#a42e2e', '#761f1f'],
  ['#3f7f4e', '#2f6340', '#20462c'],
  ['#2f2f3a', '#22222b', '#16161c'],
]
const STITCH = ['#f2d24a', '#5ab0e0', '#f08ab0'] as const
const LEDER: Pair = ['#8a6440', '#6a4a2e']
const SOCK = '#efeadc'
const DIRNDL: Tones = ['#3f5f9a', '#2f4a7c', '#22365c']
const APRON = '#f1e4c8'

const VYSHYVANKA: Tones = ['#f6f2e6', '#e2dccb', '#bab29c']
const CROSS_STITCH = '#c8302c'
const SHAROVARY: readonly Pair[] = [
  ['#d0453a', '#a63228'],
  ['#3f6fc4', '#2e549c'],
  ['#3a9a6a', '#2a7650'],
]
const SASH: readonly string[] = ['#2e8a3c', '#d8a628', '#c23a6e']
const FORELOCK = '#2b2420'
const PAPAKHA: Pair = ['#4a3c30', '#33291f']
const VINOK = ['#e03a3a', '#f2c838', '#3a7ad8', '#e8e0f0'] as const
const PLAKHTA: Tones = ['#5a2a3a', '#43202c', '#2e1620']

const PURITAN: Tones = ['#3a3a42', '#2a2a31', '#1b1b21']
const BAND = '#f6f4ee'
const BAND_SHADE = '#d2cfc4'
const BUCKLE = '#c9c2a0'

const BUFF: Tones = ['#d0aa70', '#b08a52', '#866638']
const PATCHES = ['#7a8a6a', '#8a4a3a', '#5a6078'] as const
const LINT = '#ece6d4'
const BLOOD = '#b02c2c'
const RAG_LEG: Pair = ['#7a6e5c', '#5e5444']
const SLOUCH: Pair = ['#6a5440', '#4e3d2e']

const spicePorts: Make = (w) => {
  const silk = SILKS[w.appearance]
  const trim = SILKS[(w.appearance + 3) % 6]
  const hem = w.small ? 1 : w.female ? 4 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? JEWEL : trim[1]
      if (x === 0) return r % 2 ? JEWEL : trim[0]
      return x < 0 ? silk[0] : x === 1 ? silk[1] : silk[2]
    },
    arm: (side, r) => (r === 3 ? JEWEL : side < 0 ? silk[1] : silk[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? trim[1] : x === 0 ? trim[0] : x < 0 ? silk[0] : silk[2]),
    leg: (x) => (x < 0 ? trim[1] : trim[2]),
    shoe: JEWEL,
    head: w.small
      ? { kind: 'band', c: TURBAN[0], gem: GEM_RED }
      : w.female
        ? { kind: 'hood', c: [silk[0], silk[1]] }
        : { kind: 'crest', shell: TURBAN, c: w.appearance % 2 ? GEM_RED : JEWEL },
    wrap: ['#e8466e', '#f3c23a'],
  }
}

const hanseTowns: Make = (w) => {
  const coat = WOOL_COATS[w.appearance % 4]
  const hem = w.small ? 1 : w.female ? 4 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? coat[2] : PELT
      if (x === 0) return PELT_SHADE
      if (waist) return x < 0 ? coat[1] : coat[2]
      return x < 0 ? coat[0] : coat[1]
    },
    arm: (side, r) => (r >= 3 ? PELT : side < 0 ? coat[1] : coat[2]),
    hand: (side) => (side < 0 ? PELT : PELT_SHADE),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? (x < 0 ? PELT : PELT_SHADE) : x === 0 ? PELT_SHADE : x < 0 ? coat[0] : coat[2],
    leg: (x) => (x < 0 ? VELVET[0] : VELVET[1]),
    shoe: VELVET[1],
    head: w.small
      ? { kind: 'hood', c: [coat[0], coat[1]] }
      : w.female
        ? { kind: 'hood', c: [PELT, PELT_SHADE] }
        : { kind: 'cap', c: VELVET },
    wrap: ['#5a2f2f', PELT],
  }
}

const huntingLodges: Make = (w) => {
  const green = tint(DOUBLET, w.dye.cloth, 0.1)
  const hem = w.small ? 0 : w.female ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return LEATHER[2]
      if (r === 0) return x === 0 ? SLASH : green[1]
      if ((x & 1) !== 0 && r % 3 !== 0) return SLASH
      return x < 0 ? green[0] : green[2]
    },
    arm: (side, r) => (r % 2 ? SLASH : side < 0 ? green[0] : green[2]),
    hand: (side) => (side < 0 ? LEATHER[0] : LEATHER[1]),
    hem,
    skirt: (x, r) => (x === 0 && r < 2 ? SLASH : x < 0 ? green[0] : green[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? BOOT : x < 0 ? BREECH_GREEN[0] : BREECH_GREEN[1]),
    shoe: BOOT,
    head: w.small
      ? { kind: 'hood', c: [green[1], green[2]] }
      : w.appearance % 3 === 2
        ? undefined
        : { kind: 'cap', c: [green[1], green[2]] },
    wrap: ['#3c6030', SLASH],
  }
}

const galleonHarbours: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 4 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? SAILCLOTH[0] : NAVY_COAT[1]
      if (x === 0 || x === -1) return r % 2 ? BRASS : x === 0 ? NAVY_COAT[2] : NAVY_COAT[0]
      if (waist) return NAVY_COAT[2]
      return x < 0 ? NAVY_COAT[0] : NAVY_COAT[1]
    },
    arm: (side, r) => (r === 3 ? SAILCLOTH[0] : side < 0 ? NAVY_COAT[1] : NAVY_COAT[2]),
    hem,
    skirt: w.female
      ? (x, r) => (r % 2 ? SAILCLOTH[1] : x < 0 ? NAVY_COAT[0] : NAVY_COAT[1])
      : (x, r) =>
          r === hem - 1 ? SAILCLOTH[2] : x < 0 ? SAILCLOTH[0] : x === 0 ? SAILCLOTH[2] : SAILCLOTH[1],
    leg: (x, r) => (r % 2 ? '#d8d2c4' : x < 0 ? '#ece8dc' : '#cfc8b6'),
    shoe: SEA_HAT[1],
    head: w.small
      ? { kind: 'band', c: '#c23a32' }
      : w.appearance % 2 === 0
        ? { kind: 'hat', c: SEA_HAT }
        : { kind: 'cap', c: ['#c23a32', '#962a24'] },
    wrap: [NAVY_COAT[1], BRASS],
  }
}

const alpineGuilds: Make = (w) => {
  const vest = VESTS[w.appearance % 3]
  const stitch = STITCH[w.appearance % 3]
  const dirndl = w.female && !w.small
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? stitch : '#f4f0e4'
      if (waist) return dirndl ? APRON : LEDER[1]
      if (x === 0) return '#f4f0e4'
      if ((x + r) % 3 === 0) return stitch
      return x < 0 ? vest[0] : vest[1]
    },
    arm: (side) => (side < 0 ? '#f4f0e4' : '#d8d2c2'),
    hem: dirndl ? 3 : 1,
    skirt: dirndl
      ? (x, r) => (x === 0 || x === 1 ? (r === 2 ? stitch : APRON) : x < 0 ? DIRNDL[0] : DIRNDL[2])
      : (x) => (x === 0 ? vest[2] : x < 0 ? LEDER[0] : LEDER[1]),
    leg: (x, _r, fromFoot) =>
      dirndl ? (x < 0 ? SOCK : '#d6d0c0') : fromFoot <= 2 ? SOCK : x < 0 ? LEDER[0] : LEDER[1],
    shoe: '#3c2c20',
    head: w.small
      ? { kind: 'band', c: vest[1], gem: stitch }
      : w.female && w.appearance % 2 === 1
        ? { kind: 'wreath', c: [EDELWEISS, stitch, LODEN[0]] }
        : { kind: 'hat', c: LODEN, plume: EDELWEISS },
    wrap: ['#b23a3a', LODEN[1]],
  }
}

const cossackMarches: Make = (w) => {
  const pants = SHAROVARY[w.appearance % 3]
  const sash = SASH[w.appearance % 3]
  const hem = w.small ? 1 : w.female ? 4 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return sash
      if (r === 0) return x === 0 ? CROSS_STITCH : VYSHYVANKA[0]
      if (x === 0 && r === 1) return CROSS_STITCH
      return x < 0 ? VYSHYVANKA[0] : x === 2 ? VYSHYVANKA[2] : VYSHYVANKA[1]
    },
    arm: (side, r) => (r === 3 ? CROSS_STITCH : side < 0 ? VYSHYVANKA[1] : VYSHYVANKA[2]),
    hem,
    skirt: (x, r) =>
      r === 0 ? sash : x === 0 || x === 1 ? (r % 2 ? CROSS_STITCH : PLAKHTA[0]) : PLAKHTA[x < 0 ? 1 : 2],
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#8a2a22' : x < 0 ? pants[0] : pants[1]),
    shoe: '#8a2a22',
    head: w.small
      ? { kind: 'wreath', c: [VINOK[0], VINOK[1], VINOK[2]] }
      : w.female
        ? {
            kind: 'wreath',
            c: [VINOK[w.appearance % 4], VINOK[(w.appearance + 1) % 4], VINOK[(w.appearance + 2) % 4]],
          }
        : w.appearance % 2 === 0
          ? { kind: 'mohawk', c: FORELOCK }
          : { kind: 'cap', c: PAPAKHA },
    wrap: ['#f2eee4', '#c23a2e'],
  }
}

const witchTrials: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 4 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? BAND : BAND_SHADE
      if (r === 1 && x >= -1 && x <= 1) return x < 1 ? BAND : BAND_SHADE
      if (waist) return w.female ? BAND_SHADE : PURITAN[2]
      return x < 0 ? PURITAN[0] : x === 0 ? PURITAN[1] : PURITAN[2]
    },
    arm: (side, r) => (r === 3 ? BAND : side < 0 ? PURITAN[1] : PURITAN[2]),
    hem,
    skirt: (x, r) =>
      w.female && (x === 0 || x === -1) && r < hem - 1 ? BAND_SHADE : x < 0 ? PURITAN[0] : PURITAN[2],
    leg: (x) => (x < 0 ? PURITAN[1] : PURITAN[2]),
    shoe: '#141418',
    head:
      w.small || w.female
        ? { kind: 'hood', c: [BAND, BAND_SHADE] }
        : { kind: 'hat', c: [PURITAN[1], PURITAN[2]], tall: true, plume: BUCKLE },
    stick: '#3a2c22',
    wrap: [PURITAN[1], BAND],
  }
}

const thirtyYears: Make = (w) => {
  const buff = tint(BUFF, w.dye.legs[1], 0.12)
  const patch = PATCHES[w.appearance % 3]
  const hem = w.small ? 1 : w.female ? 3 : 1
  return {
    chest: (x, r, waist) => {
      if (waist) return (x & 1) === 0 ? LEATHER[2] : deepen(buff[2])
      if ((x === 1 && r === 1) || (x === -1 && r === 2)) return patch
      if (r === 0 && x === 0) return LINT
      return x < 0 ? buff[0] : x === 0 ? buff[1] : buff[2]
    },
    arm: (side, r) => (side > 0 && r >= 2 ? (r === 2 ? BLOOD : LINT) : side < 0 ? buff[1] : buff[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && (x & 1) === 0 ? RAG_LEG[1] : x < 0 ? buff[1] : buff[2]),
    leg: (x, r, fromFoot) => (fromFoot <= 2 && r % 2 === 0 ? LINT : x < 0 ? RAG_LEG[0] : RAG_LEG[1]),
    shoe: '#3e3024',
    head:
      w.small || w.appearance % 2 === 0 ? { kind: 'band', c: LINT, gem: BLOOD } : { kind: 'hat', c: SLOUCH },
    wrap: [BUFF[0], BLOOD],
  }
}

export const OUTFITS: Record<string, Make> = {
  spice_ports: spicePorts,
  hanse_towns: hanseTowns,
  hunting_lodges: huntingLodges,
  galleon_harbours: galleonHarbours,
  alpine_guilds: alpineGuilds,
  cossack_marches: cossackMarches,
  witch_trials: witchTrials,
  thirty_years: thirtyYears,
}
