import { describe, expect, it } from 'vitest'
import type { WorldState } from '../../../../shared/types'
import {
  collectSettlementLabels,
  fadeSettlementLabels,
  heldSettlementSlots,
  placeLabels,
} from './settlement-label-list'
import { LabelPresence } from '../../label-presence'
import { LABEL_FADE_IN_MS, LABEL_FADE_OUT_MS } from '../../label-presence'
import type { PlacedLabel, SettlementLabel } from '../../settlement-labels'

function world(over: Partial<WorldState> = {}): WorldState {
  return {
    grid: { width: 200, height: 100, origin_x: 0, origin_y: 0 },
    settlements: [
      {
        lineage_id: 'a',
        name: 'Rok',
        tier: 2,
        tier_name: 'village',
        center: [40, 30],
        population: 12,
        building_count: 6,
        capacity: 1,
        score: 1,
      },
      {
        lineage_id: 'b',
        name: 'Mala',
        tier: 5,
        tier_name: 'city',
        center: [60, 30],
        population: 90,
        building_count: 40,
        capacity: 1,
        score: 1,
      },
      {
        lineage_id: 'c',
        name: 'Far',
        tier: 2,
        tier_name: 'village',
        center: [190, 90],
        population: 4,
        building_count: 3,
        capacity: 1,
        score: 1,
      },
      {
        lineage_id: 'd',
        name: 'Bare',
        tier: 0,
        tier_name: 'camp',
        center: [41, 31],
        population: 2,
        building_count: 1,
        capacity: 1,
        score: 1,
      },
    ],
    lineage_names: {},
    ...over,
  } as unknown as WorldState
}

const bounds = { c0: 0, c1: 100, r0: 0, r1: 60 }

describe('settlement labels without the building painter', () => {
  it('letters the ruins of abandoned towns with how far they have fallen, until grass covers them', () => {
    const ruins = [
      { id: 7, name: 'Wagepu', center: [50, 20], stage: 'foundations', abandoned_tick: 0 },
      { id: 8, name: 'Lupif', center: [30, 40], stage: 'overgrown', abandoned_tick: 0 },
    ]
    const near = collectSettlementLabels(world({ ruins } as Partial<WorldState>), bounds, 1)
    const ruin = near.find((l) => l.key === 'ruin:7')
    expect(ruin?.title).toBe('RUINS OF THE WAGEPU')
    expect(ruin?.sub).toBe('only foundations left')
    expect(near.some((l) => l.key === 'ruin:8')).toBe(false)
    const far = collectSettlementLabels(world({ ruins } as Partial<WorldState>), bounds, 0.5)
    expect(far.some((l) => l.key === 'ruin:7')).toBe(false)
  })

  it('writes the role of the town under its name when zoomed in', () => {
    const towns = [
      { id: 1, lineage_id: 'a', center: [40, 30], planned: true, role: 'mining' },
      { id: 2, lineage_id: 'b', center: [60, 30], planned: true, role: 'mixed' },
    ]
    const near = collectSettlementLabels(world({ towns } as Partial<WorldState>), bounds, 1.2)
    expect(near.find((l) => l.title === 'ROK')?.sub).toBe('a mining town')
    expect(near.find((l) => l.title === 'MALA')?.sub).toBe('')
    const far = collectSettlementLabels(world({ towns } as Partial<WorldState>), bounds, 0.8)
    expect(far.find((l) => l.title === 'ROK')?.sub).toBe('')
  })

  it('letters settlement names in capitals, skipping camps and places out of view', () => {
    const labels = collectSettlementLabels(world(), bounds, 1)
    expect(labels.map((l) => l.title)).toEqual(['ROK', 'MALA'])
    expect(labels[1].major).toBe(true)
    expect(labels[0].sub).toBe('')
  })

  it('fades smaller names in near the overview zoom instead of popping in', () => {
    expect(collectSettlementLabels(world(), bounds, 0.3).map((l) => l.title)).toEqual(['MALA'])
    expect(collectSettlementLabels(world(), bounds, 0.72)[0]?.alpha).toBeCloseTo(0.25)
    expect(collectSettlementLabels(world(), bounds, 1)[0]?.alpha).toBe(1)
  })

  it('always names a tribe on the brink, with what threatens it', () => {
    const w = world({
      tribes_in_peril: [{ lineage_id: 'd', population: 2, cause: 'hunger', since: 1 }],
    } as unknown as Partial<WorldState>)
    const labels = collectSettlementLabels(w, bounds, 0.3)
    const peril = labels.find((l) => l.alert)
    expect(peril).toBeDefined()
    expect(peril!.priority).toBeGreaterThan(1_000_000)
    expect(peril!.sub.startsWith('⚠')).toBe(true)
  })

  it('hangs a name on its town centre when the town has one', () => {
    const w = world()
    w.settlements![0] = { ...w.settlements![0], town_center: [20, 10] }
    const [moved, kept] = collectSettlementLabels(w, bounds, 1)
    const [still] = collectSettlementLabels(world(), bounds, 1)
    expect(moved.x).not.toBe(still.x)
    expect(moved.y).toBeLessThan(still.y)
    expect(kept.title).toBe('MALA')
  })

  it('places nearby labels without overlap, most important first', () => {
    const labels = collectSettlementLabels(world(), bounds, 1)
    const placed = placeLabels(labels, 1, (t) => t.length * 6, 1600, 800)
    expect(placed).toHaveLength(2)
    expect(placed[0].title).toBe('MALA')
    const [a, b] = placed
    const overlap = Math.abs(a.cx - b.cx) * 2 < a.w + b.w && Math.abs(a.cy - b.cy) * 2 < a.h + b.h
    expect(overlap).toBe(false)
  })
})

describe('settlement lettering fades in and out', () => {
  const rok: SettlementLabel = {
    key: 'rok',
    title: 'ROK',
    sub: '',
    x: 300,
    y: 300,
    priority: 30,
    rank: 2,
    alpha: 1,
    major: false,
  }
  const measure = () => 30
  const bounds = { w: 2000, h: 1000 }

  it('fades a settlement in as it is placed, and out where it was when it leaves the view', () => {
    const fade = new LabelPresence<PlacedLabel>()
    const placed = placeLabels([rok], 1, measure, bounds.w, bounds.h)
    const alphas: number[] = []
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) {
      const out = fadeSettlementLabels(fade, 1000 + t, [rok], placed)
      alphas.push(out[0]?.alpha ?? 0)
    }
    expect(alphas[0]).toBe(0)
    expect(alphas[alphas.length - 1]).toBeCloseTo(1)

    const leaving: PlacedLabel[] = []
    for (let t = 30; t <= LABEL_FADE_OUT_MS + 30; t += 30) {
      leaving.push(...fadeSettlementLabels(fade, 1000 + LABEL_FADE_IN_MS + t, [], []))
    }
    expect(leaving.length).toBeGreaterThan(1)
    expect(leaving[0].cx).toBe(placed[0].cx)
    expect(leaving[0].cy).toBe(placed[0].cy)
    expect(leaving[leaving.length - 1].alpha).toBeLessThan(leaving[0].alpha)
  })

  it('a settlement still in view that loses its place fades out where it was, not off at once', () => {
    const fade = new LabelPresence<PlacedLabel>()
    const placed = placeLabels([rok], 1, measure, bounds.w, bounds.h)
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) fadeSettlementLabels(fade, 1000 + t, [rok], placed)

    const lost: PlacedLabel[] = []
    for (let t = 30; t <= LABEL_FADE_OUT_MS; t += 30) {
      lost.push(...fadeSettlementLabels(fade, 1000 + LABEL_FADE_IN_MS + t, [rok], []))
    }
    expect(lost.length).toBeGreaterThan(1)
    expect(lost[0].cx).toBe(placed[0].cx)
    expect(lost[0].cy).toBe(placed[0].cy)
    expect(lost[lost.length - 1].alpha).toBeLessThan(lost[0].alpha)
  })

  it('remembers the place each shown settlement took, for the next placement', () => {
    const fade = new LabelPresence<PlacedLabel>()
    const placed = placeLabels([rok], 1, measure, bounds.w, bounds.h, undefined)
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) fadeSettlementLabels(fade, 1000 + t, [rok], placed)
    const held = heldSettlementSlots(fade, [rok])
    expect(held.get('rok')).toBe(placed[0].slot)
  })
})

describe('nation names', () => {
  it('names each nation once, above its capital, before any town name', () => {
    const nations = [
      {
        id: 7,
        name: 'Ovarra',
        colour: 1,
        capital: 1,
        capital_at: [40, 30],
        ruler: 'a',
        members: ['a', 'b'],
        towns: [1, 2],
        founded_tick: 0,
        cohesion: 1,
        relations: [],
      },
      { ...{ id: 8, name: 'Far', capital_at: [400, 30], members: ['z'] } },
    ] as unknown as WorldState['nations']
    const labels = collectSettlementLabels(world({ nations }), bounds, 1)
    const named = labels.filter((l) => l.key?.startsWith('nation:'))
    expect(named.map((l) => l.title)).toEqual(['OVARRA'])
    const rok = labels.find((l) => l.title === 'ROK')!
    expect(named[0]!.x).toBe(rok.x)
    expect(named[0]!.y).toBeLessThan(rok.y)
    expect(named[0]!.priority).toBeGreaterThan(rok.priority)
  })
})

it('shows a town’s own supported historical era up close', () => {
  const w = world()
  w.lineage_era_progress = [
    { lineage_id: 'a', era_name: 'industrial', supported_era: 'industrial', historical_era: 'Motor' },
    { lineage_id: 'b', era_name: 'space', supported_era: 'modern' },
  ] as WorldState['lineage_era_progress']
  const near = collectSettlementLabels(w, bounds, 2)
  expect(near.find((l) => l.title === 'ROK')?.sub).toBe('Motor')
  expect(near.find((l) => l.title === 'MALA')?.sub).toBe('modern')
})
