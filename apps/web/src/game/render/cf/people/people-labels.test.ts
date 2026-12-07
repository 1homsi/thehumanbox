import { describe, expect, it } from 'vitest'
import type { OrganismState } from '../../../../shared/types'
import { LABEL_FADE_IN_MS, LABEL_FADE_OUT_MS, LabelPresence } from '../../label-presence'
import {
  nameVisibilityAlpha,
  paintPeopleLabels,
  type HeldLabel,
  type PeopleLabelInput,
  type PeopleLabelSource,
} from './people-labels'

interface Call {
  fn: string
  args: unknown[]
}

/** A context that records every call and remembers assigned properties. */
function recording() {
  const calls: Call[] = []
  const state: Record<string, unknown> = {}
  const ctx = new Proxy(state, {
    get: (t, key: string) => (key in t ? t[key] : (...args: unknown[]) => calls.push({ fn: key, args })),
    set: (t, key: string, value) => ((t[key] = value), true),
  }) as unknown as CanvasRenderingContext2D
  return { ctx, calls, texts: () => calls.filter((c) => c.fn === 'fillText').map((c) => c.args[0] as string) }
}

function org(id: string, x: number, y: number, extra: Partial<OrganismState> = {}): OrganismState {
  return {
    id,
    name: id.toUpperCase(),
    alive: true,
    x,
    y,
    sex: 'female',
    age: 900,
    energy: 0.9,
    hydration: 0.9,
    health: 0.9,
    infection: 0,
    thought: '',
    lineage_id: 'L',
    ...extra,
  } as unknown as OrganismState
}

function source(orgs: OrganismState[], hidden: number[] = []): PeopleLabelSource {
  return {
    orgs,
    px: orgs.map((o) => o.x * 8 + 4),
    py: orgs.map((o) => o.y * 8 + 4),
    hidden: orgs.map((_, i) => (hidden.includes(i) ? 1 : 0)),
    phase: orgs.map(() => 0),
    step: { flipped: orgs.map(() => 0), movedAt: orgs.map(() => -Infinity) },
  }
}

function input(over: Partial<PeopleLabelInput> & { people: PeopleLabelSource }): PeopleLabelInput {
  return {
    selectedId: null,
    focus: 'all',
    viewFlags: { names: true, thoughts: true, hideUI: false },
    zoom: 3,
    now: 5000,
    prayers: undefined,
    vehicles: undefined,
    settlementLabels: [],
    window: { c0: 0, c1: 100, r0: 0, r1: 100 },
    ox: 0,
    oy: 0,
    ...over,
  }
}

describe('people labels', () => {
  it('shows unselected names only close up, never at the standard zoom (#883)', () => {
    expect(nameVisibilityAlpha(0.7)).toBe(0)
    expect(nameVisibilityAlpha(1)).toBe(0)
    expect(nameVisibilityAlpha(1.5)).toBe(0)
    expect(nameVisibilityAlpha(2)).toBe(0)
    expect(nameVisibilityAlpha(2.4)).toBe(1)
  })

  it('writes a name above each person when zoomed in', () => {
    const r = recording()
    paintPeopleLabels(r.ctx, input({ people: source([org('ada', 10, 10), org('bo', 30, 30)]) }))
    expect(r.texts()).toEqual(['ADA', 'BO'])
  })

  it('outlines the name in black before filling it white', () => {
    const r = recording()
    paintPeopleLabels(r.ctx, input({ people: source([org('ada', 10, 10)]) }))
    const strokeAt = r.calls.findIndex((c) => c.fn === 'strokeText')
    const fillAt = r.calls.findIndex((c) => c.fn === 'fillText')
    expect(strokeAt).toBeGreaterThanOrEqual(0)
    expect(strokeAt).toBeLessThan(fillAt)
  })

  it('draws nothing zoomed out unless someone is selected', () => {
    const people = source([org('ada', 10, 10)])
    const none = recording()
    paintPeopleLabels(none.ctx, input({ people, zoom: 0.4 }))
    expect(none.calls).toHaveLength(0)
    const selected = recording()
    paintPeopleLabels(selected.ctx, input({ people, zoom: 0.4, selectedId: 'ada' }))
    expect(selected.texts()).toEqual(['ADA'])
  })

  it('skips people resting indoors and people off screen', () => {
    const r = recording()
    paintPeopleLabels(
      r.ctx,
      input({
        people: source([org('in', 10, 10), org('out', 200, 10), org('seen', 20, 20)], [0]),
      }),
    )
    expect(r.texts()).toEqual(['SEEN'])
  })

  it('leaves out a name that would sit on a town name, but never the selected person', () => {
    const people = source([org('ada', 10, 10)])
    const label = { cx: 84, cy: 70, w: 120, h: 30 } as never
    const hidden = recording()
    paintPeopleLabels(hidden.ctx, input({ people, settlementLabels: [label] }))
    expect(hidden.texts()).toEqual([])
    const shown = recording()
    paintPeopleLabels(shown.ctx, input({ people, settlementLabels: [label], selectedId: 'ada' }))
    expect(shown.texts()).toContain('ADA')
  })

  it('shows the selected person thought, and everyone only at full detail', () => {
    const people = source([org('ada', 10, 10, { thought: 'looking for water' })])
    const close = recording()
    paintPeopleLabels(close.ctx, input({ people, zoom: 5 }))
    expect(close.texts()).toContain('looking for water')
    const mid = recording()
    paintPeopleLabels(mid.ctx, input({ people, zoom: 1.5 }))
    expect(mid.texts()).not.toContain('looking for water')
    const picked = recording()
    paintPeopleLabels(picked.ctx, input({ people, zoom: 1.5, selectedId: 'ada' }))
    expect(picked.texts()).toContain('looking for water')
  })

  it('writes a work pose straight into the sprite sink when it is given one, and still names the worker', () => {
    const worker = org('ada', 10, 10, { thought: 'chopping wood' })
    const solids: number[][] = []
    const poses = { solid: (...args: number[]) => solids.push(args) }
    const flags = { names: false, thoughts: false, hideUI: false }
    const quiet = recording()
    paintPeopleLabels(quiet.ctx, input({ people: source([worker]), viewFlags: flags, poses }))
    // A handle and a head, with no canvas calls for them.
    expect(solids).toHaveLength(2)
    expect(quiet.calls.filter((c) => c.fn === 'fillRect' || c.fn === 'rotate')).toHaveLength(0)
    // Fishing is strokes: it still goes through the canvas painter.
    const fisher = org('ada', 10, 10, { thought: 'fishing' })
    const strokes = recording()
    paintPeopleLabels(strokes.ctx, input({ people: source([fisher]), viewFlags: flags, poses }))
    expect(strokes.calls.some((c) => c.fn === 'stroke')).toBe(true)
    // The name still draws through the canvas calls beside the pose.
    const named = recording()
    paintPeopleLabels(
      named.ctx,
      input({ people: source([worker]), poses, viewFlags: { names: true, thoughts: false, hideUI: false } }),
    )
    expect(named.texts()).toEqual(['ADA'])
  })

  it('draws a work pose for someone working, and the prayer glyph for a praying tribe', () => {
    const worker = org('ada', 10, 10, { thought: 'chopping wood' })
    const poses = recording()
    paintPeopleLabels(
      poses.ctx,
      input({ people: source([worker]), viewFlags: { names: false, thoughts: false, hideUI: false } }),
    )
    expect(poses.calls.some((c) => c.fn === 'rotate' || c.fn === 'fillRect')).toBe(true)

    const prayer = { lineage_id: 'L', x: 10, y: 10 } as never
    const wantGlyph = org('ada', 10, 10)
    // The glyph appears for people whose id characters sum to an even seed.
    const seeds = [wantGlyph].map((o) => o.id.charCodeAt(0) + o.id.charCodeAt(o.id.length - 1))
    expect(seeds[0] % 2).toBe(0)
    const praying = recording()
    paintPeopleLabels(
      praying.ctx,
      input({
        people: source([wantGlyph]),
        prayers: [prayer],
        viewFlags: { names: false, thoughts: false, hideUI: false },
      }),
    )
    expect(praying.calls.filter((c) => c.fn === 'fillRect')).toHaveLength(4)
    const quiet = recording()
    paintPeopleLabels(
      quiet.ctx,
      input({
        people: source([wantGlyph]),
        prayers: [prayer],
        viewFlags: { names: false, thoughts: false, hideUI: true },
      }),
    )
    expect(quiet.calls.filter((c) => c.fn === 'fillRect')).toHaveLength(0)
  })
})

describe('people labels as text runs', () => {
  it('places each name and thought where the canvas painter drew it, in the same order', () => {
    const people = source([
      org('ada', 10, 10, { thought: 'chopping wood' }),
      org('bo', 30, 30, { thought: 'resting' }),
      org('cy', 50, 12),
    ])
    for (const selectedId of [null, 'bo']) {
      const canvas = recording()
      paintPeopleLabels(canvas.ctx, input({ people, selectedId }))
      const drawn = canvas.calls
        .filter((c) => c.fn === 'fillText')
        .map((c) => [c.args[0], c.args[1], c.args[2]])
      const runs: unknown[][] = []
      const names = {
        text: (text: string, x: number, y: number, style: string, alpha: number) =>
          runs.push([text, x, y, style, alpha]),
      }
      paintPeopleLabels(recording().ctx, input({ people, selectedId, names }))
      expect(runs.map((r) => r.slice(0, 3))).toEqual(drawn)
    }
  })

  it('gives the selected person the bold name and the full thought, and dims everyone out of focus', () => {
    const runs: unknown[][] = []
    const names = {
      text: (text: string, x: number, y: number, style: string, alpha: number) =>
        runs.push([text, x, y, style, alpha]),
    }
    paintPeopleLabels(
      recording().ctx,
      input({
        people: source([org('ada', 10, 10, { thought: 'chopping wood' }), org('bo', 30, 30)]),
        selectedId: 'ada',
        focus: 'hungry',
        names,
      }),
    )
    expect(runs[0][3]).toBe('nameSelected')
    expect(runs[1][3]).toBe('thoughtSelected')
    expect(runs[2][3]).toBe('name')
    expect(runs[2][4]).toBeCloseTo(0.12)
  })
})

interface NameCall {
  text: string
  x: number
  y: number
  style: string
  alpha: number
  slot: number
}

/** Paints names into a recording sink, so each name's opacity and place can be checked. */
function paintNames(
  people: PeopleLabelSource,
  now: number,
  fade?: LabelPresence<HeldLabel>,
  over: Partial<PeopleLabelInput> = {},
): NameCall[] {
  const calls: NameCall[] = []
  const names = {
    text: (text: string, x: number, y: number, style: string, alpha: number, slot: number) =>
      void calls.push({ text, x, y, style, alpha, slot }),
  }
  paintPeopleLabels(
    recording().ctx,
    input({ people, names: names as PeopleLabelInput['names'], fade, now, ...over }),
  )
  return calls
}

describe('people labels fade and hold', () => {
  it('fades a name in over the fade-in time instead of showing it at once', () => {
    const fade = new LabelPresence<HeldLabel>()
    const people = source([org('ada', 10, 10)])
    const alphas: number[] = []
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) alphas.push(paintNames(people, 5000 + t, fade)[0].alpha)
    expect(alphas[0]).toBe(0)
    expect(alphas[3]).toBeCloseTo(0.5, 1)
    expect(alphas[alphas.length - 1]).toBeCloseTo(1)
    expect([...alphas].sort((a, b) => a - b)).toEqual(alphas)
  })

  it('draws a name at full strength straight away when there is no fade to read', () => {
    expect(paintNames(source([org('ada', 10, 10)]), 5000)[0].alpha).toBe(1)
  })

  it('keeps a name that walks off screen where it was, and fades it out', () => {
    const fade = new LabelPresence<HeldLabel>()
    const shown = source([org('ada', 10, 10)])
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) paintNames(shown, 5000 + t, fade)
    const before = paintNames(shown, 5000 + LABEL_FADE_IN_MS + 30, fade)[0]
    // She is off screen now: nobody asks for her name, so it stays at the spot it was drawn and fades.
    const gone = source([org('ada', 10, 10)], [0])
    const leaving: NameCall[] = []
    for (let t = 60; t <= LABEL_FADE_OUT_MS + 60; t += 30) {
      leaving.push(...paintNames(gone, 5000 + LABEL_FADE_IN_MS + t, fade))
    }
    expect(leaving.length).toBeGreaterThan(1)
    for (const call of leaving) {
      expect(call.text).toBe('ADA')
      expect(call.slot).toBe(-1)
      expect(call.x).toBe(before.x)
      expect(call.y).toBe(before.y)
    }
    const alphas = leaving.map((c) => c.alpha)
    expect([...alphas].sort((a, b) => b - a)).toEqual(alphas)
    expect(alphas[alphas.length - 1]).toBeLessThan(alphas[0])
  })

  it('does not let a newcomer push out a name that is already showing, but fades the newcomer out instead', () => {
    const fade = new LabelPresence<HeldLabel>()
    // 'bo' is showing alone first.
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30)
      paintNames(source([org('bo', 10, 10, { name: 'BO' })]), 5000 + t, fade)
    // Now 'ann' stands on the same spot. Without a fade she would be drawn first and claim the place.
    const both = source([org('ann', 10, 10, { name: 'AN' }), org('bo', 10, 10, { name: 'BO' })])
    const now = paintNames(both, 5000 + LABEL_FADE_IN_MS + 30, fade).map((c) => c.text)
    expect(now).toEqual(['BO'])
    // Without the fade, the first in draw order takes the place: 'ann'.
    expect(paintNames(both, 5000).map((c) => c.text)).toEqual(['AN'])
  })

  it('a name that loses its place fades once per paint, not twice, so it keeps fading where it was', () => {
    const fade = new LabelPresence<HeldLabel>()
    const shown = source([org('bo', 10, 10, { name: 'BO' })])
    let at: NameCall | undefined
    for (let t = 0; t <= LABEL_FADE_IN_MS; t += 30) at = paintNames(shown, 5000 + t, fade)[0]
    // A town's name now covers the spot, so the name has no place this paint.
    const townName = {
      cx: at!.x,
      cy: at!.y - 20,
      w: 200,
      h: 40,
    } as PeopleLabelInput['settlementLabels'][number]
    const over = { settlementLabels: [townName] }
    const first = paintNames(shown, 5000 + LABEL_FADE_IN_MS + 100, fade, over).find((c) => c.text === 'BO')
    expect(first?.alpha).toBeCloseTo(1 - 100 / LABEL_FADE_OUT_MS, 2)
    // Another 100 ms: it fades on from there, once, and is still drawn.
    const second = paintNames(shown, 5000 + LABEL_FADE_IN_MS + 200, fade, over).find((c) => c.text === 'BO')
    expect(second?.alpha).toBeCloseTo(1 - 200 / LABEL_FADE_OUT_MS, 2)
  })

  it('eases the lift above the head as a vital dips, rather than snapping', () => {
    const y = (energy: number) => paintNames(source([org('ada', 10, 10, { energy })]), 5000)[0].y
    const high = y(0.3)
    const mid = y(0.26)
    const low = y(0.22)
    expect(high - mid).toBeCloseTo(4)
    expect(mid - low).toBeCloseTo(4)
  })
})
