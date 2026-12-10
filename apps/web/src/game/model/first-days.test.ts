import { describe, expect, it } from 'vitest'
import { firstDays } from './first-days'
import { YEAR_TICKS } from './calendar'

const person = (id: string, generation: number, age: number, alive = true) => ({ id, generation, age, alive })

describe('the first days of a world', () => {
  it('counts the births and picks the eldest and newest living child born in the world', () => {
    const days = firstDays({
      tick: 2580,
      history: { births: 29 },
      organisms: [person('founder', 0, 9000), person('a', 1, 900), person('b', 1, 120), person('c', 2, 400)],
    })
    expect(days).toEqual({ born: 29, eldest: person('a', 1, 900), newest: person('b', 1, 120) })
  })

  it('skips children who have died', () => {
    const days = firstDays({
      tick: 2580,
      history: { births: 2 },
      organisms: [person('a', 1, 900, false), person('b', 1, 120)],
    })
    expect(days?.eldest?.id).toBe('b')
    expect(days?.newest).toBeNull()
  })

  it('leaves out a newborn whose generation has not reached the page yet', () => {
    const newborn = { id: 'n', age: 4, alive: true } as unknown as ReturnType<typeof person>
    const days = firstDays({
      tick: 2580,
      history: { births: 3 },
      organisms: [person('a', 1, 900), person('b', 1, 120), newborn],
    })
    expect(days?.eldest?.id).toBe('a')
    expect(days?.newest?.id).toBe('b')
  })

  it('has nobody to name before the first birth', () => {
    expect(firstDays({ tick: 600, history: { births: 0 }, organisms: [person('founder', 0, 9000)] })).toEqual(
      {
        born: 0,
        eldest: null,
        newest: null,
      },
    )
  })

  it('is over once the first year is', () => {
    expect(
      firstDays({ tick: YEAR_TICKS, history: { births: 5 }, organisms: [person('a', 1, 900)] }),
    ).toBeNull()
    expect(firstDays({ organisms: [person('a', 1, 900)] })).toBeNull()
  })
})
