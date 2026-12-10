import { describe, expect, it } from 'vitest'
import type { WorldState } from '../../shared/types'
import {
  enqueueFamine,
  famineStages,
  famineStagesOf,
  FAMINE_RECOVERY_TICKS,
  FAMINE_RISK_FOOD,
  watchFamine,
  type FamineWatch,
  type QueuedFamine,
} from './famine-warning'

const org = (lineage_id: string, energy: number, alive = true) => ({ lineage_id, energy, alive })
// The chronicle's `extinct` kind comes with the tribe-history change; this test only needs the shape.
const row = (tick: number, kind: string, word: string | null = null) =>
  ({ tick, kind, other: null, word, x: null, y: null }) as never

/** A frame with the given tribes: food per living tribe, and the rest as the sim reports them. */
function frame(
  tick: number,
  food: Record<string, number>,
  extra: Partial<Pick<WorldState, 'tribes_in_peril' | 'tribe_losses' | 'tribe_chronicle'>> = {},
) {
  const organisms = Object.entries(food).flatMap(([lid, e]) => [org(lid, e), org(lid, e)])
  return {
    tick,
    organisms,
    tribes_in_peril: [],
    tribe_losses: {},
    tribe_chronicle: {},
    ...extra,
  } as unknown as Parameters<typeof watchFamine>[1]
}

describe('famineStages', () => {
  it('leaves out a living, hungry person with no tribe id, and still stages the tribes beside them', () => {
    const world = frame(100, { hungry: FAMINE_RISK_FOOD - 0.1, fed: 0.9 })
    for (const lineage_id of [undefined, null, '', 7]) {
      world.organisms.push({ lineage_id, energy: 0.05, alive: true } as never)
    }
    const stages = famineStages(world)
    expect([...stages]).toEqual([['hungry', 'risk']])
  })

  it('ignores a tribe on the brink of hunger, and a starved-out chronicle, that carry no tribe id', () => {
    const stages = famineStages(
      frame(100, { fed: 0.9 }, {
        tribes_in_peril: [{ cause: 'hunger' }, { lineage_id: '', cause: 'hunger' }],
        tribe_chronicle: { '': [row(90, 'extinct', 'starvation')] },
      } as never),
    )
    expect(stages.size).toBe(0)
  })

  it('puts a tribe losing people when hunger has it on the brink or its losses include starvation', () => {
    const onBrink = famineStages(
      frame(100, { a: 0.8 }, { tribes_in_peril: [{ lineage_id: 'a', cause: 'hunger' }] } as never),
    )
    expect(onBrink.get('a')).toBe('losing')
    const losses = famineStages(frame(100, { b: 0.8 }, { tribe_losses: { b: { starvation: 2 } } }))
    expect(losses.get('b')).toBe('losing')
  })

  it('a tribe on the brink from another cause is not losing people to famine', () => {
    const stages = famineStages(
      frame(100, { a: 0.8 }, { tribes_in_peril: [{ lineage_id: 'a', cause: 'war' }] } as never),
    )
    expect(stages.has('a')).toBe(false)
  })

  it('a tribe whose last member starved is gone; one lost to other causes is not in a famine', () => {
    const stages = famineStages(
      frame(
        100,
        {},
        {
          tribe_chronicle: {
            starved: [row(50, 'extinct', 'starvation')],
            old: [row(60, 'extinct', 'old_age')],
          },
        },
      ),
    )
    expect(stages.get('starved')).toBe('gone')
    expect(stages.has('old')).toBe(false)
  })
})

describe('famineStagesOf', () => {
  it('works out a world frame once and hands the toast and the map tints the same stages', () => {
    const world = frame(100, { hungry: 0.1, fed: 0.9 }, { tribe_losses: { fed: { starvation: 1 } } as never })
    const shared = famineStagesOf(world)
    expect([...shared]).toEqual([...famineStages(world)])
    expect(famineStagesOf(world)).toBe(shared)
    expect(watchFamine(null, world).stages).toBe(shared)
    const next = frame(101, { hungry: 0.9, fed: 0.9 })
    expect(famineStagesOf(next)).not.toBe(shared)
    expect([...famineStagesOf(next)]).toEqual([])
  })
})

describe('watchFamine', () => {
  it('warns only about real tribes when a hungry person arrives with no tribe id, and does not throw', () => {
    const first = watchFamine(null, frame(100, { a: 0.9 }))
    const next = frame(200, { a: FAMINE_RISK_FOOD - 0.1 })
    next.organisms.push({ lineage_id: undefined, energy: 0.05, alive: true } as never)
    const second = watchFamine(first.watch, next)
    expect(second.warnings).toEqual([{ lineage: 'a', stage: 'risk' }])
    expect(second.watch.announced.has(undefined as never)).toBe(false)
  })

  it('learns the state on the first look without warning about what was already true', () => {
    const result = watchFamine(null, frame(100, { hungry: 0.1 }))
    expect(result.warnings).toEqual([])
    expect(result.stages.get('hungry')).toBe('risk')
  })

  it('warns once for each stage a tribe reaches, escalating from risk to losing to gone', () => {
    let watch: FamineWatch | null = watchFamine(null, frame(100, { a: 0.8 })).watch
    const step = (f: ReturnType<typeof frame>) => {
      const r = watchFamine(watch, f)
      watch = r.watch
      return r.warnings
    }
    expect(step(frame(200, { a: 0.1 }))).toEqual([{ lineage: 'a', stage: 'risk' }])
    expect(step(frame(300, { a: 0.1 }))).toEqual([])
    expect(step(frame(400, { a: 0.1 }, { tribe_losses: { a: { starvation: 1 } } }))).toEqual([
      { lineage: 'a', stage: 'losing' },
    ])
    expect(step(frame(500, {}, { tribe_chronicle: { a: [row(500, 'extinct', 'starvation')] } }))).toEqual([
      { lineage: 'a', stage: 'gone' },
    ])
    // Gone stays warned: the next look does not repeat it.
    expect(step(frame(600, {}, { tribe_chronicle: { a: [row(500, 'extinct', 'starvation')] } }))).toEqual([])
  })

  it('a tribe that stays recovered and then falls back into a stage is warned again', () => {
    let watch: FamineWatch | null = watchFamine(null, frame(100, { a: 0.8 })).watch
    watch = watchFamine(watch, frame(200, { a: 0.1 })).watch
    watch = watchFamine(watch, frame(300, { a: 0.9 })).watch
    watch = watchFamine(watch, frame(300 + FAMINE_RECOVERY_TICKS, { a: 0.9 })).watch
    const again = watchFamine(watch, frame(400 + FAMINE_RECOVERY_TICKS, { a: 0.1 }))
    expect(again.warnings).toEqual([{ lineage: 'a', stage: 'risk' }])
  })

  it('a tribe whose food hovers around the risk line is warned once, not on every dip', () => {
    let watch: FamineWatch | null = watchFamine(null, frame(100, { a: 0.8 })).watch
    const warnings = []
    for (let tick = 200; tick < 200 + FAMINE_RECOVERY_TICKS; tick += 50) {
      const food = (tick / 50) % 2 === 0 ? FAMINE_RISK_FOOD - 0.01 : FAMINE_RISK_FOOD + 0.01
      const r = watchFamine(watch, frame(tick, { a: food }))
      watch = r.watch
      warnings.push(...r.warnings)
    }
    expect(warnings).toEqual([{ lineage: 'a', stage: 'risk' }])
  })

  it('a tribe that eases from losing people back to risk is warned again only after staying at risk a while', () => {
    const hunger = { tribes_in_peril: [{ lineage_id: 'a', cause: 'hunger' }] } as unknown as Parameters<
      typeof frame
    >[2]
    let watch: FamineWatch | null = watchFamine(null, frame(100, { a: 0.8 })).watch
    watch = watchFamine(watch, frame(200, { a: 0.1 }, hunger)).watch
    const eased = watchFamine(watch, frame(300, { a: 0.1 }))
    expect(eased.warnings).toEqual([])
    expect(watchFamine(eased.watch, frame(400, { a: 0.1 }, hunger)).warnings).toEqual([])
    const settled = watchFamine(eased.watch, frame(300 + FAMINE_RECOVERY_TICKS, { a: 0.1 }))
    const again = watchFamine(settled.watch, frame(400 + FAMINE_RECOVERY_TICKS, { a: 0.1 }, hunger))
    expect(again.warnings).toEqual([{ lineage: 'a', stage: 'losing' }])
  })

  it('a new world (time went back) starts the watch afresh', () => {
    const first = watchFamine(null, frame(900, { a: 0.8 })).watch
    const replaced = watchFamine(first, frame(10, { a: 0.1 }))
    expect(replaced.warnings).toEqual([])
    expect(replaced.watch.worldTick).toBe(10)
  })
})

describe('enqueueFamine', () => {
  const warn = (id: number): QueuedFamine => ({ id, lineage: `t${id}`, stage: 'risk', count: 1 })

  it('queues warnings while there is room', () => {
    expect(enqueueFamine([warn(1)], [warn(2)], 5).map((q) => q.id)).toEqual([1, 2])
  })

  it('folds warnings past the limit into one summary that counts them, keeping the queue at the limit', () => {
    const queue = enqueueFamine([], [1, 2, 3, 4, 5, 6].map(warn), 5)
    expect(queue).toHaveLength(5)
    expect(queue.slice(0, 4).map((q) => q.lineage)).toEqual(['t3', 't4', 't5', 't6'])
    expect(queue[4]).toMatchObject({ lineage: null, count: 2 })
    // Dismissing one warning by id must never take the summary with it.
    expect(new Set(queue.map((q) => q.id)).size).toBe(queue.length)
  })

  it('adds to the summary already waiting rather than adding a second one', () => {
    const first = enqueueFamine([], [1, 2, 3, 4, 5, 6].map(warn), 5)
    const second = enqueueFamine(first, [warn(7)], 5)
    expect(second).toHaveLength(5)
    expect(second.filter((q) => q.lineage === null)).toEqual([expect.objectContaining({ count: 3 })])
    expect(second.map((q) => q.lineage).slice(0, 4)).toEqual(['t4', 't5', 't6', 't7'])
  })
})
