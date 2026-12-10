// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'

const reloadAppSafely = vi.fn(() => true)
vi.mock('../simulation/worldSource', () => ({ reloadAppSafely: () => reloadAppSafely() }))

const { loadLocale } = await import('../i18n')
const { WorldCrashedNotice } = await import('./WorldCrashedNotice')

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

function render(detail?: string): HTMLElement {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<WorldCrashedNotice detail={detail} />))
  return document.body
}

function Page({ crashed }: { crashed: boolean }) {
  return (
    <>
      <button id="behind">behind</button>
      {crashed && <WorldCrashedNotice />}
    </>
  )
}

describe('the world crashed notice', () => {
  it('blocks the map, keeps the panic for bug reports and reloads on click', () => {
    const host = render('the simulation crashed: panicked at tick.rs:10:5')
    expect(host.querySelector('[role="alertdialog"]')).not.toBeNull()
    expect(host.textContent).toContain('The world stopped')
    expect(host.textContent).toContain('panicked at tick.rs:10:5')
    act(() => host.querySelector('button')?.click())
    expect(reloadAppSafely).toHaveBeenCalledOnce()
  })

  it('names itself from its title and body', () => {
    const page = render()
    const dialog = page.querySelector('[role="alertdialog"]')!
    expect(document.getElementById(dialog.getAttribute('aria-labelledby')!)?.textContent).toBe(
      'The world stopped',
    )
    expect(dialog.getAttribute('aria-describedby')).toBeTruthy()
  })

  it('keeps keyboard focus inside the notice and gives it back if the notice goes away', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<Page crashed={false} />))
    const behind = host.querySelector<HTMLButtonElement>('#behind')!
    act(() => behind.focus())
    act(() => root?.render(<Page crashed />))
    const reload = document.querySelector<HTMLButtonElement>('[role="alertdialog"] button')!
    expect(document.activeElement).toBe(reload)

    const tab = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    act(() => reload.dispatchEvent(tab))
    expect(tab.defaultPrevented).toBe(true)
    expect(document.activeElement).toBe(reload)

    act(() => root?.render(<Page crashed={false} />))
    await act(() => new Promise((r) => setTimeout(r, 0)))
    expect(document.activeElement).toBe(behind)
  })
})
