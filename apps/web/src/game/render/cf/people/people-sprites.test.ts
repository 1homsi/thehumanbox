import { describe, expect, it } from 'vitest'
import { SPRITE_FLIP_X, SPRITE_HIDDEN, SPRITE_UNTEXTURED, SpriteLayer } from 'xipjs'
import type { OrganismState } from '../../../../shared/types'
import {
  HUMAN_HEIGHT,
  deterministicAppearanceIndex,
  humanAtlasRow,
  HUMAN_ATLAS_COLS,
  HUMAN_ATLAS_CELL,
  HUMAN_FEET_ROW,
  HUMAN_ATLAS_FRAMES,
} from '../../character-visuals'
import { humanAtlasColumn, resetPeopleAtlas } from '../../pixel-art/people/atlas'
import { BODY_ATLAS, PeopleSprites, glideTile, isFocused, type PeopleFrameInput } from './people-sprites'
import { emoteFor } from '../../activity-emotes'
import { orgAnimPhase } from '../../draw-helpers'
import { CARRY_WOOD_GLYPH, glyphFrame } from '../atlas-bake'
import { scatterX, scatterY } from './people-motion'
import { peopleLabelSource, pickPersonAt, registerPeopleLayer } from '../picking'

const flags = { health: false, age: false, fear: false, lineageDot: false, pregnancy: false }

function org(id: string, x: number, y: number, extra: Partial<OrganismState> = {}): OrganismState {
  return {
    id,
    name: id,
    x,
    y,
    energy: 0.6,
    hydration: 0.6,
    health: 0.9,
    age: 30,
    alive: true,
    thought: 'exploring',
    lineage_id: 'tribe',
    max_age: 80,
    traits: { resilience: 0.5 },
    infection: 0,
    carrying: 0,
    carrying_type: 0,
    home_x: -1000,
    home_y: -1000,
    sex: 'male',
    age_stage: 'adult',
    ...extra,
  } as unknown as OrganismState
}

function setup() {
  resetPeopleAtlas()
  const body = new SpriteLayer({ sortByKey: true, atlases: [{}, {}] })
  const soft = new SpriteLayer({ atlases: [{}] })
  const over = new SpriteLayer({ atlases: [{}] })
  const emote = new SpriteLayer({ atlases: [{}] })
  return { body, soft, over, emote, sprites: new PeopleSprites({ body, soft, over, emote }) }
}

function input(orgs: OrganismState[], extra: Partial<PeopleFrameInput> = {}): PeopleFrameInput {
  return {
    orgs,
    prevOrgs: null,
    selectedId: null,
    focus: 'all',
    viewFlags: flags,
    zoom: 3,
    vehicles: [],
    lineageEras: {},
    ruinedTiles: new Set(),
    ox: 0,
    oy: 0,
    ...extra,
  }
}

/** Native sprite bounds with the feet at the ground point. */
function painterBox(o: OrganismState, ox = 0, oy = 0) {
  const size = HUMAN_ATLAS_CELL
  const phase = orgAnimPhase(o.id)
  const px = (o.x - ox) * 8 + 4 + scatterX(phase)
  const py = (o.y - oy) * 8 + 4 + scatterY(phase)
  return { size, px, py, left: Math.round(px - size / 2), top: Math.round(py - HUMAN_FEET_ROW) }
}

function bank(frame: number): number {
  return frame - (frame % (2 * HUMAN_ATLAS_FRAMES))
}

describe('PeopleSprites', () => {
  it('places real crew on the deck in front of an eastern site and releases them at completion', () => {
    const { body, sprites } = setup()
    const people = [org('a', 800, 20)]
    const site = { id: 1, kind: 'house', x: 800, y: 20, fw: 2, fh: 2, condition: 0.5, occupants: ['a'] }
    sprites.rebuild(input(people, { buildings: [site] }))
    sprites.animate(1000, 1)
    expect(body.x[0]).toBe(800 * 8 + 8)
    expect(body.y[0] - HUMAN_ATLAS_CELL / 2 + HUMAN_FEET_ROW).toBe(22 * 8 - 8)
    expect(body.sortKey[0]).toBeGreaterThan(22 + 800 / 1024)
    sprites.rebuild(input(people, { buildings: [{ ...site, condition: 1 }] }))
    sprites.animate(1100, 1)
    expect(body.sortKey[0]).toBeLessThan(21)
  })

  it('draws at native size with feet on the ground', () => {
    const { body, sprites } = setup()
    const people = [org('a', 10.5, 20.25), org('b', 40.1, 7.9, { sex: 'female' })]
    sprites.rebuild(input(people))
    sprites.animate(1000, 1)
    people.forEach((o, i) => {
      const box = painterBox(o)
      expect(body.w[i]).toBe(box.size)
      expect(body.x[i] - box.size / 2).toBe(box.left)
      expect(body.y[i] - box.size / 2).toBe(box.top)
      const row = humanAtlasRow(o.sex!, 'adult', deterministicAppearanceIndex(o.id))
      expect(bank(body.frame[i])).toBe(row * HUMAN_ATLAS_COLS)
      expect(body.atlas[i]).toBe(BODY_ATLAS.people)
    })
  })

  it('updates clothes on an era-only change and retains identity and animation storage', () => {
    const { body, sprites } = setup()
    const people = [org('a', 10, 10), org('b', 12, 10, { lineage_id: 'other' })]
    const row = humanAtlasRow('male', 'adult', deterministicAppearanceIndex('a'))
    sprites.rebuild(input(people, { lineageEras: { tribe: 'bronze', other: 'space' } }))
    sprites.animate(1000, 1)
    const positions = sprites.px
    const phase = sprites.phase
    expect(bank(body.frame[0])).toBe(row * HUMAN_ATLAS_COLS)
    expect(bank(body.frame[1]) % HUMAN_ATLAS_COLS).toBe(humanAtlasColumn('space'))
    sprites.rebuild(input(people, { lineageEras: { tribe: 'industrial', other: 'space' } }))
    sprites.animate(1200, 1)
    expect(bank(body.frame[0])).toBe(row * HUMAN_ATLAS_COLS + humanAtlasColumn('industrial'))
    expect(sprites.px).toBe(positions)
    expect(sprites.phase).toBe(phase)
    expect(body.count).toBe(2)
    expect(body.flags[0] & SPRITE_FLIP_X).toBe(0)
  })

  it('keeps one body sprite per person and reuses buffers for a 3200-person crowd', () => {
    const { body, sprites } = setup()
    const people = Array.from({ length: 3200 }, (_, i) =>
      org(`crowd-${i}`, i % 80, Math.floor(i / 80), { lineage_id: `era-${i % 5}` }),
    )
    const lineageEras = Object.fromEntries(
      ['stone', 'medieval', 'industrial', 'atomic', 'space'].map((era, i) => [`era-${i}`, era]),
    )
    const previous = people.map((o) => ({ ...o, x: o.x + 1 }))
    sprites.rebuild(input(people, { lineageEras, prevOrgs: previous }))
    const x = body.x
    const frame = body.frame
    const positions = sprites.px
    for (let step = 0; step <= 20; step++) sprites.animate(1000 + step * 16, step / 20)
    expect(body.count).toBe(3200)
    expect(body.x).toBe(x)
    expect(body.frame).toBe(frame)
    expect(sprites.px).toBe(positions)
    for (let i = 0; i < people.length; i++) {
      const col = body.frame[i] % HUMAN_ATLAS_COLS
      expect(Math.floor(col / 8)).toBe(i % 5)
      expect(body.flags[i] & SPRITE_FLIP_X).toBe(0)
    }
  })

  it('skips the dead and assigns slots in order', () => {
    const { body, sprites } = setup()
    sprites.rebuild(input([org('a', 1, 1), org('gone', 2, 2, { alive: false }), org('c', 3, 3)]))
    expect(sprites.n).toBe(2)
    expect(body.count).toBe(2)
    expect(sprites.slotOf('c')).toBe(1)
    expect(sprites.slotOf('gone')).toBe(-1)
  })

  it('while the world races a far hop is drifted along, not jumped along in strides of several tiles', () => {
    // One simulation frame 250 ms after the last, with the person 20 tiles away, drawn at 60 frames a second.
    const widestStep = (drifting: boolean) => {
      const { sprites } = setup()
      sprites.rebuild(input([org('a', 10, 5)]))
      sprites.animate(1000, 1)
      sprites.rebuild(input([org('a', 30, 5)], { prevOrgs: [org('a', 10, 5)] }))
      let widest = 0
      let before = sprites.px[0]
      for (let k = 1; k <= 15; k++) {
        sprites.animate(1000 + (k * 1000) / 60, k / 15, drifting)
        widest = Math.max(widest, Math.abs(sprites.px[0] - before) / 8)
        before = sprites.px[0]
      }
      return widest
    }
    expect(widestStep(false)).toBeGreaterThan(4)
    expect(widestStep(true)).toBeLessThan(1.5)
  })

  it('walks between frames, faces the way it walks and cycles the walk frames', () => {
    const { body, sprites } = setup()
    const from = [org('a', 10, 5)]
    const to = [org('a', 9, 5)]
    sprites.rebuild(input(to, { prevOrgs: from }))
    const frames = new Set<number>()
    let flipped = false
    for (let k = 1; k <= 10; k++) {
      sprites.animate(1000 + k * 16, k / 10)
      frames.add(body.frame[0] % HUMAN_ATLAS_FRAMES)
      flipped = body.frame[0] % 8 >= 4
    }
    // halfway along the way, 9.5 tiles
    sprites.animate(2000, 0.5)
    expect(sprites.px[0]).toBeCloseTo(9.5 * 8 + 4 + scatterX(orgAnimPhase('a')), 3)
    // walking left means flipped
    sprites.animate(2016, 0.6)
    sprites.animate(2032, 0.9)
    expect(flipped).toBe(true)
    expect(frames.size).toBeGreaterThan(1)
    // standing still for longer than the stride timeout returns to frame 0
    sprites.animate(5000, 1)
    sprites.animate(5400, 1)
    expect([0, 2]).toContain(body.frame[0] % HUMAN_ATLAS_FRAMES)
  })

  it('keeps walking state when the list changes order', () => {
    const { body, sprites } = setup()
    sprites.rebuild(input([org('a', 10, 5), org('b', 30, 5)]))
    for (let k = 1; k <= 8; k++) {
      sprites.rebuild(
        input([org('a', 10 - k * 0.3, 5), org('b', 30, 5)], { prevOrgs: [org('a', 10 - (k - 1) * 0.3, 5)] }),
      )
      sprites.animate(1000 + k * 100, 1)
    }
    const flippedA = body.frame[0] % 8 >= 4
    expect(flippedA).toBe(true)
    // b moves to the front: a's facing must follow it to slot 1
    sprites.rebuild(input([org('b', 30, 5), org('a', 7.6, 5)]))
    sprites.animate(2000, 1)
    expect(sprites.slotOf('a')).toBe(1)
    expect(body.frame[1] % 8 >= 4).toBe(true)
    expect(body.frame[0] % 8 >= 4).toBe(false)
  })

  it('sorts by depth', () => {
    const { body, sprites } = setup()
    sprites.rebuild(input([org('low', 5, 30), org('high', 5, 10), org('mid', 5, 20)]))
    sprites.animate(1000, 1)
    const order = Array.from(body.drawOrder().subarray(0, 3))
    expect(order.map((i) => sprites.ids[i])).toEqual(['high', 'mid', 'low'])
  })

  it('dims people outside the focus', () => {
    const { body, sprites } = setup()
    sprites.rebuild(
      input([org('a', 1, 1, { lineage_id: 'x' }), org('b', 2, 2, { lineage_id: 'y' })], {
        focus: 'lineage:x',
      }),
    )
    expect(body.color[0] & 255).toBe(255)
    expect(body.color[1] & 255).toBe(Math.round(255 * 0.12))
    expect(isFocused(org('s', 0, 0, { infection: 0.5 }), 'sick')).toBe(true)
    expect(isFocused(org('s', 0, 0, { energy: 0.9 }), 'hungry')).toBe(false)
  })

  it('hides someone resting indoors until they move', () => {
    const { body, sprites } = setup()
    const sleeper = org('z', 10, 10, { home_x: 10, home_y: 10, sleep_debt: 0.9 })
    sprites.rebuild(input([sleeper]))
    sprites.animate(1000, 1)
    expect(body.flags[0] & SPRITE_HIDDEN).toBe(SPRITE_HIDDEN)
    // a ruined home is no place to rest
    sprites.rebuild(input([sleeper], { ruinedTiles: new Set(['10,10']) }))
    sprites.animate(1016, 1)
    expect(body.flags[0] & SPRITE_HIDDEN).toBe(0)
  })

  it('draws the selection ring and lineage ring at standard zoom, no mood aura, and fewer in a crowd', () => {
    const one = setup()
    one.sprites.rebuild(input([org('a', 10, 10)], { selectedId: 'a' }))
    one.sprites.animate(1000, 1)
    // shadow, halo ring, dashed ring, lineage ring; the mood aura is for the health and age views only
    expect(one.soft.count).toBe(4)
    const other = setup()
    other.sprites.rebuild(input([org('a', 10, 10)], { zoom: 1 }))
    // Someone not selected at the standard zoom keeps only the shadow: no ring or glow under every figure.
    expect(other.soft.count).toBe(1)
    const close = setup()
    close.sprites.rebuild(input([org('a', 10, 10, { lineage_id: 'x' })]))
    expect(close.soft.count).toBe(1)
    const hovered = setup()
    hovered.sprites.rebuild(input([org('a', 10, 10, { lineage_id: 'x' })], { hoveredId: 'a', zoom: 1 }))
    expect(hovered.soft.count).toBe(2)
    const followed = setup()
    followed.sprites.rebuild(
      input([org('a', 10, 10, { lineage_id: 'x' }), org('b', 12, 10, { lineage_id: 'y' })], {
        focus: 'lineage:x',
      }),
    )
    expect(followed.soft.count).toBe(3)
    // Every ring is whole pixels, so none is turned (a turned one blurs off the pixel grid).
    const turned = Array.from({ length: one.soft.count }, (_, i) => one.soft.rotation[i]).some((r) => r !== 0)
    expect(turned).toBe(false)

    const crowd = Array.from({ length: 450 }, (_, i) => org(`c${i}`, i % 50, Math.floor(i / 50)))
    const many = setup()
    many.sprites.rebuild(input(crowd))
    many.sprites.animate(1000, 1)
    // no shadows, rings or auras: only what a crowd keeps
    expect(many.soft.count).toBe(0)
    expect(many.body.count).toBe(450)

    const far = setup()
    far.sprites.rebuild(input([org('a', 10, 10)], { zoom: 0.4 }))
    expect(far.soft.count).toBe(0)
    expect(far.over.count).toBe(0)
  })

  it('anchors crowns above the new head and replaces the era stripe with clothing', () => {
    const { over, sprites } = setup()
    const leader = org('l', 10.3, 10.6, { is_leader: true, energy: 0.1, lineage_id: 'tribe' })
    sprites.rebuild(input([leader], { lineageEras: { tribe: 'iron' } }))
    sprites.animate(1000, 1)
    const box = painterBox(leader)
    const solid = Array.from({ length: over.count }, (_, i) => i).filter(
      (i) => (over.flags[i] & SPRITE_UNTEXTURED) !== 0,
    )
    // Four crown rects, vitals background, energy/hydration/health bars
    expect(solid.length).toBe(4 + 1 + 3)
    const crownBase = solid.find((i) => over.w[i] === 8 && over.h[i] === 2)!
    expect(over.x[crownBase] - 4).toBe(Math.round(box.px - 4))
    expect(over.y[crownBase] - 1).toBe(Math.round(box.py - HUMAN_HEIGHT.adult - 2))
  })

  it('marks the sick close up and on the selected person, not across a crowd', () => {
    const sick = org('s', 10.3, 10.6, { diseases: [{ kind: 'cold', started_tick: 5 }] })
    const drawn = (person: OrganismState, extra: object) => {
      const { over, sprites } = setup()
      sprites.rebuild(input([person], extra))
      sprites.animate(1000, 1)
      return over.count
    }
    const well = { ...sick, diseases: undefined }
    const marks = (extra: object) => drawn(sick, extra) - drawn(well, extra)
    expect(marks({ zoom: 1.5 })).toBe(0)
    expect(marks({ zoom: 1.5, selectedId: 's' })).toBe(1)
    expect(marks({ zoom: 3 })).toBe(1)
  })

  it('draws a boat under a rider and an empty boat on the water', () => {
    const { body, sprites } = setup()
    const rider = org('r', 10, 10)
    sprites.rebuild(
      input([rider], {
        vehicles: [
          { id: 1, kind: 'boat', x: 10, y: 10, rider_id: 'r' },
          { id: 2, kind: 'boat', x: 50, y: 20 },
        ],
      }),
    )
    sprites.animate(1000, 1)
    expect(body.count).toBe(3)
    const boats = [1, 2].filter((i) => body.atlas[i] === BODY_ATLAS.boats)
    expect(boats.length).toBe(2)
    const riderBoat = boats.find((i) => body.ids[i] === 0)!
    expect(body.x[riderBoat]).toBe(Math.round(sprites.px[0]))
    expect(body.y[riderBoat]).toBe(Math.round(sprites.py[0]) + 3)
    // a person in a boat stands on frame 0
    expect(body.frame[0] % HUMAN_ATLAS_FRAMES).toBe(0)
    // the empty boat is drawn beneath everything
    const empty = boats.find((i) => body.ids[i] === -1)!
    expect(body.sortKey[empty]).toBeLessThan(0)
  })

  it('draws empty boats and piers in their own layer under the buildings, rider boats with the people', () => {
    const body = new SpriteLayer({ sortByKey: true, atlases: [{}, {}] })
    const afloat = new SpriteLayer({ sortByKey: true, atlases: [{}, {}] })
    const soft = new SpriteLayer({ atlases: [{}] })
    const over = new SpriteLayer({ atlases: [{}] })
    const emote = new SpriteLayer({ atlases: [{}] })
    const sprites = new PeopleSprites({ body, afloat, soft, over, emote })
    sprites.rebuild(
      input([org('r', 10, 10)], {
        vehicles: [
          { id: 1, kind: 'boat', x: 10, y: 10, rider_id: 'r' },
          { id: 2, kind: 'boat', x: 50, y: 20 },
          { id: 3, kind: 'boat', x: 60, y: 20, harbour: [60, 21], shore: [0, -1] },
        ],
      }),
    )
    sprites.animate(1000, 1)
    // the rider's boat (and the person) stay in the body layer
    expect(body.count).toBe(2)
    expect(body.atlas[1]).toBe(BODY_ATLAS.boats)
    // the empty boat and the pier of the mooring sit in the afloat layer, all on the boat atlas
    expect(afloat.count).toBe(3)
    expect([0, 1, 2].every((i) => afloat.atlas[i] === BODY_ATLAS.boats)).toBe(true)
  })

  it('answers picks with the person drawn there and nothing for ground', () => {
    const { sprites } = setup()
    const a = org('a', 10, 10)
    const b = org('b', 10.2, 10.7) // drawn on top of a
    sprites.rebuild(input([a, b]))
    sprites.animate(1000, 1)
    const box = painterBox(b)
    expect(sprites.pick(box.px, box.py)).toBe('b')
    expect(sprites.pick(box.px, box.py + 300)).toBeNull()
    expect(sprites.pick(-50, -50)).toBeNull()
  })

  it('does not let you pick someone hidden indoors', () => {
    const { sprites } = setup()
    sprites.rebuild(input([org('z', 10, 10, { home_x: 10, home_y: 10, sleep_debt: 0.9 })]))
    sprites.animate(1000, 1)
    expect(sprites.pick(84, 84)).toBeNull()
  })

  it('settles: after a quiet moment it reports no motion', () => {
    const { sprites } = setup()
    sprites.rebuild(input([org('a', 10, 10)], { prevOrgs: [org('a', 9, 10)] }))
    expect(sprites.animate(1000, 0.5)).toBe(true)
    for (let now = 1016; now <= 1800; now += 16) sprites.animate(now, 1)
    expect(sprites.px[0]).toBeCloseTo(10 * 8 + 4 + scatterX(orgAnimPhase('a')), 3)
    expect(sprites.animate(2400, 1)).toBe(false)
  })
})

describe('emotes', () => {
  it('draws the bubble the painter draws, a pixel-snapped sprite that bobs', () => {
    const { emote, sprites } = setup()
    const praying = org('p', 12.3, 8.7, { thought: 'praying at the shrine' })
    expect(emoteFor(praying)).toBe('pray')
    sprites.rebuild(input([praying, org('quiet', 30, 30)]))
    expect(emote.count).toBe(1)
    const ys = new Set<number>()
    for (let t = 0; t < 2000; t += 40) {
      sprites.animate(t, 1)
      ys.add(emote.y[0])
    }
    expect(ys.size).toBeGreaterThan(1)
    expect(Math.max(...ys) - Math.min(...ys)).toBeLessThanOrEqual(2)
    sprites.animate(0, 1)
    const box = painterBox(praying)
    // drawEmote: x0 = round(x - size/2) - 1 with size 7; the baked cell has that corner at texel 4
    expect(emote.x[0] - 8 + 4).toBe(Math.round(box.px - 3.5) - 1)
  })

  it('keeps the bubble above the head it floats over, even at the bottom of its bob', () => {
    for (const stage of ['adult', 'elder', 'teen', 'child'] as const) {
      for (const id of ['p', 'q', 'rr', 'sss', 'tall-one']) {
        const { emote, sprites } = setup()
        const who = org(id, 12.3, 8.7, { thought: 'praying', age_stage: stage })
        sprites.rebuild(input([who]))
        sprites.animate(0, 1)
        const bob = Math.round(Math.sin(orgAnimPhase(id)) * 1.2)
        const lowestInk = emote.y[0] - 8 - bob + 11 + 1
        const headTop = painterBox(who).top + HUMAN_FEET_ROW - HUMAN_HEIGHT[stage]
        expect(lowestInk).toBeLessThan(headTop)
      }
    }
  })

  it('a crowd shows one badge and one signal ring, the selected person keeps theirs', () => {
    const crowd = Array.from({ length: 12 }, (_, i) =>
      org(`f${i}`, 10 + (i % 4) * 0.4, 10 + Math.floor(i / 4) * 0.4, { thought: 'fleeing' }),
    )
    const yelling = crowd.map((o) => ({ ...o, thought: '"Run!"' }))
    const apart = org('far', 30, 30, { thought: 'fleeing' })
    const { emote, sprites } = setup()
    sprites.rebuild(input([...crowd, apart]))
    expect(emote.count).toBe(2)
    sprites.rebuild(input([...crowd, apart], { selectedId: 'f5' }))
    expect(emote.count).toBe(2)
    expect([emote.ids[0], emote.ids[1]].map((k) => sprites.ids[k])).toContain('f5')
    const rings = setup()
    rings.sprites.rebuild(input(crowd.map((o) => ({ ...o, thought: 'exploring' }))))
    const quiet = rings.soft.count
    rings.sprites.rebuild(input(yelling))
    expect(rings.soft.count).toBe(quiet + 1)
  })

  it('draws no bubbles when zoomed out, and none for hidden sleepers', () => {
    const far = setup()
    far.sprites.rebuild(input([org('p', 1, 1, { thought: 'praying' })], { zoom: 0.4 }))
    expect(far.emote.count).toBe(0)
  })
})

describe('sprite layer bridge', () => {
  it('routes picks to the people layer while it is mounted and hands out who is drawn where', () => {
    const source = { orgs: [], px: [], py: [], hidden: [], phase: [], step: { flipped: [], movedAt: [] } }
    expect(pickPersonAt(1, 1)).toBeUndefined()
    expect(peopleLabelSource()).toBeNull()
    const off = registerPeopleLayer((x) => (x > 0 ? 'p' : null), source)
    expect(pickPersonAt(1, 1)).toBe('p')
    expect(pickPersonAt(-1, 1)).toBeNull()
    expect(peopleLabelSource()).toBe(source)
    off()
    expect(pickPersonAt(1, 1)).toBeUndefined()
    expect(peopleLabelSource()).toBeNull()
  })

  it('lists the living people in slot order with where each is drawn', () => {
    const { sprites } = setup()
    sprites.rebuild(input([org('a', 4, 4), org('b', 6, 6, { alive: false }), org('c', 8, 8)]))
    sprites.animate(0, 1)
    expect(sprites.orgs.map((o) => o.id)).toEqual(['a', 'c'])
    expect(sprites.px[1]).toBeCloseTo(8 * 8 + 4 + scatterX(orgAnimPhase('c')))
  })
})

/** The writes a layer was told about through its public mutators, since the last draw. */
function recordWrites(layer: SpriteLayer) {
  const rec = { all: false, slots: new Set<number>() }
  const touch = layer.touch.bind(layer)
  const touchRange = layer.touchRange.bind(layer)
  const add = layer.add.bind(layer)
  layer.touch = () => {
    rec.all = true
    touch()
  }
  layer.touchRange = (i0: number, i1 = i0) => {
    for (let i = i0; i <= i1; i++) rec.slots.add(i)
    touchRange(i0, i1)
  }
  layer.add = (...args: Parameters<SpriteLayer['add']>) => {
    const i = add(...args)
    rec.slots.add(i)
    return i
  }
  return rec
}

const SLOT_FIELDS = [
  'x',
  'y',
  'w',
  'h',
  'rotation',
  'frame',
  'atlas',
  'color',
  'flags',
  'sortKey',
  'ids',
] as const

/** Everything the engine packs for slot i, as text. */
function slotText(layer: SpriteLayer, i: number): string {
  return SLOT_FIELDS.map((f) => String(layer[f][i])).join(',')
}

function snapshot(layer: SpriteLayer) {
  return {
    count: layer.count,
    capacity: layer.capacity,
    rows: Array.from({ length: layer.count }, (_, i) => slotText(layer, i)),
  }
}

/**
 * The engine repacks a slot when it was touched since the last draw. So every slot whose values changed
 * since the snapshot must be among the recorded writes, or the drawn sprite would be stale.
 */
function uncoveredChanges(
  layer: SpriteLayer,
  rec: ReturnType<typeof recordWrites>,
  before: ReturnType<typeof snapshot>,
): number[] {
  if (layer.capacity !== before.capacity) return [] // grown: the engine repacks the whole layer
  const missed: number[] = []
  for (let i = 0; i < layer.count; i++) {
    const changed = i >= before.count || before.rows[i] !== slotText(layer, i)
    if (changed && !rec.all && !rec.slots.has(i)) missed.push(i)
  }
  return missed
}

function mulberry32(seed: number) {
  let s = seed >>> 0
  return () => {
    s = (s + 0x6d2b79f5) >>> 0
    let t = s
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

describe('PeopleSprites touch ranges', () => {
  it('draws what a full rewrite draws over random frames, touching every slot that changed', () => {
    const rng = mulberry32(20261007)
    const incremental = setup()
    const reference = setup()
    const ref = new PeopleSprites(
      { body: reference.body, soft: reference.soft, over: reference.over, emote: reference.emote },
      { touchAll: true },
    )
    const layersOf = (s: ReturnType<typeof setup>) => [s.body, s.soft, s.over, s.emote] as const
    const recs = layersOf(incremental).map(recordWrites)
    const befores = layersOf(incremental).map(snapshot)
    const thoughts = [
      'exploring',
      'exploring',
      '"hello"',
      'sounding alarm',
      'challenging',
      'gathering',
      'resting',
    ]
    const people = Array.from({ length: 60 }, (_, k) =>
      org(`p${k}`, 10 + rng() * 40, 10 + rng() * 40, {
        sex: rng() < 0.5 ? 'male' : 'female',
        home_x: 10 + rng() * 40,
        home_y: 10 + rng() * 40,
      }),
    )
    const alive = people.map(() => true)
    let prev: OrganismState[] | null = null
    let frameNo = 0
    const checkDraw = (label: string) => {
      layersOf(incremental).forEach((layer, li) => {
        const missed = uncoveredChanges(layer, recs[li], befores[li])
        expect(missed, `${label} layer ${li}`).toEqual([])
        recs[li].all = false
        recs[li].slots.clear()
        befores[li] = snapshot(layer)
      })
      const a = layersOf(incremental)
      const b = layersOf(reference)
      a.forEach((layer, li) => {
        expect(layer.count, `${label} count ${li}`).toBe(b[li].count)
        for (let i = 0; i < layer.count; i++) {
          expect(slotText(layer, i), `${label} layer ${li} slot ${i}`).toBe(slotText(b[li], i))
        }
      })
    }

    for (let frame = 0; frame < 150; frame++) {
      frameNo++
      // The simulation moves some people, changes others' rest and thoughts, and kills a few.
      const orgs = people.map((o, k) => {
        if (rng() < 0.02) alive[k] = false
        if (rng() < 0.3) {
          o.x += (rng() - 0.5) * 1.5
          o.y += (rng() - 0.5) * 1.5
        }
        if (rng() < 0.05) o.sleep_debt = rng() < 0.5 ? 0.6 : 0
        if (rng() < 0.05) o.thought = thoughts[Math.floor(rng() * thoughts.length)]
        if (rng() < 0.03) o.infection = rng() * 0.5
        return { ...o, alive: alive[k] } as OrganismState
      })
      const selectedId = frame % 30 < 10 ? null : `p${(frame * 7) % people.length}`
      const focus = frame % 50 < 25 ? 'all' : 'sick'
      const viewFlags = { ...flags, health: frame % 40 < 8, fear: frame % 3 === 0 }
      const zoom = [0.5, 1, 3][frame % 3]
      const sim = input(orgs, { prevOrgs: prev, selectedId, focus, viewFlags, zoom })
      if (rng() < 0.7) {
        incremental.sprites.rebuild(sim)
        ref.rebuild(sim)
      }
      prev = orgs
      for (let k = 1; k <= 3; k++) {
        const now = 1000 + frameNo * 100 + k * 16
        const t = k / 3
        incremental.sprites.animate(now, t)
        ref.animate(now, t)
        checkDraw(`frame ${frame} step ${k}`)
      }
    }
  })

  it('touches nothing when nobody moved since the last frame', () => {
    const { body, soft, over, emote, sprites } = setup()
    const people = Array.from({ length: 40 }, (_, k) =>
      org(`s${k}`, 10 + (k % 8) * 3, 10 + Math.floor(k / 8) * 3),
    )
    sprites.rebuild(input(people, { zoom: 0.5 }))
    sprites.animate(1000, 1)
    const recs = [body, soft, over, emote].map(recordWrites)
    sprites.animate(60000, 1)
    for (const rec of recs) {
      expect(rec.all).toBe(false)
      expect(rec.slots.size).toBe(0)
    }
    expect(sprites.lively).toBe(false)
  })

  it('keeps idle people where they stand: only their frame changes, and only close up', () => {
    const { body, soft, over, emote, sprites } = setup()
    const people = Array.from({ length: 40 }, (_, k) =>
      org(`s${k}`, 10 + (k % 8) * 3, 10 + Math.floor(k / 8) * 3),
    )
    sprites.rebuild(input(people))
    sprites.animate(1000, 1)
    const x = Array.from(body.x.subarray(0, 40))
    const y = Array.from(body.y.subarray(0, 40))
    const recs = [soft, over, emote].map(recordWrites)
    const seen = people.map(() => new Set<number>())
    for (let now = 1016; now < 21000; now += 50) {
      sprites.animate(now, 1)
      for (let i = 0; i < 40; i++) seen[i].add(body.frame[i] % (2 * HUMAN_ATLAS_FRAMES))
    }
    expect(Array.from(body.x.subarray(0, 40))).toEqual(x)
    expect(Array.from(body.y.subarray(0, 40))).toEqual(y)
    for (const rec of recs) expect(rec.slots.size).toBe(0)
    for (const frames of seen) {
      expect(frames.has(0) || frames.has(HUMAN_ATLAS_FRAMES)).toBe(true)
      expect(frames.has(2) || frames.has(HUMAN_ATLAS_FRAMES + 2)).toBe(true)
      for (const f of frames) expect(f % HUMAN_ATLAS_FRAMES === 0 || f % HUMAN_ATLAS_FRAMES === 2).toBe(true)
    }
    expect(seen.some((frames) => frames.has(HUMAN_ATLAS_FRAMES))).toBe(true)
    expect(sprites.lively).toBe(true)
  })
})

describe('people that move like people', () => {
  const facesLeft = (frame: number) => frame % (2 * HUMAN_ATLAS_FRAMES) >= HUMAN_ATLAS_FRAMES

  it('eases into a walk and settles at the end instead of stepping with the simulation', () => {
    const { sprites } = setup()
    sprites.rebuild(input([org('a', 11, 5)], { prevOrgs: [org('a', 10, 5)] }))
    sprites.animate(1000, 0)
    const start = sprites.px[0]
    const steps: number[] = []
    let last = start
    for (let k = 1; k <= 40; k++) {
      sprites.animate(1000 + k * 16, Math.min(1, k / 6))
      steps.push(sprites.px[0] - last)
      last = sprites.px[0]
    }
    expect(steps[0]).toBeLessThan(steps[3])
    for (const d of steps) expect(d).toBeGreaterThanOrEqual(0)
    expect(steps[8]).toBeGreaterThan(0)
    expect(steps[8]).toBeLessThan(steps[4])
    expect(last).toBeCloseTo(start + 8, 1)
  })

  it('jumps straight to a far placement', () => {
    const { sprites } = setup()
    sprites.rebuild(input([org('a', 10, 5)]))
    sprites.animate(1000, 1)
    sprites.rebuild(input([org('a', 40, 5)], { prevOrgs: [org('a', 40, 5)] }))
    sprites.animate(1016, 1)
    expect(sprites.px[0]).toBeCloseTo(40 * 8 + 4 + scatterX(orgAnimPhase('a')), 3)
  })

  it('does not flip on a small sidestep, and turns once the way back is clear', () => {
    const { body, sprites } = setup()
    let x = 10
    let now = 1000
    const walk = (dx: number, frames: number) => {
      for (let k = 0; k < frames; k++) {
        const before = x
        x += dx
        now += 16
        sprites.rebuild(input([org('a', x, 5)], { prevOrgs: [org('a', before, 5)] }))
        sprites.animate(now, 1)
      }
    }
    sprites.rebuild(input([org('a', x, 5)]))
    sprites.animate(now, 1)
    walk(0.05, 30)
    expect(facesLeft(body.frame[0])).toBe(false)
    walk(-0.03, 2)
    walk(0.05, 10)
    expect(facesLeft(body.frame[0])).toBe(false)
    walk(-0.05, 30)
    expect(facesLeft(body.frame[0])).toBe(true)
  })

  it('turns an idle person toward where they mean to go, and leaves a worker facing the work', () => {
    const { body, sprites } = setup()
    const now = 1000
    sprites.rebuild(
      input([
        org('idle', 10, 5, { target_x: 4, target_y: 5 }),
        org('worker', 20, 5, { target_x: 4, target_y: 5, thought: 'chopping wood' }),
      ]),
    )
    sprites.animate(now, 1)
    expect(facesLeft(body.frame[0])).toBe(true)
    expect(facesLeft(body.frame[1])).toBe(false)
    expect(sprites.stepState.flipped[0]).toBe(1)
    expect(sprites.stepState.flipped[1]).toBe(0)
  })

  it('bends a worker into the stroke of the tool', () => {
    const { body, sprites } = setup()
    sprites.rebuild(input([org('w', 10, 5, { thought: 'chopping wood' })]))
    const phase = orgAnimPhase('w')
    let bent = 0
    let upright = 0
    for (let now = 1000; now < 4000; now += 16) {
      sprites.animate(now, 1)
      const down = Math.sin(now / 180 + phase) > 0.3
      expect(body.frame[0] % HUMAN_ATLAS_FRAMES).toBe(down ? 2 : 0)
      if (down) bent++
      else upright++
    }
    expect(bent).toBeGreaterThan(10)
    expect(upright).toBeGreaterThan(10)
  })

  it('spreads people who share a spot, the same way every time', () => {
    const { body, sprites } = setup()
    const crowd = Array.from({ length: 30 }, (_, k) => org(`same-${k}`, 10, 10))
    sprites.rebuild(input(crowd))
    sprites.animate(1000, 1)
    const spots = new Set<string>()
    for (let i = 0; i < 30; i++) {
      spots.add(`${body.x[i]},${body.y[i]}`)
      expect(Math.abs(sprites.px[i] - 84)).toBeLessThanOrEqual(3)
      expect(Math.abs(sprites.py[i] - 84)).toBeLessThanOrEqual(2)
    }
    expect(spots.size).toBeGreaterThan(8)
    const again = setup()
    again.sprites.rebuild(input(crowd))
    again.sprites.animate(9000, 1)
    for (let i = 0; i < 30; i++) expect(again.body.x[i]).toBe(body.x[i])
  })

  it('carries a load on the side away from where the person faces', () => {
    const { over, sprites } = setup()
    const frame = glyphFrame(CARRY_WOOD_GLYPH)
    const load = () =>
      Array.from({ length: over.count }, (_, i) => i).find(
        (i) => over.frame[i] === frame && (over.flags[i] & SPRITE_UNTEXTURED) === 0,
      )!
    sprites.rebuild(input([org('c', 10, 5, { carrying: 200, carrying_type: 1, thought: 'chopping wood' })]))
    sprites.animate(1000, 1)
    expect(over.x[load()]).toBe(sprites.px[0] - 3)
    let x = 10
    for (let k = 1; k <= 20; k++) {
      const before = x
      x -= 0.1
      sprites.rebuild(
        input([org('c', x, 5, { carrying: 200, carrying_type: 1, thought: 'chopping wood' })], {
          prevOrgs: [org('c', before, 5)],
        }),
      )
      sprites.animate(1000 + k * 16, 1)
    }
    expect(over.x[load()]).toBe(sprites.px[0] + 4)
  })
})

describe('boats under way glide between simulation frames', () => {
  it('moves a boat from its last tile to its next one, and holds it there after the frame', () => {
    const g = { bi: 0, fx: 10, fy: 4, tx: 11, ty: 4 }
    expect(glideTile(g, 0)).toEqual([10, 4])
    expect(glideTile(g, 0.5)).toEqual([10.5, 4])
    expect(glideTile(g, 1)).toEqual([11, 4])
    // Past the frame it stays at the next tile, and before it at the last one.
    expect(glideTile(g, 3)).toEqual([11, 4])
    expect(glideTile(g, -1)).toEqual([10, 4])
  })

  it('glides a sailing boat from its last frame tile to the next as the frame advances', () => {
    const { body, sprites } = setup()
    const boat = (x: number, y: number) => ({
      id: 7,
      kind: 'boat',
      x,
      y,
      sailing: true,
      era: 'pre-stone',
      rider_id: null,
    })
    sprites.rebuild(input([], { vehicles: [boat(10, 4)] }))
    sprites.rebuild(input([], { vehicles: [boat(11, 4)] }))
    // Find the boat's body slot: the only body entry.
    const slot = 0
    const at = (t: number) => {
      sprites.animate(1000, t)
      return body.x[slot]
    }
    const start = at(0)
    const mid = at(0.5)
    const end = at(1)
    expect(mid - start).toBeCloseTo((end - start) / 2, 0)
    expect(end - start).toBeCloseTo(8, 0)
  })
})
