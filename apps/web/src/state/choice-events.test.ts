import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { GiftOffer, WorldState } from '../shared/types'

const trackEvent = vi.hoisted(() => vi.fn())
vi.mock('../shared/observability', () => ({ trackEvent }))

const offer: GiftOffer = {
  lineage_id: 'a',
  age: 'bronze',
  options: ['healers', 'farmers', 'feared'],
  made: 100,
  expires: 900,
}
const frame = (tick: number, offers: GiftOffer[], held = {}) =>
  ({ tick, gifts: { offers, held } }) as Pick<WorldState, 'tick' | 'gifts'>
const outcome = (applied: boolean, code = 'applied') => ({ applied, code, count: 0, name: null, faith: 3 })
const sent = () => trackEvent.mock.calls.map(([name, props]) => [name, props.by ?? props.miracle ?? null])

let events: typeof import('./choice-events')
let kept: Map<string, string>
beforeEach(async () => {
  vi.resetModules()
  trackEvent.mockClear()
  kept = new Map()
  vi.stubGlobal('window', {
    localStorage: {
      getItem: (k: string) => kept.get(k) ?? null,
      setItem: (k: string, v: string) => kept.set(k, v),
    },
  })
  events = await import('./choice-events')
})

describe('gift events', () => {
  it('counts an offer once, and the elders when the player lets it pass', () => {
    events.watchGifts(frame(90, []))
    events.watchGifts(frame(100, [offer]))
    events.watchGifts(frame(110, [offer]))
    events.watchGifts(frame(900, [], { a: ['farmers'] }))
    expect(sent()).toEqual([
      ['gift_offered', null],
      ['gift_chosen', 'elders'],
    ])
    expect(trackEvent.mock.calls[1]![1].gift).toBe('farmers')
  })

  it('credits the player and not the elders, even when the frame comes before the answer', async () => {
    events.watchGifts(frame(100, [offer]))
    await events.givingGift('a', 'feared', async () => {
      events.watchGifts(frame(120, [], { a: ['feared'] }))
      return outcome(true)
    })
    expect(sent()).toEqual([['gift_chosen', 'player']])
  })

  it('leaves the choice to the elders after a refused answer', async () => {
    events.watchGifts(frame(100, [offer]))
    expect(await events.givingGift('a', 'feared', async () => outcome(false))).toBe(false)
    events.watchGifts(frame(900, [], { a: ['healers'] }))
    expect(sent()).toEqual([['gift_chosen', 'elders']])
  })

  it('says nothing of a tribe that died out, or of another world', () => {
    events.watchGifts(frame(100, [offer]))
    events.watchGifts(frame(200, []))
    events.watchGifts(frame(5, [{ ...offer, made: 5 }]))
    expect(sent()).toEqual([])
  })
})

it('counts a miracle refused for lack of faith once per burst of clicks', () => {
  events.noteRefusal('revive', outcome(false, 'little_faith'))
  events.noteRefusal('revive', outcome(false, 'little_faith'))
  events.noteRefusal('talent', outcome(false, 'little_faith'))
  events.noteRefusal('heal', outcome(false, 'none_here'))
  events.noteRefusal('heal', outcome(true))
  expect(sent()).toEqual([
    ['miracle_refused', 'revive'],
    ['miracle_refused', 'talent'],
  ])
})

it('counts an ending once, however often the silent world is opened again', () => {
  const world = {
    tick: 90000,
    organisms: [],
    pop_history: [[0, 200]],
    lineage_names: { a: 'A' },
    lineage_eras: [{ lineage_id: 'a', era_name: 'iron' }],
    cosmos: { year: 4 },
  } as unknown as WorldState
  const toBeat = { years: 3, seed: '1' }
  events.noteWorldEnded(world, { seed: '2', toBeat, witnessed: true })
  events.noteWorldEnded(world, { seed: '2', toBeat: null, witnessed: false })
  expect(trackEvent).toHaveBeenCalledTimes(1)
  expect(trackEvent.mock.calls[0]).toEqual([
    'world_ended',
    expect.objectContaining({ years: 5, peak_people: 200, age: 'iron', best_before: 3, new_record: true }),
  ])
})
