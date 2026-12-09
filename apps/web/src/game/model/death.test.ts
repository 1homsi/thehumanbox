import { afterEach, describe, expect, it } from 'vitest'
import { loadLocale } from '../../i18n'
import { deathCauseWord, deathLine } from './death'

afterEach(async () => {
  await loadLocale('en')
})

describe('deathLine', () => {
  it('names the cause and age of someone who died', () => {
    // Ages arrive in ticks and read in years, as on every other card.
    expect(deathLine({ alive: false, death_cause: 'starvation', age: 30_000 })).toBe(
      'Died of starvation at age 2.5 yrs',
    )
  })

  it('names the cause in the player language', async () => {
    await loadLocale('de')
    expect(deathLine({ alive: false, death_cause: 'starvation', age: 30_000 })).toContain('Hunger')
    expect(deathCauseWord('old age')).toBe('Altersschwäche')
  })

  it('leaves a cause it does not know as the world wrote it', () => {
    expect(deathCauseWord('meteor')).toBe('meteor')
    expect(deathCauseWord('constructor')).toBe('constructor')
  })

  it('says nothing for the living or for an unknown cause', () => {
    expect(deathLine({ alive: true, death_cause: 'starvation', age: 30 })).toBeNull()
    expect(deathLine({ alive: false, age: 30 })).toBeNull()
    expect(deathLine({ alive: false, death_cause: '', age: 30 })).toBeNull()
  })
})
