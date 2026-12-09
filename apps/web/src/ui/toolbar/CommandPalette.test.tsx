// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { CommandPalette } from './CommandPalette'
import { t } from '../../i18n'
import type { DesktopBridge } from '../../shared/desktop'

// The desktop bridge is only present in the Electron build; each test sets the one it needs.
const desktopBridge = vi.hoisted(() => ({ current: null as unknown }))
vi.mock('../../shared/desktop', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../shared/desktop')>()
  return { ...actual, getDesktop: () => desktopBridge.current as DesktopBridge | null }
})

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

function mount() {
  const map = document.createElement('div')
  map.className = 'map2d-world'
  map.tabIndex = 0
  const host = document.createElement('div')
  document.body.append(map, host)
  root = createRoot(host)
  act(() => root?.render(<CommandPalette />))
  return map
}

const key = (init: KeyboardEventInit) =>
  act(() => void document.dispatchEvent(new KeyboardEvent('keydown', init)))

describe('CommandPalette while an IME composes', () => {
  it('an Enter or Escape that ends a composed word leaves the palette and its command alone', () => {
    mount()
    key({ key: 'k', ctrlKey: true })
    key({ key: 'Enter', isComposing: true })
    expect(document.querySelector('.cmd-input')).not.toBeNull()
    key({ key: 'Escape', isComposing: true })
    expect(document.querySelector('.cmd-input')).not.toBeNull()
  })
})

describe('CommandPalette focus', () => {
  it('returns focus to the map when it closes, so the map keys keep working', () => {
    const map = mount()
    map.focus()
    key({ key: 'k', ctrlKey: true })
    expect(document.activeElement).toBe(document.querySelector('.cmd-input'))
    key({ key: 'Escape' })
    expect(document.querySelector('.cmd-input')).toBeNull()
    expect(document.activeElement).toBe(map)
  })

  it('falls back to the map when nothing had focus', () => {
    const map = mount()
    key({ key: 'k', metaKey: true })
    key({ key: 'Escape' })
    expect(document.activeElement).toBe(map)
  })

  it('after a command, gives focus back to the map unless the command opened a dialog', async () => {
    const map = mount()
    map.focus()
    key({ key: 'k', ctrlKey: true })
    key({ key: 'Enter' })
    await act(() => new Promise((resolve) => setTimeout(resolve, 40)))
    expect(document.activeElement).toBe(map)

    map.blur()
    key({ key: 'k', ctrlKey: true })
    const dialog = document.createElement('div')
    dialog.setAttribute('role', 'dialog')
    document.body.append(dialog)
    key({ key: 'Enter' })
    await act(() => new Promise((resolve) => setTimeout(resolve, 40)))
    expect(document.activeElement).not.toBe(map)
  })

  it('leaves focus alone when something else took it', () => {
    const map = mount()
    const other = document.createElement('button')
    document.body.append(other)
    key({ key: 'k', ctrlKey: true })
    other.focus()
    key({ key: 'Escape' })
    expect(document.activeElement).toBe(other)
    expect(document.activeElement).not.toBe(map)
  })
})

describe('CommandPalette for screen readers', () => {
  it('is a named dialog whose input points at the highlighted command', () => {
    mount()
    key({ key: 'k', ctrlKey: true })
    const dialog = document.querySelector('.cmd-panel')!
    expect(dialog.getAttribute('role')).toBe('dialog')
    expect(dialog.getAttribute('aria-label')).toBe(t('dock.palette.aria'))
    const input = document.querySelector<HTMLInputElement>('.cmd-input')!
    const options = [...document.querySelectorAll<HTMLElement>('[role="option"]')]
    expect(options.length).toBeGreaterThan(1)
    expect(input.getAttribute('aria-activedescendant')).toBe(options[0]!.id)
    expect(options[0]!.getAttribute('aria-selected')).toBe('true')
    key({ key: 'ArrowDown' })
    expect(input.getAttribute('aria-activedescendant')).toBe(options[1]!.id)
    expect(options[1]!.getAttribute('aria-selected')).toBe('true')
    expect(options[0]!.getAttribute('aria-selected')).toBe('false')
  })
})

function commandRow(label: string): HTMLElement {
  const row = [...document.querySelectorAll<HTMLElement>('.cmd-row')].find((el) =>
    el.textContent?.includes(label),
  )
  if (!row) throw new Error(`no command row "${label}"`)
  return row
}

const flush = () => act(() => new Promise((resolve) => setTimeout(resolve, 0)))

function deferred<T>() {
  let resolve!: (value: T) => void
  let reject!: (reason: unknown) => void
  const promise = new Promise<T>((res, rej) => {
    resolve = res
    reject = rej
  })
  return { promise, resolve, reject }
}

describe('CommandPalette superseded commands', () => {
  it('ignores the result of a command the player closed the palette over', async () => {
    const logs = deferred<void>()
    desktopBridge.current = {
      app: {
        screenshot: vi.fn(async () => '/pictures/thb.png'),
        openLogs: vi.fn(() => logs.promise),
        openWorlds: vi.fn(async () => undefined),
      },
    }
    mount()
    key({ key: 'k', ctrlKey: true })
    act(() => commandRow(t('dock.commands.openLogs')).click())
    key({ key: 'Escape' })
    key({ key: 'k', ctrlKey: true })
    await act(async () => logs.resolve())
    await flush()

    expect(document.querySelector('.cmd-input')).not.toBeNull()
  })

  it('ignores a failure from a command a newer command has superseded', async () => {
    const worlds = deferred<void>()
    const logs = deferred<void>()
    desktopBridge.current = {
      app: {
        screenshot: vi.fn(async () => '/pictures/thb.png'),
        openLogs: vi.fn(() => logs.promise),
        openWorlds: vi.fn(() => worlds.promise),
      },
    }
    mount()
    key({ key: 'k', ctrlKey: true })
    act(() => commandRow(t('dock.commands.openWorlds')).click())
    act(() => commandRow(t('dock.commands.openLogs')).click())
    await act(async () => worlds.reject(new Error('stale folder error')))
    await flush()
    expect(document.querySelector('[role="alert"]')).toBeNull()

    await act(async () => logs.resolve())
    await flush()
    expect(document.querySelector('.cmd-input')).toBeNull()
  })
})

describe('CommandPalette desktop commands', () => {
  it('shows why a desktop command failed and stays open, instead of failing silently', async () => {
    desktopBridge.current = {
      app: {
        screenshot: vi.fn(async () => null),
        openLogs: vi.fn(async () => undefined),
        openWorlds: vi.fn(() => Promise.reject(new Error('the folder is on an unplugged drive'))),
      },
    }
    mount()
    key({ key: 'k', ctrlKey: true })
    act(() => commandRow(t('dock.commands.openWorlds')).click())
    await flush()

    expect(document.querySelector('.cmd-input')).not.toBeNull()
    expect(document.querySelector('[role="alert"]')?.textContent).toBe(
      t('settings.desktop.openWorldsFailed', { error: 'the folder is on an unplugged drive' }),
    )
  })

  it('reports a screenshot that came back empty as a failure', async () => {
    desktopBridge.current = {
      app: {
        screenshot: vi.fn(async () => null),
        openLogs: vi.fn(async () => undefined),
        openWorlds: vi.fn(async () => undefined),
      },
    }
    mount()
    key({ key: 'k', ctrlKey: true })
    act(() => commandRow(t('dock.commands.screenshot')).click())
    await flush()

    expect(document.querySelector('[role="alert"]')?.textContent).toBe(
      t('settings.desktop.screenshotFailed', { error: t('settings.desktop.captureFailed') }),
    )
  })

  it('closes after a desktop command succeeds', async () => {
    desktopBridge.current = {
      app: {
        screenshot: vi.fn(async () => '/pictures/thb.png'),
        openLogs: vi.fn(async () => undefined),
        openWorlds: vi.fn(async () => undefined),
      },
    }
    mount()
    key({ key: 'k', ctrlKey: true })
    act(() => commandRow(t('dock.commands.openLogs')).click())
    await flush()

    expect(document.querySelector('.cmd-input')).toBeNull()
  })

  afterEach(() => {
    desktopBridge.current = null
  })
})

describe('CommandPalette highlight', () => {
  it('scrolls the highlighted command into view as the arrows move it', () => {
    const scrolled: Element[] = []
    const spy = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(function (this: Element) {
      scrolled.push(this)
    })
    try {
      mount()
      key({ key: 'k', ctrlKey: true })
      key({ key: 'ArrowDown' })
      key({ key: 'ArrowDown' })
      const rows = [...document.querySelectorAll('.cmd-row')]
      expect(scrolled.at(-1)).toBe(rows[2])
      expect(rows[2]!.classList.contains('cmd-row-active')).toBe(true)
    } finally {
      spy.mockRestore()
    }
  })
})
