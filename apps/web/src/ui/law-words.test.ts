import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../i18n'
import { lawWord } from './sim-words'

describe('lawWord', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('has a word for every law the simulation sends', () => {
    const source = readFileSync(
      path.join(
        path.dirname(fileURLToPath(import.meta.url)),
        '../../../../crates/sim-core/src/sim/civ/society/government.rs',
      ),
      'utf8',
    )
    const laws = [...source.matchAll(/LawKind::\w+ => "([^"]+)"/g)].map((m) => m[1]!)
    expect(laws.length).toBeGreaterThanOrEqual(19)
    expect(laws.filter((law) => !hasMessage(`model.words.law.${law}`))).toEqual([])
  })

  it('names a law in the active language, and an unknown one as its words', async () => {
    expect(lawWord('no_murder')).toBe('murder ban')
    await loadLocale('de')
    expect(lawWord('freedom_of_worship')).toBe('Religionsfreiheit')
    expect(lawWord('sea_rights')).toBe('sea rights')
  })
})
