import { readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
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

  it('names every era the simulation sends in another language', async () => {
    const dir = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../crates/sim-core/src/sim/civ/progress/eras',
    )
    const names = readdirSync(dir)
      .filter((file) => file.endsWith('.rs') && file !== 'mod.rs')
      .map((file) => /name: "([^"]+)"/.exec(readFileSync(path.join(dir, file), 'utf8'))?.[1])
      .filter((name): name is string => !!name)
    expect(names.length).toBeGreaterThanOrEqual(45)
    await loadLocale('ja')
    expect(names.filter((name) => /[a-z]/i.test(eraWord(name).replace(/I+$/, '')))).toEqual([])
  })
})
