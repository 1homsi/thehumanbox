// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { SandboxToolbar } from './SandboxToolbar'
import { useWorldStore } from '../../state/worldStore'
import type { WorldState } from '../../shared/types'

// The phone's bar: one row, with the tools in a sheet it opens.
;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

type ToolbarProps = Parameters<typeof SandboxToolbar>[0]

let container: HTMLDivElement
let root: Root
let phone = true

function render(overrides: Partial<ToolbarProps> = {}) {
  const props: ToolbarProps = {
    armedToolId: null,
    brush: 2,
    onBrush: vi.fn(),
    onPick: vi.fn(),
    onClearArmed: vi.fn(),
    ...overrides,
  }
  act(() => root.render(<SandboxToolbar {...props} />))
  return props
}

const click = (el: Element | null) => {
  if (!el) throw new Error('missing element')
  act(() => (el as HTMLElement).click())
}
const bar = () => container.querySelector('.sandbox-bar')
const opener = () => container.querySelector<HTMLButtonElement>('.dock-thumb-open')
const tile = (label: string) => container.querySelector(`.dock-tile[aria-label="${label}"]`)

beforeEach(() => {
  phone = true
  vi.stubGlobal('matchMedia', (query: string) => ({
    matches: phone,
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }))
  Object.defineProperty(window, 'localStorage', {
    value: { getItem: () => null, setItem: () => {}, removeItem: () => {} },
    configurable: true,
  })
  useWorldStore.setState({ world: { grid: { width: 800, height: 400 } } as WorldState })
  container = document.createElement('div')
  document.body.appendChild(container)
  root = createRoot(container)
})

afterEach(() => {
  act(() => root.unmount())
  container.remove()
  vi.unstubAllGlobals()
})

describe('the world dock on a phone', () => {
  it('suggests speed once after the tutorial and identifies the people tools', () => {
    window.sessionStorage.setItem('thb-tutorial-handoff-v1', '1')
    render()
    expect(container.querySelector('.dock-hint')?.textContent).toContain('Try 4×')
    expect(
      container.querySelector('[aria-description*="follow"]')?.getAttribute('aria-description'),
    ).toContain('name · marry')
    render({ runtimeSpeed: 4 })
    render()
    expect(container.querySelector('.dock-hint')?.textContent).toBe('')
  })

  it('is a wide-screen bar without the sheet button when the screen is wide', () => {
    phone = false
    render()
    expect(opener()).toBeNull()
    expect(bar()?.classList.contains('phone')).toBe(false)
    expect(container.querySelector('.dock-row .time-control')).not.toBeNull()
  })

  it('starts closed, with the time control on the bar and every tool named', () => {
    render()
    expect(bar()?.classList.contains('sheet-open')).toBe(false)
    expect(opener()?.getAttribute('aria-expanded')).toBe('false')
    expect(opener()?.textContent).toContain('tools')
    expect(container.querySelector('.dock-thumb .time-control')).not.toBeNull()
    expect(container.querySelector('.dock-row .time-control')).toBeNull()
    expect(container.querySelectorAll('.time-control')).toHaveLength(1)
    expect(tile('gift food')?.querySelector('.dock-tile-name')?.textContent).toBe('gift food')
  })

  it('opens and closes from its button, and closes on Escape or a touch outside it', () => {
    render()
    click(opener())
    expect(bar()?.classList.contains('sheet-open')).toBe(true)
    expect(opener()?.getAttribute('aria-expanded')).toBe('true')
    click(opener())
    expect(bar()?.classList.contains('sheet-open')).toBe(false)

    click(opener())
    act(() => {
      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    })
    expect(bar()?.classList.contains('sheet-open')).toBe(false)

    click(opener())
    act(() => {
      container.querySelector('.dock-tab')?.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    })
    expect(bar()?.classList.contains('sheet-open')).toBe(true)
    act(() => {
      document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    })
    expect(bar()?.classList.contains('sheet-open')).toBe(false)
  })

  it('closes when a tool is picked up for the map', () => {
    const props = render()
    click(opener())
    click(tile('gift food'))
    expect(props.onPick).toHaveBeenCalledTimes(1)
    expect(bar()?.classList.contains('sheet-open')).toBe(false)
  })

  it('names the held tool on the bar and puts it down from there', () => {
    const props = render({ armedToolId: 'gift_food' })
    expect(opener()?.textContent).toContain('gift food')
    expect(opener()?.textContent).toContain('tap the map')
    click(container.querySelector('.dock-thumb-drop'))
    expect(props.onClearArmed).toHaveBeenCalledTimes(1)
  })
})
