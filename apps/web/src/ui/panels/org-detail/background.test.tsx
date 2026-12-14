// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale } from '../../../i18n'
import type { OrganismState } from '../../../shared/types'
import { WealthSection } from './background'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

function render(org: Record<string, unknown>): HTMLElement {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<WealthSection org={org as unknown as OrganismState} />))
  return host
}

describe('person card wealth', () => {
  it('groups the digits of a large fortune', () => {
    const host = render({ wealth: 12345 })
    expect(host.textContent).toContain('12,345')
  })

  it('groups the digits the way the player language does', async () => {
    await loadLocale('de')
    const host = render({ wealth: 12345 })
    expect(host.textContent).toContain('12.345')
  })
})
it('shows a spent wallet with only the selected receipts', () => {
  const host = document.body.appendChild(document.createElement('div'))
  root = createRoot(host)
  const org = { id: 'a', wealth: 0 } as OrganismState
  const row = { buyer_id: 'a', seller_id: 'b', good: 'food', amount: 1, tick: 12, price: 4 }
  act(() =>
    root?.render(
      <WealthSection
        org={org}
        trades={[
          row,
          { ...row, buyer_id: 'c', price: 900 },
          { ...row, buyer_id: 'd', seller_id: 'a', price: 8 },
        ]}
      />,
    ),
  )
  expect(host.textContent).toContain('−4')
  expect(host.textContent).toContain('+8')
  expect(host.textContent).not.toContain('900')
})
