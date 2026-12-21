import { describe, it, expect } from 'vitest'
import { mergeFrame, type MergeCaches } from './merge'
import type { IncomingWorldFrame } from './wire'
import type { OrganismState, AnimalState, Building } from '../shared/types'

function emptyCaches(): MergeCaches {
  return {
    organisms: new Map<string, OrganismState>(),
    animals: new Map<number, AnimalState>(),
    grid: null,
    prevWorld: null,
  }
}

function baseFrame(overrides: Partial<IncomingWorldFrame> = {}): IncomingWorldFrame {
  return {
    frame_id: 1,
    server_sent_at_ms: 0,
    frame_kind: 'delta',
    tick: 0,
    is_day: true,
    day_progress: 0,
    season: 'recovery',
    season_progress: 0,
    drought: false,
    weather: { kind: 'clear', intensity: 0 },
    grid: { width: 4, height: 3, origin_x: 0, origin_y: 0, fire: [], structure: [] },
    organisms_complete: false,
    animals: [],
    animals_complete: false,
    ...overrides,
  }
}

describe('mergeFrame organism handling', () => {
  it('carries lineage word summaries across deltas without organism vocabularies', () => {
    const caches = emptyCaches()
    const words = { lineage: { food: 'mara', home: 'tora' } }
    const first = mergeFrame(
      baseFrame({ frame_kind: 'full', organisms_complete: true, lineage_words: words }),
      caches,
    )
    caches.prevWorld = first.next
    const next = mergeFrame(baseFrame({ frame_id: 2 }), caches)

    expect(first.next.lineage_words).toEqual(words)
    expect(next.next.lineage_words).toEqual(words)
    expect(next.next.organisms).toEqual([])
  })

  it('drops a delta-only org that has no prior cache entry', () => {
    // SoA delta arrives carrying an id the cache has never seen. The
    // cold fields (name, lineage_id, traits) aren't on the wire, so
    // inserting the record would corrupt every downstream renderer
    // that reads those fields off the cached entry. The merge layer
    // should silently drop the orphan and wait for the next full
    // frame to seed the cache.
    const caches = emptyCaches()
    const frame = baseFrame({
      organisms_hot: {
        ids: ['ghost-1'],
        xs: [100],
        ys: [100],
        vxs: [0],
        vys: [0],
        energies: [50],
        hydrations: [50],
        healths: [50],
        thoughts: [],
        infections: [0],
        fear_levels: [0],
        carryings: [0],
        carrying_types: [0],
        pregnants: [false],
        partner_ids: [],
        attracted_tos: [],
      },
    })
    const res = mergeFrame(frame, caches)
    expect(caches.organisms.has('ghost-1')).toBe(false)
    expect(res.next.organisms.length).toBe(0)
  })

  it('seeds the cache on a full frame, then merges subsequent deltas', () => {
    const caches = emptyCaches()
    // Full frame seeds cold fields.
    const fullOrg: OrganismState = {
      id: 'a',
      name: 'Alia',
      lineage_id: 'lin-x',
      x: 50,
      y: 50,
      vx: 0,
      vy: 0,
      energy: 0.8,
      hydration: 0.8,
      health: 0.9,
      age: 100,
      alive: true,
      thought: 'starting',
      infection: 0,
      fear_level: 0,
      carrying: 0,
      carrying_type: 0,
      pregnant: false,
      generation: 1,
      max_age: 5000,
      traits: {
        aggression: 0.5,
        curiosity: 0.5,
        social_tendency: 0.5,
        memory_strength: 0.5,
        resilience: 0.5,
      },
    } as unknown as OrganismState
    const fullFrame = baseFrame({
      frame_kind: 'full',
      organisms_complete: true,
      organisms: [fullOrg],
    })
    mergeFrame(fullFrame, caches)
    expect(caches.organisms.get('a')?.name).toBe('Alia')

    // Delta updates a hot field - cold fields preserved.
    const deltaFrame = baseFrame({
      frame_id: 2,
      organisms_hot: {
        ids: ['a'],
        xs: [600],
        ys: [500],
        vxs: [3],
        vys: [-1],
        energies: [70],
        hydrations: [70],
        healths: [85],
        thoughts: [[0, 'wandering']],
        infections: [0],
        fear_levels: [0],
        carryings: [0],
        carrying_types: [0],
        pregnants: [false],
        partner_ids: [],
        attracted_tos: [],
      },
    })
    mergeFrame(deltaFrame, caches)
    const merged = caches.organisms.get('a')!
    expect(merged.name).toBe('Alia') // cold preserved
    expect(merged.lineage_id).toBe('lin-x') // cold preserved
    expect(merged.x).toBeCloseTo(60, 5) // 600 / 10
    expect(merged.thought).toBe('wandering') // sparse thought applied
    expect(merged.energy).toBeCloseTo(0.7, 5)
  })

  it('carries strategy objectives and campaign history across delta frames', () => {
    const caches = emptyCaches()
    const first = mergeFrame(
      baseFrame({
        lineage_strategies: {
          'lin-a': {
            strategy: 'settle',
            expires_tick: 900,
            started_tick: 300,
            progress: 40,
            target: 100,
            completed: false,
            status: 'active',
          },
        },
        lineage_strategy_history: [
          {
            lineage_id: 'lin-a',
            lineage_name: 'Lineage A',
            strategy: 'explore',
            started_tick: 100,
            ended_tick: 250,
            progress: 60,
            target: 60,
            outcome: 'completed',
            reason: null,
          },
        ],
      }),
      caches,
    )
    caches.prevWorld = first.next

    const inherited = mergeFrame(baseFrame({ frame_id: 2, tick: 301 }), caches)
    expect(inherited.next.lineage_strategies?.['lin-a']?.progress).toBe(40)
    expect(inherited.next.lineage_strategy_history?.[0]?.outcome).toBe('completed')
    caches.prevWorld = inherited.next

    const cleared = mergeFrame(
      baseFrame({
        frame_id: 3,
        tick: 900,
        lineage_strategies: {},
        lineage_strategy_history: [
          {
            lineage_id: 'lin-a',
            lineage_name: 'Lineage A',
            strategy: 'settle',
            started_tick: 300,
            ended_tick: 900,
            progress: 78,
            target: 100,
            outcome: 'expired',
            reason: 'deadline',
          },
        ],
      }),
      caches,
    )
    expect(cleared.next.lineage_strategies).toEqual({})
    expect(cleared.next.lineage_strategy_history?.[0]?.outcome).toBe('expired')
  })
})

describe('mergeFrame null-clear identity stability', () => {
  // A delta whose only content is "this field is now cleared" must not
  // allocate. The server sends the -32768 sentinel every frame for an
  // organism with no wander target, which the wire turns into an explicit
  // `null`. Comparing that `null` against a cached `undefined` with `!==`
  // reported a change forever, so every organism was reallocated 10x/s even
  // when nothing about it had changed.
  const noTargetDelta = (frameId: number) =>
    baseFrame({
      frame_id: frameId,
      organisms_hot: {
        ids: ['a'],
        target_xs: [-32768],
        target_ys: [-32768],
      },
    } as Partial<IncomingWorldFrame>)

  function seed(): { caches: MergeCaches; org: OrganismState } {
    const caches = emptyCaches()
    const org = { id: 'a', name: 'Alia', x: 5, y: 5 } as unknown as OrganismState
    mergeFrame(baseFrame({ frame_kind: 'full', organisms_complete: true, organisms: [org] }), caches)
    return { caches, org: caches.organisms.get('a')! }
  }

  it('does not carry sparse values from one reused SoA row into the next', () => {
    const caches = emptyCaches()
    mergeFrame(
      baseFrame({
        frame_kind: 'full',
        organisms_complete: true,
        organisms: [
          { id: 'a', name: 'Alia' } as unknown as OrganismState,
          { id: 'b', name: 'Bora' } as unknown as OrganismState,
        ],
      }),
      caches,
    )

    mergeFrame(
      baseFrame({
        frame_id: 2,
        organisms_hot: {
          ids: ['a', 'b'],
          thoughts: [[0, 'wandering']],
          partner_ids: [[0, 'b']],
          attracted_tos: [[0, 'b']],
          target_xs: [120, -32768],
          target_ys: [130, -32768],
        },
      } as Partial<IncomingWorldFrame>),
      caches,
    )

    expect(caches.organisms.get('a')).toMatchObject({
      thought: 'wandering',
      partner_id: 'b',
      attracted_to: 'b',
      target_x: 120,
      target_y: 130,
    })
    const second = caches.organisms.get('b')!
    expect('thought' in second).toBe(false)
    expect('partner_id' in second).toBe(false)
    expect('attracted_to' in second).toBe(false)
    expect('target_x' in second).toBe(false)
    expect('target_y' in second).toBe(false)
  })

  it('clears a dissolved partner and a faded attraction on the next delta', () => {
    const caches = emptyCaches()
    mergeFrame(
      baseFrame({
        frame_kind: 'full',
        organisms_complete: true,
        organisms: [
          { id: 'a', name: 'Alia', partner_id: 'b', attracted_to: 'b' } as unknown as OrganismState,
        ],
      }),
      caches,
    )
    expect(caches.organisms.get('a')).toMatchObject({ partner_id: 'b', attracted_to: 'b' })

    // The partner died / the bond dissolved: the sparse lists omit the
    // index (empty here), which is the server's "now unpartnered" signal.
    mergeFrame(
      baseFrame({
        frame_id: 2,
        organisms_hot: {
          ids: ['a'],
          xs: [50],
          ys: [50],
          vxs: [0],
          vys: [0],
          energies: [60],
          hydrations: [60],
          healths: [90],
          thoughts: [],
          infections: [0],
          fear_levels: [0],
          carryings: [0],
          carrying_types: [0],
          pregnants: [false],
          partner_ids: [],
          attracted_tos: [],
          target_xs: [-32768],
          target_ys: [-32768],
        },
      }),
      caches,
    )

    const after = caches.organisms.get('a')!
    expect('partner_id' in after).toBe(false)
    expect('attracted_to' in after).toBe(false)
  })

  it('keeps a cached partner when the delta omits the partner columns', () => {
    const caches = emptyCaches()
    mergeFrame(
      baseFrame({
        frame_kind: 'full',
        organisms_complete: true,
        organisms: [
          { id: 'a', name: 'Alia', partner_id: 'b', attracted_to: 'b' } as unknown as OrganismState,
        ],
      }),
      caches,
    )

    // A frame with no partner column at all means "unchanged"; only a present
    // list that omits the index means "unset".
    mergeFrame(
      baseFrame({
        frame_id: 2,
        organisms_hot: {
          ids: ['a'],
          xs: [50],
          ys: [50],
          target_xs: [-32768],
          target_ys: [-32768],
        },
      } as Partial<IncomingWorldFrame>),
      caches,
    )

    const after = caches.organisms.get('a')!
    expect(after.partner_id).toBe('b')
    expect(after.attracted_to).toBe('b')
  })

  it('reuses the cached organism when the wire clears a never-set field', () => {
    const { caches, org } = seed()
    expect('target_x' in org).toBe(false)

    mergeFrame(noTargetDelta(2), caches)
    const after1 = caches.organisms.get('a')!
    expect(after1).toBe(org)
    expect('target_x' in after1).toBe(false)

    // And it stays stable over many frames, not just the first.
    for (let i = 3; i < 25; i++) mergeFrame(noTargetDelta(i), caches)
    expect(caches.organisms.get('a')).toBe(org)
  })

  it('still clears a field that was previously set', () => {
    const caches = emptyCaches()
    const org = { id: 'a', name: 'Alia', target_x: 40 } as unknown as OrganismState
    mergeFrame(baseFrame({ frame_kind: 'full', organisms_complete: true, organisms: [org] }), caches)
    expect(caches.organisms.get('a')!.target_x).toBe(40)

    mergeFrame(noTargetDelta(2), caches)
    const after = caches.organisms.get('a')!
    expect('target_x' in after).toBe(false)
  })

  it('keeps identity across a clear-then-reassert cycle', () => {
    const caches = emptyCaches()
    const org = { id: 'a', name: 'Alia' } as unknown as OrganismState
    mergeFrame(baseFrame({ frame_kind: 'full', organisms_complete: true, organisms: [org] }), caches)
    mergeFrame(noTargetDelta(2), caches)
    const cleared = caches.organisms.get('a')!

    // A real target reappears, then is cleared again. The second clear must
    // reuse the object the reassert produced.
    mergeFrame(
      baseFrame({
        frame_id: 3,
        organisms_hot: { ids: ['a'], target_xs: [120], target_ys: [-32768] },
      } as Partial<IncomingWorldFrame>),
      caches,
    )
    const reasserted = caches.organisms.get('a')!
    expect(reasserted).not.toBe(cleared)
    expect(reasserted.target_x).toBe(120)

    // Clearing a field that *was* set is a real change, so it allocates.
    mergeFrame(noTargetDelta(4), caches)
    const recleared = caches.organisms.get('a')!
    expect(recleared).not.toBe(reasserted)
    expect('target_x' in recleared).toBe(false)

    // From here on the field is absent again, so clears must be free.
    for (let i = 5; i < 30; i++) mergeFrame(noTargetDelta(i), caches)
    expect(caches.organisms.get('a')).toBe(recleared)
  })
})

describe('mergeFrame person facts', () => {
  const FACTS = {
    custom_name: 'Mira',
    is_leader: true,
    religion_id: 'rel1',
    piety: 0.4,
    literacy: 0.7,
    degrees: ['law'],
    diseases: [{ kind: 'plague', started_tick: 40 }],
  }
  const full = (rows: object[], frameId = 1) =>
    baseFrame({
      frame_id: frameId,
      frame_kind: 'full',
      organisms_complete: true,
      organisms: rows as OrganismState[],
    })
  const delta = (hot: object) => baseFrame({ frame_id: 2, organisms_hot: hot as never })

  it('takes a full row without facts as cleared, and keeps the cold fields it does not send', () => {
    const caches = emptyCaches()
    mergeFrame(full([{ id: 'a', name: 'Alia', x: 1, ...FACTS }]), caches)
    expect(caches.organisms.get('a')).toMatchObject(FACTS)

    // The server's periodic full: hot fields and facts only. The sickness is over, another leads.
    mergeFrame(full([{ id: 'a', x: 2, custom_name: 'Mira', religion_id: 'rel2', piety: 0.2 }], 2), caches)
    expect(caches.organisms.get('a')).toEqual({
      id: 'a',
      name: 'Alia',
      x: 2,
      custom_name: 'Mira',
      religion_id: 'rel2',
      piety: 0.2,
    })
  })

  it('applies changed facts from a delta to that person only, clearing what it leaves out', () => {
    const caches = emptyCaches()
    mergeFrame(
      full([
        { id: 'a', name: 'Alia', ...FACTS },
        { id: 'b', name: 'Bora', ...FACTS },
        { id: 'c', name: 'Cato' },
      ]),
      caches,
    )
    const [b, c] = [caches.organisms.get('b'), caches.organisms.get('c')]
    mergeFrame(delta({ ids: ['a', 'b', 'c'], facts: [[0, { custom_name: 'Ada' }]] }), caches)
    expect(caches.organisms.get('a')).toEqual({ id: 'a', name: 'Alia', custom_name: 'Ada' })
    expect(caches.organisms.get('b')).toBe(b)
    expect(caches.organisms.get('c')).toBe(c)

    mergeFrame(delta({ ids: ['c'], facts: [[0, { is_leader: true }]] }), caches)
    expect(caches.organisms.get('c')).toEqual({ id: 'c', name: 'Cato', is_leader: true })
  })

  it('leaves facts alone when a delta has no facts column or an empty one', () => {
    const caches = emptyCaches()
    mergeFrame(full([{ id: 'a', name: 'Alia', ...FACTS }]), caches)
    const before = caches.organisms.get('a')
    mergeFrame(delta({ ids: ['a'] }), caches)
    mergeFrame(delta({ ids: ['a'], facts: [] }), caches)
    expect(caches.organisms.get('a')).toBe(before)
  })
})

describe('mergeFrame trade network handling', () => {
  it('retains moving routes across sparse deltas and accepts authoritative empty arrays', () => {
    const caches = emptyCaches()
    const tradeRoutes = [
      {
        id: 3,
        lineage_a: 'lin-a',
        lineage_b: 'lin-b',
        a_center: [10, 20] as [number, number],
        b_center: [80, 90] as [number, number],
        established_tick: 100,
        last_dispatch_tick: 120,
        deliveries: 2,
        volume: 5,
      },
    ]
    const caravans = [
      {
        id: 4,
        route_id: 3,
        sender_lineage: 'lin-a',
        receiver_lineage: 'lin-b',
        sender_org_id: 'org-a',
        cargo: 'food',
        amount: 2,
        unit_price: 3,
        departed_tick: 120,
        arrives_tick: 240,
        from: [10, 20] as [number, number],
        to: [80, 90] as [number, number],
      },
    ]

    const first = mergeFrame(baseFrame({ frame_kind: 'full', trade_routes: tradeRoutes, caravans }), caches)
    caches.prevWorld = first.next
    const sparse = mergeFrame(baseFrame({ frame_id: 2, tick: 121 }), caches)
    expect(sparse.next.trade_routes).toBe(tradeRoutes)
    expect(sparse.next.caravans).toBe(caravans)

    caches.prevWorld = sparse.next
    const arrived = mergeFrame(
      baseFrame({ frame_id: 3, tick: 240, trade_routes: tradeRoutes, caravans: [] }),
      caches,
    )
    expect(arrived.next.trade_routes).toBe(tradeRoutes)
    expect(arrived.next.caravans).toEqual([])
  })
})

describe('mergeFrame civilization state handling', () => {
  it('preserves cold civilization payloads across deltas and accepts authoritative empty updates', () => {
    const caches = emptyCaches()
    const territory = {
      claimed: [{ lid: 'lin-x', tiles: [[2, 3] as [number, number]] }],
      contested: [] as [number, number][],
    }
    const trades = [
      {
        tick: 1,
        buyer_id: 'a',
        seller_id: 'b',
        good: 'grain',
        amount: 2,
        price: 4,
      },
    ]
    const governments = [{ lineage_id: 'lin-x', kind: 'council', laws: ['commons'] }]
    const artworks = [
      {
        id: 1,
        kind: 'mural',
        title: 'Dawn',
        creator_name: 'Alia',
        x: 2,
        y: 3,
      },
    ]
    const buildings: Building[] = [
      {
        id: 9,
        kind: 'house',
        x: 2,
        y: 3,
        condition: 1,
        damage: 0.6,
        integrity: 0.4,
        ruined: false,
        repairing: true,
      },
    ]

    const full = mergeFrame(
      baseFrame({
        frame_kind: 'full',
        territory,
        trades,
        governments,
        artworks,
        buildings,
      }),
      caches,
    )
    expect(full.next.territory).toBe(territory)
    expect(full.next.trades).toBe(trades)
    expect(full.next.governments).toBe(governments)
    expect(full.next.artworks).toBe(artworks)
    expect(full.next.buildings).toBe(buildings)

    caches.prevWorld = full.next
    const delta = mergeFrame(baseFrame({ frame_id: 2, tick: 2 }), caches)
    expect(delta.next.territory).toBe(territory)
    expect(delta.next.trades).toBe(trades)
    expect(delta.next.governments).toBe(governments)
    expect(delta.next.artworks).toBe(artworks)
    expect(delta.next.buildings).toBe(buildings)

    caches.prevWorld = delta.next
    const rebuiltBuildings: Building[] = [
      {
        ...buildings[0],
        damage: 0,
        integrity: 1,
        repairing: false,
      },
    ]
    const rebuilt = mergeFrame(
      baseFrame({
        frame_id: 3,
        tick: 3,
        buildings: rebuiltBuildings,
      }),
      caches,
    )
    expect(rebuilt.next.buildings).toBe(rebuiltBuildings)

    caches.prevWorld = rebuilt.next
    const cleared = mergeFrame(
      baseFrame({
        frame_id: 4,
        frame_kind: 'full',
        tick: 4,
        territory: { claimed: [], contested: [] },
        trades: [],
        governments: [],
        artworks: [],
        buildings: [],
      }),
      caches,
    )
    expect(cleared.next.territory).toEqual({ claimed: [], contested: [] })
    expect(cleared.next.trades).toEqual([])
    expect(cleared.next.governments).toEqual([])
    expect(cleared.next.artworks).toEqual([])
    expect(cleared.next.buildings).toEqual([])
  })
})

describe('mergeFrame world swaps', () => {
  it('clears the lost banner when a live world replaces a lost one', () => {
    const caches = emptyCaches()
    const lost = mergeFrame(
      baseFrame({ frame_kind: 'full', organisms_complete: true, lost_tick: 900, featured_org_id: 'old' }),
      caches,
    )
    caches.prevWorld = lost.next
    expect(lost.next.lost_tick).toBe(900)

    const live = mergeFrame(
      baseFrame({ frame_id: 2, frame_kind: 'full', organisms_complete: true, lost_tick: null }),
      caches,
    )
    expect(live.next.lost_tick).toBeNull()
    expect(live.next.featured_org_id).toBeUndefined()
  })

  it('keeps the lost tick and featured person across deltas that omit them', () => {
    const caches = emptyCaches()
    const first = mergeFrame(
      baseFrame({ frame_kind: 'full', organisms_complete: true, lost_tick: 900, featured_org_id: 'ada' }),
      caches,
    )
    caches.prevWorld = first.next
    const delta = mergeFrame(baseFrame({ frame_id: 2 }), caches)
    expect(delta.next.lost_tick).toBe(900)
    expect(delta.next.featured_org_id).toBe('ada')
  })

  it('takes a new featured person from a deep frame', () => {
    const caches = emptyCaches()
    caches.prevWorld = mergeFrame(
      baseFrame({ frame_kind: 'full', organisms_complete: true, lost_tick: null, featured_org_id: 'ada' }),
      caches,
    ).next
    const next = mergeFrame(
      baseFrame({
        frame_id: 2,
        frame_kind: 'full',
        organisms_complete: true,
        lost_tick: null,
        featured_org_id: 'bo',
      }),
      caches,
    )
    expect(next.next.featured_org_id).toBe('bo')
  })
})
it('retains actual market and food readings only until replaced', () => {
  const caches = emptyCaches()
  const labor = {
    a: {
      workers: 12,
      seeking: 3,
      broke: 2,
      sales: [0, 0, 2, 4, 8, 3, 1],
      days: 5,
      receipts: 2,
      recession: false,
      rebound: 0,
      normal_sales: 0,
    },
  }
  const readings = {
    labor,
    lineage_inequality: [{ lineage_id: 'a', gini: 0.4, people: 12 }],
    lineage_food_stores: [{ lineage_id: 'a', stock: 8 }],
    lineage_bread_stores: [{ lineage_id: 'a', loaves: 2 }],
  }
  caches.prevWorld = mergeFrame(baseFrame({ ...readings, frame_kind: 'full' }), caches).next
  const delta = mergeFrame(baseFrame({ frame_id: 2 }), caches).next
  expect(delta).toMatchObject(readings)
  caches.prevWorld = delta
  const reset = mergeFrame(baseFrame({ frame_id: 3, labor: {}, lineage_food_stores: [] }), caches).next
  expect(reset.labor).toEqual({})
  expect(reset.lineage_food_stores).toEqual([])
})

describe('mergeFrame wars, grudges and unrest', () => {
  it('keeps them across deltas and takes a full frame that empties them', () => {
    const caches = emptyCaches()
    const war = { id: 1, attacker: 'a', defender: 'b', allies: [], reason: 'land', started_tick: 0, score: 0 }
    const reasons = [{ a: 'a', b: 'b', reasons: [{ kind: 'raid', weight: -0.5, count: 2 }] }]
    const unrest = [{ lineage_id: 'a', state: 'brink' as const }]
    const full = { frame_kind: 'full' as const, organisms_complete: true }
    const step = (over: Partial<IncomingWorldFrame>) =>
      (caches.prevWorld = mergeFrame(baseFrame(over), caches).next)

    // A server from before these existed.
    expect(step(full).wars).toBeUndefined()
    step({ ...full, frame_id: 2, wars: [war], relation_reasons: reasons, lineage_unrest: unrest })
    expect(step({ frame_id: 3 })).toMatchObject({
      wars: [war],
      relation_reasons: reasons,
      lineage_unrest: unrest,
    })
    expect(step({ ...full, frame_id: 4, wars: [], relation_reasons: [], lineage_unrest: [] })).toMatchObject({
      wars: [],
      relation_reasons: [],
      lineage_unrest: [],
    })
  })
})
