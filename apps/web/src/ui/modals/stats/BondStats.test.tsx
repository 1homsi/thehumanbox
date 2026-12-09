// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../../shared/types'
import { BondStats } from './BondStats'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

describe('BondStats', () => {
  it('groups the digits of large counts', () => {
    const organisms = Array.from({ length: 1200 }, (_, i) => ({
      id: String(i),
      partner_id: 'p',
      infection: 0,
      energy: 1,
      hydration: 1,
    })) as unknown as WorldState['organisms']
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<BondStats organisms={organisms} />))
    expect(host.textContent).toContain('1,200 (100%)')
  })
})
