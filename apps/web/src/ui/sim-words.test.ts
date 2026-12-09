import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../i18n'
import {
  buildingKindWord,
  discoveryWord,
  itemWord,
  moonPhaseWord,
  religionKindWord,
  seasonWord,
} from './sim-words'

describe('words for the ids the simulation sends', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('shows an id it does not know as its words, so a new id never breaks', () => {
    expect(buildingKindWord('fusion_reactor_x')).toBe('fusion reactor x')
    expect(moonPhaseWord('blue_moon')).toBe('blue moon')
    expect(buildingKindWord('constructor')).toBe('constructor')
    expect(seasonWord(undefined)).toBe('')
    expect(moonPhaseWord(null)).toBe('')
  })

  it('translates a known id in the active language', async () => {
    await loadLocale('de')
    expect(buildingKindWord('hut')).toBe('Hütte')
    expect(moonPhaseWord('full_moon')).toBe('Vollmond')
    expect(seasonWord('recovery')).toBe('Erholung')
    expect(religionKindWord('monotheism')).toBe('Monotheismus')
  })

  it('names every kind of religion the simulation founds', () => {
    const file = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../crates/sim-core/src/sim/civ/society/culture.rs',
    )
    const names = [...readFileSync(file, 'utf8').matchAll(/ReligionKind::\w+ => "([a-z_]+)"/g)].map(
      (m) => m[1]!,
    )
    expect(names.length).toBeGreaterThan(0)
    expect(names.filter((name) => !hasMessage(`model.words.religion.${name}`))).toEqual([])
  })
})

describe('words for the items a person carries', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names an item in the active language, falling back to the trade good and then the id', async () => {
    await loadLocale('de')
    expect(itemWord('stone_axe')).toBe('Steinaxt')
    expect(itemWord('winter_provisions')).toBe('Wintervorräte')
    expect(itemWord('meat')).toBe('Fleisch')
    expect(itemWord('mystery_box')).toBe('mystery box')
  })

  it('names every tool the simulation crafts', () => {
    const file = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../crates/sim-core/src/sim/tech/tools.rs',
    )
    const names = [...readFileSync(file, 'utf8').matchAll(/ToolKind::\w+ => "([a-z_]+)"/g)].map((m) => m[1]!)
    expect(names.length).toBeGreaterThan(0)
    expect(names.filter((name) => !hasMessage(`model.words.item.${name}`))).toEqual([])
  })
})

describe('words for the discoveries the simulation records', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('shows a discovery as its words, with underscores turned into spaces', () => {
    expect(discoveryWord('stone_tools')).toBe('stone tools')
    expect(discoveryWord('harvest-festival')).toBe('harvest-festival')
  })

  it('shows a discovery it does not name as its words in every language', async () => {
    await loadLocale('de')
    expect(discoveryWord('made_up_discovery')).toBe('made up discovery')
  })

  it('names every discovery of the translated tech-tree files', () => {
    const dir = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../crates/sim-core/src/sim/tech/tech_tree',
    )
    for (const file of ['ancient.rs', 'historic.rs', 'near_future.rs', 'cosmic.rs', 'branches.rs']) {
      const names = [...readFileSync(path.join(dir, file), 'utf8').matchAll(/^ {8}name: "([^"]+)"/gm)].map(
        (m) => m[1]!,
      )
      expect(names.length).toBeGreaterThan(0)
      expect(names.filter((name) => !hasMessage(`model.words.discovery.${name}`))).toEqual([])
    }
  })
})
