import { afterEach, describe, expect, it } from 'vitest'
import { loadLocale } from '../i18n'
import { eraWord } from './era-words'

describe('eraWord', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('shows an era as its English name, with the simulation id written either way', () => {
    expect(eraWord('stone')).toBe('stone')
    expect(eraWord('pre-stone')).toBe('pre stone')
    expect(eraWord('pre_stone')).toBe('pre stone')
    expect(eraWord(null)).toBe('')
  })

  it('shows an era it does not know as its words', () => {
    expect(eraWord('dawn_of_time')).toBe('dawn of time')
  })
})
