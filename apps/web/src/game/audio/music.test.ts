import { it, expect, vi } from 'vitest'
import { Music, score } from './music'
import type { Mixer } from './mixer'

const day = {
  current_era: 'stone',
  season: 'recovery',
  is_day: true,
  weather: { kind: 'clear' as const, intensity: 0 },
}
it('adapts pace, register and arrangement to the world', () => {
  const start = score(day, 0)
  expect(score({ ...day, is_day: false }, 0).beat).toBeGreaterThan(start.beat)
  expect(score({ ...day, season: 'scarcity' }, 0).quiet).toBe(true)
  expect(score({ ...day, current_era: 'modern' }, 0).tier).toBeGreaterThan(start.tier)
  expect(score({ ...day, weather: { kind: 'storm', intensity: 1 } }, 0).storm).toBe(true)
})
it('schedules one bar even when frames repeat or the clock jumps', () => {
  const m = { ctx: { currentTime: 0 }, tone: vi.fn() }
  const music = new Music()
  const play = () => music.update(m as unknown as Mixer, day)
  play()
  expect(m.tone).toHaveBeenCalledTimes(5)
  play()
  expect(m.tone).toHaveBeenCalledTimes(5)
  m.ctx.currentTime = 200
  play()
  expect(m.tone).toHaveBeenCalledTimes(11)
  for (const args of m.tone.mock.calls) expect(args[4]).toBeGreaterThanOrEqual(0)
})
