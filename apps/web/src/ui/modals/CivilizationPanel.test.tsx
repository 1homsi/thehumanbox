// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { loadLocale, t } from '../../i18n'
import { eraWord } from '../../shared/era-words'
import { CivilizationPanel } from './CivilizationPanel'
import { discoveryWord } from '../sim-words'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

/** A world with two people, one of them renamed by the player, and a government led by her. */
function worldWithRenamedLeader(): WorldState {
  const organisms = [
    { id: 'p1', name: 'Ada-GEN', custom_name: 'Ada', alive: true, lineage_id: 'L', age: 900, generation: 0 },
    { id: 'p2', name: 'Bo-GEN', custom_name: 'Bo', alive: true, lineage_id: 'L', age: 900, generation: 0 },
  ]
  return {
    tick: 0,
    organisms,
    animals: [],
    events: [],
    pop_history: [],
    lineage_names: { L: 'Lions' },
    lineage_sizes: [],
    governments: [{ lineage_id: 'L', kind: 'chiefdom', leader_id: 'p1' }],
    trades: [{ tick: 10, buyer_id: 'p1', seller_id: 'p2', good: 'fish', amount: 1, price: 1 }],
    history: {
      births: 0,
      deaths_old_age: 0,
      deaths_starvation: 0,
      deaths_dehydration: 0,
      deaths_sickness: 0,
      deaths_combat: 0,
      droughts: 0,
      outbreaks: 0,
    },
  } as unknown as WorldState
}

describe('CivilizationPanel wars', () => {
  const names = { r: 'River', h: 'Hill', f: 'Ford' }
  const rows = (wars: WorldState['wars']) => {
    const world = { ...worldWithRenamedLeader(), lineage_names: names, wars }
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world} onClose={() => {}} />))
    return [...host.querySelectorAll('.civ-war')].map((row) => row.textContent ?? '')
  }
  const war = { id: 1, attacker: 'r', defender: 'h', allies: [], reason: 'water', started_tick: 0, score: 0 }

  it('shows the cause, the sides and who is ahead while a war is fought', () => {
    const [losing, even, unknown] = rows([
      { ...war, allies: ['f'], score: -1 },
      { ...war, id: 2 },
      { ...war, id: 3, reason: 'not_known_yet', score: 2 },
    ])
    expect(losing).toContain('War over water')
    expect(losing).toContain('River vs Hill, Ford')
    expect(losing).toContain('Hill ahead')
    expect(losing).toContain('ongoing')
    expect(even).toContain('evenly matched')
    expect(unknown).toContain('War')
    expect(unknown).toContain('River ahead')
  })

  it('shows how a war ended and what was given up', () => {
    const over = { ...war, ended_tick: 900, outcome: 'border_change', winner: 'r' }
    const [taken, held, tribute, peace, odd] = rows([
      { ...over, towns_ceded: 1, tiles_ceded: 40 },
      { ...over, id: 2, winner: 'h', towns_ceded: 0, tiles_ceded: 0 },
      { ...over, id: 3, outcome: 'tribute' },
      { ...over, id: 4, outcome: 'peace', winner: null },
      { ...over, id: 5, outcome: 'not_known_yet' },
    ])
    expect(taken).toContain('River took land from Hill')
    expect(taken).toContain('1 town ceded')
    expect(taken).toContain('40 tiles of land ceded')
    expect(taken).not.toContain('ongoing')
    expect(held).toContain('Hill held its ground')
    expect(held).not.toContain('ceded')
    expect(tribute).toContain('Hill pays tribute to River')
    expect(peace).toContain('both sides made peace')
    expect(odd).toContain('River won')
  })

  it('lists no wars for a world that does not send them', () => {
    expect(rows(undefined)).toEqual([])
  })
})

describe('CivilizationPanel calendar', () => {
  it('gives the day of the season the time tag shows, out of five, not a day of the year', () => {
    // Tick 3600 is the second day of the second season of year 1: the tag reads "Day 2 of 5".
    const world = {
      ...worldWithRenamedLeader(),
      tick: 3600,
      cosmos: { year: 0, day_of_year: 6, moon_phase: 'new', moon_illum: 0 },
    }
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world as unknown as WorldState} onClose={() => {}} />))

    const day = document.querySelector('.civ-cal-sub')?.textContent
    expect(day).toBe(t('dialogs.civ.calendar.day', { day: 2 }))
    expect(day).not.toContain('84')
    expect(day).not.toContain('7')
  })
})

describe('CivilizationPanel names people as the player named them', () => {
  it('shows the leader of a government by the name they were given', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={worldWithRenamedLeader()} onClose={() => {}} />))
    const leaderTags = [...document.querySelectorAll('.civ-row-tag')].map((el) => el.textContent ?? '')
    expect(leaderTags.some((text) => text.includes('Ada'))).toBe(true)
    expect(leaderTags.some((text) => text.includes('Ada-GEN'))).toBe(false)
  })

  it('shows the trade log by the names people were given', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={worldWithRenamedLeader()} onClose={() => {}} />))
    const rows = [...document.querySelectorAll('.civ-row-head')].map((el) => el.textContent ?? '')
    const trade = rows.find((text) => text.includes('→'))
    expect(trade).toBeDefined()
    expect(trade).toContain('Bo')
    expect(trade).toContain('Ada')
    expect(trade).not.toContain('Ada-GEN')
    expect(trade).not.toContain('Bo-GEN')
  })
})

describe('CivilizationPanel nations', () => {
  it('lists each nation with its colour, capital, member tribes, towns and its standing with others', () => {
    const world = {
      ...worldWithRenamedLeader(),
      faith: { by_lineage: { L: -2 }, encounters: { L: [[32, 'harm']] } },
      lineage_names: { L: 'Lions', M: 'Moths' },
      settlements: [
        { lineage_id: 'L', name: 'Lionhold', tier: 3, population: 20, building_count: 4, capacity: 0 },
      ],
      nations: [
        {
          id: 3,
          name: 'Ovarra',
          colour: 1,
          capital: 7,
          capital_at: [10, 10],
          ruler: 'L',
          members: ['L', 'M'],
          towns: [7, 8],
          founded_tick: 100,
          cohesion: 0.8,
          relations: [
            { with: 'n:4', name: 'Kezeria', opinion: -0.6, status: 'war' },
            { with: 'X', name: 'Xan', opinion: 0.01, status: '' },
          ],
          sovereign: {
            title: 'queen',
            predecessors: [{ title: 'king', name: 'Ravi', house: 'Bero', since: 12, until: 50 }],
            name: 'Ada',
            house: 'Bero',
            generation: 3,
            since: 50,
            traits: ['warlike', 'builder'],
          },
          claims: [{ on: 'Rize', pressed: true }],
        },
      ],
    }
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world as unknown as WorldState} onClose={() => {}} />))
    const row = document.querySelector('.civ-nation')
    expect(row?.textContent).toContain('Ovarra')
    expect(row?.textContent).toContain(t('dialogs.civ.nations.capital', { name: 'Lionhold' }))
    expect(row?.textContent).toContain('Lions, Moths')
    expect(row?.textContent).toContain(t('dialogs.civ.nations.towns', { count: '2' }))
    expect(row?.textContent).toContain(t('dialogs.civ.nations.relation.war', { name: 'Kezeria' }))
    expect(row?.textContent).not.toContain('Xan')
    expect(row?.textContent).toContain('Queen Ada')
    expect(row?.textContent).toContain('King Ravi')
    expect(host.textContent).toContain('Harmed')
    expect(row?.querySelectorAll('.civ-nation-swatch rect').length).toBeGreaterThan(0)
    expect(row?.textContent).toContain(t('dialogs.civ.nations.generation', { count: 3 }))
    expect(row?.textContent).toContain(t('dialogs.civ.nations.trait.warlike'))
    expect(row?.textContent).toContain(t('dialogs.civ.nations.claimPressed', { name: 'Rize' }))
    expect((row?.querySelector('.civ-nation-swatch') as HTMLElement | null)?.style.background).not.toBe('')
  })

  it('says so under Still to come when there are no nations yet', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={worldWithRenamedLeader()} onClose={() => {}} />))
    const later = document.querySelector('.civ-later')?.textContent ?? ''
    expect(later).toContain(t('dialogs.civ.nations.heading'))
    expect(later).toContain(t('dialogs.civ.nations.empty'))
  })
})

describe('CivilizationPanel in a young world', () => {
  const headings = () => [...document.querySelectorAll('.civ-section > h3')].map((el) => el.textContent)

  function renderCiv(world: WorldState) {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world} onClose={() => {}} />))
  }

  it('keeps sections with something in them and gathers the empty ones under Still to come', () => {
    renderCiv(worldWithRenamedLeader())
    expect(headings()).toContain(t('dialogs.civ.governments.heading'))
    expect(headings()).toContain(t('dialogs.civ.tradeLog.heading'))
    expect(headings()).not.toContain(t('dialogs.civ.conflicts.heading'))
    expect(headings()).not.toContain(t('dialogs.civ.books.heading'))
    expect(headings()).toContain(t('dialogs.civ.later.heading'))
    const later = document.querySelector('.civ-later')?.textContent ?? ''
    expect(later).toContain(t('dialogs.civ.later.intro'))
    expect(later).toContain(t('dialogs.civ.conflicts.empty'))
    expect(later).toContain(t('dialogs.civ.books.empty'))
    expect(later).not.toContain(t('dialogs.civ.governments.heading'))
    expect(document.querySelectorAll('.civ-empty')).toHaveLength(0)
  })

  it('shows a section in its place once it has something, and drops Still to come when nothing is left', () => {
    const full = {
      ...worldWithRenamedLeader(),
      religions: [{ id: 'r', name: 'First Word', adherents: 1, founder_lineage: 'L' }],
      battles: [
        {
          id: 1,
          scale: 'skirmish',
          attackers: ['L'],
          defenders: ['L'],
          casualties_a: 0,
          casualties_d: 0,
          ended: false,
        },
      ],
      treaties: [{ a_lineage: 'L', b_lineage: 'L', kind: 'alliance' }],
      nations: [
        {
          id: 1,
          name: 'Ovarra',
          colour: 1,
          ruler: 'L',
          members: ['L'],
          towns: [],
          cohesion: 1,
          relations: [],
        },
      ],
      buildings: [{ kind: 'hut' }],
      settlements: [{ lineage_id: 'L', name: 'Lionhold', tier: 1, tier_name: 'camp', population: 2 }],
      farms: [{ crop: 'wheat' }],
      organisms: worldWithRenamedLeader().organisms.map((o) => ({ ...o, tools: { meat: 1 } })),
      books: [{ id: 'b', title: 'Lore', copies: 1 }],
      artworks: [{ id: 'a', kind: 'sculpture', title: 'Head', creator_name: 'Ada' }],
      trade_routes: [
        {
          id: 1,
          lineage_a: 'L',
          lineage_b: 'L',
          a_center: [0, 0],
          b_center: [1, 1],
          deliveries: 0,
          volume: 0,
          last_dispatch_tick: 0,
        },
      ],
      headlines: [{ tick: 1, text: 'Something happened' }],
    }
    renderCiv(full as unknown as WorldState)
    expect(headings()).toContain(t('dialogs.civ.conflicts.heading'))
    expect(headings()).toContain(t('dialogs.civ.books.heading'))
    expect(document.querySelector('.civ-later')).toBeNull()
  })

  it('names what a tribe still needs for its next era in words, not ids', () => {
    renderCiv({
      ...worldWithRenamedLeader(),
      lineage_sizes: [{ id: 'L', count: 2 }],
      lineage_era_progress: [{ lineage_id: 'L', next_era: 'stone', ready: false, missing: ['stone_tools'] }],
    } as unknown as WorldState)
    const missing = document.querySelector('.civ-era-missing')?.textContent ?? ''
    expect(missing).toContain(discoveryWord('stone_tools'))
    expect(missing).not.toContain('stone_tools')
  })

  it('counts a single trade delivery in the singular', () => {
    renderCiv({
      ...worldWithRenamedLeader(),
      trade_routes: [
        {
          id: 1,
          lineage_a: 'L',
          lineage_b: 'L',
          a_center: [0, 0],
          b_center: [1, 1],
          deliveries: 1,
          volume: 3,
          last_dispatch_tick: 0,
        },
      ],
    } as unknown as WorldState)
    const subs = [...document.querySelectorAll('.civ-row-sub')].map((el) => el.textContent ?? '')
    expect(subs).toContain('1 delivery · 3 goods moved')
  })

  it('drops the milestone id the simulation puts in front of a headline', () => {
    renderCiv({
      ...worldWithRenamedLeader(),
      headlines: [
        { tick: 400, text: 'first_fire: the first flame is tamed' },
        { tick: 450, text: 'The Jumeju sent 40 measures of grain: a gift.' },
      ],
    } as unknown as WorldState)
    const texts = [...document.querySelectorAll('.civ-headline-text')].map((el) => el.textContent)
    expect(texts).toEqual(['The first flame is tamed', 'The Jumeju sent 40 measures of grain: a gift.'])
  })
})

describe('CivilizationPanel in another language', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names the world era and a settlement tier in the active language', async () => {
    await loadLocale('de')
    const world = {
      ...worldWithRenamedLeader(),
      current_era: 'bronze',
      cosmos: { year: 0, day_of_year: 6, moon_phase: 'new', moon_illum: 0 },
      settlements: [
        {
          lineage_id: 'L',
          name: 'Lionhold',
          tier: 3,
          tier_name: 'village',
          center: [5, 5],
          population: 40,
          building_count: 9,
          capacity: 50,
          score: 1,
        },
      ],
    }
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world as unknown as WorldState} onClose={() => {}} />))
    const values = [...document.querySelectorAll('.civ-cal-value')].map((el) => el.textContent)
    expect(eraWord('bronze')).not.toBe('bronze')
    expect(values).toContain(eraWord('bronze'))
    const subs = [...document.querySelectorAll('.civ-row-sub')].map((el) => el.textContent)
    expect(subs).toContain('Dorf')
  })
})

describe('CivilizationPanel percentages', () => {
  it('writes a caravan trip the way the player language does', async () => {
    await loadLocale('tr')
    try {
      const world = {
        ...worldWithRenamedLeader(),
        tick: 150,
        caravans: [
          {
            id: 1,
            sender_lineage: 'L',
            receiver_lineage: 'L',
            cargo: 'fish',
            amount: 3,
            departed_tick: 100,
            arrives_tick: 200,
          },
        ],
      }
      const host = document.createElement('div')
      document.body.append(host)
      root = createRoot(host)
      act(() => root?.render(<CivilizationPanel world={world as unknown as WorldState} onClose={() => {}} />))
      const rows = [...document.querySelectorAll('.civ-row-sub')].map((el) => el.textContent ?? '')
      expect(rows.some((text) => text.endsWith('%50'))).toBe(true)
    } finally {
      await loadLocale('en')
    }
  })
})

describe('CivilizationPanel durations', () => {
  function worldWithCampaignAndCaravan(): WorldState {
    return {
      ...worldWithRenamedLeader(),
      tick: 1000,
      lineage_sizes: [{ id: 'L', count: 2 }],
      lineage_strategies: {
        L: { strategy: 'expand', expires_tick: 1000 + 1800, progress: 1, target: 5 },
      },
      caravans: [
        {
          id: 1,
          sender_lineage: 'L',
          receiver_lineage: 'L',
          cargo: 'fish',
          amount: 3,
          departed_tick: 900,
          arrives_tick: 1300,
        },
      ],
    } as unknown as WorldState
  }

  function show(world: WorldState) {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world} onClose={() => {}} />))
    return host.ownerDocument
  }

  it('counts a campaign down in days, not ticks', () => {
    const doc = show(worldWithCampaignAndCaravan())
    const copy = doc.querySelector('.civ-campaign-progress-copy')?.textContent ?? ''
    expect(copy).toContain('3 days left')
    expect(copy).not.toContain('tick')
  })

  it('says a caravan less than a day out is less than a day away', () => {
    const doc = show(worldWithCampaignAndCaravan())
    const tags = [...doc.querySelectorAll('.civ-row-tag')].map((el) => el.textContent ?? '')
    expect(tags).toContain('less than a day away')
    expect(tags.some((text) => text.includes('ticks away'))).toBe(false)
  })

  it('writes both in the player language', async () => {
    await loadLocale('de')
    try {
      const doc = show(worldWithCampaignAndCaravan())
      expect(doc.querySelector('.civ-campaign-progress-copy')?.textContent).toContain('noch 3 Tage')
      const tags = [...doc.querySelectorAll('.civ-row-tag')].map((el) => el.textContent ?? '')
      expect(tags).toContain('noch weniger als ein Tag unterwegs')
    } finally {
      await loadLocale('en')
    }
  })
})

it('compares normalized prices at the same merchant across distinct ticks', () => {
  const w = worldWithRenamedLeader()
  const item = w.trades![0]
  w.trades = [
    { ...item, tick: 15, price: 3 },
    { ...item, tick: 14, seller_id: 'other', price: 10 },
    { ...item, tick: 10, amount: 2, price: 4 },
  ]
  const host = document.body.appendChild(document.createElement('div'))
  root = createRoot(host)
  act(() => root?.render(<CivilizationPanel world={w} onClose={() => {}} />))
  expect(document.querySelector('.market-price-change')?.textContent).toContain('↑ 4 / 2')
})
