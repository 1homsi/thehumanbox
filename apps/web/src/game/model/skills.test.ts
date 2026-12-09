import { afterEach, describe, expect, it } from 'vitest'
import { loadLocale } from '../../i18n'
import { skillPercent, skillWord } from './skills'

afterEach(async () => {
  await loadLocale('en')
})

describe('skillWord', () => {
  it('ranks practice from apprentice to master', () => {
    expect(skillWord(0)).toBe('apprentice')
    expect(skillWord(0.3)).toBe('journeyman')
    expect(skillWord(0.7)).toBe('skilled')
    expect(skillWord(0.95)).toBe('master')
  })
})

describe('skillPercent', () => {
  it('reads practice as a percentage and keeps it in range', () => {
    expect(skillPercent(0.37)).toBe('37%')
    expect(skillPercent(1.4)).toBe('100%')
    expect(skillPercent(-0.2)).toBe('0%')
  })

  it('writes the percentage the way the player language does', async () => {
    await loadLocale('tr')
    expect(skillPercent(0.37)).toBe('%37')
    await loadLocale('de')
    expect(skillPercent(0.37)).toBe('37\u00a0%')
  })
})
