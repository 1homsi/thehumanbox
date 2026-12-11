import { expect, it, vi } from 'vitest'
import { ActivityAudio } from './activity'
import type { Mixer } from './mixer'
import type { WorldState } from '../../shared/types'
it('uses local coordinates, skips planned jobs and bounds dense or paused work', () => {
  const actor = { alive: true, x: 104, y: 204, thought: 'chopping wood' }
  const world = {
    tick: 4,
    grid: { origin_x: 100, origin_y: 200, tiles: [] },
    organisms: [{ ...actor, thought: 'looking for wood' }],
  } as unknown as WorldState
  const m = { ctx: { currentTime: 0 }, burst: vi.fn(), tone: vi.fn() }
  const activity = new ActivityAudio()
  const play = () => activity.update(m as unknown as Mixer, world, { x: 0, y: 32, zoom: 2 })
  play()
  expect(m.burst).not.toHaveBeenCalled()
  world.organisms = Array(200).fill(actor)
  m.ctx.currentTime = 2
  play()
  expect(m.burst).not.toHaveBeenCalled()
  world.tick += 500
  play()
  world.tick++
  play()
  expect(m.burst).toHaveBeenCalledTimes(1)
  expect(m.burst.mock.calls[0][5]).toBeGreaterThan(0)
})
