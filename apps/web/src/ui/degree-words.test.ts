import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../i18n'
import { degreeWord } from './sim-words'

describe('degreeWord', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('has a word for every degree the simulation grants', () => {
    const source = readFileSync(
      path.join(
        path.dirname(fileURLToPath(import.meta.url)),
        '../../../../crates/sim-core/src/sim/civ/civ_tick/people.rs',
      ),
      'utf8',
    )
    const body = /fn pick_degree[\s\S]*?\n}\n/.exec(source)?.[0] ?? ''
    const subjects = [...body.matchAll(/"([a-z_]+)"/g)].map((m) => m[1]!)
    expect(subjects.length).toBeGreaterThanOrEqual(13)
    expect(subjects.filter((subject) => !hasMessage(`model.words.degree.${subject}`))).toEqual([])
  })

  it('names a degree in the active language, and an unknown one as its words', async () => {
    await loadLocale('de')
    expect(degreeWord('mathematics')).toBe('Mathematik')
    expect(degreeWord('star_lore')).toBe('star lore')
  })
})
