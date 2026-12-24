import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../i18n'
import { diseaseWord } from './sim-words'

describe('diseaseWord', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('has a word for every sickness the simulation sends', () => {
    const source = readFileSync(
      path.join(
        path.dirname(fileURLToPath(import.meta.url)),
        '../../../../crates/sim-core/src/sim/health/medicine.rs',
      ),
      'utf8',
    )
    const kinds = [...source.matchAll(/DiseaseKind::\w+ => "([^"]+)"/g)].map((m) => m[1]!)
    expect(kinds.length).toBeGreaterThanOrEqual(10)
    expect(kinds.filter((kind) => !hasMessage(`model.words.disease.${kind}`))).toEqual([])
  })

  it('names a sickness in the active language, and an unknown one as its words', async () => {
    await loadLocale('de')
    expect(diseaseWord('plague')).toBe('Pest')
    expect(diseaseWord('swamp_fever')).toBe('swamp fever')
  })
})
