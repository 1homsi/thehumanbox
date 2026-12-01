import { describe, expect, it } from 'vitest'
import { customLines, wayLine } from './tribe-customs'

describe('tribe customs', () => {
  it('tells a custom as the situation and what the tribe does there', () => {
    expect(wayLine({ when: ['thirsty', 'water_here'], do: 'drink' })).toBe('thirsty, at the water: drink')
    expect(wayLine({ when: ['calm'], do: 'rest' })).toBe('nothing pressing: rest')
  })

  it('reads a situation with no tags as calm', () => {
    expect(wayLine({ when: [], do: 'sing' })).toBe('nothing pressing: sing')
  })

  it('shows an id it has no words for yet as its own words', () => {
    expect(wayLine({ when: ['new_thing'], do: 'sail_away' })).toBe('new thing: sail away')
  })

  it('has nothing to tell for a tribe with no ways yet', () => {
    expect(customLines(undefined)).toBeNull()
    expect(customLines({ readily: [], avoided: [] })).toBeNull()
    expect(customLines({ readily: [], avoided: [{ when: ['danger'], do: 'fight' }] })).toEqual({
      readily: [],
      avoided: ['danger near: fight'],
    })
  })
})
