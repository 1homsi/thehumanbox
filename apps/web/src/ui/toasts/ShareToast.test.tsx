// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, expect, it, vi } from 'vitest'
import { showShareFailure, showShareToast } from '../../shared/shareToast'
import { ShareToast } from './ShareToast'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

function mount() {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<ShareToast />))
  return host
}

it('says which picture could not be made, and goes when dismissed', () => {
  const host = mount()
  act(() => showShareFailure('share'))
  expect(host.querySelector('[role="alert"]')?.textContent).toContain('The world could not be shared')
  act(() => showShareFailure('picture'))
  expect(host.querySelector('[role="alert"]')?.textContent).toContain('The picture could not be saved')
  act(() => host.querySelector<HTMLButtonElement>('.desktop-toast-close')!.click())
  expect(host.querySelector('.share-toast')).toBeNull()
})

it('a copy after a failure replaces it', () => {
  const host = mount()
  act(() => showShareFailure('share'))
  act(() => showShareToast('My world'))
  expect(host.querySelector('[role="alert"]')).toBeNull()
  expect(host.querySelector('.share-toast-text')?.textContent).toBe('My world')
})

it('gives the same failure its full time again when it happens again', () => {
  vi.useFakeTimers()
  try {
    const host = mount()
    act(() => showShareFailure('picture'))
    act(() => vi.advanceTimersByTime(11_000))
    act(() => showShareFailure('picture'))
    act(() => vi.advanceTimersByTime(11_000))
    expect(host.querySelector('[role="alert"]')).not.toBeNull()
    act(() => vi.advanceTimersByTime(1_000))
    expect(host.querySelector('[role="alert"]')).toBeNull()
  } finally {
    vi.useRealTimers()
  }
})
