import { describe, expect, it } from 'vitest'
import { loadLocale } from '../../i18n'
import { lifeStory, shortLifeStory, type StoryPerson } from './life-story'

const base: StoryPerson = {
  id: 'me',
  name: 'Ada',
  alive: true,
  age: 600 * 30,
  generation: 2,
}

describe('lifeStory', () => {
  it('tells parents, trade, partner and children in order, then how life stands', () => {
    const mum: StoryPerson = { ...base, id: 'mum', name: 'Mira' }
    const dad: StoryPerson = { ...base, id: 'dad', name: 'Tomas', custom_name: 'Tom' }
    const partner: StoryPerson = { ...base, id: 'pal', name: 'Bo' }
    const me: StoryPerson = {
      ...base,
      parent_id: 'mum',
      father_id: 'dad',
      specialty: 'healer',
      partner_id: 'pal',
      children_count: 2,
    }
    expect(lifeStory(me, [mum, dad, partner])).toEqual([
      'Child of Mira and Tom.',
      'Took up the trade of healer.',
      'Partnered with Bo.',
      'Parent of 2 children.',
      'Living, 30 days old.',
    ])
  })

  it('names the cause of a death and uses the single-day wording', () => {
    const dead: StoryPerson = { ...base, alive: false, age: 600, death_cause: 'starvation' }
    expect(lifeStory(dead, [])).toEqual(['Died of starvation at 1 day old.'])
  })

  it('groups the digits of a long life', () => {
    expect(lifeStory({ ...base, age: 600 * 1200 }, [])).toEqual(['Living, 1,200 days old.'])
  })

  it('names the cause of death in the player language', async () => {
    await loadLocale('fr')
    try {
      const dead: StoryPerson = { ...base, alive: false, age: 600 * 2, death_cause: 'starvation' }
      expect(lifeStory(dead, [])).toEqual(['Mort de faim à 2 jours.'])
    } finally {
      await loadLocale('en')
    }
  })

  it('keeps the last major events, and leaves out the minor ones', () => {
    const events = [
      { category: 'witnessed', text: 'saw a storm' },
      { category: 'friendship', text: 'became close friends with Bo' },
      { category: 'loss', text: 'lost my beloved Bo' },
      { category: 'inheritance', text: 'inherited the family home from Mum' },
      { category: 'apprenticeship', text: 'apprenticed to Mum and took up their trade' },
    ]
    const story = lifeStory(base, [], events)
    expect(story).toEqual([
      'Lost my beloved Bo.',
      'Inherited the family home from Mum.',
      'Apprenticed to Mum and took up their trade.',
      'Living, 30 days old.',
    ])
  })
})

describe('shortLifeStory', () => {
  const dead: StoryPerson = {
    ...base,
    alive: false,
    parent_id: 'mum',
    specialty: 'healer',
    children_count: 1,
  }
  const mum: StoryPerson = { ...base, id: 'mum', name: 'Mira' }

  it('keeps the most telling lines, in story order, and leaves the death out', () => {
    expect(shortLifeStory(dead, [mum])).toEqual(['Took up the trade of healer.', 'Parent of 1 child.'])
    expect(shortLifeStory({ ...dead, is_leader: true }, [mum])).toEqual([
      'Led the tribe as its chief.',
      'Parent of 1 child.',
    ])
    expect(shortLifeStory({ ...base, alive: false }, [])).toEqual([])
  })

  it('names the trade in the language of the sentence', async () => {
    await loadLocale('de')
    try {
      const person: StoryPerson = { ...base, alive: false, specialty: 'hunter' }
      expect(shortLifeStory(person, [])).toEqual(['Hat den Beruf Jäger ergriffen.'])
      expect(shortLifeStory({ ...person, specialty: 'star_gazer' }, [])[0]).toContain('star gazer')
    } finally {
      await loadLocale('en')
    }
  })

  it('agrees the number of children with the language', async () => {
    await loadLocale('ru')
    try {
      const line = (children_count: number) =>
        shortLifeStory({ ...base, alive: false, children_count }, []).join()
      expect(line(1)).toBe('Родитель 1 ребёнка.')
      expect(line(3)).toBe('Родитель 3 детей.')
      expect(line(21)).toBe('Родитель 21 ребёнка.')
    } finally {
      await loadLocale('en')
    }
  })
})
