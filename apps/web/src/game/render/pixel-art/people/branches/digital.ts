import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const TABARD: Tones = ['#5c6470', '#474e58', '#353a42']
const UNDER: Pair = ['#b9bdb4', '#979b92']
const WRIST_CODES = ['#46f0d8', '#46f0d8', '#f0e046', '#46f0d8', '#f0e046', '#46f0d8'] as const
const BLOCK_CAP: Pair = ['#474e58', '#353a42']
const BLOCK_LEG: Pair = ['#3a3e46', '#2c3036']

const JACKET: Tones = ['#6b5a3e', '#54462f', '#3c3222']
const PATCHES = ['#c0503a', '#3f7fa8', '#d6b04a', '#5e9a4a', '#a8509a', '#e0e0d0'] as const
const CABLE = '#1c1c1c'
const PLUG = '#e07a2a'
const CARGO: Pair = ['#7a7458', '#5e5944']

const SLEEP: Tones = ['#d6d0e4', '#b8b1cc', '#8d86a4']
const RIG = '#ff4fd0'
const PORT = '#62e8ff'
const SOCK = '#ece8f2'

const PRINTS: readonly Pair[] = [
  ['#ffd23a', '#ff3d7f'],
  ['#9cff3a', '#3a7dff'],
  ['#ff8a1e', '#8a3aff'],
  ['#3affd8', '#ff3ad2'],
  ['#ff3a3a', '#ffe63a'],
  ['#ffffff', '#1e8aff'],
]
const PHONES: readonly Tones[] = [
  ['#ff3d7f', '#e02a68', '#a81e4e'],
  ['#2a2a30', '#1c1c22', '#101014'],
  ['#3a7dff', '#2a5ed0', '#1e4298'],
]
const LEGGINGS: readonly Pair[] = [
  ['#2a2a30', '#1c1c22'],
  ['#ff6ab0', '#d84c90'],
  ['#5ad8ff', '#3ab0d8'],
]

const SMOCK: Tones = ['#f6f6f0', '#dedfd6', '#b8b9b0']
const BAR = '#18181a'
const STATUS = '#3cff8a'

const COAT: Tones = ['#4a3f36', '#3a3129', '#2a231d']
const DEAD_CLOTH = '#2b2f33'
const DEAD_PIXEL = '#3d4a52'
const RAG_HOOD: Pair = ['#5a5048', '#433b34']
const BLACK_LEG: Pair = ['#2e2c2a', '#222020']

const PONCHO: Tones = ['#6d6f5a', '#575946', '#404234']
const JAMMER = '#2a2c2a'
const JAM_LED = '#d04030'
const BOONIE: Pair = ['#5e604c', '#46483a']
const DRAB_LEG: Pair = ['#55554a', '#43433a']

const arcologyBlocks: Make = (w) => {
  const code = WRIST_CODES[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (x === -2 || x === 2) return x < 0 ? UNDER[0] : UNDER[1]
      if (waist) return TABARD[2]
      if (r === 1 && x === 0) return '#d8dcd4'
      return x < 0 ? TABARD[0] : x === 0 ? TABARD[1] : TABARD[1]
    },
    arm: (side, r) => (r === 3 || (w.stage !== 'adult' && r === 2) ? code : side < 0 ? UNDER[0] : UNDER[1]),
    hem: 0,
    skirt: (x) => (x < 0 ? TABARD[1] : TABARD[2]),
    leg: (x) => (x < 0 ? BLOCK_LEG[0] : BLOCK_LEG[1]),
    shoe: '#1e2024',
    head: { kind: 'cap', c: BLOCK_CAP },
    wrap: [TABARD[0], '#46f0d8'],
  }
}

const pirateMesh: Make = (w) => {
  const patch = PATCHES[w.appearance]
  const patch2 = PATCHES[(w.appearance + 2) % PATCHES.length]
  return {
    chest: (x, r, waist) => {
      if (waist) return x % 2 === 0 ? CABLE : x === 1 ? PLUG : CABLE
      if (x === 0) return r === 0 ? '#2a2620' : '#8a8478'
      if ((x === -2 && r === 1) || (x === 1 && r === 2)) return x < 0 ? patch : patch2
      return x < 0 ? JACKET[0] : x === 2 ? JACKET[2] : JACKET[1]
    },
    arm: (side, r) => (side > 0 && r === 2 ? patch2 : side < 0 ? JACKET[1] : JACKET[2]),
    hem: w.small ? 0 : 1,
    skirt: (x) => (x === 0 ? '#8a8478' : x < 0 ? JACKET[1] : JACKET[2]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? '#3a3328' : x < 0 ? CARGO[0] : CARGO[1]),
    shoe: '#2a2620',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [JACKET[1], JACKET[2]] } : { kind: 'band', c: patch },
    wrap: [JACKET[0], PLUG],
  }
}

const attentionMines: Make = (w) => ({
  chest: (x, r, waist) => {
    if (r === 1 && x === 0) return PORT
    if (waist) return x === 0 ? SLEEP[2] : SLEEP[1]
    if ((x + r) % 3 === 0) return SLEEP[1]
    return x < 0 ? SLEEP[0] : x === 2 ? SLEEP[2] : SLEEP[1]
  },
  arm: (side, r) => (r === 3 ? SLEEP[2] : side < 0 ? SLEEP[0] : SLEEP[1]),
  hem: 0,
  skirt: (x) => (x < 0 ? SLEEP[0] : SLEEP[1]),
  leg: (x, r) => (r % 2 === 1 ? SLEEP[2] : x < 0 ? SLEEP[0] : SLEEP[1]),
  shoe: SOCK,
  head: { kind: 'visor', c: w.appearance % 2 ? PORT : RIG },
  wrap: [SLEEP[0], RIG],
})

const creatorBoom: Make = (w) => {
  const [p1, p2] = PRINTS[w.appearance]
  const phones = PHONES[w.appearance % 3]
  const legs = LEGGINGS[(w.appearance + 1) % 3]
  const dress = w.female && !w.small && w.appearance % 2 === 0
  return {
    chest: (x, r, waist) => (waist && !dress ? legs[0] : (x + r) % 2 === 0 ? p1 : p2),
    arm: (side, r) => (r === 1 ? p2 : side < 0 ? w.skin[0] : w.skin[1]),
    hem: dress ? 2 : 0,
    skirt: (x, r) => ((x + r + 1) % 2 === 0 ? p1 : p2),
    leg: (x) => (x < 0 ? legs[0] : legs[1]),
    shoe: '#f8f8f8',
    head: w.small ? { kind: 'band', c: phones[0] } : { kind: 'helmet', shell: phones, glass: w.skin[0] },
    wrap: ['#ffd23a', '#ff3d7f'],
  }
}

const theAlgorithm: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === 2 - r || x === 1 - r) return (r + x) % 2 === 0 ? BAR : SMOCK[0]
      if (waist) return SMOCK[2]
      return x < 0 ? SMOCK[0] : x === 2 ? SMOCK[2] : SMOCK[1]
    },
    arm: (side) => (side < 0 ? SMOCK[1] : SMOCK[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && x === -1 ? BAR : x < 0 ? SMOCK[0] : x > 0 ? SMOCK[2] : SMOCK[1]),
    leg: (x) => (x < 0 ? SMOCK[1] : SMOCK[2]),
    shoe: '#e8e8e2',
    head: w.appearance % 2 === 0 ? { kind: 'band', c: SMOCK[0], gem: STATUS } : undefined,
    wrap: [SMOCK[0], BAR],
  }
}

const blackout: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === 0 || (x === 1 && r > 0)) return (r + w.appearance) % 3 === 1 ? DEAD_PIXEL : DEAD_CLOTH
      if (waist) return COAT[2]
      return x < 0 ? COAT[0] : COAT[1]
    },
    arm: (side, r) => (r === 3 ? COAT[2] : side < 0 ? COAT[1] : COAT[2]),
    hem,
    skirt: (x, r) => (x === 0 ? (r === hem - 1 ? COAT[2] : BLACK_LEG[0]) : x < 0 ? COAT[0] : COAT[1]),
    leg: (x) => (x < 0 ? BLACK_LEG[0] : BLACK_LEG[1]),
    shoe: '#1a1816',
    head: w.appearance % 2 === 1 ? { kind: 'hood', c: RAG_HOOD } : undefined,
    wrap: [COAT[0], DEAD_PIXEL],
  }
}

const droneWar: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (x === 1 && r === 1) return JAMMER
      if (x === 1 && r === 0) return JAM_LED
      if (waist) return (x & 1) === 0 ? PONCHO[2] : PONCHO[1]
      return x < 0 ? PONCHO[0] : PONCHO[1]
    },
    arm: (side) => (side < 0 ? PONCHO[1] : PONCHO[2]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? ((x & 1) === 0 ? PONCHO[2] : DRAB_LEG[1]) : x < 0 ? PONCHO[0] : PONCHO[1],
    leg: (x) => (x < 0 ? DRAB_LEG[0] : DRAB_LEG[1]),
    shoe: '#33342c',
    head: w.appearance % 2 === 0 ? { kind: 'hat', c: BOONIE } : { kind: 'hood', c: [PONCHO[1], PONCHO[2]] },
    wrap: [PONCHO[0], JAM_LED],
  }
}

export const OUTFITS: Record<string, Make> = {
  arcology_blocks: arcologyBlocks,
  pirate_mesh: pirateMesh,
  attention_mines: attentionMines,
  creator_boom: creatorBoom,
  the_algorithm: theAlgorithm,
  blackout,
  drone_war: droneWar,
}
