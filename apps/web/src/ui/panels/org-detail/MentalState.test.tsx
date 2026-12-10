// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale } from '../../../i18n'
import type { OrganismState } from '../../../shared/types'
import { MentalState } from './MentalState'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

function rows(org: Partial<OrganismState>): string[] {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<MentalState org={{ comfort: 0.5, ...org } as OrganismState} />))
  return [...host.querySelectorAll('.trait-full-row')].map((el) => el.textContent ?? '')
}

describe('MentalState grief and joy', () => {
  it('says how long grief and joy last in days instead of ticks', () => {
    const text = rows({ grief_ticks: 300, joy_ticks: 1200 })
    expect(text).toContain('grievingless than a day left')
    expect(text).toContain('joyful2 days left')
    expect(text.some((line) => line.includes('tick'))).toBe(false)
  })

  it('writes the time left in the player language', async () => {
    await loadLocale('fr')
    const text = rows({ joy_ticks: 600 })
    expect(text.some((line) => line.endsWith('encore 1 jour'))).toBe(true)
  })
})
