import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const RUST: Tones = ['#b4502c', '#963f22', '#702e18']
const CAPE: Pair = ['#d0a874', '#a8844f']
const BADGE = '#f0c040'
const LORD: Tones = ['#eef6fc', '#c8dcec', '#9ab8d0']
const BRASS = '#c8a040'
const SPRING = '#5ab0e0'
const SCOURED: Tones = ['#c8b490', '#a89470', '#86744f']
const TURBAN: Pair = ['#dccca8', '#b4a47e']
const VEIL: Tones = ['#d03a48', '#b02c3a', '#82202c']
const CANAL = '#3a78c0'
const SHIRT: Pair = ['#f4f0d8', '#dcd6b4']
const SPROUT: Pair = ['#6a9a50', '#4e7a3a']
const SCARF: Pair = ['#58c0a0', '#3e9a80']
const FADED: Tones = ['#a89c98', '#8c807c', '#6e6260']
const HEIRLOOM = ['#d8a040', '#4a8ad0', '#c04a8a', '#50a060', '#e0703a', '#8a6ad0']
const CLIMB: Tones = ['#3a8a8a', '#2c6e6e', '#1e5050']
const ROPE = '#d8b878'
const CLIMB_HELM: Tones = ['#f4e060', '#d8c040', '#a89020']

const redRepublic: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return RUST[2]
    if (x === -2 || x === 2) return x < 0 ? CAPE[0] : CAPE[1]
    if (x === -1 && r === 1) return BADGE
    return x < 0 ? RUST[0] : RUST[1]
  },
  arm: (side) => (side < 0 ? CAPE[0] : CAPE[1]),
  hem: w.small ? 0 : 1,
  skirt: (x) => (x === -2 || x === 2 ? CAPE[1] : RUST[1]),
  leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#3a2418' : x < 0 ? RUST[1] : RUST[2]),
  shoe: '#2a1810',
  head: { kind: 'cap', c: [RUST[2], '#4e2010'] },
  wrap: [RUST[0], CAPE[0]],
})

const waterLords: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return SPRING
      if (x === 0 && r > 0) return LORD[2]
      return x < 0 ? LORD[0] : LORD[1]
    },
    arm: (side) => (side < 0 ? LORD[1] : LORD[2]),
    hand: (side) => (side > 0 ? BRASS : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 ? SPRING : x < 0 ? LORD[0] : x > 0 ? LORD[2] : LORD[1]),
    leg: (x) => (x < 0 ? LORD[1] : LORD[2]),
    shoe: BRASS,
    head: { kind: 'hat', c: [LORD[0], LORD[2]], tall: true, plume: SPRING },
    stick: BRASS,
    wrap: [LORD[0], SPRING],
  }
}

const dustStormYears: Make = (w) => {
  const hem = w.small ? 1 : 2
  const worn = (x: number, r: number) =>
    (x * 3 + r * 7 + w.appearance) % 5 === 0 ? SCOURED[2] : x < 0 ? SCOURED[0] : SCOURED[1]
  return {
    chest: (x, r, waist) => (waist ? SCOURED[2] : worn(x, r)),
    arm: (side, r) => worn(side * 3, r),
    hand: () => SCOURED[2],
    hem,
    skirt: (x, r) => ((x + r + w.appearance) % 2 === 0 && r === hem - 1 ? SCOURED[2] : worn(x, r + 4)),
    leg: (x) => (x < 0 ? '#6e5e44' : '#56483a'),
    shoe: '#3e3226',
    head: { kind: 'hood', c: TURBAN },
    wrap: [SCOURED[1], TURBAN[0]],
  }
}

const canalDreamers: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return VEIL[2]
      if ((r === 1 && (x === -2 || x === 0)) || (r === 2 && (x === -1 || x === 1)) || (r === 3 && x === 2))
        return CANAL
      return x < 0 ? '#e8dcc4' : '#cfc0a2'
    },
    arm: (side) => (side < 0 ? VEIL[1] : VEIL[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? CANAL : x < 0 ? VEIL[0] : VEIL[1]),
    leg: (x) => (x < 0 ? VEIL[1] : VEIL[2]),
    shoe: '#5a2018',
    head:
      w.female || w.small
        ? { kind: 'hood', c: [VEIL[0], VEIL[1]] }
        : { kind: 'band', c: VEIL[0], gem: CANAL },
    wrap: [VEIL[0], CANAL],
  }
}

const terraformGardens: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return SPROUT[1]
    if (r === 0) return x < 0 ? SCARF[0] : SCARF[1]
    return x < 0 ? SHIRT[0] : SHIRT[1]
  },
  arm: (side, r) => (r <= 1 ? (side < 0 ? SHIRT[0] : SHIRT[1]) : side < 0 ? w.skin[0] : w.skin[1]),
  hem: 0,
  skirt: (x) => (x < 0 ? SPROUT[0] : SPROUT[1]),
  leg: (x) => (x < 0 ? SPROUT[0] : SPROUT[1]),
  shoe: '#6a4a2c',
  head: { kind: 'mask', c: SCARF },
  wrap: [SHIRT[0], SCARF[0]],
})

const ghostColonies: Make = (w) => {
  const patch = HEIRLOOM[w.appearance]
  const second = HEIRLOOM[(w.appearance + 3) % HEIRLOOM.length]
  return {
    chest: (x, r, waist) => {
      if (waist) return FADED[2]
      if (r === 1 && x === -1) return patch
      if (r === 2 && x === 1) return second
      return x < 0 ? FADED[0] : FADED[1]
    },
    arm: (side, r) => (r === 1 && side > 0 ? patch : side < 0 ? FADED[1] : FADED[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? FADED[1] : FADED[2]),
    leg: (x, r) => (r === 1 && x === -1 ? second : x < 0 ? FADED[1] : FADED[2]),
    shoe: '#4a4240',
    head: w.appearance % 2 === 0 ? { kind: 'dome', shell: FADED, visor: ['#5a5a5e', '#3a3a3e'] } : undefined,
    stick: FADED[2],
    wrap: [FADED[1], patch],
  }
}

const olympusHolds: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return '#2a2a2a'
    if (x === 1 - r || x === 2 - r) return ROPE
    return x < 0 ? CLIMB[0] : CLIMB[1]
  },
  arm: (side, r) => (r === 0 && side > 0 ? ROPE : side < 0 ? CLIMB[1] : CLIMB[2]),
  hand: () => '#3a3a3a',
  hem: 0,
  skirt: (x) => (x < 0 ? CLIMB[1] : CLIMB[2]),
  leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#5a3a24' : x < 0 ? CLIMB[1] : CLIMB[2]),
  shoe: '#3a2618',
  head: w.small ? { kind: 'band', c: ROPE } : { kind: 'helmet', shell: CLIMB_HELM, glass: '#2a2a2a' },
  stick: ROPE,
  wrap: [CLIMB[0], ROPE],
})

export const OUTFITS: Record<string, Make> = {
  red_republic: redRepublic,
  water_lords: waterLords,
  dust_storm_years: dustStormYears,
  canal_dreamers: canalDreamers,
  terraform_gardens: terraformGardens,
  ghost_colonies: ghostColonies,
  olympus_holds: olympusHolds,
}
