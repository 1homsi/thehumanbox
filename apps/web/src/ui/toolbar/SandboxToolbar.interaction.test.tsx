// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { SANDBOX_CATEGORIES, type SandboxTool } from '../../simulation/sandbox'
import { DOCK_TABS, groupLabel, groupsFor, NEW_TOOL_IDS } from './dock-tabs'
import { SandboxToolbar } from './SandboxToolbar'
import { useWorldStore } from '../../state/worldStore'
import { useOpeningGuide } from '../../state/opening-guide'
import { DOCK_TAB_STORAGE_KEY } from '../../shared/empty-world'
import type { WorldState } from '../../shared/types'

// Every button in the world dock, clicked through the real component.
;(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true

type ToolbarProps = Parameters<typeof SandboxToolbar>[0]

let container: HTMLDivElement
let root: Root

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
const tab = (id: string) =>
  container.querySelector(`.dock-tab:nth-child(${DOCK_TABS.findIndex((t) => t.id === id) + 1})`)
const tile = (label: string) => container.querySelector(`.dock-tile[aria-label="${label}"]`)
const chip = (label: string) =>
  [...container.querySelectorAll<HTMLElement>('.dock-group-chip')].find((c) => c.textContent === label) ??
  null
const key = (k: string, init: KeyboardEventInit = {}) =>
  act(() => {
    window.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, ...init }))
  })

// Recent Node versions shadow happy-dom's storage, so give the dock a
// plain in-memory one to remember its tab in.
function memoryStorage(): Storage {
  const data = new Map<string, string>()
  return {
    get length() {
      return data.size
    },
    clear: () => data.clear(),
    getItem: (key) => data.get(key) ?? null,
    key: (i) => [...data.keys()][i] ?? null,
    removeItem: (key) => void data.delete(key),
    setItem: (key, value) => void data.set(key, String(value)),
  }
}

beforeEach(() => {
  Object.defineProperty(window, 'localStorage', { value: memoryStorage(), configurable: true })
  useWorldStore.setState({ world: { grid: { width: 800, height: 400 } } as WorldState })
  container = document.createElement('div')
  document.body.appendChild(container)
  root = createRoot(container)
})

afterEach(() => {
  act(() => root.unmount())
  container.remove()
  useWorldStore.setState({ world: null })
  useOpeningGuide.setState({ beat: null, suggested: null })
  vi.restoreAllMocks()
})

// Every test renders the dock, whose first tab (life, with every animal) builds many sprites in
// happy-dom; the default 5 s budget is too little on a loaded machine.
describe('world dock buttons', { timeout: 20_000 }, () => {
  // One test per tab, so each tab's clicks get their own time budget. Clicking every tab in
  // one test took about 5 s, which timed out whenever the full suite ran in parallel. Most of
  // a tab's time is the first render (happy-dom building every sprite's rects), so the budget
  // is explicit: the default 5 s is too little on a loaded machine.
  for (const dockTab of DOCK_TABS) {
    it(`shows the ${dockTab.id} tab's tools and picks each one when clicked`, () => {
      const props = render()
      click(tab(dockTab.id))
      expect(tab(dockTab.id)?.getAttribute('aria-pressed')).toBe('true')
      const groups = groupsFor(dockTab.id)
      // A tab with one group needs no chips; its tools are on the row straight away.
      expect(container.querySelectorAll('.dock-group-chip')).toHaveLength(
        groups.length > 1 ? groups.length : 0,
      )
      const tools = groups.flatMap((group) => group.tools)
      for (const group of groups) {
        if (groups.length > 1) click(chip(groupLabel(group)))
        expect(container.querySelectorAll('.dock-tools .dock-tile')).toHaveLength(group.tools.length)
        for (const tool of group.tools) {
          click(tile(tool.label))
          // The dice roll their own event when picked, so they are checked by id.
          if (tool.id === 'dice')
            expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ id: 'dice' }))
          else expect(props.onPick).toHaveBeenLastCalledWith(tool)
        }
      }
      expect(props.onPick).toHaveBeenCalledTimes(tools.length)
    }, 20_000)
  }

  it('rolls events using the loaded world dimensions', () => {
    const props = render()
    click(tab('nature'))
    click(chip('sky'))
    vi.spyOn(Math, 'random').mockReturnValue(0.99).mockReturnValueOnce(0.2)
    click(tile('dice'))
    expect(props.onPick).toHaveBeenLastCalledWith(
      expect.objectContaining({ fire: expect.objectContaining({ x: 792, y: 396 }) }),
    )
  })

  it('waits for a world before rolling a random event', () => {
    useWorldStore.setState({ world: null })
    const props = render()
    click(tab('nature'))
    click(chip('sky'))
    click(tile('dice'))
    expect(props.onPick).not.toHaveBeenCalled()
  })

  it('remembers the chosen tab', () => {
    render()
    click(tab('resources'))
    expect(window.localStorage.getItem('thb-sandbox-category')).toBe('resources')
    act(() => root.unmount())
    root = createRoot(container)
    render()
    expect(tab('resources')?.getAttribute('aria-pressed')).toBe('true')
  })

  it('opens a category on its first group and switches groups with the chips', () => {
    render()
    expect(chip('people')?.getAttribute('aria-pressed')).toBe('true')
    expect(tile('wolf')).toBeNull()
    click(chip('animals'))
    expect(chip('animals')?.getAttribute('aria-pressed')).toBe('true')
    expect(chip('people')?.getAttribute('aria-pressed')).toBe('false')
    expect(tile('wolf')).not.toBeNull()
    expect(tile('person')).toBeNull()
  })

  it('remembers the last group of each category, across categories and reloads', () => {
    render()
    click(chip('animals'))
    click(tab('nature'))
    click(chip('sky'))
    click(tab('life'))
    expect(chip('animals')?.getAttribute('aria-pressed')).toBe('true')
    click(tab('nature'))
    expect(chip('sky')?.getAttribute('aria-pressed')).toBe('true')
    act(() => root.unmount())
    root = createRoot(container)
    render()
    expect(tab('nature')?.getAttribute('aria-pressed')).toBe('true')
    expect(chip('sky')?.getAttribute('aria-pressed')).toBe('true')
    click(tab('life'))
    expect(chip('animals')?.getAttribute('aria-pressed')).toBe('true')
  })

  it('falls back to the first group when the remembered one is gone', () => {
    window.localStorage.setItem('thb-sandbox-groups', JSON.stringify({ life: 'retired-group' }))
    render()
    expect(chip('people')?.getAttribute('aria-pressed')).toBe('true')
  })

  it('names the held tool above the bar', () => {
    render({ armedToolId: 'wolf', armedToolLabel: 'wolf' })
    expect(container.querySelector('.dock-held')?.textContent).toBe('wolf · click the map')
    render({ armedToolId: null })
    expect(container.querySelector('.dock-held')).toBeNull()
  })

  it('gives the hotkeys to the first ten tools on the row', () => {
    const props = render()
    click(chip('animals'))
    const animals = groupsFor('life').find((g) => g.id === 'animals')!.tools
    expect(tile(animals[0].label)?.getAttribute('aria-keyshortcuts')).toBe('Q')
    key('e')
    expect(props.onPick).toHaveBeenLastCalledWith(animals[1])
  })

  it('marks a group that holds a tool added since the player last saw the dock, until it is opened', () => {
    // A returning player has seen every tool except the owl.
    window.localStorage.setItem(
      'thb-seen-new-tools',
      JSON.stringify(NEW_TOOL_IDS.filter((id) => id !== 'owl')),
    )
    render()
    const birds = chip('birds')
    expect(birds?.querySelector('.dock-new')).not.toBeNull()
    click(birds)
    expect(chip('birds')?.querySelector('.dock-new')).toBeNull()
  })

  it('shows no new marks to a first-time player, for whom nothing is new', () => {
    render()
    expect(container.querySelectorAll('.dock-new')).toHaveLength(0)
  })

  it('puts an armed tool away when its tile is clicked again', () => {
    const person = SANDBOX_CATEGORIES.flatMap((c) => c.tools).find((t) => t.id === 'spawn1') as SandboxTool
    const props = render({ armedToolId: 'spawn1', armedToolLabel: 'person' })
    expect(tile('person')?.getAttribute('aria-pressed')).toBe('true')
    expect(tab('life')?.classList.contains('engaged')).toBe(true)
    click(tile('person'))
    expect(props.onClearArmed).toHaveBeenCalledTimes(1)
    expect(props.onPick).not.toHaveBeenCalledWith(person)
  })

  it('marks active map layers on their tiles and tab', () => {
    render({ activeOverlay: 'density', activeViewFlags: { territory: true } })
    click(tab('world'))
    expect(chip('maps')?.classList.contains('engaged')).toBe(true)
    click(chip('maps'))
    expect(tile('borders')?.getAttribute('aria-pressed')).toBe('true')
    expect(tile('people')?.getAttribute('aria-pressed')).toBe('true')
    expect(tile('towns')?.getAttribute('aria-pressed')).toBe('false')
    expect(tab('world')?.classList.contains('engaged')).toBe(true)
  })

  it('steps the brush from size to size, and greys out each button at its end', () => {
    const props = render({ armedToolId: 'fire', brush: 0 })
    click(container.querySelector('[aria-label="Larger brush"]'))
    expect(props.onBrush).toHaveBeenLastCalledWith(1)
    expect(container.querySelector<HTMLButtonElement>('[aria-label="Smaller brush"]')!.disabled).toBe(true)
    render({ ...props, brush: 4 })
    click(container.querySelector('[aria-label="Larger brush"]'))
    expect(props.onBrush).toHaveBeenLastCalledWith(7)
    click(container.querySelector('[aria-label="Smaller brush"]'))
    expect(props.onBrush).toHaveBeenLastCalledWith(2)
    render({ ...props, brush: 11 })
    click(container.querySelector('[aria-label="Larger brush"]'))
    expect(props.onBrush).toHaveBeenLastCalledWith(15)
    render({ ...props, brush: 63 })
    expect(container.querySelector<HTMLButtonElement>('[aria-label="Larger brush"]')!.disabled).toBe(true)
  })

  it('swaps the six brush discs for the region-sized rings, and back', () => {
    const props = render({ armedToolId: 'fire', brush: 2 })
    const steps = () => [...container.querySelectorAll('.dock-size .dock-size-step:not(.dock-size-more)')]
    expect(steps().map((b) => b.getAttribute('aria-label'))).toEqual([
      'Brush size 1',
      'Brush size 2',
      'Brush size 3',
      'Brush size 5',
      'Brush size 8',
      'Brush size 12',
    ])
    click(container.querySelector('[aria-label="Region-sized brushes, 16 to 64 tiles"]'))
    expect(steps().map((b) => b.getAttribute('aria-label'))).toEqual([
      'Brush size 16',
      'Brush size 24',
      'Brush size 32',
      'Brush size 48',
      'Brush size 64',
    ])
    click(steps()[4])
    expect(props.onBrush).toHaveBeenLastCalledWith(63)
    render({ ...props, brush: 47 })
    expect(container.querySelector('.dock-size-step.active')?.getAttribute('aria-label')).toBe(
      'Brush size 48',
    )
    click(container.querySelector('[aria-label="Back to the regular brushes"]'))
    expect(steps()).toHaveLength(6)
  })

  it('shows a count instead of the brush for the tribe tool, and sends the count picked', () => {
    const onCount = vi.fn()
    render({ armedToolId: 'spawn5', brush: 2, count: 5, onCount })
    expect(container.querySelector('.dock-count-value')?.textContent).toBe('5')
    expect(container.querySelector('.dock-count-value')?.getAttribute('title')).toBe(
      'Start the tribe with 5 people',
    )
    click(container.querySelector('[aria-label="Start the tribe with 20 people"]'))
    expect(onCount).toHaveBeenLastCalledWith(20)
    click(container.querySelector('[aria-label="One more"]'))
    expect(onCount).toHaveBeenLastCalledWith(6)
    render({ armedToolId: 'spawn5', brush: 2, count: 50, onCount })
    expect(container.querySelector<HTMLButtonElement>('[aria-label="One more"]')!.disabled).toBe(true)
    render({ armedToolId: 'deer', brush: 2, count: 1, onCount })
    expect(container.querySelector('.dock-count-value')?.getAttribute('title')).toBe('Bring 1 animal')
    expect(container.querySelector('[aria-label="Bring 20 animals"]')).toBeNull()
  })

  it('on touch, names a tool that acts at once on the first tap and starts it on the second', () => {
    const props = render({ armedToolId: null })
    click(tab('deadly'))
    const storm = container.querySelector<HTMLElement>('.dock-tile[data-tool="storm"]')!
    const tap = () =>
      act(() => {
        storm.dispatchEvent(new PointerEvent('pointerdown', { pointerType: 'touch', bubbles: true }))
        storm.click()
      })
    tap()
    expect(props.onPick).not.toHaveBeenCalled()
    expect(document.querySelector('.dock-tile-confirm')?.textContent).toContain('storm')
    tap()
    expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ id: 'storm' }))
  })

  it('with a mouse, a tool that acts at once still starts on one click', () => {
    const props = render({ armedToolId: null })
    click(tab('deadly'))
    click(container.querySelector('.dock-tile[data-tool="storm"]'))
    expect(props.onPick).toHaveBeenLastCalledWith(expect.objectContaining({ id: 'storm' }))
  })

  it('hides brush controls when no tool is armed', () => {
    render()
    expect(container.querySelector('.dock-size')?.getAttribute('aria-hidden')).toBe('true')
  })

  it('has no save or search buttons of its own, now that both are in the ⋯ menu', () => {
    render()
    expect(container.querySelector('[aria-label="save world"]')).toBeNull()
    expect(container.querySelector('[aria-label="Search all world tools"]')).toBeNull()
  })

  it('shows tool status messages in the hint line', () => {
    render({ status: 'smite · no one there' })
    expect(container.querySelector('.dock-hint')?.textContent).toContain('smite · no one there')
  })

  it('stays on screen but out of reach before the opening reaches its powers, then lights up', () => {
    useOpeningGuide.setState({ beat: 'meet' })
    const props = render()
    const bar = container.querySelector<HTMLElement>('.sandbox-bar')!
    expect(bar.inert).toBe(true)
    expect(bar.getAttribute('aria-disabled')).toBe('true')
    key('q')
    expect(props.onPick).not.toHaveBeenCalled()

    act(() => useOpeningGuide.setState({ beat: 'powers' }))
    expect(bar.inert).toBe(false)
    expect(bar.hasAttribute('aria-disabled')).toBe(false)
    key('q')
    expect(props.onPick).toHaveBeenCalled()
  })

  it('opens the group of the tool the opening suggests and lets it glow while the rest steps back', () => {
    render()
    // The player last chose the animals in the life tab, then went on to nature.
    const animals = groupsFor('life').find((g) => g.id === 'animals')!
    click(chip(groupLabel(animals)))
    click(tab('nature'))
    const savedGroups = window.localStorage.getItem('thb-sandbox-groups')
    expect(savedGroups).toContain('"life":"animals"')
    expect(container.querySelector('.dock-tile[data-tool="gift_food"]')).toBeNull()

    act(() => useOpeningGuide.setState({ beat: 'powers', suggested: 'gift_food' }))
    const food = container.querySelector('.dock-tile[data-tool="gift_food"]')
    expect(food?.classList.contains('suggested')).toBe(true)
    expect(container.querySelectorAll('.dock-tile.suggested')).toHaveLength(1)
    expect(container.querySelector('.sandbox-bar')?.classList.contains('suggesting')).toBe(true)
    // The tab the player last chose is still the one remembered.
    expect(window.localStorage.getItem(DOCK_TAB_STORAGE_KEY)).toBe('nature')

    // Nor the group: what the player chose is still what they come back to.
    expect(window.localStorage.getItem('thb-sandbox-groups')).toBe(savedGroups)

    act(() => useOpeningGuide.setState({ suggested: null }))
    expect(container.querySelector('.dock-tile.suggested')).toBeNull()
    expect(container.querySelector('.sandbox-bar')?.classList.contains('suggesting')).toBe(false)
    // The row stays on the tool until the player moves the bar themselves.
    expect(container.querySelector('.dock-tile[data-tool="gift_food"]')).not.toBeNull()
    click(tab('nature'))
    click(tab('life'))
    expect(container.querySelector('.dock-tile[data-tool="gift_food"]')).toBeNull()
    expect(container.querySelector('.dock-group-chip.active')?.textContent).toBe(groupLabel(animals))
  })
})
