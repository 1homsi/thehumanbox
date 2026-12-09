import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const RAG_HALF: readonly Tones[] = [
  ['#9a5a3a', '#7a442a', '#58301e'],
  ['#7c7a4a', '#626038', '#464428'],
  ['#8a5a6a', '#6e4454', '#50303c'],
]
const SLICK_HALF: readonly Tones[] = [
  ['#8fe0e8', '#6cc4d0', '#4a9aa8'],
  ['#e8e8f4', '#c8c8dc', '#9e9eb8'],
  ['#c8f0a0', '#a4d47c', '#7aa858'],
]
const FLICKER = ['#ff5ad8', '#5afff0'] as const

const SHELL: Tones = ['#a4a8ae', '#8c9096', '#6c7076']
const SHELL_JOINT = '#4a4e54'
const MIRROR: Pair = ['#f2fbff', '#a9c7d8']

const ROSE: Tones = ['#f0a8c4', '#e08aac', '#b46484']
const TEAL: Tones = ['#8ad6e0', '#68bcc8', '#4a96a2']
const LINK = '#9ff5ff'
const LINK_GOLD = '#ffe48a'

const VEIL: Pair = ['#ece6f6', '#cbc2de']
const ROBE: Tones = ['#5d4884', '#4d3a70', '#382a54']
const PIP_WHITE = '#f8f8f8'
const PIP_BLACK = '#202020'

const SEAL: Tones = ['#a9d6c4', '#8cbcaa', '#68968a']
const SEAM = '#3a4a44'
const STEADY = '#fff6c8'

const QUILT: Tones = ['#f2f4f8', '#dde2ea', '#b4bcc8']
const FROST: Pair = ['#bfe6f4', '#98cee4']
const SNOW_LEG: Pair = ['#9aa4b0', '#7e8894']

const PLAIN: Tones = ['#8a8c8f', '#7d7f82', '#606265']
const CODE_INK = '#2f6f5a'
const PLAIN_LEG: Pair = ['#5c5e61', '#4a4c4f']

const probabilitySlums: Make = (w) => {
  const rag = RAG_HALF[w.appearance % 3]
  const slick = SLICK_HALF[(w.appearance + (w.female ? 1 : 0)) % 3]
  const flick = FLICKER[w.appearance % 2]
  return {
    chest: (x, r, waist) => {
      if (x === 0) return (r + w.appearance) % 2 ? flick : waist ? rag[2] : slick[2]
      if (x < 0) return (r === 2 && x === -2) || waist ? rag[2] : x === -2 ? rag[0] : rag[1]
      return r === 1 && x === 2 ? flick : x === 2 ? slick[1] : slick[0]
    },
    arm: (side) => (side < 0 ? rag[1] : slick[1]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x) => (x < 0 ? rag[1] : x === 0 ? flick : slick[1]),
    leg: (x, r) => (x < 0 ? (r % 2 ? rag[2] : rag[1]) : slick[2]),
    shoe: '#3a3430',
    head: w.appearance % 3 === 0 ? { kind: 'cap', c: [rag[1], slick[0]] } : undefined,
    wrap: [RAG_HALF[0][0], SLICK_HALF[0][0]],
  }
}

const observerState: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist || r === 2) return SHELL_JOINT
    if (r === 0 && x === 0) return MIRROR[1]
    return x < 0 ? SHELL[0] : x === 2 ? SHELL[2] : SHELL[1]
  },
  arm: (side, r) => (r === 2 ? SHELL_JOINT : side < 0 ? SHELL[1] : SHELL[2]),
  hem: 0,
  skirt: (x) => (x < 0 ? SHELL[1] : SHELL[2]),
  leg: (x, r) => (r === 1 ? SHELL_JOINT : x < 0 ? SHELL[1] : SHELL[2]),
  shoe: '#3c3f44',
  head:
    w.appearance % 2 === 0 ? { kind: 'dome', shell: SHELL, visor: MIRROR } : { kind: 'visor', c: MIRROR[0] },
  wrap: [SHELL[1], MIRROR[0]],
})

const entangledTowns: Make = (w) => {
  const main = w.appearance % 2 === 0 ? ROSE : TEAL
  const other = w.appearance % 2 === 0 ? TEAL : ROSE
  const band = w.appearance % 3 === 0 ? LINK_GOLD : LINK
  return {
    chest: (x, r, waist) => {
      if (waist) return other[1]
      if (x === -1 && r > 0) return other[0]
      return x < 0 ? main[0] : x === 2 ? main[2] : main[1]
    },
    arm: (side, r) => (r === 3 ? band : side < 0 ? main[1] : main[2]),
    hand: (side) => (w.stage === 'adult' ? undefined : side < 0 ? band : undefined),
    hem: w.female && !w.small ? 3 : 0,
    skirt: (x, r) => (r === 2 ? other[1] : x < 0 ? main[0] : main[1]),
    leg: (x) => (x < 0 ? other[1] : other[2]),
    shoe: '#3a3a44',
    head: w.appearance % 3 === 1 ? { kind: 'band', c: other[1], gem: band } : undefined,
    wrap: [ROSE[0], TEAL[0]],
  }
}

const uncertainChurch: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === 0 && r > 0) return (r + w.appearance) % 2 ? PIP_WHITE : PIP_BLACK
      if (waist) return ROBE[2]
      return x < 0 ? ROBE[0] : x === 2 ? ROBE[2] : ROBE[1]
    },
    arm: (side) => (side < 0 ? ROBE[1] : ROBE[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && x === 0 ? PIP_WHITE : x < 0 ? ROBE[0] : x > 0 ? ROBE[2] : ROBE[1]),
    leg: (x) => (x < 0 ? ROBE[1] : ROBE[2]),
    shoe: '#2a2236',
    head: { kind: 'hood', c: VEIL },
    wrap: [ROBE[1], VEIL[0]],
  }
}

const decoherence: Make = () => ({
  chest: (x, r, waist) => {
    if (waist || x === 0) return SEAM
    if (r === 1 && x === -2) return STEADY
    return x < 0 ? SEAL[0] : x === 2 ? SEAL[2] : SEAL[1]
  },
  arm: (side, r) => (r === 3 ? SEAM : side < 0 ? SEAL[1] : SEAL[2]),
  hand: () => SEAM,
  hem: 0,
  skirt: (x) => (x < 0 ? SEAL[1] : SEAL[2]),
  leg: (x, _r, fromFoot) => (fromFoot === 1 ? SEAM : x < 0 ? SEAL[1] : SEAL[2]),
  shoe: SEAM,
  head: { kind: 'helmet', shell: SEAL, glass: STEADY },
  stick: null,
  wrap: [SEAL[0], STEADY],
})

const coldLabs: Make = (w) => ({
  chest: (x, r, waist) => {
    if (r === 0) return x < 0 ? FROST[0] : FROST[1]
    if (waist) return QUILT[2]
    if (r % 2 === 0) return QUILT[2]
    return x < 0 ? QUILT[0] : QUILT[1]
  },
  arm: (side, r) => (r % 2 === 0 ? QUILT[2] : side < 0 ? QUILT[0] : QUILT[1]),
  hem: w.small ? 0 : 1,
  skirt: (x) => (x < 0 ? QUILT[1] : QUILT[2]),
  leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#5a6470' : x < 0 ? SNOW_LEG[0] : SNOW_LEG[1]),
  shoe: '#5a6470',
  head:
    w.appearance % 2 === 0
      ? { kind: 'hood', c: FROST }
      : { kind: 'nightcap', c: [QUILT[0], QUILT[2]], tip: FROST[0] },
  wrap: [QUILT[0], FROST[0]],
})

const cipherWar: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return PLAIN[2]
    if (r === 0 && x === 0) return (w.appearance & 1) === 0 ? CODE_INK : w.skin[1]
    return x < 0 ? PLAIN[0] : x === 2 ? PLAIN[2] : PLAIN[1]
  },
  arm: (side, r) => {
    if (r <= 1) return side < 0 ? PLAIN[1] : PLAIN[2]
    if ((r + side + w.appearance) % 2 === 0) return CODE_INK
    return side < 0 ? w.skin[0] : w.skin[1]
  },
  hem: 0,
  skirt: (x) => (x < 0 ? PLAIN_LEG[0] : PLAIN_LEG[1]),
  leg: (x) => (x < 0 ? PLAIN_LEG[0] : PLAIN_LEG[1]),
  shoe: '#2c2e30',
  head: w.appearance % 3 === 2 ? { kind: 'band', c: CODE_INK } : undefined,
  wrap: [PLAIN[1], CODE_INK],
})

export const OUTFITS: Record<string, Make> = {
  probability_slums: probabilitySlums,
  observer_state: observerState,
  entangled_towns: entangledTowns,
  uncertain_church: uncertainChurch,
  decoherence,
  cold_labs: coldLabs,
  cipher_war: cipherWar,
}
