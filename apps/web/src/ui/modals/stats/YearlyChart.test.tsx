// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { formatNumber } from '../../../i18n'
import { YearlyChart } from './YearlyChart'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

describe('YearlyChart axis', () => {
  it('writes a busy year’s scale the way the language writes numbers', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<YearlyChart births={[400, 1500]} deaths={[300, 1200]} />))
    const labels = [...host.querySelectorAll('text')]
      .filter((text) => text.getAttribute('text-anchor') === 'end')
      .map((text) => text.textContent)
    expect(labels).toEqual([formatNumber(1500), formatNumber(1500)])
    expect(labels[0]).not.toBe('1500')
  })
})
