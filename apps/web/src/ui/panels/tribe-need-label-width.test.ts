import { readdirSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

const localesDir = new URL('../../i18n/locales/', import.meta.url)
const css = readFileSync(new URL('../../styles/app/13-silence-tribe-card.css', import.meta.url), 'utf8')

function labelColumnCh(): number {
  const rule = /\.tribe-need\s*\{([^}]*)\}/.exec(css)?.[1] ?? ''
  const column = /grid-template-columns:\s*([\d.]+)ch\s/.exec(rule)
  return column ? Number(column[1]) : 0
}

function monospaceWidth(text: string): number {
  return [...text].reduce((sum, ch) => sum + (/[ᄀ-ￜ]/u.test(ch) ? 2 : 1), 0)
}

describe('tribe card need rows', () => {
  const labels = readdirSync(localesDir).flatMap((code) => {
    const panels = JSON.parse(readFileSync(new URL(`${code}/panels.json`, localesDir), 'utf8'))
    return [panels.tribe.food, panels.tribe.water, panels.tribe.health].map((label: string) => ({
      code,
      label,
    }))
  })

  it.each(labels)('$code "$label" fits the label column', ({ label }) => {
    expect(monospaceWidth(label)).toBeLessThanOrEqual(labelColumnCh())
  })
})
