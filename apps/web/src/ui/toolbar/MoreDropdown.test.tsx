// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { saveMapPicture } from '../../shared/mapPicture'
import { SHARE_TOAST_EVENT } from '../../shared/shareToast'
import { useUIStore } from '../../state/store'
import { MoreDropdown } from './MoreDropdown'
import { worldActionForKey, type WorldActions, type WorldSave } from './world-actions'

vi.mock('../../shared/mapPicture', async (original) => ({
  ...(await original<typeof import('../../shared/mapPicture')>()),
  saveMapPicture: vi.fn(),
}))

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

let container: HTMLDivElement
let root: Root

const save = (over: Partial<WorldSave> = {}): WorldSave => ({
  onSave: vi.fn(),
  busy: false,
  error: false,
  retryable: false,
  ...over,
})
function render(worldActions?: WorldActions) {
  act(() => root.render(<MoreDropdown worldActions={worldActions} />))
}
const actions = () => [...container.querySelectorAll<HTMLButtonElement>('.more-dropdown-action')]
const item = (text: string) => actions().find((b) => b.textContent?.includes(text))

beforeEach(() => {
  container = document.createElement('div')
  document.body.appendChild(container)
  root = createRoot(container)
  useUIStore.setState({ showMore: true })
})
afterEach(() => {
  act(() => root.unmount())
  container.remove()
})

describe('the ⋯ menu', () => {
  it('opens the tool search and closes the menu', () => {
    const findTool = vi.fn()
    render({ findTool })
    act(() => item('Find a tool')!.click())
    expect(findTool).toHaveBeenCalledTimes(1)
    expect(useUIStore.getState().showMore).toBe(false)
  })

  it('saves, and shows how the save went in the item', () => {
    const world = save({ status: 'saved locally · Year 2, Spring · day 1' })
    render({ save: world })
    act(() => item('Save world')!.click())
    expect(world.onSave).toHaveBeenCalledTimes(1)
    expect(item('Save world')?.textContent).toContain('saved locally · Year 2, Spring · day 1')
  })

  it('says saving while a save runs, and blocks a second one', () => {
    render({ save: save({ busy: true, status: 'saving Year 1, Spring · day 1…' }) })
    const busy = item('Saving…')
    expect(busy?.disabled).toBe(true)
    expect(busy?.getAttribute('aria-busy')).toBe('true')
    expect(busy?.textContent).toContain('saving Year 1, Spring · day 1…')
  })

  it('offers a retry after a failed save that can be retried', () => {
    render({ save: save({ error: true, retryable: true, status: 'temporary storage failure' }) })
    const retry = item('↻ Retry save')
    expect(retry?.disabled).toBe(false)
    expect(retry?.classList.contains('error')).toBe(true)
    expect(retry?.textContent).toContain('temporary storage failure')
  })

  it('blocks saving after a failure that cannot be retried', () => {
    render({ save: save({ error: true, retryable: false, status: 'another tab owns this world' }) })
    expect(item('Save world')?.disabled).toBe(true)
  })

  it('leaves both out when the world has neither', () => {
    render()
    expect(actions()).toHaveLength(0)
    expect(container.querySelector('.more-dropdown')?.firstElementChild?.className).toBe(
      'more-dropdown-section',
    )
  })
})

describe('saving a picture of the map', () => {
  const click = async () => {
    render()
    const picture = [...container.querySelectorAll<HTMLButtonElement>('.lang-btn')].find((b) =>
      b.textContent?.includes('picture'),
    )
    await act(async () => picture!.click())
  }

  it('says so when it could not be saved, and nothing when it was', async () => {
    const failed = vi.fn()
    window.addEventListener(SHARE_TOAST_EVENT, failed)
    try {
      vi.mocked(saveMapPicture).mockResolvedValueOnce(true)
      await click()
      expect(failed).not.toHaveBeenCalled()
      vi.mocked(saveMapPicture).mockResolvedValueOnce(false)
      await click()
      vi.mocked(saveMapPicture).mockRejectedValueOnce(new Error('no canvas'))
      await click()
      expect(failed.mock.calls.map(([event]) => (event as CustomEvent).detail)).toEqual([
        { failed: 'picture' },
        { failed: 'picture' },
      ])
    } finally {
      window.removeEventListener(SHARE_TOAST_EVENT, failed)
    }
  })
})

describe('the find and save keys', () => {
  const field = document.createElement('input')
  it('saves on ⌘S or Ctrl+S, even from a field, but not ⌘⇧S', () => {
    expect(worldActionForKey({ key: 's', metaKey: true, target: null })).toBe('save')
    expect(worldActionForKey({ key: 's', ctrlKey: true, target: field })).toBe('save')
    expect(worldActionForKey({ key: 'S', metaKey: true, shiftKey: true, target: null })).toBeNull()
    expect(worldActionForKey({ key: 's', target: null })).toBeNull()
  })

  it('does nothing for a key an input method is composing', () => {
    expect(worldActionForKey({ key: '/', isComposing: true, target: null })).toBeNull()
    expect(worldActionForKey({ key: 's', metaKey: true, isComposing: true, target: null })).toBeNull()
    expect(worldActionForKey({ target: null })).toBeNull()
  })

  it('finds a tool on /, unless the player is typing', () => {
    expect(worldActionForKey({ key: '/', target: document.body })).toBe('find')
    expect(worldActionForKey({ key: '/', target: field })).toBeNull()
    expect(worldActionForKey({ key: '/', metaKey: true, target: null })).toBeNull()
  })
})

describe('the ⋯ menu and Escape', () => {
  it('an Escape from inside the menu gives focus back to the ⋯ button', () => {
    // The header's ⋯ button, with the attributes AppHeader gives it while the menu is open.
    const trigger = document.createElement('button')
    trigger.className = 'hdr-btn active'
    trigger.dataset.tour = 'more-btn'
    trigger.setAttribute('aria-expanded', 'true')
    document.body.append(trigger)
    try {
      render({ findTool: vi.fn(), save: save() })
      item('Find a tool')!.focus()
      act(() => {
        item('Find a tool')!.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
        )
      })
      expect(document.activeElement).toBe(trigger)
    } finally {
      trigger.remove()
    }
  })

  it('an Escape closes the menu and does not also disarm the held tool', () => {
    // The app's own Escape handler listens on the window and disarms the tool unless something took the key.
    const disarm = vi.fn()
    const app = (event: KeyboardEvent) => {
      if (!event.defaultPrevented) disarm()
    }
    window.addEventListener('keydown', app)
    try {
      render({ findTool: vi.fn(), save: save() })
      act(() => {
        document.body.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
        )
      })
      expect(useUIStore.getState().showMore).toBe(false)
      expect(disarm).not.toHaveBeenCalled()
    } finally {
      window.removeEventListener('keydown', app)
    }
  })
})

describe('the ⋯ menu and Stats for nerds', () => {
  const labels = () => [...container.querySelectorAll('.lang-btn')].map((b) => b.textContent?.trim() ?? '')
  const flags = () => useUIStore.getState().viewFlags

  afterEach(() => {
    useUIStore.setState({ nerdStats: false, viewFlags: { ...flags(), fps: false, hazard: false } })
  })

  it('keeps the debug overlays out of the menu by default', () => {
    useUIStore.setState({ nerdStats: false })
    render()
    expect(labels().some((l) => l.includes('perf'))).toBe(false)
    expect(labels().some((l) => l.includes('hazard'))).toBe(false)
    expect(labels().some((l) => l.includes('tribe'))).toBe(true)
    expect(container.textContent).not.toContain('for nerds')
  })

  it('shows them with Stats for nerds on', () => {
    useUIStore.setState({ nerdStats: true })
    render()
    expect(container.textContent).toContain('for nerds')
    for (const label of ['trails', 'fertility', 'hazard', 'history', 'perf']) {
      expect(labels().some((l) => l.includes(label))).toBe(true)
    }
  })

  it('still offers an overlay that is on, so it can be turned off', () => {
    useUIStore.setState({ nerdStats: false, viewFlags: { ...flags(), fps: true } })
    render()
    const perf = [...container.querySelectorAll<HTMLButtonElement>('.lang-btn')].find((b) =>
      b.textContent?.includes('perf'),
    )
    expect(perf?.getAttribute('aria-pressed')).toBe('true')
    act(() => perf!.click())
    expect(flags().fps).toBe(false)
  })
})
