import { describe, expect, it } from 'vitest'
import type { WorldState } from '../../shared/types'
import {
  deathCauses,
  ideasKnown,
  popHistoryToNow,
  populationStory,
  relationsStory,
  traitLevel,
  yearStory,
} from './stats-story'
import { YEAR_TICKS } from './calendar'

const alive = (n: number, energy = 0.8) => Array.from({ length: n }, () => ({ alive: true, energy }))

describe('the population story', () => {
  it('is just beginning without a history', () => {
    expect(populationStory({ tick: 0, pop_history: [], organisms: alive(4) })).toMatchObject({
      now: 4,
      span: null,
      why: 'young',
    })
  })

  it('compares with a year ago and says food is plentiful when growing', () => {
    const story = populationStory({
      tick: YEAR_TICKS * 2,
      pop_history: [
        [0, 10],
        [YEAR_TICKS, 50],
        [YEAR_TICKS * 2 - 100, 60],
      ],
      organisms: alive(62),
    })
    expect(story).toMatchObject({ change: 12, span: 'year', trend: 'up', why: 'food' })
  })

  it('names the biggest loss when shrinking', () => {
    const story = populationStory({
      tick: 900,
      pop_history: [
        [0, 40],
        [600, 30],
      ],
      organisms: alive(20),
      tribe_losses: { a: { war: 3, starvation: 1 }, b: { war: 2 } },
    })
    expect(story).toMatchObject({ span: 'start', trend: 'down', why: 'deaths', cause: 'war' })
  })

  it('notices hunger while growing', () => {
    const story = populationStory({
      tick: 900,
      pop_history: [
        [0, 5],
        [600, 6],
      ],
      organisms: alive(10, 0.1),
    })
    expect(story.why).toBe('tightFood')
  })
})

describe('the population line', () => {
  it('ends at the people alive now when the last daily sample is older', () => {
    expect(
      popHistoryToNow(
        [
          [0, 120],
          [600, 120],
        ],
        2580,
        149,
      ),
    ).toEqual([
      [0, 120],
      [600, 120],
      [2580, 149],
    ])
  })

  it('adds nothing when the last sample is from this tick', () => {
    expect(popHistoryToNow([[600, 120]], 600, 121)).toEqual([[600, 120]])
  })

  it('starts from now in a world with no samples yet', () => {
    expect(popHistoryToNow([], 10, 120)).toEqual([[10, 120]])
  })
})

describe('the year so far', () => {
  it('reads the current year', () => {
    expect(yearStory({ births_by_year: [5, 30], deaths_by_year: [2, 10] }, YEAR_TICKS + 5)).toEqual({
      born: 30,
      died: 10,
      why: 'boom',
    })
    expect(yearStory({ births_by_year: [5], deaths_by_year: [9] }, 0).why).toBe('fewer')
    expect(yearStory({}, 0).why).toBe('quiet')
  })

  it('counts nobody for a year in which nothing has happened yet', () => {
    expect(yearStory({ births_by_year: [5, 30], deaths_by_year: [2, 10] }, 3 * YEAR_TICKS)).toEqual({
      born: 0,
      died: 0,
      why: 'quiet',
    })
  })

  it('never mixes the births of one year with the deaths of another', () => {
    expect(yearStory({ births_by_year: [4, 0, 6], deaths_by_year: [1, 3] }, 2 * YEAR_TICKS)).toEqual({
      born: 6,
      died: 0,
      why: 'boom',
    })
  })
})

describe('ideas, ties, traits and deaths', () => {
  it('counts what the living know, most known first', () => {
    const ideas = ideasKnown([
      { alive: true, discoveries: ['fire', 'wood'] },
      { alive: true, discoveries: ['fire'] },
      { alive: false, discoveries: ['bronze'] },
    ])
    expect(ideas.map((i) => [i.id, i.people, i.share])).toEqual([
      ['fire', 2, 1],
      ['wood', 1, 0.5],
    ])
  })

  it('reads the mood between tribes', () => {
    const rel = (status: string) => ({ status }) as NonNullable<WorldState['tribal_relations']>[number]
    expect(relationsStory({ tribal_relations: [] }).mood).toBe('alone')
    expect(relationsStory({ tribal_relations: [rel('ally'), rel('neutral')] }).mood).toBe('peace')
    expect(relationsStory({ tribal_relations: [rel('neutral')] }).mood).toBe('met')
    expect(relationsStory({ tribal_relations: [rel('rivals'), rel('rivals'), rel('ally')] }).mood).toBe(
      'tense',
    )
    const battles = [{ attackers: ['a'], defenders: ['b'], ended: false }] as unknown as WorldState['battles']
    expect(relationsStory({ tribal_relations: [rel('ally')], battles })).toMatchObject({
      mood: 'war',
      wars: 1,
    })
    // A war between battles is still a war, and one that ended is not.
    const wars = [{ id: 1 }, { id: 2, ended_tick: 900 }] as unknown as WorldState['wars']
    expect(relationsStory({ tribal_relations: [rel('ally')], wars })).toMatchObject({ mood: 'war', wars: 1 })
  })

  it('turns a trait into a word', () => {
    expect([0.1, 0.4, 0.5, 0.6, 0.9].map(traitLevel)).toEqual([
      'veryLow',
      'low',
      'average',
      'high',
      'veryHigh',
    ])
  })

  it('lists causes of death without the empty ones, biggest first', () => {
    expect(deathCauses({ deaths_old_age: 2, deaths_combat: 5, deaths_fire: 0 })).toEqual([
      { cause: 'combat', count: 5 },
      { cause: 'oldAge', count: 2 },
    ])
  })
})
