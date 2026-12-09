import { beforeEach, describe, expect, it } from 'vitest'
import { HUMAN_ATLAS_SLOTS } from '../../character-visuals'
import {
  beginPeoplePass,
  eraBankPixels,
  humanAtlasColumn,
  onPeopleAtlasChange,
  peopleEraSlot,
  resetPeopleAtlas,
} from './atlas'

beforeEach(resetPeopleAtlas)

describe('people atlas slots', () => {
  it('gives each era seen its own bank of eight columns and keeps it', () => {
    expect(humanAtlasColumn(undefined)).toBe(0)
    expect(humanAtlasColumn('pre-stone')).toBe(0)
    expect(humanAtlasColumn('kardashev-2')).toBe(8)
    expect(humanAtlasColumn('kardashev_2', true)).toBe(12)
    expect(humanAtlasColumn('medieval')).toBe(16)
    expect(humanAtlasColumn('pre_stone')).toBe(0)
  })

  it('tells listeners when a new era is painted and not when one is reused', () => {
    let changes = 0
    const stop = onPeopleAtlasChange(() => changes++)
    peopleEraSlot(3)
    peopleEraSlot(3)
    peopleEraSlot(4)
    stop()
    peopleEraSlot(5)
    expect(changes).toBe(2)
  })

  it('reuses a bank only once its era has gone unseen for a whole pass', () => {
    for (let era = 0; era < HUMAN_ATLAS_SLOTS; era++) expect(peopleEraSlot(era)).toBe(era)
    expect(peopleEraSlot(20)).toBe(HUMAN_ATLAS_SLOTS - 1)
    beginPeoplePass()
    for (let era = 1; era < HUMAN_ATLAS_SLOTS; era++) peopleEraSlot(era)
    expect(peopleEraSlot(20)).toBe(HUMAN_ATLAS_SLOTS - 1)
    beginPeoplePass()
    for (let era = 1; era < HUMAN_ATLAS_SLOTS; era++) peopleEraSlot(era)
    expect(peopleEraSlot(20)).toBe(0)
    expect(peopleEraSlot(20)).toBe(0)
  })

  it('paints a different bank for every era', () => {
    const banks = new Set<string>()
    for (const era of [0, 1, 11, 44]) {
      const pixels = eraBankPixels(era)
      expect(pixels.some((v) => v !== 0)).toBe(true)
      banks.add(pixels.join(','))
    }
    expect(banks.size).toBe(4)
  })
})
