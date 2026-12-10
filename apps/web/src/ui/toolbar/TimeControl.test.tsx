// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { speedTools } from './dock-tabs'
import { TimeControl } from './TimeControl'
import { formatSpeed } from '../../simulation/speedSteps'
import { useWorldStore } from '../../state/worldStore'
import type { WorldState } from '../../shared/types'

;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

let container: HTMLDivElement
let root: Root

function render(props: Partial<Parameters<typeof TimeControl>[0]> = {}) {
  const all = { paused: false, speed: 1, onPick: vi.fn(), ...props }
  act(() => root.render(<TimeControl {...all} />))
  return all
}
const q = (selector: string) => container.querySelector<HTMLElement>(selector)
const click = (el: Element | null) => {
  if (!el) throw new Error('missing element')
  act(() => (el as HTMLElement).click())
}
const key = (k: string) =>
  act(() => {
    window.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true }))
  })

beforeEach(() => {
  container = document.createElement('div')
  document.body.appendChild(container)
  root = createRoot(container)
})
afterEach(() => {
  act(() => root.unmount())
  container.remove()
  useWorldStore.setState({ world: null })
  vi.restoreAllMocks()
})

describe('the time control', () => {
  it('pauses and resumes', () => {
    const props = render()
    click(q('[aria-label="Pause simulation"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ time: { control: 'pause' } }))
    render({ ...props, paused: true })
    click(q('[aria-label="Resume simulation"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ time: { control: 'resume' } }))
  })

  it('steps one speed faster or slower from the speed the world runs at', () => {
    const props = render({ speed: 1 })
    expect(q('.time-speed-value')?.textContent).toBe('1×')
    click(q('[aria-label="faster"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 2 } }),
    )
    click(q('[aria-label="slower"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 0.5 } }),
    )
  })

  it('stops stepping at either end', () => {
    render({ speed: 0.25 })
    expect(q('[aria-label="slower"]')?.hasAttribute('disabled')).toBe(true)
    render({ speed: 5000 })
    expect(q('[aria-label="faster"]')?.hasAttribute('disabled')).toBe(true)
  })

  it('steps with the , and . keys', () => {
    const props = render({ speed: 2 })
    key('.')
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 5 } }),
    )
    key(',')
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 1 } }),
    )
  })

  it('opens the list of every speed from the value, picks one, and closes', () => {
    const props = render({ speed: 10 })
    expect(q('.time-speed-list')).toBeNull()
    click(q('.time-speed-value'))
    const items = [...container.querySelectorAll('.time-speed-list button')]
    expect(items.map((b) => b.getAttribute('aria-label'))).toEqual(
      speedTools().map((t) => `Speed ${formatSpeed(t.time?.mult ?? 1)}`),
    )
    expect(q('[aria-label="Speed 10×"]')?.getAttribute('aria-checked')).toBe('true')
    click(q('[aria-label="Speed 5000×"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(speedTools().find((t) => t.id === 'fast5000'))
    expect(q('.time-speed-list')).toBeNull()
  })

  it('moves through the speed list with the arrow keys and hands focus back on Escape', () => {
    render({ speed: 10 })
    click(q('.time-speed-value'))
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Speed 10×')
    const press = (k: string) =>
      act(() => {
        document.activeElement!.dispatchEvent(
          new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }),
        )
      })
    const labels = speedTools().map((tool) => `Speed ${formatSpeed(tool.time?.mult ?? 1)}`)
    const at = labels.indexOf('Speed 10×')
    press('ArrowDown')
    expect(document.activeElement?.getAttribute('aria-label')).toBe(labels[at + 1])
    press('ArrowUp')
    press('ArrowUp')
    expect(document.activeElement?.getAttribute('aria-label')).toBe(labels[at - 1])
    press('End')
    expect(document.activeElement?.getAttribute('aria-label')).toBe(labels[labels.length - 1])
    press('ArrowDown')
    expect(document.activeElement?.getAttribute('aria-label')).toBe(labels[0])
    press('Escape')
    expect(q('.time-speed-list')).toBeNull()
    expect(document.activeElement).toBe(q('.time-speed-value'))
  })

  it('an Escape that closes the speed list does not also disarm the held tool', () => {
    // The app's own Escape handler listens on the window and disarms the tool unless something took the key.
    const disarm = vi.fn()
    const app = (event: KeyboardEvent) => {
      if (!event.defaultPrevented) disarm()
    }
    window.addEventListener('keydown', app)
    try {
      render()
      click(q('.time-speed-value'))
      act(() => {
        document.body.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
        )
      })
      expect(q('.time-speed-list')).toBeNull()
      expect(disarm).not.toHaveBeenCalled()
    } finally {
      window.removeEventListener('keydown', app)
    }
  })

  it('closes the list on Escape and on a click elsewhere', () => {
    render()
    click(q('.time-speed-value'))
    act(() => {
      document.body.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
      )
    })
    expect(q('.time-speed-list')).toBeNull()
    click(q('.time-speed-value'))
    act(() => {
      document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    })
    expect(q('.time-speed-list')).toBeNull()
  })
})

describe('the lagging mark', () => {
  // The clock is stubbed from before the first render, whose sample starts the measurement.
  const runTicks = (samples: [number, number][]) => {
    const now = vi.mocked(performance.now)
    for (const [ms, tick] of samples) {
      now.mockReturnValue(ms)
      act(() => useWorldStore.setState({ world: { tick } as WorldState }))
    }
  }

  beforeEach(() => {
    vi.spyOn(performance, 'now').mockReturnValue(0)
  })

  it('marks the speed when this computer falls well behind it', () => {
    render({ speed: 40 })
    // 50 ticks a second is 6× at the 120 ms base tick, far short of 40×.
    runTicks([
      [0, 0],
      [1000, 50],
      [2000, 100],
    ])
    expect(q('.time-control')?.classList.contains('lagging')).toBe(true)
    // The speed it really reaches shows under the one asked for.
    expect(q('.time-actual')?.textContent).toBe('≈6×')
  })

  it('says so at low speeds too, not only past 10×', () => {
    render({ speed: 5 })
    // 25 ticks a second is 3× at the 120 ms base tick, short of 5×.
    runTicks([
      [0, 0],
      [1000, 25],
      [2000, 50],
    ])
    expect(q('.time-actual')?.textContent).toBe('≈3×')
  })

  it('does not call a speed just picked lagging, from frames run at the old speed', () => {
    render({ speed: 2 })
    runTicks([
      [0, 0],
      [1000, 17],
      [2000, 34],
      [3000, 50],
    ])
    expect(q('.time-control')?.classList.contains('lagging')).toBe(false)
    render({ speed: 4 })
    runTicks([
      [3500, 67],
      [4000, 84],
    ])
    expect(q('.time-control')?.classList.contains('lagging')).toBe(false)
    expect(q('[aria-label="faster"]')?.getAttribute('aria-disabled')).toBeNull()
  })

  it('does not carry a lag from before a pause into the run after it', () => {
    render({ speed: 40 })
    runTicks([
      [0, 0],
      [1000, 50],
      [2000, 100],
    ])
    expect(q('.time-actual')).not.toBeNull()

    render({ speed: 40, paused: true })
    render({ speed: 40, paused: false })
    // No new ticks yet: the run has not been measured, so there is nothing to say about it.
    expect(q('.time-actual')).toBeNull()
  })

  it('keeps measuring through frames that arrive before React gets to its scheduled renders', async () => {
    const props = render({ speed: 40 })
    const now = vi.mocked(performance.now)
    const env = globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
    env.IS_REACT_ACT_ENVIRONMENT = false
    let tick = 0
    try {
      for (let frame = 1; frame <= 120; frame++) {
        now.mockReturnValue(frame * 500)
        tick += 20 + (frame % 7)
        useWorldStore.setState({ world: { tick } as WorldState })
        await Promise.resolve()
        await Promise.resolve()
      }
    } finally {
      env.IS_REACT_ACT_ENVIRONMENT = true
    }
    await act(async () => {})
    expect(q('.time-actual')?.textContent).toMatch(/^≈\d/)
    expect(q('.time-control')?.classList.contains('lagging')).toBe(true)
    expect(useWorldStore.getState().world?.tick).toBe(tick)
    click(q('[aria-label="Pause simulation"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ time: { control: 'pause' } }))
    render({ ...props, paused: true })
    expect(q('[aria-label="Resume simulation"]')).not.toBeNull()
    expect(q('.time-actual')).toBeNull()
  })

  it('holds faster back while the world is behind, and flashes the real speed instead', () => {
    const props = render({ speed: 40 })
    runTicks([
      [0, 0],
      [1000, 50],
      [2000, 100],
    ])
    const faster = q('[aria-label="faster"]')
    expect(faster?.classList.contains('maxed')).toBe(true)
    expect(faster?.getAttribute('aria-disabled')).toBe('true')
    expect(faster?.classList.contains('ph-no-rageclick')).toBe(false)
    // Left enabled, so the tip saying why still shows on hover and focus.
    expect(faster?.hasAttribute('disabled')).toBe(false)
    vi.mocked(props.onPick).mockClear()
    click(faster)
    key('.')
    expect(props.onPick).not.toHaveBeenCalled()
    expect(q('.time-actual')?.classList.contains('nudged')).toBe(true)
    // Slower and the speed list still work.
    click(q('[aria-label="slower"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 20 } }),
    )
    click(q('.time-speed-value'))
    click(q('[aria-label="Speed 5000×"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(speedTools().find((t) => t.id === 'fast5000'))
  })

  it('says in words that the world is at this computer’s top speed when faster is pressed anyway', () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    try {
      render({ speed: 2 })
      runTicks([
        [0, 0],
        [1000, 8],
        [2000, 16],
      ])
      expect(q('.time-maxed-note')).toBeNull()
      click(q('[aria-label="faster"]'))
      const note = 'Running as fast as this computer allows (about 0.96×). Faster will not speed it up.'
      expect(q('.time-maxed-note')?.textContent).toBe(note)
      expect(q('[role="status"]')?.textContent).toBe(note)
      act(() => vi.advanceTimersByTime(5000))
      expect(q('.time-maxed-note')).toBeNull()
      expect(q('[role="status"]')?.textContent).toMatch(/^Asked for 2×/)
    } finally {
      vi.useRealTimers()
    }
  })

  it('lets faster step again once the world keeps up', () => {
    const props = render({ speed: 40 })
    runTicks([
      [0, 0],
      [1000, 333],
      [2000, 667],
    ])
    const faster = q('[aria-label="faster"]')
    expect(faster?.classList.contains('maxed')).toBe(false)
    expect(faster?.hasAttribute('aria-disabled')).toBe(false)
    expect(faster?.classList.contains('ph-no-rageclick')).toBe(true)
    click(faster)
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ time: { control: 'speed', mult: 50 } }),
    )
  })

  it('stays quiet while the world keeps up', () => {
    render({ speed: 40 })
    // 333 ticks a second is 40×.
    runTicks([
      [0, 0],
      [1000, 333],
      [2000, 667],
    ])
    expect(q('.time-actual')).toBeNull()
  })
})

describe('speed labels', () => {
  it('writes halves and quarters as fractions', () => {
    expect(formatSpeed(0.5)).toBe('½×')
    expect(formatSpeed(0.25)).toBe('¼×')
    expect(formatSpeed(1)).toBe('1×')
    expect(formatSpeed(5000)).toBe('5000×')
  })
})
