// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { WorldFooter } from './WorldFooter'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

function era(current_era: string): string | null | undefined {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  const world = { current_era, tribal_relations: [] } as unknown as WorldState
  act(() => root?.render(<WorldFooter world={world} />))
  return document.querySelector('.era-tag')?.textContent
}

describe('WorldFooter era', () => {
  it('names the era the simulation sends in the active language', async () => {
    await loadLocale('de')
    expect(era('pre_stone')).toBe('VORSTEIN')
  })

  it('names it in words, not as its id, in English', () => {
    expect(era('pre_stone')).toBe('PRE STONE')
  })

  it('names the world before its first era', () => {
    expect(era('genesis')).toBe('GENESIS')
  })
})
