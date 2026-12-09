import { tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const DUSTER: Tones = ['#dcc89c', '#bca678', '#937f58']
const DUST_HAT: Pair = ['#7e5e3e', '#5e442c']
const BANDANA = '#b8402e'
const CHAPS: Pair = ['#8a6a4a', '#6a4e34']

const OILSKIN: Tones = ['#f0cc44', '#d0a82a', '#9e7c1c']
const KNIT: readonly Pair[] = [
  ['#c8443a', '#9c3028'],
  ['#3a5a8a', '#2a4268'],
  ['#e6e2d6', '#bdb8aa'],
]
const SEA_BOOT = '#24262a'
const JERSEY: Pair = ['#2c3a4f', '#1f2a3a']

const CHECKS: readonly Pair[] = [
  ['#c8392e', '#24201e'],
  ['#3a7a48', '#24201e'],
  ['#3a5aa8', '#24201e'],
]
const BRACES = '#5a3a24'
const CANVAS: Pair = ['#8a7d5e', '#6c6148']
const TOQUE: readonly Pair[] = [
  ['#d84a3a', '#b0362a'],
  ['#e8b83a', '#c4962a'],
  ['#4a8ad0', '#346aa8'],
]

const PEA: Tones = ['#404a66', '#30384f', '#22283a']
const MUFFLERS = ['#c4473a', '#d4b04a', '#4a9a6a', '#8a5ab0', '#e07a3a', '#5ab0c8'] as const
const FLAT_CAP: Pair = ['#7a7468', '#5a554c']
const DOCK_TROUSER: Pair = ['#5a5a5e', '#46464a']
const SHAWL: Tones = ['#6a4a5a', '#523846', '#3a2832']

const SOOT: Tones = ['#4a4a4c', '#363638', '#232325']
const GRIME: Pair = ['#3c3a38', '#2a2826']
const LAMP_SHELL: Tones = ['#5a5c5e', '#45474a', '#323436']
const LAMP = '#ffd84a'
const PIT_APRON: Tones = ['#c8c2b0', '#a8a290', '#7e7868']

const DENIM: Tones = ['#5b7fb0', '#46679a', '#334d78']
const STRAW: Pair = ['#ecd27e', '#ccb05a']
const CALICO: readonly Tones[] = [
  ['#f0b8b0', '#d8948a', '#a86a62'],
  ['#b8d8f0', '#90b8d8', '#6a8eae'],
  ['#f4e0a0', '#d8c07a', '#a89054'],
  ['#c8e4b8', '#a2c690', '#76986a'],
  ['#e0c4ec', '#c4a0d4', '#9478a6'],
  ['#f6ece0', '#ddd0c0', '#ada08e'],
]
const FLANNEL = '#e8e4d8'

const SMOG_COAT: Tones = ['#8c8c88', '#70706c', '#545450']
const MOUTH_RAG: readonly Pair[] = [
  ['#aaa08a', '#867c68'],
  ['#9a8a7a', '#786a5c'],
  ['#b4ac9c', '#8e8676'],
]
const SMOG_HOOD: Pair = ['#6a6a66', '#50504c']
const SMOG_LEG: Pair = ['#4c4a48', '#3a3836']

const STRIPE_A = '#5b6f8f'
const STRIPE_B = '#e8e6dc'
const STRIPE_SHADE = '#465872'
const CLOG = '#a87a48'
const WARD_CAP: Pair = ['#8a909a', '#6c727c']

const railOasis: Make = (w) => {
  const coat = tint(DUSTER, w.dye.cloth, 0.08)
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 || x === 1 ? BANDANA : coat[0]
      if (waist) return x === 0 ? '#c8a040' : CHAPS[1]
      if (x === 0) return w.dye.cloth[2]
      return x < 0 ? coat[0] : coat[1]
    },
    arm: (side) => (side < 0 ? coat[1] : coat[2]),
    hem,
    skirt: (x, r) =>
      x === 0 ? (r === hem - 1 ? CHAPS[1] : CHAPS[0]) : x < 0 ? coat[0] : x === 2 ? coat[2] : coat[1],
    leg: (x) => (x < 0 ? CHAPS[0] : CHAPS[1]),
    shoe: '#4a3020',
    head: w.small ? { kind: 'band', c: BANDANA } : { kind: 'hat', c: DUST_HAT },
    wrap: [DUSTER[0], BANDANA],
  }
}

const whalingStations: Make = (w) => {
  const knit = KNIT[w.appearance % 3]
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? JERSEY[1] : x < 0 ? OILSKIN[0] : OILSKIN[1]
      if (waist) return OILSKIN[2]
      if (x === 0) return r % 2 ? '#2a2a26' : OILSKIN[2]
      return x < 0 ? OILSKIN[0] : x === 2 ? OILSKIN[2] : OILSKIN[1]
    },
    arm: (side) => (side < 0 ? OILSKIN[1] : OILSKIN[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? OILSKIN[2] : x < 0 ? OILSKIN[0] : OILSKIN[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 3 ? SEA_BOOT : x < 0 ? JERSEY[0] : JERSEY[1]),
    shoe: SEA_BOOT,
    head: w.small ? { kind: 'nightcap', c: knit, tip: knit[1] } : { kind: 'cap', c: knit },
    wrap: [OILSKIN[0], JERSEY[0]],
  }
}

const timberCamps: Make = (w) => {
  const [hot, dark] = CHECKS[w.appearance % 3]
  const check = (x: number, r: number) => ((x + r) & 1 ? dark : hot)
  const toque = TOQUE[w.appearance % 3]
  const hem = w.small ? 0 : w.female ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return w.female ? CANVAS[1] : BRACES
      if (!w.female && (x === -1 || x === 1)) return BRACES
      return check(x, r)
    },
    arm: (side, r) => check(side, r),
    hem,
    skirt: (x, r) => (r === hem - 1 ? CANVAS[1] : x < 0 ? CANVAS[0] : CANVAS[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#2c2420' : x < 0 ? CANVAS[0] : CANVAS[1]),
    shoe: '#2c2420',
    head: { kind: 'nightcap', c: toque, tip: '#f4f0e4' },
    wrap: [hot, '#1f1f24'],
  }
}

const dockland: Make = (w) => {
  const muffler = MUFFLERS[w.appearance]
  const hem = w.small ? 1 : w.female ? 4 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return muffler
      if (r === 1 && x === 1) return muffler
      if (w.female) return x < 0 ? SHAWL[0] : x === 2 ? SHAWL[2] : SHAWL[1]
      if (x === -1 || x === 1) return r % 2 ? '#a8a49a' : PEA[1]
      if (waist) return PEA[2]
      return x < 0 ? PEA[0] : x === 0 ? PEA[2] : PEA[1]
    },
    arm: (side) => (w.female ? (side < 0 ? SHAWL[1] : SHAWL[2]) : side < 0 ? PEA[1] : PEA[2]),
    hem,
    skirt: (x) => (x < 0 ? DOCK_TROUSER[0] : DOCK_TROUSER[1]),
    leg: (x) => (x < 0 ? DOCK_TROUSER[0] : DOCK_TROUSER[1]),
    shoe: '#1e1e20',
    head: w.small
      ? { kind: 'hood', c: FLAT_CAP }
      : w.female
        ? { kind: 'hood', c: [SHAWL[0], SHAWL[1]] }
        : { kind: 'cap', c: FLAT_CAP },
    wrap: [PEA[1], '#c4a24a'],
  }
}

const pitVillages: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return w.female ? PIT_APRON[2] : GRIME[1]
      if (w.female && x >= -1 && x <= 1 && r > 0) return x === 1 ? PIT_APRON[1] : PIT_APRON[0]
      if (r === 0 && x === 0) return GRIME[0]
      return x < 0 ? SOOT[0] : x === 0 ? SOOT[1] : SOOT[2]
    },
    arm: (side) => (side < 0 ? SOOT[1] : SOOT[2]),
    hand: (side) => (side < 0 ? GRIME[0] : GRIME[1]),
    hem,
    skirt: (x, r) => (x >= -1 && x <= 1 && r < hem - 1 ? PIT_APRON[1] : x < 0 ? SOOT[0] : SOOT[2]),
    leg: (x, r) => (r === 1 ? '#5a5650' : x < 0 ? SOOT[1] : SOOT[2]),
    shoe: '#141414',
    head: w.small
      ? { kind: 'hood', c: GRIME }
      : w.female || w.appearance % 2 === 1
        ? { kind: 'mask', c: GRIME }
        : { kind: 'helmet', shell: LAMP_SHELL, glass: LAMP },
    wrap: ['#3b3b3b', '#f0c040'],
  }
}

const prairieHomesteads: Make = (w) => {
  const calico = CALICO[w.appearance]
  const dress = w.female && !w.small
  return {
    chest: dress
      ? (x, r, waist) => (waist ? calico[2] : r === 0 && x === 0 ? FLANNEL : x < 0 ? calico[0] : calico[1])
      : (x, r, waist) => {
          if (waist) return DENIM[2]
          if (x >= -1 && x <= 1 && r > 0) return x === 1 ? DENIM[1] : DENIM[0]
          if (r === 0 && (x === -1 || x === 1)) return DENIM[2]
          return x < 0 ? calico[0] : calico[1]
        },
    arm: (side) => (side < 0 ? calico[1] : calico[2]),
    hem: dress ? 4 : 0,
    skirt: (x, r) => (r === 3 ? calico[2] : x < 0 ? calico[0] : x === 0 ? FLANNEL : calico[1]),
    leg: (x) => (x < 0 ? DENIM[0] : DENIM[1]),
    shoe: '#5a3a24',
    head: w.small
      ? w.female
        ? { kind: 'hood', c: [calico[0], calico[1]] }
        : { kind: 'band', c: STRAW[0] }
      : w.female
        ? { kind: 'hood', c: [calico[0], calico[2]] }
        : { kind: 'hat', c: STRAW },
    wrap: [DENIM[1], STRAW[0]],
  }
}

const theSmog: Make = (w) => {
  const rag = MOUTH_RAG[w.appearance % 3]
  const hem = w.small ? 1 : w.female ? 4 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return SMOG_COAT[2]
      if (x === 0) return r % 2 ? '#3a3a38' : SMOG_COAT[1]
      return x < 0 ? SMOG_COAT[0] : SMOG_COAT[1]
    },
    arm: (side) => (side < 0 ? SMOG_COAT[1] : SMOG_COAT[2]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 && (x & 1) === 1
        ? SMOG_LEG[1]
        : x < 0
          ? SMOG_COAT[0]
          : x === 0
            ? SMOG_COAT[1]
            : SMOG_COAT[2],
    leg: (x) => (x < 0 ? SMOG_LEG[0] : SMOG_LEG[1]),
    shoe: '#1c1c1c',
    head: w.small ? { kind: 'hood', c: SMOG_HOOD } : { kind: 'mask', c: rag },
    wrap: [SMOG_COAT[1], MOUTH_RAG[0][0]],
  }
}

const workhouseAge: Make = (w) => {
  const stripe = (r: number) => (r % 2 ? STRIPE_B : STRIPE_A)
  const hem = w.small ? 1 : w.female ? 4 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return STRIPE_SHADE
      if (x === 2) return r % 2 ? '#c8c6bc' : STRIPE_SHADE
      return stripe(r)
    },
    arm: (side, r) => (side < 0 ? stripe(r) : r % 2 ? '#c8c6bc' : STRIPE_SHADE),
    hem,
    skirt: (x, r) => (x === 2 ? (r % 2 ? '#c8c6bc' : STRIPE_SHADE) : stripe(r + 1)),
    leg: (x, r) => (x < 0 ? stripe(r) : r % 2 ? '#c8c6bc' : STRIPE_SHADE),
    shoe: CLOG,
    stick: null,
    head: w.small || w.female ? { kind: 'hood', c: [STRIPE_B, '#c8c6bc'] } : { kind: 'cap', c: WARD_CAP },
    wrap: [STRIPE_A, STRIPE_B],
  }
}

export const OUTFITS: Record<string, Make> = {
  rail_oasis: railOasis,
  whaling_stations: whalingStations,
  timber_camps: timberCamps,
  dockland,
  pit_villages: pitVillages,
  prairie_homesteads: prairieHomesteads,
  the_smog: theSmog,
  workhouse_age: workhouseAge,
}
