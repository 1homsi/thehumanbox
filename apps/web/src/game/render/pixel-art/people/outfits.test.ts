import { describe, expect, it } from 'vitest'
import { ERA_ORDER } from '../../../model/era-tier'
import {
  HUMAN_APPEARANCES,
  HUMAN_ATLAS_CELL,
  HUMAN_FEET_ROW,
  HUMAN_HEIGHT,
  HUMAN_SEX_ORDER,
  HUMAN_STAGE_ORDER,
} from '../../character-visuals'
import { figureCell } from './figure'
import { OUTFITS } from './outfits'

const signature = (cell: Map<number, string>) =>
  [...cell]
    .sort((a, b) => a[0] - b[0])
    .map(([k, c]) => `${k}${c}`)
    .join('')

describe('clothing of each era', () => {
  it('has an outfit for every era', () => {
    expect(OUTFITS).toHaveLength(ERA_ORDER.length)
  })

  it('dresses no two eras alike, for any person', () => {
    for (const sex of HUMAN_SEX_ORDER)
      for (const stage of HUMAN_STAGE_ORDER)
        for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++) {
          const seen = new Map<string, number>()
          for (let era = 0; era < ERA_ORDER.length; era++) {
            const key = signature(figureCell(sex, stage, appearance, era, 0, 0))
            const other = seen.get(key)
            expect(
              other,
              `${sex} ${stage} ${appearance}: ${ERA_ORDER[era]} looks like ${ERA_ORDER[other ?? 0]}`,
            ).toBeUndefined()
            seen.set(key, era)
          }
        }
  })

  it('keeps the six appearances of one era apart', () => {
    for (let era = 0; era < ERA_ORDER.length; era++)
      for (const sex of HUMAN_SEX_ORDER) {
        const looks = new Set<string>()
        for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++)
          looks.add(signature(figureCell(sex, 'adult', appearance, era, 0, 0)))
        expect(looks.size, `${ERA_ORDER[era]} ${sex}`).toBe(HUMAN_APPEARANCES)
      }
  })

  it('draws every figure inside its height, standing on the feet row', () => {
    for (let era = 0; era < ERA_ORDER.length; era++)
      for (const sex of HUMAN_SEX_ORDER)
        for (const stage of HUMAN_STAGE_ORDER)
          for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++)
            for (let facing = 0; facing < 2; facing++)
              for (let frame = 0; frame < 4; frame++) {
                const cell = figureCell(sex, stage, appearance, era, facing, frame)
                let top = HUMAN_ATLAS_CELL
                let bottom = 0
                for (const key of cell.keys()) {
                  const y = Math.floor(key / HUMAN_ATLAS_CELL)
                  if (y < top) top = y
                  if (y > bottom) bottom = y
                }
                if (top < HUMAN_FEET_ROW - HUMAN_HEIGHT[stage] || bottom > HUMAN_FEET_ROW || cell.size < 10)
                  throw new Error(`${ERA_ORDER[era]} ${sex} ${stage} ${appearance} spans ${top}..${bottom}`)
              }
  })
})
