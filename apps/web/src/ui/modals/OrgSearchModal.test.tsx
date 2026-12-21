// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { OrgSearchModal } from './OrgSearchModal'
import type { OrganismState } from '../../shared/types'
import { useUIStore } from '../../state/store'
import type { OrgDetail } from '../panels/OrgDetail'

type DetailProps = Parameters<typeof OrgDetail>[0]

// The person's detail pane has its own data hooks; the list and its controls are what is under test.
vi.mock('../panels/OrgDetail', () => ({
  OrgDetail: ({ org, following, onFollow }: Pick<DetailProps, 'org' | 'following' | 'onFollow'>) => (
    <button
      className="detail-follow"
      aria-pressed={following}
      onClick={() => onFollow(following ? null : org.id)}
    />
  ),
}))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
const roots: Array<{ unmount: () => void }> = []
afterEach(() => {
  act(() => roots.splice(0).forEach((root) => root.unmount()))
  document.body.innerHTML = ''
})

function organism(id: string): OrganismState {
  return {
    id,
    name: `person ${id}`,
    alive: true,
    age: 6000,
    generation: 1,
    thought: '',
    energy: 1,
    hydration: 1,
    health: 1,
    lineage_id: 'lineage-a',
    aspiration: 'seeker',
    discoveries: [],
    sex: 'male',
  } as unknown as OrganismState
}

function render(organisms: OrganismState[]) {
  const root = createRoot(document.createElement('div'))
  roots.push(root)
  act(() => root.render(<OrgSearchModal organisms={organisms} onClose={() => {}} />))
}

const el = <T extends Element = HTMLElement>(selector: string) => document.querySelector<T>(selector)!

describe('OrgSearchModal', () => {
  it('badges each person with their aspiration, named in the tip, and ✦ for one it does not know', () => {
    render([organism('a'), { ...organism('b'), aspiration: 'stargazer' } as OrganismState])
    const badges = [...document.querySelectorAll('.org-search-badges > span[title]')]
    expect(badges.map((b) => [!!b.querySelector('svg'), b.textContent, b.getAttribute('title')])).toEqual([
      [true, '', 'seeker'],
      [false, '✦', 'stargazer'],
    ])
  })

  it('names each badge on a row as an image, so the row reads its aspiration and discoveries aloud', () => {
    render([{ ...organism('a'), discoveries: ['spear', 'fire', 'pottery'] } as OrganismState])
    const badges = [...document.querySelectorAll('.org-search-entry [role="img"]')].filter(
      (b) => !b.closest('.org-search-bars'),
    )
    expect(badges.map((b) => b.getAttribute('aria-label'))).toEqual(['seeker', 'fire', 'spear'])
  })

  it('returning from a person to the list starts the list at the top', () => {
    render([organism('a'), organism('b')])
    const list = el('.org-search-list')
    list.scrollTop = 240
    act(() => el('.org-search-entry').click())
    act(() => el('.org-search-back').click())
    expect(list.scrollTop).toBe(0)
  })

  it('finds a renamed person by the name their card shows', () => {
    render([{ ...organism('a'), name: 'Ada', custom_name: 'Bob' } as OrganismState, organism('b')])
    const search = el<HTMLInputElement>('.org-search-input')
    expect(search.getAttribute('aria-label')).toBe('Search organisms')
    act(() => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(search, 'bob')
      search.dispatchEvent(new Event('input', { bubbles: true }))
    })
    const names = [...document.querySelectorAll('.org-search-entry')].map((e) => e.textContent ?? '')
    expect(names).toHaveLength(1)
    expect(names[0]).toContain('Bob')
  })

  it('a desktop deselect of the row under the pointer keeps the list where it was', () => {
    render([organism('a'), organism('b')])
    const list = el('.org-search-list')
    list.scrollTop = 240
    act(() => el('.org-search-entry').click())
    act(() => el('.org-search-entry').click())
    expect(list.scrollTop).toBe(240)
  })

  it('opens a person with a real button that sits beside the track button, not around it', () => {
    const onTrack = vi.fn()
    const root = createRoot(document.createElement('div'))
    roots.push(root)
    act(() =>
      root.render(<OrgSearchModal organisms={[organism('a')]} onTrack={onTrack} onClose={() => {}} />),
    )
    const entry = el('.org-search-entry')
    expect(entry.getAttribute('role')).toBeNull()
    expect(entry.hasAttribute('tabindex')).toBe(false)
    const pick = el<HTMLButtonElement>('.org-search-pick')
    expect(pick.tagName).toBe('BUTTON')
    expect(pick.textContent).toBe('person a')
    expect(pick.contains(el('.org-track-btn'))).toBe(false)
    expect(entry.querySelectorAll('button').length).toBe(2)

    act(() => el('.org-track-btn').click())
    expect(onTrack).toHaveBeenCalledWith('a')
    expect(pick.getAttribute('aria-pressed')).toBe('false')
    act(() => pick.click())
    expect(el('.org-search-pick').getAttribute('aria-pressed')).toBe('true')
    expect(el('.org-search-back')).not.toBeNull()
  })

  it('follows from the open person as the track button does, and shows who is followed', () => {
    const onTrack = vi.fn()
    const root = createRoot(document.createElement('div'))
    roots.push(root)
    useUIStore.setState({ followOrgId: null })
    act(() =>
      root.render(
        <OrgSearchModal organisms={[organism('a'), organism('b')]} onTrack={onTrack} onClose={() => {}} />,
      ),
    )
    act(() => el('.org-search-entry').click())
    const follow = () => el('.detail-follow')
    expect(follow().getAttribute('aria-pressed')).toBe('false')
    act(() => follow().click())
    expect(onTrack).toHaveBeenCalledWith('a')

    act(() => useUIStore.setState({ followOrgId: 'b' }))
    expect(follow().getAttribute('aria-pressed')).toBe('false')
    act(() => useUIStore.setState({ followOrgId: 'a' }))
    expect(follow().getAttribute('aria-pressed')).toBe('true')
    act(() => follow().click())
    expect(useUIStore.getState().followOrgId).toBeNull()
    expect(onTrack).toHaveBeenCalledTimes(1)
  })

  it('reads each vitals bar as its word and share', () => {
    render([{ ...organism('a'), energy: 0.5, hydration: 0.25, health: 1 } as OrganismState])
    const bars = [...document.querySelectorAll('.org-search-bars [role="img"]')]
    expect(bars.map((b) => b.getAttribute('aria-label'))).toEqual([
      'energy 50%',
      'hydration 25%',
      'health 100%',
    ])
  })

  it('picks a tribe from the list with buttons a keyboard can reach', () => {
    render([organism('a'), { ...organism('b'), lineage_id: 'lineage-b' } as OrganismState])
    const toggle = el('.tribe-dropdown-btn')
    expect(toggle.getAttribute('aria-expanded')).toBe('false')
    act(() => toggle.click())
    expect(toggle.getAttribute('aria-expanded')).toBe('true')
    const items = [...document.querySelectorAll<HTMLElement>('.tribe-dropdown-item')]
    expect(items.map((i) => i.tagName)).toEqual(['BUTTON', 'BUTTON', 'BUTTON'])
    act(() => items[2]!.click())
    expect(document.querySelectorAll('.org-search-entry')).toHaveLength(1)
  })

  it('tells assistive tech which filter chips are on', () => {
    render([organism('a')])
    const chips = () =>
      [...document.querySelectorAll<HTMLElement>('.org-search-filters .filter-chip')].map((c) =>
        c.getAttribute('aria-pressed'),
      )
    expect(chips()[0]).toBe('true')
    expect(
      chips()
        .slice(1)
        .every((p) => p === 'false'),
    ).toBe(true)
    const fire = document.querySelectorAll<HTMLElement>('.org-search-filters .filter-chip')[3]!
    act(() => fire.click())
    expect(fire.getAttribute('aria-pressed')).toBe('true')
    act(() => fire.click())
    expect(fire.getAttribute('aria-pressed')).toBe('false')
  })

  it('names the sex filter chips in words', () => {
    render([organism('a')])
    const chips = [...document.querySelectorAll<HTMLElement>('.org-search-filters .filter-chip')]
    const named = (symbol: string) => chips.find((c) => c.textContent === symbol)?.getAttribute('aria-label')
    expect(named('♀')).toBe('women')
    expect(named('♂')).toBe('men')
  })

  it('shows a founder as generation 1, as the card does', () => {
    render([{ ...organism('a'), generation: 0 } as OrganismState])
    const meta = el('.org-search-meta').textContent ?? ''
    expect(meta).toContain('g1')
    expect(meta).not.toContain('g0')
  })

  it('an Escape with the tribe list open closes the list and keeps the search open', () => {
    const onClose = vi.fn()
    const root = createRoot(document.createElement('div'))
    roots.push(root)
    act(() => root.render(<OrgSearchModal organisms={[organism('a')]} onClose={onClose} />))
    act(() => el('.tribe-dropdown-btn').click())
    expect(el('.tribe-dropdown-menu')).not.toBeNull()

    act(() => {
      document.body.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
      )
    })
    expect(el('.tribe-dropdown-menu')).toBeNull()
    expect(el('.org-search-input')).not.toBeNull()
    expect(onClose).not.toHaveBeenCalled()
  })

  it('a second Escape closes the search', () => {
    const onClose = vi.fn()
    const root = createRoot(document.createElement('div'))
    roots.push(root)
    act(() => root.render(<OrgSearchModal organisms={[organism('a')]} onClose={onClose} />))
    act(() => el('.tribe-dropdown-btn').click())
    const escape = () =>
      act(() => {
        document.body.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
        )
      })
    escape()
    escape()
    expect(onClose).toHaveBeenCalledTimes(1)
  })
})
