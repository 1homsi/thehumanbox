import { futureStyles } from '../../../model/historical-styles.ts'
import { historicalOutfit } from './historical-outfit.ts'
import type { Outfit, Wearer } from './figure.ts'
import {
  ASH,
  BRONZE,
  CAP_GREY,
  CLOUD,
  CREAM_SUIT,
  EMBER,
  FIRE,
  FOIL,
  FUR,
  GALAXY,
  GLASS,
  GLOW,
  GOLD,
  GROWN,
  HIDES,
  HIDE_ACCENT,
  INK_HEX,
  LEAF,
  LEATHER,
  LILAC,
  LINEN,
  MOON,
  NEON,
  OMEGA,
  PANEL,
  PAPER,
  PARCHMENT,
  PASTEL,
  PINK,
  PLASMA,
  PURE,
  RADIANT,
  SANDAL,
  SHIRT,
  SHOE,
  STATION,
  STEEL,
  STREET,
  SUIT,
  SUIT_ACCENT,
  TECH,
  VOID,
  DYES,
  deepen,
  mix,
  tint,
} from './colours.ts'
import type { Pair, Tones } from './colours.ts'

export type Make = (w: Wearer) => Outfit

const sides = (t: Tones | Pair) => (x: number) => (x < 0 ? t[0] : t[1])
const legs = (t: Tones | Pair) => (x: number) => (x < 0 ? t[0] : t[1])
const skirtOf = (t: Tones) => (x: number, r: number) => (x < 0 ? t[0] : x > 0 ? t[2] : r > 0 ? t[2] : t[1])
const sleeve = (t: Tones) => (side: number) => (side < 0 ? t[2] : deepen(t[2]))
const bare = (w: Wearer) => (side: number) => (side < 0 ? w.skin[0] : w.skin[1])
const wrapped = (n: number) => ((n % 4) + 4) % 4

const preStone: Make = (w) => {
  const hide = HIDES[(w.appearance + 2) % HIDES.length]
  const skin = w.skin
  return {
    chest: (x, r, waist) => {
      if (waist) return (x & 1) === 0 ? hide[1] : hide[2]
      if (w.female && r === 1) return x < 0 ? hide[0] : hide[1]
      if (x === r - 2) return hide[2]
      return x < 0 ? skin[0] : x === 0 ? skin[1] : skin[2]
    },
    arm: bare(w),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 0 ? (x < 0 ? hide[0] : hide[1]) : (x & 1) === 0 ? hide[1] : hide[2]),
    leg: (x) => (x < 0 ? skin[0] : skin[1]),
    shoe: skin[2],
    head: w.appearance % 3 === 1 ? { kind: 'dot', c: FUR } : undefined,
    wrap: [hide[0], hide[2]],
  }
}

const stone: Make = (w) => {
  const hide = HIDES[w.appearance]
  const band = HIDES[(w.appearance + 3) % HIDES.length]
  const accent = HIDE_ACCENT[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? FUR : x === 0 ? hide[0] : hide[1]
      if (waist) return (x + r) % 2 ? hide[2] : hide[1]
      if (r === 1 && x === 0 && !w.small) return accent
      return x < 0 ? hide[0] : hide[1]
    },
    arm: bare(w),
    hem: w.female && !w.small ? 1 : 0,
    skirt: (x) => ((x & 1) === 0 ? hide[2] : x < 0 ? hide[0] : hide[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? band[2] : x < 0 ? band[0] : band[1]),
    shoe: band[2],
    wrap: [FUR, hide[1]],
  }
}

const bronze: Make = (w) => {
  const skin = w.skin
  const accent = w.dye.accent
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? GOLD[0] : GOLD[1]
      if (waist) return accent
      if (w.female) return x < 0 ? LINEN[0] : LINEN[1]
      return x < 0 ? skin[0] : x === 0 ? skin[1] : skin[2]
    },
    arm: (side, r) => (r === 1 && w.appearance % 2 === 0 ? GOLD[1] : side < 0 ? skin[0] : skin[1]),
    hem: w.small ? 1 : w.female ? 3 : 2,
    skirt: (x, r) => (r === 1 ? w.dye.cloth[1] : x < 0 ? LINEN[0] : x > 0 ? LINEN[2] : LINEN[1]),
    leg: (x) => (x < 0 ? skin[0] : skin[1]),
    shoe: LEATHER[1],
    head: w.appearance % 3 === 0 ? { kind: 'band', c: GOLD[1] } : undefined,
    wrap: [LINEN[0], GOLD[1]],
  }
}

const iron: Make = (w) => {
  const cloth = w.dye.cloth
  const plaid = (x: number, r: number) => (x === -1 || x === 1 || r % 2 === 1 ? cloth[1] : cloth[0])
  return {
    chest: (x, r, waist) => (waist ? LEATHER[2] : r === 0 && x === -2 ? GOLD[0] : plaid(x, r)),
    arm: sleeve(cloth),
    hem: w.female && !w.small ? 3 : 0,
    skirt: (x, r) => plaid(x, r + 1),
    leg: (_x, r) => (r % 2 ? w.dye.legs[1] : w.dye.legs[0]),
    shoe: LEATHER[2],
    head: w.appearance % 3 === 2 ? { kind: 'hood', c: [cloth[1], cloth[2]] } : undefined,
    wrap: [cloth[0], cloth[2]],
  }
}

const classical: Make = (w) => {
  const accent = w.dye.accent === LINEN[0] ? w.dye.cloth[1] : mix(w.dye.accent, w.dye.cloth[1], 0.25)
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => (x === 2 - r ? accent : waist ? LINEN[2] : x < 0 ? LINEN[0] : LINEN[1]),
    arm: (side) => (side > 0 ? w.skin[1] : LINEN[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? accent : x < 0 ? LINEN[0] : x > 0 ? LINEN[2] : LINEN[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: LEATHER[1],
    head: w.appearance % 2 === 0 ? { kind: 'band', c: LEAF[1] } : undefined,
    wrap: [LINEN[0], accent],
  }
}

const medieval: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const robe = (w.female || w.appearance % 3 === 1) && !w.small
  return {
    chest: (x, r, waist) =>
      waist ? w.dye.accent : r === 0 && x === 0 ? shade : x < 0 ? lit : x > 0 ? mid : lit,
    arm: sleeve(w.dye.cloth),
    hem: robe ? 3 : 0,
    skirt: skirtOf(w.dye.cloth),
    leg: (x) => (x < 0 ? w.dye.legs[0] : mid),
    shoe: SANDAL,
    head: !w.female && w.appearance % 3 === 0 ? { kind: 'hood', c: [shade, deepen(shade)] } : undefined,
    wrap: [lit, mid],
  }
}

const renaissance: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const accent = w.dye.accent
  const hose: Pair = ['#f1ece0', '#cfc8b8']
  return {
    chest: (x, r, waist) =>
      r === 0 ? SHIRT : waist ? shade : x === 0 ? (r % 2 ? GOLD[1] : shade) : x < 0 ? lit : mid,
    arm: (side, r) => (r % 2 === 1 ? accent : side < 0 ? mid : shade),
    hem: w.small ? 0 : w.female ? 3 : 1,
    skirt: w.female
      ? (x, r) => (x === 0 ? accent : x < 0 ? lit : r > 0 ? shade : mid)
      : (x) => ((x & 1) === 0 ? accent : shade),
    leg: legs(hose),
    shoe: SHOE,
    head: w.appearance % 2 === 0 ? { kind: 'hat', c: [mid, shade], plume: accent } : undefined,
    wrap: [accent, SHIRT],
  }
}

const industrial: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const dress = w.female && !w.small && w.appearance % 2 === 0
  return {
    chest: (x, r, waist) => (x === 0 ? (r === 0 ? w.dye.accent : SHIRT) : waist ? mid : x < 0 ? lit : mid),
    arm: sleeve(w.dye.cloth),
    hem: dress ? 3 : w.small ? 0 : 1,
    skirt: dress ? skirtOf(w.dye.cloth) : (x) => (x === 0 ? SHOE : x < 0 ? lit : shade),
    leg: legs(w.dye.legs),
    shoe: SHOE,
    head: w.female
      ? undefined
      : w.appearance % 3 === 0
        ? { kind: 'cap', c: CAP_GREY }
        : w.appearance % 3 === 1
          ? { kind: 'hat', c: CAP_GREY, tall: true }
          : undefined,
    wrap: [SHIRT, mid],
  }
}

const modern: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const accent = w.dye.accent
  const suit = w.appearance % 2 === 0
  const dress = w.female && !w.small && suit
  return {
    chest: suit
      ? (x, r, waist) =>
          x === 0 ? (r === 0 ? SHIRT : waist ? mid : accent) : waist ? mid : x < 0 ? lit : mid
      : (x, r, waist) =>
          waist ? accent : r === 0 ? (x === 0 ? SHIRT : x < 0 ? lit : mid) : x < 0 ? lit : mid,
    arm: sleeve(w.dye.cloth),
    hem: dress ? 2 : 0,
    skirt: skirtOf(w.dye.cloth),
    leg: suit ? legs([mid, shade]) : legs(w.dye.legs),
    shoe: SHOE,
    wrap: [lit, accent],
  }
}

const information: Make = (w) => {
  const [lit, mid] = w.dye.cloth
  const accent = w.dye.accent
  const jeans: Pair = w.appearance % 2 ? ['#d2c29a', '#ad9d76'] : ['#7d9cc9', '#5b79a6']
  return {
    chest: (x, r) => ((r === 1 || r === 2) && (x === -1 || x === 0) ? accent : x < 0 ? lit : mid),
    arm: (side, r) => (r === 1 ? mid : side < 0 ? w.skin[0] : w.skin[1]),
    hem: w.female && !w.small && w.appearance % 3 === 0 ? 2 : 0,
    skirt: (x) => (x < 0 ? jeans[0] : jeans[1]),
    leg: legs(jeans),
    shoe: '#f4f1e8',
    head: w.appearance % 3 === 1 ? { kind: 'cap', c: [accent, deepen(accent)] } : undefined,
    wrap: [lit, jeans[0]],
  }
}

const atomic: Make = (w) => {
  const coat = SUIT
  return {
    chest: (x, r, waist) =>
      x === 0 ? (r === 0 ? w.dye.accent : w.dye.cloth[1]) : waist ? coat[2] : x < 0 ? coat[0] : coat[1],
    arm: (side) => (side < 0 ? coat[1] : coat[2]),
    hem: w.small ? 0 : 2,
    skirt: (x) => (x === 0 ? w.dye.legs[1] : x < 0 ? coat[0] : coat[2]),
    leg: legs(w.dye.legs),
    shoe: SHOE,
    head: w.appearance % 2 === 1 ? { kind: 'band', c: STEEL[2], gem: GLASS } : undefined,
    wrap: [coat[1], w.dye.cloth[1]],
  }
}

const space: Make = (w) => {
  const suit = w.appearance % 2 ? CREAM_SUIT : SUIT
  const stripe = SUIT_ACCENT[w.appearance]
  const panel = w.appearance % 2 === 1
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? suit[0] : suit[1]
      if (waist) return x === 0 ? stripe : suit[2]
      if (panel) return r === 1 && x <= 0 ? stripe : x < 0 ? suit[0] : suit[1]
      return x === 0 ? stripe : x < 0 ? suit[0] : suit[1]
    },
    arm: (side, r) => (r === 1 ? stripe : side < 0 ? suit[1] : suit[2]),
    hem: 0,
    skirt: skirtOf(suit),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? stripe : x < 0 ? suit[0] : suit[1]),
    shoe: '#8d8a80',
    head: w.appearance % 2 === 0 ? { kind: 'helmet', shell: SUIT, glass: GLASS } : undefined,
    stick: null,
    wrap: [SUIT[0], stripe],
  }
}

const digital: Make = (w) => {
  const neon = NEON[w.appearance]
  const trousers: Pair = ['#8f97a6', '#727a8a']
  return {
    chest: (x, r, waist) => (waist || r === 0 ? TECH[2] : x === -1 ? neon : x < 0 ? TECH[0] : TECH[1]),
    arm: (side, r) => (r === 3 ? neon : side < 0 ? TECH[1] : TECH[2]),
    hem: 0,
    skirt: skirtOf(TECH),
    leg: (x) => (x === -2 ? neon : x < 0 ? trousers[0] : trousers[1]),
    shoe: '#f4f1e8',
    head: w.appearance % 2 === 0 ? { kind: 'visor', c: neon } : undefined,
    wrap: [TECH[0], neon],
  }
}

const quantum: Make = (w) => {
  const a = PASTEL[w.appearance]
  const b = PASTEL[(w.appearance + 1) % PASTEL.length]
  const check = (x: number, r: number) => ((x + r) & 1 ? b[x > 0 ? 1 : 0] : a[x > 0 ? 1 : 0])
  return {
    chest: (x, r, waist) => (waist ? GLOW : check(x, r)),
    arm: (side) => (side < 0 ? a[1] : b[1]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x, r) => check(x, r + 1),
    leg: (_x, r) => (r < 2 ? a[1] : b[1]),
    shoe: b[2],
    head: w.appearance % 2 === 0 ? { kind: 'band', c: STEEL[0], gem: GLOW } : undefined,
    wrap: [a[0], b[0]],
  }
}

const solar: Make = (w) => {
  const cloth = tint(LINEN, w.dye.cloth, 0.35)
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) =>
      r === 0
        ? x < 0
          ? GOLD[0]
          : GOLD[1]
        : waist
          ? w.dye.accent
          : r === 2 && x === 0
            ? GOLD[0]
            : x < 0
              ? cloth[0]
              : cloth[1],
    arm: (side, r) => (r === 1 ? PANEL[0] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? GOLD[1] : x < 0 ? cloth[0] : x > 0 ? cloth[2] : cloth[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: LEATHER[1],
    head: w.appearance % 3 === 0 ? { kind: 'hat', c: ['#f0dc9a', '#cfb86e'] } : undefined,
    wrap: [cloth[0], GOLD[0]],
  }
}

const fusion: Make = (w) => {
  const stripe = SUIT_ACCENT[w.appearance]
  const boots: Pair = ['#e9a05a', '#c47a3a']
  return {
    chest: (x, r, waist) => {
      if (waist) return stripe
      if (r === 0) return x < 0 ? STEEL[1] : STEEL[2]
      if (r === 1 && x === 0) return GLOW
      if ((r === 1 && (x === -1 || x === 1)) || (r === 2 && x === 0)) return EMBER
      return x < 0 ? PLASMA[0] : PLASMA[1]
    },
    arm: (side, r) => (r === 3 ? EMBER : side < 0 ? PLASMA[1] : PLASMA[2]),
    hem: 0,
    skirt: skirtOf(PLASMA),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? (x < 0 ? boots[0] : boots[1]) : x < 0 ? PLASMA[0] : PLASMA[1]),
    shoe: '#a85f2a',
    wrap: [PLASMA[0], EMBER],
  }
}

const genetic: Make = (w) => {
  const base = GROWN[w.appearance]
  return {
    chest: (x, r, waist) =>
      waist || x === 0 || (r === 1 && (x === -1 || x === 1)) ? base[2] : x < 0 ? base[0] : base[1],
    arm: (side, r) => (r === 1 ? base[1] : side < 0 ? w.skin[0] : w.skin[1]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x) => ((x & 1) === 0 ? base[1] : base[0]),
    leg: (x) => (x < 0 ? base[1] : base[2]),
    shoe: deepen(base[2]),
    head: w.appearance % 2 === 0 ? { kind: 'dot', c: PINK } : undefined,
    wrap: [base[0], base[2]],
  }
}

const orbital: Make = (w) => {
  const mark = w.dye.cloth[1]
  return {
    chest: (x, r, waist) =>
      r === 0
        ? mark
        : waist
          ? STATION[2]
          : x === 0
            ? STEEL[2]
            : r === 1 && x === -1
              ? w.dye.accent
              : x < 0
                ? STATION[0]
                : STATION[1],
    arm: (side, r) => (r === 1 ? mark : side < 0 ? STATION[1] : STATION[2]),
    hem: 0,
    skirt: skirtOf(STATION),
    leg: (x, r) => (r === 1 ? mark : x < 0 ? STATION[0] : STATION[1]),
    shoe: '#f4f1e8',
    head: w.appearance % 3 === 0 ? { kind: 'hood', c: ['#f4f1e8', '#cfd3d6'] } : undefined,
    wrap: [STATION[0], mark],
  }
}

const lunar: Make = (w) => {
  const stripe = SUIT_ACCENT[w.appearance]
  const dust: Pair = ['#a39f95', '#85817a']
  return {
    chest: (x, r, waist) => {
      if (r === 0) return STEEL[1]
      if (waist) return MOON[2]
      if (x === 0 && r <= 2) return r === 1 ? '#c8463a' : PANEL[0]
      if (x === -1 || x === 1) return MOON[2]
      return x < 0 ? MOON[0] : MOON[1]
    },
    arm: (side, r) => (r === 2 ? stripe : side < 0 ? MOON[1] : MOON[2]),
    hand: () => MOON[2],
    hem: 0,
    skirt: skirtOf(MOON),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? (x < 0 ? dust[0] : dust[1]) : x < 0 ? MOON[0] : MOON[1]),
    shoe: '#6f6b65',
    head: w.appearance % 2 === 0 ? { kind: 'dome', shell: MOON, visor: [GOLD[0], GOLD[1]] } : undefined,
    stick: null,
    wrap: [MOON[0], MOON[2]],
  }
}

const martian: Make = (w) => {
  const base = tint(w.dye.cloth, '#c9683f', 0.55)
  const sand: Pair = ['#d9c4a0', '#b39f7c']
  return {
    chest: (x, r, waist) => (waist || x === r - 2 || x === 2 - r ? LEATHER[2] : x < 0 ? base[0] : base[1]),
    arm: (side) => (side < 0 ? base[1] : base[2]),
    hem: w.small ? 0 : 2,
    skirt: (x) => (x === 0 ? sand[1] : base[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? LEATHER[2] : x < 0 ? sand[0] : sand[1]),
    shoe: LEATHER[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'mask', c: [STEEL[1], STEEL[2]] }
        : { kind: 'band', c: LEATHER[2], gem: '#f0a040' },
    wrap: [base[0], LEATHER[2]],
  }
}

const cyber: Make = (w) => {
  const base = STREET[w.appearance]
  const neon = NEON[(w.appearance + 1) % NEON.length]
  const dark = '#5a5670'
  return {
    chest: (x, r, waist) => (waist ? dark : x === 0 ? (r === 1 ? neon : dark) : x < 0 ? base[0] : base[1]),
    arm: (side) => (side > 0 ? STEEL[2] : base[1]),
    hand: (side) => (side > 0 ? STEEL[1] : undefined),
    hem: 0,
    skirt: skirtOf(base),
    leg: (x, r) => (r === 1 ? neon : x < 0 ? '#77738c' : dark),
    shoe: base[0],
    head:
      w.appearance % 2 === 0
        ? { kind: 'visor', c: neon }
        : w.appearance % 3 === 1
          ? { kind: 'mohawk', c: neon }
          : undefined,
    wrap: [base[0], neon],
  }
}

const neural: Make = (w) => {
  const base = tint(LILAC, w.dye.cloth, 0.3)
  const spark = NEON[0]
  const pale: Pair = ['#cfc6dd', '#a9a0bb']
  return {
    chest: (x, r, waist) =>
      waist
        ? base[2]
        : x === 0
          ? r % 2 === 0
            ? spark
            : base[2]
          : r === 0 && (x === -2 || x === 2)
            ? spark
            : x < 0
              ? base[0]
              : base[1],
    arm: (side) => (side < 0 ? base[1] : base[2]),
    hem: w.small ? 0 : w.female ? 3 : 2,
    skirt: (x, r) => (x === 0 ? (r % 2 ? spark : base[2]) : x < 0 ? base[0] : base[2]),
    leg: legs(pale),
    shoe: base[2],
    head: { kind: 'band', c: STEEL[0], gem: NEON[w.appearance] },
    wrap: [base[0], spark],
  }
}

const posthuman: Make = (w) => {
  const glow = NEON[w.appearance]
  const joint = '#5d6770'
  return {
    chest: (x, r, waist) =>
      waist || r === 2
        ? STEEL[2]
        : r === 1 && x === 0
          ? glow
          : x < 0
            ? STEEL[0]
            : x === 0
              ? STEEL[1]
              : STEEL[2],
    arm: (side, r) => (r === 2 ? joint : side < 0 ? STEEL[1] : STEEL[2]),
    hand: () => STEEL[1],
    hem: 0,
    skirt: skirtOf(STEEL),
    leg: (x, r) => (r === 1 ? joint : x < 0 ? STEEL[0] : STEEL[1]),
    shoe: STEEL[2],
    head: { kind: 'hood', c: [STEEL[0], STEEL[1]] },
    stick: null,
    wrap: [STEEL[0], glow],
  }
}

const interstellar: Make = (w) => {
  const base = tint(w.dye.cloth, '#5f79b8', 0.6)
  const pale: Pair = ['#e4e7ee', '#bfc5d2']
  return {
    chest: (x, r, waist) =>
      waist
        ? GOLD[1]
        : x === 0
          ? r === 0
            ? GOLD[0]
            : base[2]
          : r === 1 && x === -2
            ? GOLD[0]
            : x < 0
              ? base[0]
              : base[1],
    arm: (side, r) => (r === 3 ? GOLD[1] : side < 0 ? base[1] : base[2]),
    hem: w.small ? 0 : 3,
    skirt: (x) => (x === 0 ? pale[1] : x < 0 ? base[0] : base[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#6b7186' : x < 0 ? pale[0] : pale[1]),
    shoe: '#565c70',
    head: w.appearance % 3 === 0 ? { kind: 'cap', c: [base[1], base[2]] } : undefined,
    wrap: [base[0], GOLD[1]],
  }
}

const singularity: Make = (w) => ({
  chest: (x, r, waist) =>
    waist ? mix(PURE[2], w.dye.accent, 0.35) : r === 1 && x === 0 ? INK_HEX : x < 0 ? PURE[0] : PURE[1],
  arm: (side) => (side < 0 ? PURE[1] : PURE[2]),
  hem: w.small ? 1 : 4,
  skirt: (x) => (x < 0 ? PURE[0] : x > 0 ? PURE[2] : PURE[1]),
  leg: legs(PURE),
  shoe: PURE[2],
  head: w.appearance % 2 === 0 ? { kind: 'hood', c: [PURE[0], PURE[1]] } : { kind: 'dot', c: GLOW },
  wrap: [PURE[0], PURE[2]],
})

const galactic: Make = (w) => {
  const base = tint(w.dye.cloth, '#7d6fd0', 0.55)
  const star = (x: number, r: number) => (x === -1 && r === 1) || (x === 1 && r === 3) || (x === 2 && r === 0)
  return {
    chest: (x, r, waist) => (waist ? GOLD[1] : star(x, r) ? GLOW : x < 0 ? base[0] : base[1]),
    arm: (side, r) => (r === 1 ? GOLD[1] : side < 0 ? base[1] : base[2]),
    hem: w.small ? 0 : 2,
    skirt: (x, r) => (x === -1 && r === 1 ? GLOW : x < 0 ? base[0] : base[2]),
    leg: (x) => (x < 0 ? base[2] : deepen(base[2])),
    shoe: GOLD[2],
    head:
      w.appearance % 3 === 0
        ? { kind: 'spikes', c: GOLD[0] }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: GOLD[1], gem: GLOW }
          : undefined,
    wrap: [base[0], GOLD[0]],
  }
}

const dyson: Make = (w) => {
  const stripe = SUIT_ACCENT[w.appearance]
  return {
    chest: (x, r, waist) =>
      waist
        ? stripe
        : r === 0
          ? FOIL[2]
          : r <= 2 && x >= -1 && x <= 1
            ? PANEL[(x + r) & 1]
            : x < 0
              ? FOIL[0]
              : FOIL[1],
    arm: (side, r) => (r === 1 ? PANEL[1] : side < 0 ? FOIL[1] : FOIL[2]),
    hand: () => FOIL[2],
    hem: 0,
    skirt: skirtOf(FOIL),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#8a6a28' : x < 0 ? FOIL[0] : FOIL[1]),
    shoe: '#6f5520',
    head: w.appearance % 2 === 0 ? { kind: 'dome', shell: FOIL, visor: PANEL } : undefined,
    stick: null,
    wrap: [FOIL[0], PANEL[0]],
  }
}

const kardashev2: Make = (w) => {
  const fire = FIRE.map((c) => mix(c, w.dye.cloth[1], 0.2))
  const at = (i: number) => fire[Math.min(4, Math.max(0, i))]
  const span = 5 - w.rows
  return {
    chest: (x, r, waist) =>
      waist ? at(4) : r === 0 && x === 0 ? w.dye.accent : at(r + span + (x > 0 ? 1 : 0) - (span ? 1 : 0)),
    arm: (_side, r) => at(r + 1),
    hem: 0,
    skirt: () => at(4),
    leg: (x) => (x < 0 ? at(4) : deepen(at(4))),
    shoe: '#7e2c26',
    head: w.appearance % 2 === 0 ? { kind: 'spikes', c: FIRE[1] } : undefined,
    wrap: [at(1), at(3)],
  }
}

const kardashev3: Make = (w) => {
  const sky = GALAXY.map((c) => mix(c, w.dye.cloth[1], 0.2))
  const at = (i: number) => sky[Math.min(4, Math.max(0, i))]
  return {
    chest: (x, r, waist) =>
      waist ? at(4) : r === 2 && (x & 1) === 0 ? '#ffffff' : at(4 - r - (x < 0 ? 1 : 0)),
    arm: (side) => (side < 0 ? at(3) : at(4)),
    hem: w.small ? 1 : 3,
    skirt: (x, r) => at(2 - r + (x > 0 ? 1 : 0)),
    leg: (x) => (x < 0 ? at(1) : at(2)),
    shoe: GALAXY[4],
    head: w.appearance % 2 === 1 ? { kind: 'band', c: GALAXY[0], gem: GLOW } : undefined,
    wrap: [at(3), at(0)],
  }
}

const stellar: Make = (w) => {
  const corona = mix('#f9c04a', w.dye.accent, 0.3)
  return {
    chest: (x, r, waist) =>
      waist ? EMBER : x === -2 || x === 2 ? corona : r >= 1 && r <= 3 ? '#fffbe0' : GLOW,
    arm: (side) => (side < 0 ? EMBER : '#d9692a'),
    hem: 0,
    skirt: () => corona,
    leg: (x) => (x < 0 ? '#f9c04a' : '#e0962e'),
    shoe: '#c06a20',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [GLOW, '#f9c04a'] } : undefined,
    stick: null,
    wrap: [GLOW, corona],
  }
}

const nebular: Make = (w) => {
  const a = w.appearance
  const puff = (x: number, r: number) => CLOUD[wrapped(x * 3 + r * 5 + a * 7)]
  return {
    chest: (x, r, waist) => (waist ? '#8c76b5' : puff(x, r)),
    arm: (side, r) => CLOUD[wrapped(side + r + a)],
    hem: w.small ? 1 : 3,
    skirt: (x, r) => puff(x + 1, r + 2),
    leg: (x) => (x < 0 ? '#b9a1e0' : '#8c76b5'),
    shoe: '#6f5c96',
    head: a % 2 === 0 ? { kind: 'hood', c: ['#d9c8f2', '#b9a1e0'] } : undefined,
    wrap: [CLOUD[a % 4], CLOUD[(a + 2) % 4]],
  }
}

const universal: Make = (w) => {
  const ring = w.dye.cloth[1]
  const core = w.dye.cloth[2]
  return {
    chest: (x, r, waist) =>
      waist || r === 0 || x === -2 || x === 2
        ? ring
        : x === 0 && r === Math.floor(w.rows / 2)
          ? core
          : x < 0
            ? PAPER[0]
            : PAPER[1],
    arm: (side, r) => (r === 2 ? ring : side < 0 ? PAPER[1] : PAPER[2]),
    hem: w.small ? 0 : 2,
    skirt: (x, r) => (r === 1 || x === -2 || x === 2 ? ring : PAPER[0]),
    leg: (x) => (x < 0 ? PAPER[1] : PAPER[2]),
    shoe: core,
    head: w.appearance % 2 === 0 ? { kind: 'band', c: ring } : undefined,
    wrap: [PAPER[0], ring],
  }
}

const multiverse: Make = (w) => {
  const a = w.dye.cloth
  const b = DYES[(w.appearance + 3) % DYES.length].cloth
  return {
    chest: (x, r, waist) =>
      waist ? (x < 0 ? b[2] : a[2]) : x < 0 ? a[0] : x > 0 ? b[1] : r % 2 ? a[1] : b[0],
    arm: (side) => (side < 0 ? a[2] : b[2]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x) => (x < 0 ? b[0] : x > 0 ? a[1] : b[2]),
    leg: (x) => (x < 0 ? b[0] : a[1]),
    shoe: SHOE,
    head: w.appearance % 2 === 1 ? { kind: 'spikes', c: b[1] } : undefined,
    wrap: [a[0], b[0]],
  }
}

const transcendent: Make = (w) => {
  const base = tint(RADIANT, w.dye.cloth, 0.15)
  return {
    chest: (x, r, waist) => (waist || r === 0 ? GOLD[0] : x === 0 ? '#ffffff' : x < 0 ? base[0] : base[1]),
    arm: (side) => (side < 0 ? base[1] : base[2]),
    hem: w.small ? 1 : 4,
    skirt: (x, r) => (r >= 2 ? base[2] : x < 0 ? base[0] : x > 0 ? base[2] : base[1]),
    leg: legs(base),
    shoe: base[2],
    head: { kind: 'halo', c: GOLD[0] },
    stick: null,
    wrap: [base[0], GOLD[0]],
  }
}

const eldritch: Make = (w) => {
  const families: readonly Tones[] = [
    ['#b8d6a0', '#8fb47c', '#63875a'],
    ['#c9a2c8', '#a47ba6', '#775879'],
    ['#a8c8c4', '#7fa5a1', '#587a77'],
  ]
  const base = families[w.appearance % 3]
  const other = families[(w.appearance + 1) % 3]
  const eye = '#f2e36b'
  return {
    chest: (x, r, waist) =>
      waist
        ? (x & 1) === 0
          ? base[2]
          : other[1]
        : r === 1 && x >= -1 && x <= 1
          ? x === 0
            ? INK_HEX
            : eye
          : x < 0
            ? base[0]
            : base[1],
    arm: (_side, r) => (r === 3 ? other[1] : base[2]),
    hem: w.small ? 1 : 3,
    skirt: (x, r) => (r === 2 ? ((x & 1) === 0 ? base[2] : other[2]) : (x & 1) === 0 ? base[2] : base[1]),
    leg: (x) => (x < 0 ? other[1] : other[2]),
    shoe: deepen(other[2]),
    head: w.appearance % 3 !== 1 ? { kind: 'hood', c: [base[1], base[2]] } : undefined,
    wrap: [base[0], eye],
  }
}

const voidborn: Make = (w) => {
  const rim = mix('#e9e4ff', w.dye.cloth[0], 0.5)
  return {
    chest: (x, r, waist) =>
      waist ? VOID[2] : x === -2 || x === 2 ? rim : r === 0 ? VOID[0] : x === 0 ? VOID[2] : VOID[1],
    arm: (_side, r) => (r === 1 ? rim : VOID[2]),
    hem: w.small ? 0 : 2,
    skirt: (x) => (x === -2 || x === 2 ? rim : x === 0 ? VOID[2] : VOID[1]),
    leg: (x) => (x < 0 ? VOID[1] : VOID[2]),
    shoe: '#3d3763',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [VOID[1], VOID[2]] } : { kind: 'visor', c: rim },
    wrap: [VOID[0], rim],
  }
}

const chronal: Make = (w) => {
  const base = tint(['#a9dcd3', '#7fbdb2', '#588f86'], w.dye.cloth, 0.25)
  const sand: Pair = ['#d9c4a0', '#b39f7c']
  return {
    chest: (x, r) => {
      const half = Math.max(0, 2 - Math.min(r, w.rows - 1 - r))
      return Math.abs(x) <= half ? (x < 0 ? GOLD[0] : GOLD[1]) : x < 0 ? base[0] : base[1]
    },
    arm: (side, r) => (side < 0 ? base[2] : r === 1 ? base[1] : w.skin[1]),
    hem: 0,
    skirt: skirtOf(base),
    leg: (x, _r, fromFoot) => (x < 0 && fromFoot <= 2 ? LEATHER[1] : x < 0 ? sand[0] : sand[1]),
    shoe: LEATHER[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'band', c: BRONZE[1], gem: GLASS }
        : w.appearance % 3 === 1
          ? { kind: 'hat', c: [BRONZE[1], BRONZE[2]], tall: true }
          : undefined,
    wrap: [base[0], GOLD[1]],
  }
}

const akashic: Make = (w) => {
  const script = '#6a78a8'
  const sash = w.dye.accent === '#f3e8cb' ? w.dye.cloth[1] : w.dye.accent
  const line = (x: number, r: number) =>
    r % 2 === 1 && x !== 2 && wrapped(x + w.appearance) % 3 !== 0
      ? script
      : x < 0
        ? PARCHMENT[0]
        : PARCHMENT[1]
  return {
    chest: (x, r, waist) => (waist || r === 0 ? sash : line(x, r)),
    arm: (side) => (side < 0 ? PARCHMENT[1] : PARCHMENT[2]),
    hem: w.small ? 1 : 3,
    skirt: (x, r) => line(x, r),
    leg: () => PARCHMENT[2],
    shoe: LEATHER[1],
    head: { kind: 'band', c: sash, gem: GOLD[0] },
    wrap: [PARCHMENT[0], script],
  }
}

const entropic: Make = (w) => {
  const skin = w.skin
  const torn = (x: number, r: number) => wrapped(x * 7 + r * 3 + w.appearance) === 0
  return {
    chest: (x, r, waist) =>
      waist
        ? (x & 1) === 0
          ? ASH[2]
          : skin[2]
        : r === 2 && x === 1
          ? EMBER
          : torn(x, r)
            ? skin[1]
            : x < 0
              ? ASH[0]
              : ASH[1],
    arm: (side, r) => (r === 2 ? (side < 0 ? skin[0] : skin[1]) : r === 1 ? ASH[1] : ASH[2]),
    hem: w.small ? 0 : 1,
    skirt: (x) => ((x & 1) === 0 ? ASH[1] : ASH[2]),
    leg: (x, r) => (r === 1 && x < 0 ? skin[1] : x < 0 ? ASH[1] : ASH[2]),
    shoe: skin[2],
    head: w.appearance % 3 === 0 ? { kind: 'hood', c: [ASH[1], ASH[2]] } : undefined,
    wrap: [ASH[0], EMBER],
  }
}

const oneiric: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const cream = '#fbf6ea'
  const stripes = (x: number) => (x & 1 ? cream : x <= 0 ? lit : mid)
  return {
    chest: (x, _r, waist) => (waist ? (x & 1 ? '#e2dcc9' : mid) : stripes(x)),
    arm: (side, r) => (r === 3 ? cream : side < 0 ? mid : shade),
    hem: w.female && !w.small && w.appearance % 3 === 0 ? 3 : 0,
    skirt: (x) => stripes(x),
    leg: (x) => (x === -1 || x === 1 ? cream : mid),
    shoe: w.dye.accent === '#f3e8cb' ? shade : w.dye.accent,
    head: w.appearance % 2 === 0 ? { kind: 'nightcap', c: [lit, mid], tip: cream } : undefined,
    wrap: [cream, mid],
  }
}

const mythic: Make = (w) => {
  const plume = w.dye.cloth[1]
  const skin = w.skin
  return {
    chest: (x, r, waist) =>
      waist
        ? x === 0
          ? GOLD[0]
          : LEATHER[2]
        : x === 0
          ? BRONZE[2]
          : r === 2
            ? BRONZE[1]
            : x < 0
              ? BRONZE[0]
              : BRONZE[1],
    arm: (side, r) => (r === 1 ? BRONZE[1] : side < 0 ? skin[0] : skin[1]),
    hem: w.small ? 1 : w.female ? 2 : 1,
    skirt: w.female
      ? (x) => (x < 0 ? plume : deepen(plume))
      : (x) => ((x & 1) === 0 ? LEATHER[1] : LEATHER[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? (x < 0 ? BRONZE[1] : BRONZE[2]) : x < 0 ? skin[0] : skin[1]),
    shoe: BRONZE[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'crest', shell: [BRONZE[0], BRONZE[1]], c: plume }
        : { kind: 'band', c: GOLD[1] },
    wrap: [BRONZE[0], plume],
  }
}

const demiurge: Make = (w) => {
  const apron = tint(LEATHER, w.dye.cloth, 0.35)
  return {
    chest: (x, r, waist) =>
      waist
        ? x === -2
          ? GOLD[0]
          : x === 2
            ? STEEL[1]
            : LEATHER[2]
        : r === 0
          ? x === 0
            ? w.skin[1]
            : SHIRT
          : x >= -1 && x <= 1
            ? x < 0
              ? apron[0]
              : apron[1]
            : x < 0
              ? SHIRT
              : '#d6d9cf',
    arm: (side, r) => (r === 1 ? '#d6d9cf' : side < 0 ? w.skin[0] : w.skin[1]),
    hem: w.small ? 0 : 2,
    skirt: (x) => (x >= -1 && x <= 1 ? apron[1] : w.dye.legs[1]),
    leg: legs(w.dye.legs),
    shoe: SHOE,
    head: w.appearance % 3 === 0 ? { kind: 'band', c: GOLD[1], gem: STEEL[0] } : undefined,
    wrap: [SHIRT, apron[1]],
  }
}

const pantheon: Make = (w) => {
  const base = tint(w.dye.cloth, '#ffffff', 0.45)
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) =>
      waist ? GOLD[1] : r === 0 ? (x === 2 ? w.skin[1] : GOLD[0]) : x < 0 ? base[0] : base[1],
    arm: (side, r) => (r === 2 ? GOLD[0] : side > 0 ? w.skin[1] : base[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? GOLD[1] : x < 0 ? base[0] : x > 0 ? base[2] : base[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: GOLD[2],
    head: w.appearance % 2 === 0 ? { kind: 'spikes', c: GOLD[0] } : { kind: 'band', c: GOLD[0] },
    wrap: [base[0], GOLD[1]],
  }
}

const omega: Make = (w) => {
  const mark = SUIT_ACCENT[w.appearance]
  const ring = (x: number, r: number) =>
    (r === 1 && x >= -1 && x <= 1) || (r === 2 && (x === -1 || x === 1)) || (r === 3 && x !== 0)
  return {
    chest: (x, r, waist) => (waist ? OMEGA[2] : ring(x, r) ? mark : x < 0 ? OMEGA[0] : OMEGA[1]),
    arm: (side) => (side < 0 ? OMEGA[1] : OMEGA[2]),
    hem: 0,
    skirt: skirtOf(OMEGA),
    leg: sides([OMEGA[1], OMEGA[2]]),
    shoe: '#6c6c74',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [OMEGA[0], OMEGA[1]] } : { kind: 'visor', c: mark },
    wrap: [OMEGA[0], mark],
  }
}

const rebirth: Make = (w) => {
  const base = tint(LINEN, w.dye.cloth, 0.2)
  const skin = w.skin
  const blooms = [LEAF[1], PINK, LEAF[0], '#ffffff', LEAF[1], GOLD[0]]
  const turn = w.appearance
  return {
    chest: (x, r, waist) =>
      waist
        ? x === 1
          ? PINK
          : LEAF[2]
        : (r === 1 && x === -1) || (r === 0 && x === 1)
          ? LEAF[1]
          : r === 2 && x === 0
            ? LEAF[0]
            : x < 0
              ? base[0]
              : base[1],
    arm: (side, r) => (r === 1 ? base[1] : side < 0 ? skin[0] : skin[1]),
    hem: w.small ? 1 : w.female ? 2 : 1,
    skirt: (x, r) => (r === 0 && x === -1 ? LEAF[1] : x < 0 ? base[0] : x > 0 ? base[2] : base[1]),
    leg: (x) => (x < 0 ? skin[0] : skin[1]),
    shoe: skin[2],
    head: { kind: 'wreath', c: blooms.map((_, i) => blooms[(i + turn) % blooms.length]).slice(0, 5) },
    wrap: [base[0], LEAF[1]],
  }
}

export const OUTFITS: readonly Make[] = [
  preStone,
  stone,
  bronze,
  iron,
  classical,
  medieval,
  renaissance,
  industrial,
  modern,
  information,
  atomic,
  space,
  digital,
  quantum,
  solar,
  fusion,
  genetic,
  orbital,
  lunar,
  martian,
  cyber,
  neural,
  posthuman,
  interstellar,
  singularity,
  galactic,
  dyson,
  kardashev2,
  kardashev3,
  stellar,
  nebular,
  universal,
  multiverse,
  transcendent,
  eldritch,
  voidborn,
  chronal,
  akashic,
  entropic,
  oneiric,
  mythic,
  demiurge,
  pantheon,
  omega,
  rebirth,
  ...futureStyles.map((style) => (w: Wearer) => historicalOutfit(w, style)),
]
