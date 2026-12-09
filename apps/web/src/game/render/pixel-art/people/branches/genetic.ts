import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const FLAWLESS: Tones = ['#fdfdfb', '#ecebe7', '#cfcec8']
const SIGIL: Pair = ['#e2bd3c', '#a88624']
const PONCHO: readonly Tones[] = [
  ['#9a7a58', '#7e6246', '#624c36'],
  ['#7d8656', '#646c44', '#4c5234'],
  ['#8a6a7a', '#705664', '#56424e'],
]
const ODD: readonly Pair[] = [
  ['#a7b88f', '#8a9c74'],
  ['#b88aa8', '#9a708c'],
  ['#d09a7a', '#b07e60'],
]
const SACK: Tones = ['#aaa28c', '#8e8772', '#706a58']
const CORD = '#4e4636'
const SNOUT: Pair = ['#5a5852', '#34332f']
const PETAL: Tones = ['#f8c4d4', '#ec9cb6', '#c87894']
const STEM: Tones = ['#8cc47a', '#6aa45a', '#4e8042']
const SEEDS = ['#7a4a26', '#e8c45a', '#a0522d']
const FUR: Tones = ['#c49060', '#a47448', '#7c5634']
const SCALE: Tones = ['#4fb4a0', '#36907e', '#25695c']
const PLUMES = ['#e8503a', '#3a6ae0', '#f0c030', '#9a48c8', '#30b070', '#f07ab0']
const SHIFT: Tones = ['#f6ece2', '#e2d2c4', '#c4b2a2']
const BLOOD: Pair = ['#c42a40', '#8e1a2e']
const HIVE: Tones = ['#5e4c34', '#4a3c28', '#382e20']
const RANK = ['#e0b030', '#c8402c', '#3c78c0', '#4ca050', '#9a9a9a', '#a060c0']

const thePerfected: Make = (w) => {
  const hem = w.female && !w.small ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (x === 0 && r === 1) return SIGIL[0]
      if (x === 0 && r === 2) return SIGIL[1]
      if (waist) return x === 0 ? SIGIL[0] : FLAWLESS[2]
      return x < 0 ? FLAWLESS[0] : FLAWLESS[1]
    },
    arm: (side) => (side < 0 ? FLAWLESS[0] : FLAWLESS[1]),
    hand: (side) => (side < 0 ? FLAWLESS[1] : FLAWLESS[2]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 && x === 0 ? SIGIL[0] : x < 0 ? FLAWLESS[0] : x > 0 ? FLAWLESS[2] : FLAWLESS[1],
    leg: (x) => (x < 0 ? FLAWLESS[0] : FLAWLESS[1]),
    shoe: '#dcdbd4',
    head: w.small ? { kind: 'band', c: SIGIL[0] } : { kind: 'band', c: FLAWLESS[0], gem: SIGIL[0] },
    stick: '#e8e6de',
    wrap: [FLAWLESS[0], SIGIL[0]],
  }
}

const unlicensed: Make = (w) => {
  const cloth = PONCHO[w.appearance % PONCHO.length]
  const odd = ODD[(w.appearance + 1) % ODD.length]
  const limb = w.appearance % 2 ? 1 : -1
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return (x & 1) === 0 ? cloth[2] : cloth[1]
      if (r === 2 && x === -limb) return odd[0]
      if (r >= 1 && (x + r) % 3 === 0) return cloth[2]
      return x < 0 ? cloth[0] : cloth[1]
    },
    arm: (side, r) =>
      side === limb ? (r % 2 ? odd[0] : odd[1]) : r <= 1 ? cloth[1] : w.skin[side < 0 ? 0 : 1],
    hand: (side) => (side === limb ? odd[1] : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ((x & 1) === 0 ? cloth[2] : '#3e3228') : x < 0 ? cloth[0] : cloth[1]),
    leg: (x) => (x === -limb || x === -limb * 2 ? odd[1] : w.skin[x < 0 ? 0 : 2]),
    shoe: '#3a3024',
    head: w.appearance % 3 === 2 ? undefined : { kind: 'hood', c: [cloth[0], cloth[2]] },
    wrap: [cloth[1], odd[0]],
  }
}

const blight: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist || r === 2) return CORD
      if (x === 0 && r === 0) return SACK[2]
      return x < 0 ? SACK[0] : SACK[1]
    },
    arm: (side, r) => (r === 2 ? CORD : side < 0 ? SACK[1] : SACK[2]),
    hand: () => '#6a6454',
    hem,
    skirt: (x, r) => (r === hem - 1 ? CORD : x < 0 ? SACK[0] : SACK[1]),
    leg: (x, r) => (r % 2 ? CORD : x < 0 ? SACK[1] : SACK[2]),
    shoe: '#3c3830',
    head: w.small ? { kind: 'hood', c: [SACK[0], SACK[2]] } : { kind: 'mask', c: SNOUT },
    stick: '#5c5444',
    wrap: [SACK[1], CORD],
  }
}

const orchardAge: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x !== 0) return SEEDS[(x + 2 + w.appearance) % SEEDS.length]
      if (waist) return STEM[2]
      if (Math.abs(x) <= 1 && r >= 1) return x === 0 ? STEM[1] : STEM[0]
      return x < 0 ? PETAL[0] : PETAL[1]
    },
    arm: (side, r) => (r % 2 ? PETAL[0] : side < 0 ? PETAL[1] : PETAL[2]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 && (x & 1) === 0 ? PETAL[2] : x < 0 ? PETAL[0] : x > 0 ? PETAL[2] : PETAL[1],
    leg: (x) => (x < 0 ? STEM[1] : STEM[2]),
    shoe: '#6a4a2c',
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'wreath', c: [PETAL[0], '#fff2a0', PETAL[1], SEEDS[1]] }
        : { kind: 'dot', c: PETAL[1] },
    wrap: [PETAL[0], STEM[1]],
  }
}

const chimeraCourts: Make = (w) => {
  const plume = PLUMES[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return '#d8a838'
      if (x < 0) return (x + r) % 2 ? FUR[0] : FUR[1]
      if (x > 0) return (x + r) % 2 ? SCALE[0] : SCALE[1]
      return r === 0 ? plume : '#d8a838'
    },
    arm: (side, r) => (r === 1 ? plume : side < 0 ? FUR[2] : SCALE[2]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x, r) => (r === 1 ? plume : x < 0 ? FUR[1] : SCALE[1]),
    leg: (x) => (x < 0 ? FUR[2] : SCALE[2]),
    shoe: '#3c2a1c',
    head: w.small
      ? { kind: 'band', c: plume }
      : w.appearance % 2 === 0
        ? { kind: 'crest', shell: [SCALE[0], SCALE[2]], c: plume }
        : { kind: 'hat', c: [FUR[0], FUR[2]], plume },
    wrap: [FUR[0], SCALE[0]],
  }
}

const wombChurch: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return BLOOD[0]
      if (r === 0 && Math.abs(x) === 2) return BLOOD[1]
      return x < 0 ? SHIFT[0] : x === 0 ? SHIFT[1] : SHIFT[1]
    },
    arm: (side, r) => (r === 0 ? BLOOD[1] : side < 0 ? SHIFT[1] : SHIFT[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? (x === 0 ? BLOOD[0] : SHIFT[2]) : x < 0 ? SHIFT[0] : SHIFT[1]),
    leg: (x) => (x < 0 ? SHIFT[1] : SHIFT[2]),
    shoe: '#8e6a5a',
    head: { kind: 'hood', c: BLOOD },
    stick: '#7a2a2a',
    wrap: [SHIFT[0], BLOOD[0]],
  }
}

const casteHives: Make = (w) => {
  const rank = RANK[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return HIVE[2]
      if (r === 1 || r === 3) return rank
      return x < 0 ? HIVE[0] : HIVE[1]
    },
    arm: (side, r) => (r === 1 ? rank : side < 0 ? HIVE[1] : HIVE[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? HIVE[0] : HIVE[1]),
    leg: (x, r) => (r === 1 ? rank : x < 0 ? HIVE[1] : HIVE[2]),
    shoe: '#241c14',
    head: w.small ? { kind: 'band', c: rank } : { kind: 'cap', c: [rank, HIVE[2]] },
    wrap: [HIVE[0], rank],
  }
}

export const OUTFITS: Record<string, Make> = {
  the_perfected: thePerfected,
  unlicensed,
  blight,
  orchard_age: orchardAge,
  chimera_courts: chimeraCourts,
  womb_church: wombChurch,
  caste_hives: casteHives,
}
