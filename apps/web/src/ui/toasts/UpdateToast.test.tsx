// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, expect, it, vi } from 'vitest'
import { UpdateToast } from './UpdateToast'

vi.mock('../../shared/hooks/useVersionCheck', () => ({
  useVersionCheck: () => ({ newVersionAvailable: true }),
}))
vi.mock('../../simulation/worldSource', () => ({ reloadAppSafely: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

it('leaves focus on the map, so Space still pauses, and keeps its buttons in the tab order', () => {
  const map = document.createElement('div')
  map.tabIndex = 0
  const host = document.createElement('div')
  document.body.append(map, host)
  map.focus()
  root = createRoot(host)
  act(() => root?.render(<UpdateToast />))
  const refresh = host.querySelector<HTMLButtonElement>('.update-toast__cta')!
  expect(document.activeElement).toBe(map)
  expect(refresh.disabled).toBe(false)
  expect(refresh.tabIndex).toBe(0)
})
