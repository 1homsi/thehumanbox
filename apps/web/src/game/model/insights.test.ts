import { describe, expect, it } from 'vitest'
import { insightLine, insightMix, insightSource } from './insights'

describe('insights in words', () => {
  it('tells when work goes well or badly', () => {
    expect(insightLine({ when: 'morning', do: 'fishing', good: true })).toBe(
      'fishing goes well in the morning',
    )
    expect(insightLine({ when: 'scarcity', do: 'hunting', good: false })).toBe('hunting goes badly in winter')
  })

  it('tells what was done about a need', () => {
    expect(insightLine({ when: 'hungry', do: 'dig_roots', good: true })).toBe('hungry: dig for roots')
  })

  it('says where it came from', () => {
    const insight = { when: 'rain', do: 'fishing', good: true, tick: 1 }
    expect(insightSource({ ...insight, how: 'taught', from: 'Ama' })).toBe('told by Ama')
    expect(insightSource({ ...insight, how: 'watched', from: 'Bo' })).toBe('from watching Bo')
    expect(insightSource({ ...insight, how: 'tried' })).toBe('found out alone')
  })

  it('tells a mix rather than everything about one need', () => {
    const one = (when: string, what: string) => ({
      when,
      do: what,
      good: true,
      tick: 1,
      how: 'tried' as const,
    })
    const all = [one('danger', 'a'), one('danger', 'b'), one('danger', 'c'), one('rain', 'fishing')]
    expect(insightMix(all, 3).map((i) => i.do)).toEqual(['a', 'b', 'fishing'])
    expect(insightMix(all, 4)).toHaveLength(4)
  })
})
