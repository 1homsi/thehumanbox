// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'

const reloadAppSafely = vi.fn(() => true)
vi.mock('../simulation/worldSource', () => ({ reloadAppSafely: () => reloadAppSafely() }))

const { loadLocale } = await import('../i18n')
const { StartupScreen } = await import('./StartupScreen')

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  reloadAppSafely.mockClear()
  await loadLocale('en')
})

function render(props: Parameters<typeof StartupScreen>[0]): HTMLElement {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<StartupScreen {...props} />))
  return host
}

describe('the startup screen', () => {
  it('keeps the worker error for bug reports and retries on click', () => {
    const host = render({ failed: true, desktop: false, detail: 'wasm init failed: out of memory' })
    expect(host.querySelector('.waiting-detail')?.textContent).toBe('wasm init failed: out of memory')
    expect(host.querySelector('.waiting-spinner')).toBeNull()
    act(() => host.querySelector('button')?.click())
    expect(reloadAppSafely).toHaveBeenCalledOnce()
  })
})
