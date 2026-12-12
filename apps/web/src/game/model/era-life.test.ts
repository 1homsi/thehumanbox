import { expect, it, vi } from 'vitest'
import { ERA_ORDER } from './era-tier'
import { eraLife } from './era-life'
import { localCulture } from '../audio/era-ambience'
import { score } from '../audio/music'
import { paintStation } from '../scenes/home/era-furniture'
import type { WorldState } from '../../shared/types'
import { eraWork } from '../render/era-work'

it('gives each era a distinct room and musical theme', () => {
  const rooms = new Set<string>(),
    music = new Set<string>()
  for (const era of ERA_ORDER) {
    const style = eraLife(era.replaceAll('_', '-'))
    const fillRect = vi.fn(function (this: CanvasRenderingContext2D) {
      return this.fillStyle
    })
    paintStation({ fillRect } as unknown as CanvasRenderingContext2D, style, 1234, true)
    rooms.add(JSON.stringify([fillRect.mock.calls, fillRect.mock.results.map((r) => r.value)]))
    music.add(
      score(
        { current_era: era, is_day: true, weather: { kind: 'clear', intensity: 0 }, season: 'recovery' },
        0,
      ).phrase.join(),
    )
  }
  expect(rooms.size).toBe(ERA_ORDER.length)
  expect(music.size).toBe(ERA_ORDER.length)
})
it('listens to the nearest settlement in grid coordinates, with a world overview fallback', () => {
  const w = {
    grid: { origin_x: 100, origin_y: 50 },
    lineage_eras: { a: 'stone', b: 'lunar' },
    settlements: [
      { lineage_id: 'a', center: [101, 51] },
      { lineage_id: 'b', center: [111, 51] },
    ],
  } as unknown as WorldState
  expect(localCulture(w, { x: 8, y: 8, zoom: 2 })?.era).toBe('stone')
  expect(localCulture(w, { x: 88, y: 8, zoom: 2 })?.era).toBe('lunar')
  expect(localCulture(w, { x: 8, y: 8, zoom: 0.3 })).toBeUndefined()
})
it('animates real work while leaving idle people and unknown lineages alone', () => {
  const c = {
    save: vi.fn(),
    restore: vi.fn(),
    translate: vi.fn(),
    fillRect: vi.fn(),
  } as unknown as CanvasRenderingContext2D
  expect(eraWork(c, null, 'stone', 0, 0, false, 0, 0, 1)).toBe(false)
  expect(eraWork(c, 'craft', undefined, 0, 0, false, 0, 0, 1)).toBe(false)
  expect(eraWork(c, 'craft', 'digital', 0, 0, false, 0, 0, 1)).toBe(true)
  expect(c.fillRect).toHaveBeenCalled()
  expect(c.restore).toHaveBeenCalledOnce()
})
