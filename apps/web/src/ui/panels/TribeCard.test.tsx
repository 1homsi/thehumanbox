// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { TribeCard } from './TribeCard'
import { useUIStore } from '../../state/store'
import { useWorldStore } from '../../state/worldStore'
import { useTribeFollow } from '../../state/tribe-follow'
import { t } from '../../i18n'
import { trackEvent } from '../../shared/observability'
import type { OrganismState, WorldState } from '../../shared/types'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
const roots: Root[] = []
afterEach(() => {
  act(() => roots.splice(0).forEach((root) => root.unmount()))
  document.body.innerHTML = ''
})

function person(id: string, lineage: string): OrganismState {
  return {
    id,
    name: id.toUpperCase(),
    lineage_id: lineage,
    alive: true,
    sex: 'female',
    age: 900,
    max_age: 5000,
    energy: 0.9,
    hydration: 0.9,
    health: 0.9,
    infection: 0,
    fear_level: 0,
    carrying: 0,
    carrying_type: 0,
    pregnant: false,
    thought: '',
    generation: 1,
    x: 0,
    y: 0,
    parent_id: '',
  } as unknown as OrganismState
}

/** Tribes a and b are both alive, or only the ones listed. */
function world(alive: string[]): WorldState {
  return {
    tick: 1,
    organisms: alive.map((l) => person(`p-${l}`, l)),
    lineage_names: { a: 'Ash', b: 'Bren' },
    battles: [],
    settlements: [],
  } as unknown as WorldState
}

function card(w: WorldState) {
  return (
    <TribeCard
      world={w}
      onAnswer={() => {}}
      onTool={() => {}}
      onRename={() => Promise.resolve(true)}
      onTeach={() => {}}
      onGift={() => Promise.resolve(true)}
    />
  )
}

function typeInto(input: HTMLInputElement, value: string) {
  const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!
  act(() => {
    setValue.call(input, value)
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })
}

describe('TribeCard', () => {
  it('says when the poor are stirring, and nothing when they are calm or the world does not tell', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    const show = (lineage_unrest?: WorldState['lineage_unrest']) =>
      act(() => root.render(card({ ...world(['a', 'b']), lineage_unrest })))

    show([{ lineage_id: 'a', state: 'protest' }])
    expect(host.textContent).toContain(t('panels.tribe.unrest.protest'))
    show([{ lineage_id: 'a', state: 'brink' }])
    expect(host.textContent).toContain(t('panels.tribe.unrest.brink'))
    show([{ lineage_id: 'b', state: 'brink' }])
    expect(host.querySelector('.tribe-war')).toBeNull()
    show(undefined)
    expect(host.querySelector('.tribe-war')).toBeNull()
  })

  it('closes on one press of the ×, without following the tribe', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(world(['a', 'b']))))
    const close = host.querySelector<HTMLButtonElement>('.tribe-card-close')!
    expect(close.getAttribute('type')).toBe('button')
    act(() => close.click())

    expect(useUIStore.getState().focus).toBe('all')
    act(() => root.render(card(world(['a', 'b']))))
    expect(host.querySelector('.tribe-card')).toBeNull()
    expect(useTribeFollow.getState().followed).not.toContain('a')
  })

  it('does not carry a rename draft over to another tribe', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(world(['a', 'b']))))
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    typeInto(host.querySelector<HTMLInputElement>('.tribe-card-name-input')!, 'Draft')

    // Tribe a dies out during the edit, the card hides, then the player focuses tribe b.
    act(() => useUIStore.setState({ focus: 'all' }))
    act(() => root.render(card(world(['b']))))
    act(() => useUIStore.setState({ focus: 'lineage:b' }))
    act(() => root.render(card(world(['b']))))

    expect(host.querySelector('.tribe-card-name-input')).toBeNull()
    expect(host.querySelector('.tribe-card-rename')?.textContent).toContain('Bren')
  })

  it('an Enter that commits a composed name does not rename the tribe yet', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    const onRename = vi.fn(() => Promise.resolve(true))

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={world(['a', 'b'])}
          onAnswer={() => {}}
          onTool={() => {}}
          onRename={onRename}
          onTeach={() => {}}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    const input = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    typeInto(input, 'Ashen')
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', isComposing: true, bubbles: true }))
    })

    expect(onRename).not.toHaveBeenCalled()
    expect(host.querySelector('.tribe-card-name-input')).not.toBeNull()
  })

  it('gives screen readers the level of each of the tribe needs', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(world(['a']))))
    const meters = [...host.querySelectorAll('.tribe-need-bar[role="meter"]')]
    expect(meters.map((m) => m.getAttribute('aria-label'))).toEqual([
      t('panels.tribe.food'),
      t('panels.tribe.water'),
      t('panels.tribe.health'),
    ])
    expect(meters.every((m) => m.getAttribute('aria-valuenow') === '90')).toBe(true)
  })

  it('groups a large tribe and its sick count the way the rest of the interface does', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    const crowd = Array.from({ length: 1234 }, (_, i) => ({ ...person(`p-${i}`, 'a'), infection: 0.5 }))

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card({ ...world(['a']), organisms: crowd } as WorldState)))

    expect(host.querySelector('.tribe-card-sub')?.textContent).toContain('1,234 people')
    expect(host.querySelector('.tribe-sick')?.textContent).toBe('1,234 sick')
  })

  it('a refused tribe name keeps the field open and says the name was not saved', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    const onRename = vi.fn(() => Promise.resolve(false))

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={world(['a', 'b'])}
          onAnswer={() => {}}
          onTool={() => {}}
          onRename={onRename}
          onTeach={() => {}}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    const input = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    typeInto(input, 'Ashen')
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    })
    await act(() => new Promise((resolve) => setTimeout(resolve, 0)))

    expect(onRename).toHaveBeenCalledWith('a', 'Ashen')
    expect(host.querySelector('.tribe-card-name-input')).not.toBeNull()
    expect(host.querySelector('[role="alert"]')?.textContent).toBe(t('panels.rename.refused'))
    expect(trackEvent).toHaveBeenLastCalledWith('tribe_rename', { saved: false })
  })

  it('reports a saved tribe name without the name itself', async () => {
    vi.mocked(trackEvent).mockReset()
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(world(['a', 'b']))))
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    const input = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    typeInto(input, 'Ashen')
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    })
    await act(() => new Promise((resolve) => setTimeout(resolve, 0)))

    expect(trackEvent).toHaveBeenCalledTimes(1)
    expect(trackEvent).toHaveBeenCalledWith('tribe_rename', { saved: true })
  })

  it('a blur while the name is being saved keeps the field open, and a refusal puts the cursor back in it', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    let answer: (saved: boolean) => void = () => {}
    const onRename = vi.fn(() => new Promise<boolean>((resolve) => (answer = resolve)))

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={world(['a', 'b'])}
          onAnswer={() => {}}
          onTool={() => {}}
          onRename={onRename}
          onTeach={() => {}}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    const input = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    typeInto(input, 'Ashen')
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    })
    act(() => {
      input.dispatchEvent(new FocusEvent('focusout', { bubbles: true }))
    })
    expect(host.querySelector('.tribe-card-name-input')).not.toBeNull()

    await act(async () => answer(false))

    const field = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    expect(host.querySelector('[role="alert"]')?.textContent).toBe(t('panels.rename.refused'))
    expect(document.activeElement).toBe(field)
  })

  it('a refusal does not show again once the player reopens the field', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    const onRename = vi.fn(() => Promise.resolve(false))

    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={world(['a', 'b'])}
          onAnswer={() => {}}
          onTool={() => {}}
          onRename={onRename}
          onTeach={() => {}}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())
    const input = host.querySelector<HTMLInputElement>('.tribe-card-name-input')!
    typeInto(input, 'Ashen')
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    })
    await act(() => new Promise((resolve) => setTimeout(resolve, 0)))
    expect(host.querySelector('[role="alert"]')).not.toBeNull()

    act(() => {
      host
        .querySelector<HTMLInputElement>('.tribe-card-name-input')!
        .dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    })
    act(() => host.querySelector<HTMLButtonElement>('.tribe-card-rename')!.click())

    expect(host.querySelector('[role="alert"]')).toBeNull()
  })

  it('names an enemy tribe that has died out by the name it had while it lived', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    // The enemy was on the snapshot the player saw; the latest one has dropped its name.
    useWorldStore
      .getState()
      .setWorld({ tick: 10, organisms: [], lineage_names: { gone: 'Gonefolk' } } as unknown as WorldState)
    const war = {
      id: 'war-1',
      attackers: ['a'],
      defenders: ['gone'],
      scale: 'raid',
      location: [0, 0],
      started_tick: 5,
      ended: false,
      casualties_a: 0,
      casualties_d: 0,
    }
    const w = { ...world(['a']), battles: [war] } as unknown as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain('Gonefolk')
  })

  it('tells what the tribe has been through: a hungry winter and its war dead', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = { ...world(['a', 'b']), lineage_lore: { a: { hungry_winter: 3, war_weary: 9 } } } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain('remembers the hungry winter of year 3')
    expect(host.textContent).toContain('weary of war after 9 of their own fell in battle')
    expect(host.textContent).not.toContain('customs learned together')
  })

  it("groups a long war's dead and a large store of customs", () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = { ...world(['a', 'b']), lineage_lore: { a: { war_weary: 1234, customs: 2048 } } } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain('weary of war after 1,234 of their own fell in battle')
    expect(host.textContent).toContain('customs learned together: 2,048')
  })

  it('tells how much the tribe has learned together', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = { ...world(['a', 'b']), lineage_lore: { a: { customs: 212 } } } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain('customs learned together: 212')
    expect(host.textContent).not.toContain('customs favour')

    const leaning = {
      ...world(['a', 'b']),
      lineage_lore: { a: { customs: 212, favours: 'foraging', shuns: 'hunting' } },
    } as WorldState
    act(() => root.render(card(leaning)))
    expect(host.textContent).toContain('customs favour: foraging · customs warn against: hunting')

    const wary = {
      ...world(['a', 'b']),
      lineage_lore: { a: { customs: 40, shuns: 'hunting' } },
    } as WorldState
    act(() => root.render(card(wary)))
    expect(host.textContent).toContain('customs warn against: hunting')
    expect(host.textContent).not.toContain('customs favour')
  })

  it('tells what the tribe does most readily and what it has learned to avoid', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const ways = {
      readily: [
        { when: ['hungry', 'food_here'], do: 'eat' },
        { when: ['water_south'], do: 'walk_south' },
      ],
      avoided: [{ when: ['beast'], do: 'explore' }],
    }
    const w = { ...world(['a', 'b']), lineage_lore: { a: { customs: 40, ways } } } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain('what they do most readily')
    expect(host.textContent).toContain('hungry, food underfoot: eat')
    expect(host.textContent).toContain('water to the south: walk south')
    expect(host.textContent).toContain('what they have learned to avoid')
    expect(host.textContent).toContain('a beast near: wander and explore')
  })

  it('tells the detail of its customs under the trade they favour', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const ways = { readily: [{ when: ['hungry', 'food_here'], do: 'eat' }], avoided: [] }
    const w = {
      ...world(['a', 'b']),
      lineage_lore: { a: { customs: 40, favours: 'foraging', ways } },
    } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    const text = host.textContent ?? ''
    expect(text).toContain('customs favour: foraging')
    expect(text.indexOf('customs favour')).toBeLessThan(text.indexOf('hungry, food underfoot: eat'))
  })

  it('says nothing of customs a tribe has not yet learned', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = { ...world(['a', 'b']), lineage_lore: { a: { customs: 3 } } } as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).not.toContain('what they do most readily')
    expect(host.textContent).not.toContain('what they have learned to avoid')
  })

  it('guides a tribe to its next age by the world it needs, not by its own size', () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = {
      ...world(['a', 'b']),
      lineage_era_progress: [
        {
          lineage_id: 'a',
          era_name: 'stone',
          next_era: 'bronze',
          pop: 1,
          pop_required: 8,
          pop_ready: false,
          world_population: 2,
          world_population_required: 6,
          world_population_ready: false,
          required: ['farming', 'pottery'],
          known: ['pottery'],
          missing: ['farming'],
          discovery_ready: false,
          ready: false,
        },
      ],
    } as unknown as WorldState
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() => root.render(card(w)))

    expect(host.textContent).toContain(t('panels.tribe.guide.known', { known: '1', required: '2' }))
    expect(host.textContent).toContain(t('panels.tribe.stillToLearn', { list: 'farming' }))
    expect(host.textContent).toContain(
      t('panels.tribe.guide.worldPeople', { have: '2', need: '6', short: '4' }),
    )
  })

  it('says on the card what a help or prayer press did to the tribe', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)
    const w = {
      ...world(['a']),
      tribes_in_peril: [
        { lineage_id: 'a', tribe: 'Ash', population: 1, peak: 9, cause: 'dwindling', since: 0 },
      ],
      prayers: [{ id: 1, lineage_id: 'a', tribe: 'Ash', kind: 'food', x: 4, y: 5, created: 0, expires: 99 }],
    } as unknown as WorldState
    const onTool = vi.fn(() => Promise.resolve('blessed Ash'))
    const onAnswer = vi.fn(() => Promise.resolve('fed Ash'))
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={w}
          onAnswer={onAnswer}
          onTool={onTool}
          onRename={() => Promise.resolve(true)}
          onTeach={() => {}}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )

    await act(async () => host.querySelector<HTMLButtonElement>('.tribe-peril-help')!.click())
    expect(onTool).toHaveBeenCalledWith('bless', { x: 0, y: 0 })
    expect([...host.querySelectorAll('.tribe-next-note')].map((n) => n.textContent)).toContain('blessed Ash')

    await act(async () => host.querySelector<HTMLButtonElement>('.tribe-card-prayer')!.click())
    expect(onAnswer).toHaveBeenCalledWith(expect.objectContaining({ id: 1 }))
    expect([...host.querySelectorAll('.tribe-next-note')].map((n) => n.textContent)).toContain('fed Ash')
  })

  it('says what an inspire or teach press did, and inspires a tribe with no settlement yet', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    const root = createRoot(host)
    roots.push(root)

    const w = {
      ...world(['a', 'b']),
      lineage_era_progress: [
        {
          lineage_id: 'a',
          era_name: 'stone',
          next_era: 'bronze',
          required: ['farming'],
          known: [],
          missing: ['farming'],
          ready: false,
        },
      ],
    } as unknown as WorldState
    const onTool = vi.fn()
    let said = t('header.sandbox.taughtSecret')
    const onTeach = vi.fn(() => Promise.resolve(said))
    act(() => useUIStore.setState({ focus: 'lineage:a' }))
    act(() =>
      root.render(
        <TribeCard
          world={w}
          onAnswer={() => {}}
          onTool={onTool}
          onRename={() => Promise.resolve(true)}
          onTeach={onTeach}
          onGift={() => Promise.resolve(true)}
        />,
      ),
    )
    const button = (label: string) =>
      [...host.querySelectorAll<HTMLButtonElement>('.tribe-inspire')].find((b) =>
        b.textContent?.includes(label),
      )!

    await act(async () => button(t('panels.tribe.inspire')).click())
    expect(onTool).toHaveBeenCalledWith('inspire', { x: 0, y: 0 })
    expect(host.querySelector('.tribe-next-note')?.textContent).toBe(t('panels.tribe.inspireReady'))

    await act(async () => button(t('panels.tribe.teach')).click())
    expect(onTeach).toHaveBeenCalledWith('a')
    expect(host.querySelector('.tribe-next-note')?.textContent).toBe(t('header.sandbox.taughtSecret'))

    said = t('header.sandbox.cannotTeach')
    await act(async () => button(t('panels.tribe.teach')).click())
    expect(host.querySelector('.tribe-next-note')?.textContent).toBe(t('header.sandbox.cannotTeach'))
  })
})
it('shows only the selected labor market', () => {
  const host = document.createElement('div')
  document.body.append(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => useUIStore.setState({ focus: 'lineage:a' }))
  const w = world(['a', 'b'])
  const market = {
    workers: 12,
    seeking: 4,
    broke: 2,
    sales: [0, 0, 2, 4, 8, 3, 1],
    days: 5,
    receipts: 2,
    recession: false,
    rebound: 0,
    normal_sales: 0,
  }
  w.labor = { a: market }
  act(() => root.render(card(w)))
  expect(host.textContent).toContain('Seeking work 4/12')
  act(() => useUIStore.setState({ focus: 'lineage:b' }))
  expect(host.textContent).not.toContain('Seeking work')
})
it('charts completed sales days without invented history', () => {
  const host = document.createElement('div')
  document.body.append(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => useUIStore.setState({ focus: 'lineage:a' }))
  const w = world(['a', 'b'])
  const market = {
    workers: 12,
    seeking: 4,
    broke: 2,
    sales: [0, 0, 2, 4, 8, 3, 1],
    days: 5,
    receipts: 2,
    recession: false,
    rebound: 0,
    normal_sales: 0,
  }
  w.labor = { a: market }
  act(() => root.render(card(w)))
  expect(host.querySelectorAll('svg[aria-label^="Daily sales"] rect').length).toBe(5)
  expect(host.querySelector('svg[aria-label^="Daily sales"]')?.getAttribute('aria-label')).toBe(
    'Daily sales 2 · 4 · 8 · 3 · 1',
  )
})
it('shows the required three day receipts and clears after recovery', () => {
  const host = document.createElement('div')
  document.body.append(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => useUIStore.setState({ focus: 'lineage:a' }))
  const w = world(['a', 'b'])
  const market = {
    workers: 12,
    seeking: 4,
    broke: 2,
    sales: [0, 0, 2, 4, 8, 3, 1],
    days: 5,
    receipts: 2,
    recession: false,
    rebound: 0,
    normal_sales: 0,
  }
  w.labor = { a: market }
  act(() => root.render(card(w)))
  market.recession = true
  market.normal_sales = 21
  act(() => root.render(card({ ...w })))
  expect(host.textContent).toContain('Recession · Sales (3 days) 12/16')
  market.recession = false
  act(() => root.render(card({ ...w })))
  expect(host.textContent).not.toContain('Recession')
})
