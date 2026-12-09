import { describe, expect, it } from 'vitest'
import { lineageDress } from './lineageEras'

describe('lineageDress', () => {
  it('is the era map itself while no tribe is in a branch', () => {
    const lineage_eras = { a: 'stone', b: 'iron' }
    expect(lineageDress({ lineage_eras })).toBe(lineage_eras)
  })

  it('names the branch for a tribe that is in one', () => {
    const world = {
      lineage_eras: { a: 'stone', b: 'iron' },
      lineage_branches: { b: 'the_enslaved', gone: 'x' },
    }
    expect(lineageDress(world)).toEqual({ a: 'stone', b: 'the_enslaved' })
    expect(lineageDress(world)).toBe(lineageDress(world))
  })

  it('reads eras sent as rows', () => {
    const world = {
      lineage_eras: [{ lineage_id: 'a', era_name: 'bronze' }],
      lineage_branches: { a: 'sea_peoples' },
    }
    expect(lineageDress(world)).toEqual({ a: 'sea_peoples' })
  })
})
