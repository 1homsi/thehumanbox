import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../../../i18n'
import { memoryKindWord } from '../../sim-words'

describe('words for the kinds of memory a person holds', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names a memory kind in the active language and an unknown one as its words', async () => {
    await loadLocale('de')
    expect(memoryKindWord('dream')).toBe('Traum')
    expect(memoryKindWord('déjà_vu')).toBe('déjà vu')
  })

  it('names every kind the simulation sends', () => {
    const file = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../../../crates/sim-core/src/organism/memory.rs',
    )
    const names = [...readFileSync(file, 'utf8').matchAll(/MemoryKind::\w+ => "([a-z_]+)"/g)].map(
      (m) => m[1]!,
    )
    expect(names.length).toBeGreaterThan(0)
    expect(names.filter((name) => !hasMessage(`person.memories.kind.${name}`))).toEqual([])
  })
})
