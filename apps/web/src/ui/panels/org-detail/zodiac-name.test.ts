import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../../../i18n'
import { zodiacName } from './icons'

describe('zodiac sign names', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names a sign in the active language and an unknown one as sent', async () => {
    await loadLocale('de')
    expect(zodiacName('crane')).toBe('Kranich')
    expect(zodiacName('comet')).toBe('comet')
    expect(zodiacName('constructor')).toBe('constructor')
  })

  it('names every sign the simulation hands out', () => {
    const file = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../../../crates/sim-core/src/sim/cosmos.rs',
    )
    const signs = [...readFileSync(file, 'utf8').matchAll(/ZodiacSign::\w+ => "([a-z_]+)"/g)].map(
      (m) => m[1]!,
    )
    expect(signs).toHaveLength(12)
    expect(signs.filter((sign) => !hasMessage(`person.zodiac.sign.${sign}`))).toEqual([])
  })
})
