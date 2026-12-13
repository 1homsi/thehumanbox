import { describe, expect, it } from 'vitest'
import { historicalStyles } from '../../../model/historical-styles'
import { ERA_BRANCHES, branchOf, lookIndex, lookOfName, historicalLook } from '../../../model/era-branches'
import { ERA_ORDER } from '../../../model/era-tier'
import {
  HUMAN_APPEARANCES,
  HUMAN_ATLAS_CELL,
  HUMAN_FEET_ROW,
  HUMAN_HEIGHT,
  HUMAN_SEX_ORDER,
  HUMAN_STAGE_ORDER,
} from '../../character-visuals'
import { INK_HEX } from './colours'
import { figureCell } from './figure'
import { OUTFITS } from './outfits'
import { BRANCH_OUTFITS } from './outfits-branches'

const signature = (cell: Map<number, string>) =>
  [...cell]
    .sort((a, b) => a[0] - b[0])
    .map(([k, c]) => `${k}${c}`)
    .join('')

const DRAWN_BRANCHES = ERA_BRANCHES.filter((b) => b.name in BRANCH_OUTFITS)
const LOOKS = [
  ...ERA_ORDER.map((_, era) => era),
  ...historicalStyles.map((s) => lookOfName(s.name)),
  ...DRAWN_BRANCHES.map((b) => lookIndex(ERA_ORDER[b.step], b.name)),
]
const nameOf = (look: number) => historicalLook(look)?.name ?? branchOf(look)?.name ?? ERA_ORDER[look]

describe('clothing of each era', { timeout: 60_000 }, () => {
  it('has an outfit for every era', () => {
    expect(OUTFITS).toHaveLength(ERA_ORDER.length)
  })

  it('dresses no two eras alike, for any person', () => {
    for (const sex of HUMAN_SEX_ORDER)
      for (const stage of HUMAN_STAGE_ORDER)
        for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++) {
          const seen = new Map<string, number>()
          for (const era of LOOKS) {
            const key = signature(figureCell(sex, stage, appearance, era, 0, 0))
            const other = seen.get(key)
            if (other !== undefined)
              throw new Error(`${sex} ${stage} ${appearance}: ${nameOf(era)} looks like ${nameOf(other)}`)
            seen.set(key, era)
          }
        }
  })

  it('keeps the six appearances of one era apart', () => {
    for (const era of LOOKS)
      for (const sex of HUMAN_SEX_ORDER) {
        const looks = new Set<string>()
        for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++)
          looks.add(signature(figureCell(sex, 'adult', appearance, era, 0, 0)))
        expect(looks.size, `${nameOf(era)} ${sex}`).toBe(HUMAN_APPEARANCES)
      }
  })

  it('draws every figure inside its height, standing on the feet row', () => {
    for (const era of LOOKS)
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
                  throw new Error(`${nameOf(era)} ${sex} ${stage} ${appearance} spans ${top}..${bottom}`)
              }
  })

  it('keeps the bottom row of a skirt while walking', () => {
    const lowestFull = (cell: Map<number, string>) => {
      for (let y = HUMAN_FEET_ROW; y >= 0; y--) {
        const row = [-2, -1, 0, 1, 2].map((x) => cell.get(y * HUMAN_ATLAS_CELL + 16 + x))
        if (row.every((c) => c && c !== INK_HEX)) return row.join()
      }
      return ''
    }
    for (const era of LOOKS)
      for (const sex of HUMAN_SEX_ORDER)
        for (const stage of HUMAN_STAGE_ORDER) {
          if (stage === 'infant' || stage === 'child') continue
          const standing = lowestFull(figureCell(sex, stage, 0, era, 0, 0))
          const walking = lowestFull(figureCell(sex, stage, 0, era, 0, 2))
          if (standing !== walking)
            throw new Error(`${nameOf(era)} ${sex} ${stage}: ${standing} vs ${walking}`)
        }
  })

  it('has clothing only for branch eras that exist', () => {
    const known = new Set(ERA_BRANCHES.map((b) => b.name))
    expect(Object.keys(BRANCH_OUTFITS).filter((name) => !known.has(name))).toEqual([])
  })

  it('dresses a branch era with no clothing of its own as its step', () => {
    const plain = ERA_BRANCHES.find((b) => !(b.name in BRANCH_OUTFITS))
    if (!plain) return
    const look = lookIndex(ERA_ORDER[plain.step], plain.name)
    expect(signature(figureCell('female', 'adult', 0, look, 0, 0))).toBe(
      signature(figureCell('female', 'adult', 0, plain.step, 0, 0)),
    )
  })
})
