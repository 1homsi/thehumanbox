// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale } from '../../i18n'
import { AllLineagesModal } from './AllLineagesModal'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

describe('AllLineagesModal', () => {
  it("writes a tribe's head count the way the active language groups numbers", async () => {
    await loadLocale('de')
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() =>
      root?.render(
        <AllLineagesModal
          lineages={{ a: { count: 1234, minGen: 1, maxGen: 1, orgs: [] } }}
          lineageNames={{ a: 'Ashari' }}
          onClose={() => {}}
        />,
      ),
    )
    const count = await vi.waitFor(() => {
      const found = document.querySelector('.lineage-count')
      if (!found) throw new Error('not open yet')
      return found
    })
    expect(count.textContent).toBe('1.234')
  })
})
