import { readdirSync, readFileSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../../i18n'
import { lifeCategoryWord } from './life-category'

const SIM = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../../../crates/sim-core/src')

function rustFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const file = path.join(dir, name)
    if (statSync(file).isDirectory()) return rustFiles(file)
    return name.endsWith('.rs') ? [file] : []
  })
}

describe('words for the life story categories', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names a category in the active language and an unknown one as its words', async () => {
    await loadLocale('de')
    expect(lifeCategoryWord('friendship')).toBe('Freundschaft')
    expect(lifeCategoryWord('first_steps')).toBe('first steps')
  })

  it('names every category the simulation logs', () => {
    const categories = new Set<string>(['build'])
    for (const file of rustFiles(SIM)) {
      for (const m of readFileSync(file, 'utf8').matchAll(/log_life(?:_rel)?\(\s*[^,]+,\s*"([a-z_]+)"/g)) {
        categories.add(m[1]!)
      }
    }
    expect(categories.size).toBeGreaterThan(10)
    expect([...categories].filter((c) => !hasMessage(`dialogs.life.category.${c}`))).toEqual([])
  })
})
