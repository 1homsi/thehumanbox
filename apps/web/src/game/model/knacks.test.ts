import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import {
  DEGREE_CRAFTS,
  degreeEffect,
  SIGN_EFFECTS,
  signEffect,
  STATECRAFT,
  TAG_EFFECTS,
  tagEffect,
} from './knacks'

const sim = (path: string) =>
  readFileSync(join(__dirname, '../../../../../crates/sim-core/src', path), 'utf8')
const between = (text: string, from: string, to: string) => {
  const start = text.indexOf(from)
  expect(start, from).toBeGreaterThan(-1)
  return text.slice(start, text.indexOf(to, start))
}
const id = (name: string) => (name === 'Sociability' ? 'social' : name.toLowerCase())
type Table = Record<string, Record<string, number>>

describe('what the words on a card do', () => {
  const attributes = sim('organism/attributes.rs')

  it('says what the simulation does with body and nature', () => {
    const table: Table = {}
    for (const [, word, skills, by] of between(attributes, 'const KNACKS', '];').matchAll(
      /"([\w-]+)",\s*&\[([^\]]+)\],\s*(-?)/g,
    ))
      for (const [, skill] of skills!.matchAll(/Skill::(\w+)/g))
        (table[word!] ??= {})[id(skill!)] = by ? -1 : 1
    for (const [, word, trait, by] of between(attributes, 'const NATURES', '];').matchAll(
      /"([\w-]+)",\s*Trait::(\w+),\s*(-?)/g,
    ))
      (table[word!] ??= {})[id(trait!)] = by ? -1 : 1
    expect(TAG_EFFECTS).toEqual(table)
  })

  it('says what the simulation does with the signs', () => {
    const table: Table = {}
    const leanings = between(sim('sim/cosmos.rs'), 'fn leanings', 'pub fn from_birth_tick')
    for (const [, sign, list] of leanings.matchAll(/ZodiacSign::(\w+) =>[\s{]*&\[([^\]]+)\]/g))
      for (const [, trait, by] of list!.matchAll(/\((\w+), (-?)/g))
        (table[sign!.toLowerCase()] ??= {})[id(trait!)] = by ? -1 : 1
    expect(SIGN_EFFECTS).toEqual(table)
  })

  it('says what the simulation does with degrees', () => {
    const crafts = between(attributes, 'const DEGREE_CRAFTS', '];').matchAll(/"(\w+)", Skill::(\w+)/g)
    expect(DEGREE_CRAFTS).toEqual(Object.fromEntries([...crafts].map(([, d, s]) => [d, id(s!)])))
    const state = between(sim('sim/knowledge/learning.rs'), 'fn statecraft', '_ =>').matchAll(/"(\w+)"/g)
    expect([...state].map(([, d]) => d).sort()).toEqual([...STATECRAFT].sort())
  })

  it('reads as signs and names', () => {
    expect(tagEffect('keen-eyed')).toBe('+ hunting, + foraging')
    expect(tagEffect('methodical')).toBe('+ crafting, + farming, − curiosity')
    expect(tagEffect('freckled')).toBe('')
    expect(tagEffect('constructor')).toBe('')
    expect(signEffect('wolf')).toBe('+ aggression, − fear')
    expect(degreeEffect('economics')).toBe('+ new discoveries, + standing as a leader, + pay')
  })
})
