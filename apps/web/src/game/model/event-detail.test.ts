import { readdirSync, readFileSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../../i18n'
import { eventDetailText, FIXED_EVENT_DETAILS } from './event-detail'
import { eventLine } from './world-feed'

const SIM = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../../../crates/sim-core/src')

function rustFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const file = path.join(dir, name)
    if (statSync(file).isDirectory()) return rustFiles(file)
    return name.endsWith('.rs') ? [file] : []
  })
}

describe('event details fixed by their type', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('reads the detail in the active language', async () => {
    await loadLocale('de')
    expect(eventDetailText({ type: 'disease_death', detail: 'succumbed to illness' })).toBe(
      'erlag einer Krankheit',
    )
    expect(eventLine({ type: 'disease_death', actor: 'Ama', detail: 'succumbed to illness' })).toEqual({
      lead: 'Ama',
      text: 'erlag einer Krankheit',
    })
  })

  it('reads the same in English as the simulation wrote it', () => {
    for (const [type, detail] of Object.entries(FIXED_EVENT_DETAILS)) {
      expect(eventDetailText({ type, detail })).toBe(detail)
    }
  })

  it('distinguishes an assembly decision from a petition and preserves old speeches', async () => {
    await loadLocale('de')
    const speech = (detail: string) => eventDetailText({ type: 'speech', detail })
    expect(speech('the assembly granted emergency food aid')).toContain('bewilligte')
    expect(speech('residents petitioned the leader for food relief')).toContain('baten')
    expect(speech('the leader gives a speech on the plaza')).toContain('Rede')
    expect(speech('local news')).toBe('local news')
  })

  it('keeps any other detail as the simulation wrote it', async () => {
    await loadLocale('de')
    expect(eventDetailText({ type: 'disease_death', detail: 'died of a fever' })).toBe('died of a fever')
    expect(eventDetailText({ type: 'died', detail: 'succumbed to illness' })).toBe('succumbed to illness')
    expect(eventDetailText({ detail: 'succumbed to illness' })).toBe('succumbed to illness')
    expect(eventDetailText({ type: 'toString', detail: 'x' })).toBe('x')
  })

  it('has a word for every fixed detail', () => {
    expect(
      Object.keys(FIXED_EVENT_DETAILS).filter((type) => !hasMessage(`panels.eventRow.detail.${type}`)),
    ).toEqual([])
  })

  it('knows only types the simulation logs with exactly that one detail', () => {
    const details = new Map<string, Set<string>>()
    // `push_event(&mut events, tick, "type", who, detail)`, or a domain's `world.event("type", who, detail)`.
    const call =
      /(?:push_event\(\s*[^,]+,\s*[^,]+,|\.event(?:_at)?\((?:\s*[\w.()]+,)?)\s*"([a-z_]+)",\s*[^,]+,\s*("(?:[^"\\]|\\.)*"|[^)]*\))/g
    for (const file of rustFiles(SIM)) {
      if (file.endsWith('tests.rs')) continue
      for (const m of readFileSync(file, 'utf8').matchAll(call)) {
        const seen = details.get(m[1]!) ?? new Set<string>()
        seen.add(m[2]!.startsWith('"') ? m[2]!.slice(1, -1) : '?')
        details.set(m[1]!, seen)
      }
    }
    for (const [type, detail] of Object.entries(FIXED_EVENT_DETAILS)) {
      expect([...(details.get(type) ?? [])]).toEqual([detail])
    }
  })
})
