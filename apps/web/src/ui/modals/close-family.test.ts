import { it, expect } from 'vitest'
import { closeFamily } from './close-family'
it('includes parents, siblings, partner and children without merging unrelated roots', () => {
  const people = [
    { id: 'a', parent_id: '' },
    { id: 'b', parent_id: 'a', partner_id: 'd' },
    { id: 'c', parent_id: 'a' },
    { id: 'd', parent_id: '' },
    { id: 'e', parent_id: 'd', father_id: 'b' },
    { id: 'f', parent_id: '' },
  ]
  expect(closeFamily(people, 'b').map((p) => p.id)).toEqual(['a', 'b', 'c', 'd', 'e'])
  expect(closeFamily(people, 'a').map((p) => p.id)).toEqual(['a', 'b', 'c'])
})
