import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const REACTOR: Tones = ['#a6d4f2', '#80b8e2', '#5a90bc']
const CORE = '#ff7a1a'
const CORE_HOT = '#ffc04a'
const REACTOR_BOOT = '#3a4656'
const REACTOR_CAP: Pair = ['#c8e4f8', '#94c0e2']

const PRIEST: Tones = ['#5a2a6a', '#46205a', '#301640']
const RING = '#f27ad8'
const RING_DIM = '#b850a8'
const PRIEST_HOOD: Tones = ['#6a3480', '#4a2260', '#2c1240']
const PRIEST_VISOR: Pair = ['#ffb0f0', '#3a1448']

const HAZARD: Tones = ['#e8d43a', '#c8b222', '#94821a']
const HAZ_PATCHES = ['#7a7a70', '#d86a2a', '#5a6a7a', '#a0a088', '#8a4a3a', '#6a8a5a'] as const
const RESPIRATOR: Pair = ['#4a4a44', '#2e2e2a']
const HAZ_BOOT = '#2a2a26'

const BARON_COAT: Tones = ['#fffaf0', '#f0e6c8', '#c8b88e']
const BARON_GOLD = '#e8b830'
const STAFF_GLOW = '#8af0ff'
const STAFF = '#d8a82a'
const BARON_LEG: Pair = ['#e8e2d2', '#c0b89e']

const BROWN_COAT: Tones = ['#8a6a4a', '#6e5236', '#4e3a26']
const UNDERSUIT: Pair = ['#a8b4bc', '#86929a']
const HAND_LAMP = '#ffd24a'
const BROWN_CAP: Pair = ['#7a6248', '#5a4632']

const ARMOUR: Tones = ['#7a828c', '#5c636c', '#40464e']
const EMBER_VISOR = '#ff6a2a'
const EMBER_SEAM = '#e8501e'
const ARMOUR_BOOT = '#262a30'

const SLICKER: Tones = ['#4cb4a8', '#30948a', '#1e6c64']
const BREATHER: Pair = ['#d4dce0', '#9aa6ac']
const BREATHER_PORT = '#24343a'
const WADER = '#2a3a3a'
const SOUWESTER: Pair = ['#5cc4b6', '#34988e']

const reactorTowns: Make = (w) => {
  const trim = w.dye.accent
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? trim : Math.abs(x) === 2 ? REACTOR_BOOT : x < 0 ? REACTOR[0] : REACTOR[1]
      if (r === 2 && x === 0) return CORE
      if ((r === 1 || r === 3) && x === 0) return CORE_HOT
      if (r === 2 && Math.abs(x) === 1) return CORE_HOT
      if (waist) return REACTOR_BOOT
      return x < 0 ? REACTOR[0] : REACTOR[1]
    },
    arm: (side, r) => (r === 3 ? REACTOR_BOOT : side < 0 ? REACTOR[1] : REACTOR[2]),
    hem,
    skirt: (x, r) => (r === last ? CORE : x < 0 ? REACTOR[0] : REACTOR[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? REACTOR_BOOT : x < 0 ? REACTOR[1] : REACTOR[2]),
    shoe: REACTOR_BOOT,
    head: w.appearance % 3 === 2 ? undefined : { kind: 'cap', c: REACTOR_CAP },
    wrap: [REACTOR[0], CORE],
  }
}

const plasmaPriests: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const sash = w.dye.cloth[1]
  return {
    chest: (x, r, waist) => {
      if (r === 1 || r === 3) return x < 0 ? RING : RING_DIM
      if (waist) return sash
      return x < 0 ? PRIEST[0] : x === 2 ? PRIEST[2] : PRIEST[1]
    },
    arm: (side, r) => (r === 2 ? RING_DIM : side < 0 ? PRIEST[1] : PRIEST[2]),
    hem,
    skirt: (x, r) => (r === last || r === 0 ? (x < 0 ? RING : RING_DIM) : x < 0 ? PRIEST[0] : PRIEST[1]),
    leg: (x) => (x < 0 ? PRIEST[1] : PRIEST[2]),
    shoe: '#1c0c24',
    head: w.small
      ? { kind: 'hood', c: [PRIEST_HOOD[0], PRIEST_HOOD[1]] }
      : { kind: 'dome', shell: PRIEST_HOOD, visor: PRIEST_VISOR },
    wrap: [PRIEST[0], RING],
  }
}

const meltdownZone: Make = (w) => {
  const patch = HAZ_PATCHES[w.appearance]
  const at = w.appearance % 3
  return {
    chest: (x, r, waist) => {
      if (waist) return HAZ_BOOT
      if (r === 0) return x < 0 ? HAZARD[0] : HAZARD[1]
      if ((x === at - 1 && r === 1) || (x === at - 2 && r === 2) || (x === 1 - at && r === 3)) return patch
      return x < 0 ? HAZARD[0] : x === 2 ? HAZARD[2] : HAZARD[1]
    },
    arm: (side, r) => (r === 2 && side > 0 ? patch : side < 0 ? HAZARD[1] : HAZARD[2]),
    hand: () => RESPIRATOR[1],
    hem: 0,
    skirt: (x) => (x < 0 ? HAZARD[0] : HAZARD[1]),
    leg: (x, r, fromFoot) =>
      fromFoot <= 1 ? HAZ_BOOT : r === 1 && x === (at === 1 ? 1 : -1) ? patch : x < 0 ? HAZARD[1] : HAZARD[2],
    shoe: HAZ_BOOT,
    head: w.small ? { kind: 'hood', c: [HAZARD[0], HAZARD[2]] } : { kind: 'mask', c: RESPIRATOR },
    wrap: [HAZARD[0], RESPIRATOR[0]],
  }
}

const energyBarons: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return Math.abs(x) === 2 ? BARON_GOLD : x < 0 ? BARON_COAT[0] : BARON_COAT[1]
      if (x === 0) return waist ? BARON_GOLD : w.dye.accent
      if (waist) return BARON_COAT[2]
      return x === -1 || x === 1 ? BARON_GOLD : x < 0 ? BARON_COAT[0] : BARON_COAT[1]
    },
    arm: (side, r) => (r === 3 ? BARON_GOLD : side < 0 ? BARON_COAT[1] : BARON_COAT[2]),
    hand: (side) => (side > 0 && !w.small ? STAFF_GLOW : undefined),
    hem,
    skirt: (x, r) =>
      r === last ? BARON_GOLD : x < 0 ? BARON_COAT[0] : x > 0 ? BARON_COAT[2] : BARON_COAT[1],
    leg: (x) => (x < 0 ? BARON_LEG[0] : BARON_LEG[1]),
    shoe: BARON_GOLD,
    head: w.appearance % 2 === 0 ? { kind: 'band', c: BARON_GOLD, gem: STAFF_GLOW } : undefined,
    stick: STAFF,
    wrap: [BARON_COAT[0], BARON_GOLD],
  }
}

const brownoutAge: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  const scarf = w.dye.cloth[2]
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? scarf : x < 0 ? BROWN_COAT[0] : BROWN_COAT[1]
      if (x === 0) return waist ? BROWN_COAT[2] : UNDERSUIT[r % 2]
      return x < 0 ? BROWN_COAT[0] : x === 2 ? BROWN_COAT[2] : BROWN_COAT[1]
    },
    arm: (side) => (side < 0 ? BROWN_COAT[1] : BROWN_COAT[2]),
    hand: (side) => (side > 0 ? HAND_LAMP : undefined),
    hem,
    skirt: (x, r) =>
      x === 0 ? UNDERSUIT[1] : r === last ? BROWN_COAT[2] : x < 0 ? BROWN_COAT[0] : BROWN_COAT[1],
    leg: (x) => (x < 0 ? UNDERSUIT[0] : UNDERSUIT[1]),
    shoe: '#2e241a',
    head: w.appearance % 3 !== 2 ? { kind: 'cap', c: BROWN_CAP } : undefined,
    wrap: [BROWN_COAT[1], UNDERSUIT[0]],
  }
}

const starfireLegion: Make = (w) => {
  const crest = w.dye.accent
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? EMBER_SEAM : ARMOUR[2]
      if (r === 0) return Math.abs(x) === 2 ? ARMOUR[0] : x < 0 ? ARMOUR[1] : ARMOUR[2]
      if (x === 0 && r === 1) return EMBER_SEAM
      if (r === 2) return x < 0 ? ARMOUR[0] : ARMOUR[2]
      return x < 0 ? ARMOUR[1] : ARMOUR[2]
    },
    arm: (side, r) => (r === 1 ? ARMOUR[0] : side < 0 ? ARMOUR[1] : ARMOUR[2]),
    hand: () => ARMOUR_BOOT,
    hem: 0,
    skirt: (x) => (x < 0 ? ARMOUR[1] : ARMOUR[2]),
    leg: (x, r) => (r === 1 ? ARMOUR[0] : x < 0 ? ARMOUR[1] : ARMOUR[2]),
    shoe: ARMOUR_BOOT,
    head: w.small
      ? { kind: 'band', c: EMBER_SEAM }
      : w.appearance % 2 === 0
        ? { kind: 'helmet', shell: ARMOUR, glass: EMBER_VISOR }
        : { kind: 'crest', shell: [ARMOUR[1], ARMOUR[2]], c: crest },
    wrap: [ARMOUR[1], EMBER_VISOR],
  }
}

const deuteriumCoast: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? BREATHER_PORT : x < 0 ? BREATHER[0] : BREATHER[1]
      if (waist) return SLICKER[2]
      if (x === 0) return r % 2 ? BREATHER[1] : SLICKER[2]
      return x < 0 ? SLICKER[0] : SLICKER[1]
    },
    arm: (side, r) => (r === 3 ? BREATHER[1] : side < 0 ? SLICKER[1] : SLICKER[2]),
    hem,
    skirt: (x, r) => (r === last ? SLICKER[2] : x < 0 ? SLICKER[0] : SLICKER[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? WADER : x < 0 ? w.dye.legs[0] : w.dye.legs[1]),
    shoe: WADER,
    head: w.appearance % 3 === 1 ? undefined : { kind: 'hat', c: SOUWESTER },
    wrap: [SLICKER[0], BREATHER[1]],
  }
}

export const OUTFITS: Record<string, Make> = {
  reactor_towns: reactorTowns,
  plasma_priests: plasmaPriests,
  meltdown_zone: meltdownZone,
  energy_barons: energyBarons,
  brownout_age: brownoutAge,
  starfire_legion: starfireLegion,
  deuterium_coast: deuteriumCoast,
}
