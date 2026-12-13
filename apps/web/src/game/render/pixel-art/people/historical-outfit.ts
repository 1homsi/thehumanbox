import type { HistoricalStyle } from '../../../model/historical-styles.ts'
import type { Outfit, Wearer, Head } from './figure.ts'
import { deepen, mix, type Pair } from './colours.ts'

export function historicalOutfit(w: Wearer, style: HistoricalStyle): Outfit {
  const { cut, hat, trim } = style
  const cloth = mix(style.cloth, w.dye.cloth[1], 0.19)
  const shadow = deepen(cloth)
  const light = mix(cloth, '#fff5d4', 0.28)
  const pair: Pair = [light, shadow]
  const heads: Record<typeof hat, Head> = {
    band: { kind: 'band', c: trim, gem: shadow },
    cap: { kind: 'cap', c: [trim, shadow] },
    hood: { kind: 'hood', c: pair },
    visor: { kind: 'visor', c: trim },
    hat: { kind: 'hat', c: [trim, shadow], tall: style.name === 'Steam' },
    wreath: { kind: 'wreath', c: [shadow, trim, cloth, trim, shadow] },
    dome: { kind: 'dome', shell: [light, cloth, shadow], visor: ['#acf4ff', '#365068'] },
    crest: { kind: 'crest', shell: pair, c: trim },
  }
  const shade = (x: number) => (x < 0 ? light : x > 0 ? shadow : cloth)
  const hem = cut === 'robe' ? 3 : cut === 'apron' ? 2 : cut === 'coat' ? 1 : 0
  return {
    head: heads[hat],
    wrap: pair,
    hem: w.small ? Math.min(1, hem) : hem,
    chest(x, r, waist) {
      switch (cut) {
        case 'sash':
          return x === r - 2 || waist ? trim : shade(x)
        case 'apron':
          return r === 0 && Math.abs(x) !== 1 ? w.dye.cloth[1] : waist ? trim : shade(x)
        case 'coat':
          return x === 0 || r === 0 ? trim : shade(x)
        case 'robe':
          return waist || Math.abs(x) === 1 - r ? trim : shade(x)
        case 'vest':
          return x === 0 ? trim : r === 0 ? w.dye.cloth[0] : shade(x)
        case 'suit':
          return waist || (r === 1 && x === 1) ? trim : shade(x)
      }
    },
    skirt: (x, r) => (r === hem - 1 || (cut === 'coat' && x === 0) ? trim : shade(x)),
    arm: (side, r) =>
      cut === 'apron' || cut === 'vest' ? w.dye.cloth[side < 0 ? 0 : 2] : r === 1 ? trim : shade(side),
    leg: (x) => (cut === 'suit' ? shade(x) : w.dye.legs[x < 0 ? 0 : 1]),
    shoe: '#402e2e',
  }
}
