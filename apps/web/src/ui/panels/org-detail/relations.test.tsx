// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale } from '../../../i18n'
import type { OrganismState } from '../../../shared/types'
import { RelationsSection } from './relations'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

function chips(attitudes: Record<string, number>): string[] {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  const org = { attitudes } as unknown as OrganismState
  act(() => root?.render(<RelationsSection org={org} tn={(lid) => lid} />))
  return [...host.querySelectorAll('.relation-tag')].map((el) => el.textContent ?? '')
}

describe('tribe relation chips', () => {
  it('write the percentage the way the player language does', async () => {
    await loadLocale('tr')
    expect(chips({ A: 0.25, B: -0.4 })).toEqual(['♥ A %25', '✕ B -%40'])
  })
})
