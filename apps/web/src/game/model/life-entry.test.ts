import { readdirSync, readFileSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { loadLocale } from '../../i18n'
import { LIFE_ENTRY_TEMPLATES, lifeEntryText } from './life-entry'

const SIM = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../../../crates/sim-core/src')

function rustFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const file = path.join(dir, name)
    if (statSync(file).isDirectory()) return rustFiles(file)
    return name.endsWith('.rs') ? [file] : []
  })
}

describe('life-log entries in the chosen language', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('reads an entry about another person in the active language', async () => {
    await loadLocale('de')
    expect(lifeEntryText({ category: 'love', text: 'fell in love with Ama', related_name: 'Ama' })).toBe(
      'verliebte sich in Ama',
    )
    await loadLocale('ja')
    expect(lifeEntryText({ category: 'household', text: 'Bo moved in with me', related_name: 'Bo' })).toBe(
      'Boが私の家に移り住んだ',
    )
  })

  it('reads the same in English as the simulation wrote it', () => {
    for (const [category, english] of LIFE_ENTRY_TEMPLATES) {
      const text = english.replace('{name}', 'Ama')
      expect(lifeEntryText({ category, text, related_name: 'Ama' })).toBe(text)
    }
  })

  it('keeps the simulation text when the entry does not match a known sentence', async () => {
    await loadLocale('de')
    expect(lifeEntryText({ category: 'love', text: 'fell in love with Ama', related_name: 'Bo' })).toBe(
      'fell in love with Ama',
    )
    expect(lifeEntryText({ category: 'loss', text: 'fell in love with Ama', related_name: 'Ama' })).toBe(
      'fell in love with Ama',
    )
    expect(lifeEntryText({ category: 'love', text: 'fell in love with Ama' })).toBe('fell in love with Ama')
  })

  it('keeps a name with replacement patterns as it is', async () => {
    await loadLocale('de')
    expect(lifeEntryText({ category: 'love', text: 'fell in love with $&', related_name: '$&' })).toBe(
      'verliebte sich in $&',
    )
  })

  it('knows only sentences the simulation writes under their category', () => {
    const written = new Set<string>()
    const call = /log_life_rel\(\s*[^,]+,\s*"([a-z_]+)",\s*format!\(\s*"([^"]*)"/g
    for (const file of rustFiles(SIM)) {
      for (const m of readFileSync(file, 'utf8').matchAll(call)) {
        written.add(`${m[1]}|${m[2]!.replace(/\{[a-z_]*\}/g, '{name}')}`)
      }
    }
    expect(written.size).toBeGreaterThan(10)
    const unknown = LIFE_ENTRY_TEMPLATES.map(([category, english]) => `${category}|${english}`).filter(
      (entry) => !written.has(entry),
    )
    expect(unknown).toEqual([])
  })
})
