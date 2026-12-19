import { describe, expect, it } from 'vitest'
import { Art } from '../art.ts'
import { historicalStyles } from '../../../model/historical-styles.ts'
import { historicalHome } from './historical-homes.ts'
import { fixtureColours, litFixtureColours, spaceFixtures } from './space-fixtures.ts'
import { longFixtures } from './long-fixtures.ts'
import { INK } from '../palette.ts'
import { FOOTPRINTS } from '../../building-draw/footprint-table.ts'
import { DRAWN, FLAT, drawBuildingArt } from './index.ts'
import type { Look } from './index.ts'
import { HOME_KIND_TIER, accent } from './homes.ts'
import { ROOF } from '../palette.ts'
import type { RoofName } from '../palette.ts'
import { ERA_HOMES, HOME_KIND_ERA, home, homeBranch } from './home-by-era.ts'
import { BRANCH_HOMES } from './homes-branches.ts'
import { ERA_BRANCHES, lookIndex } from '../../../model/era-branches.ts'
import { ERA_ORDER } from '../../../model/era-tier.ts'
import { SIGNS } from './trades.ts'
import { snowOn, wornOn } from './wear.ts'

const look = (kind: string, over: Partial<Look> = {}): Look => {
  const [fw, fh] = FOOTPRINTS[kind] ?? [1, 1]
  return { kind, fw, fh, variant: 0, night: 0, tier: 4, state: '', land: '', ...over }
}
const draw = (kind: string, over: Partial<Look> = {}): Art => drawBuildingArt(look(kind, over))!
const sig = (a: Art) => `${a.w}x${a.h}:${a.px.join(',')}`
const HOMES = Object.keys(HOME_KIND_TIER).filter((k) => k !== 'Tent')
/** Kinds whose edge is the ground's own tone, not ink (see finishGround), and walls that join end to end. */
const SOFT_EDGED = new Set([...FLAT, 'Wall'])

describe('the drawn buildings', () => {
  it('renders every long age on its own base home in daylight and at night', () => {
    const silhouettes = new Set<string>()
    expect(Object.keys(longFixtures)).toHaveLength(100)
    for (const [name, rows] of Object.entries(longFixtures)) {
      const style = historicalStyles.find((s) => s.name === name)
      if (!style) throw new Error(`Missing historical style: ${name}`)
      expect(
        rows.every((row) => row.length === 6),
        name,
      ).toBe(true)
      expect(rows.join(''), name).toContain('*')
      silhouettes.add(rows.join('/').replace(/[^./]/g, '#'))
      for (let variant = 0; variant < 8; variant++)
        for (const night of [0, 2]) {
          const l = look('Hut', { era: lookIndex(name), variant, night })
          const base = ERA_HOMES[style.step](l)
          const original = sig(base)
          const painted = home(l)
          expect(sig(painted), name).not.toBe(original)
          const left = variant % 2 ? base.w - 6 : 1
          const top = base.h - 1 - rows.length
          for (const [j, row] of rows.entries()) {
            for (const [i, pixel] of [...row].entries()) {
              if (pixel === '.') continue
              const colour = painted.get(left + i, top + j)
              if (pixel === '*') expect(colour, name).toBe((night ? litFixtureColours : fixtureColours)['*'])
              else if (!colour) throw new Error(`${name}: clipped pixel at ${i},${j}`)
            }
          }
        }
    }
    expect(silhouettes.size).toBe(100)
  })

  it('gives each intermediate space age a distinct powered fixture beside the door', () => {
    const styles = historicalStyles.filter(({ name }) => Object.hasOwn(spaceFixtures, name))
    expect(styles).toHaveLength(40)
    const silhouettes = new Set<string>()
    for (const style of styles) {
      const fixture = (variant: number, night: number) =>
        historicalHome(new Art(18, 12), style, variant, night)
      const day = fixture(0, 0)
      const right = fixture(1, 0)
      expect(sig(fixture(0, 2)), style.name).not.toBe(sig(day))
      silhouettes.add(day.px.map((c) => Number(c !== 0)).join(''))
      for (let y = 0; y < day.h; y++) {
        expect(day.px.slice(y * day.w + 1, y * day.w + 7)).toEqual(
          right.px.slice(y * day.w + 12, y * day.w + 18),
        )
      }
    }
    expect(silhouettes.size).toBe(styles.length)
  })

  it('draw every kind of the footprint table', () => {
    expect(Object.keys(FOOTPRINTS).filter((k) => !(k in DRAWN))).toEqual([])
  })

  it('fit the cell the map bakes them into, in every variant, era and light', () => {
    const misfits: string[] = []
    for (const kind of Object.keys(DRAWN)) {
      const [fw, fh] = FOOTPRINTS[kind] ?? [1, 1]
      const eras = kind in HOME_KIND_TIER ? ERA_ORDER.map((_, i) => i) : [undefined]
      for (const era of eras)
        for (let variant = 0; variant < 8; variant++)
          for (const night of [0, 2]) {
            const a = draw(kind, { era, variant, night })
            if (a.w > fw * 8 + 16 || a.h > fh * 8 + 26)
              misfits.push(`${kind} e${era} v${variant}: ${a.w}x${a.h}`)
            if (!a.px.some((c) => c !== 0)) misfits.push(`${kind} e${era} v${variant}: empty`)
          }
    }
    expect(misfits).toEqual([])
  })

  it('are the same every time', () => {
    for (const kind of Object.keys(DRAWN))
      expect(sig(draw(kind, { variant: 3 }))).toBe(sig(draw(kind, { variant: 3 })))
  })

  it('have an ink outline all the way round, so nothing bleeds into the ground', () => {
    const open: string[] = []
    for (const kind of Object.keys(DRAWN)) {
      if (SOFT_EDGED.has(kind)) continue
      const a = draw(kind)
      for (let y = 0; y < a.h; y++)
        for (let x = 0; x < a.w; x++) {
          const c = a.get(x, y)
          if (!c || c === INK) continue
          const onEdge = x === 0 || y === 0 || x === a.w - 1 || y === a.h - 1
          const besideEmpty = !a.get(x - 1, y) || !a.get(x + 1, y) || !a.get(x, y - 1) || !a.get(x, y + 1)
          if (onEdge || besideEmpty) open.push(`${kind} at ${x},${y}`)
        }
    }
    expect(open.slice(0, 5)).toEqual([])
  })

  it('give every kind a drawing of its own: no two kinds share a sprite', () => {
    const seen = new Map<string, string>()
    const twins: string[] = []
    for (const kind of Object.keys(DRAWN)) {
      const s = sig(draw(kind))
      const other = seen.get(s)
      if (other) twins.push(`${kind} = ${other}`)
      seen.set(s, kind)
    }
    expect(twins).toEqual([])
  })

  it('light their windows at night', () => {
    for (const kind of ['House', 'TownHouse', 'Manor', 'Hospital', 'Library', 'Lighthouse', 'Factory'])
      expect(sig(draw(kind, { night: 2 }))).not.toBe(sig(draw(kind)))
  })
})

describe('homes', () => {
  it('carry every tribe colour as their accent', () => {
    const roofs = Object.keys(ROOF) as RoofName[]
    const pairs = new Set(roofs.map((roof) => accent(look('House', { roof })).join()))
    pairs.add(accent(look('House')).join())
    expect(pairs.size).toBe(roofs.length + 1)
  })

  it('change with every era, from the first era the kind exists in', () => {
    for (const kind of HOMES) {
      const looks = new Set<string>()
      const first = HOME_KIND_TIER[kind]
      for (let tier = first; tier <= 8; tier++) looks.add(sig(draw(kind, { tier })))
      expect(looks.size).toBe(9 - first)
    }
  })

  it('never look older than the kind is', () => {
    expect(sig(draw('Apartment', { tier: 0 }))).toBe(sig(draw('Apartment', { tier: 6 })))
    expect(sig(draw('Manor', { tier: 1 }))).toBe(sig(draw('Manor', { tier: 3 })))
  })

  it('carry their tribe’s roof colour', () => {
    const roofs = (['tile', 'slate', 'moss', 'straw'] as const).map((roof) =>
      sig(draw('House', { tier: 3, roof })),
    )
    expect(new Set(roofs).size).toBe(4)
  })

  it('follow the land in the first ages: six ways of building', () => {
    const lands = ['snow', 'adobe', 'stilt', 'longhouse', 'round', 'turf']
    for (const fp of [1, 2, 3]) {
      const looks = lands.map((land) => sig(draw('Hut', { era: 1, land, fw: fp, fh: fp })))
      expect(new Set(looks).size).toBe(6)
    }
  })

  it('stay small on a small plot, even in the space age', () => {
    for (let variant = 0; variant < 8; variant++)
      expect(draw('Hut', { tier: 7, variant }).h).toBeLessThanOrEqual(26)
    expect(draw('Skyscraper', { tier: 7 }).h).toBeGreaterThan(40)
  })
})

describe('homes of each era', () => {
  const VARIANTS = [0, 1, 2, 3, 4, 5, 6, 7]
  const homesOf = (era: number) => {
    const looks = new Set<string>()
    for (const kind of HOMES) {
      if (HOME_KIND_ERA[kind] > era) continue
      for (const variant of VARIANTS) looks.add(sig(draw(kind, { era, variant })))
    }
    return looks
  }
  const own = Object.keys(ERA_HOMES).map(Number)

  it('every era has homes of its own', () => {
    expect(own).toEqual(ERA_ORDER.map((_, era) => era))
  })

  it('an era with homes of its own shares none of them with any other era', () => {
    const all = ERA_ORDER.map((_, era) => homesOf(era))
    const shared: string[] = []
    for (const era of own)
      for (let other = 0; other < ERA_ORDER.length; other++) {
        if (other === era) continue
        if ([...all[era]].some((look) => all[other].has(look)))
          shared.push(`${ERA_ORDER[era]} shares a home with ${ERA_ORDER[other]}`)
      }
    expect(shared).toEqual([])
  })

  it('an era with homes of its own has at least two forms of house', () => {
    for (const era of own) {
      const kind = HOME_KIND_ERA.House <= era ? 'House' : 'Hut'
      const forms = new Set(VARIANTS.map((variant) => sig(draw(kind, { era, variant }))))
      expect(forms.size, ERA_ORDER[era]).toBeGreaterThanOrEqual(2)
    }
  })

  it('passes the era through the sprite the map bakes', () => {
    expect(sig(draw('House', { era: 5 }))).toBe(sig(draw('House', { tier: 3 })))
    expect(sig(draw('House', { era: 7 }))).not.toBe(sig(draw('House', { era: 5 })))
  })
})

describe('trades and passing states', () => {
  it('give every shop its own sign', () => {
    const signs = Object.values(SIGNS).map((s) => s.join('|'))
    expect(new Set(signs).size).toBe(signs.length)
  })

  it('show a hull growing on the shipyard’s slip', () => {
    const stages = ['', 'hull1', 'hull2', 'hull3'].map((state) => sig(draw('Shipyard', { state })))
    expect(new Set(stages).size).toBe(4)
  })

  it('empty the launch pad while the rocket is away', () => {
    expect(sig(draw('Spaceport', { state: 'empty' }))).not.toBe(sig(draw('Spaceport')))
  })
})

describe('wear and weather', () => {
  it('lays snow on the top of a roof without changing the silhouette', () => {
    const plain = draw('House', { tier: 3 })
    const snowy = snowOn(plain)
    expect(sig(snowy)).not.toBe(sig(plain))
    for (let i = 0; i < plain.px.length; i++) expect(snowy.px[i] === 0).toBe(plain.px[i] === 0)
  })

  it('cracks a worn building inside its outline, differently by variant', () => {
    const plain = draw('House', { tier: 3 })
    const worn = wornOn(plain, 1)
    expect(sig(worn)).not.toBe(sig(plain))
    expect(sig(wornOn(plain, 2))).not.toBe(sig(worn))
    for (let i = 0; i < plain.px.length; i++) {
      expect(worn.px[i] === 0).toBe(plain.px[i] === 0)
      if (plain.px[i] === INK) expect(worn.px[i]).toBe(INK)
    }
  })
})

describe('homes of each branch era', { timeout: 60_000 }, () => {
  const VARIANTS = [0, 1, 2, 3, 4, 5, 6, 7]
  const drawn = ERA_BRANCHES.filter((b) => b.name in BRANCH_HOMES)
  const homesOf = (era: number, step: number) => {
    const looks = new Set<string>()
    for (const kind of HOMES) {
      if (HOME_KIND_ERA[kind] > step) continue
      for (const variant of VARIANTS) looks.add(sig(draw(kind, { era, variant })))
    }
    return looks
  }

  it('has homes only for branch eras that exist', () => {
    const known = new Set(ERA_BRANCHES.map((b) => b.name))
    expect(Object.keys(BRANCH_HOMES).filter((name) => !known.has(name))).toEqual([])
  })

  it('houses a branch era with no homes of its own as its step', () => {
    const plain = ERA_BRANCHES.find((b) => !(b.name in BRANCH_HOMES))
    if (!plain) return
    const era = lookIndex(ERA_ORDER[plain.step], plain.name)
    expect(sig(draw('House', { era }))).toBe(sig(draw('House', { era: plain.step })))
  })

  it('keeps a home kind that belongs to a later era in that era', () => {
    const era = lookIndex('stone', 'bone_winter')
    expect(sig(draw('Skyscraper', { era }))).toBe(sig(draw('Skyscraper', { era: 1 })))
  })

  it('shares no home between a branch era and any era or other branch', () => {
    const owner = new Map<string, string>()
    const shared: string[] = []
    const claim = (name: string, looks: Set<string>) => {
      for (const look of looks) {
        const other = owner.get(look)
        if (other) shared.push(`${name} shares a home with ${other}`)
        else owner.set(look, name)
      }
    }
    ERA_ORDER.forEach((name, era) => claim(name, homesOf(era, era)))
    for (const b of drawn) claim(b.name, homesOf(lookIndex(ERA_ORDER[b.step], b.name), b.step))
    expect([...new Set(shared)]).toEqual([])
  })

  it('builds at least two forms of house in each drawn branch era', () => {
    for (const b of drawn) {
      const era = lookIndex(ERA_ORDER[b.step], b.name)
      const forms = new Set(VARIANTS.map((variant) => sig(draw('House', { era, variant }))))
      expect(forms.size, b.name).toBeGreaterThanOrEqual(2)
    }
  })
})

describe('homes of each branch era, on every plot', { timeout: 60_000 }, () => {
  const drawn = ERA_BRANCHES.filter((b) => b.name in BRANCH_HOMES)
  const kindsAt = (step: number) => HOMES.filter((kind) => HOME_KIND_ERA[kind] <= step)

  it('fit the cell the map bakes them into, on any plot up to four by four', () => {
    const misfits: string[] = []
    for (const b of drawn) {
      const era = lookIndex(ERA_ORDER[b.step], b.name)
      for (const kind of kindsAt(b.step))
        for (let fw = 1; fw <= 4; fw++)
          for (let fh = 1; fh <= 4; fh++)
            for (let variant = 0; variant < 2; variant++) {
              const a = draw(kind, { era, variant, fw, fh })
              if (a.w > fw * 8 + 16 || a.h > fh * 8 + 26)
                misfits.push(`${b.name} ${kind} ${fw}x${fh} v${variant}: ${a.w}x${a.h}`)
            }
    }
    expect(misfits).toEqual([])
  })

  it('carry their tribe’s roof colour wherever their step’s own homes do', () => {
    const roofs = ['tile', 'slate', 'moss', 'straw'] as const
    const tinted = (kind: string, era: number, variant: number) =>
      new Set(roofs.map((roof) => sig(draw(kind, { era, variant, roof })))).size === roofs.length
    const plain: string[] = []
    for (const b of drawn) {
      const era = lookIndex(ERA_ORDER[b.step], b.name)
      for (const kind of kindsAt(b.step).filter(
        (k) => HOME_KIND_ERA[k] === 0 || HOME_KIND_ERA[k] === b.step || k === 'House',
      ))
        for (let variant = 0; variant < 2; variant++)
          if (
            homeBranch(look(kind, { era, variant })) &&
            tinted(kind, b.step, variant) &&
            !tinted(kind, era, variant)
          )
            plain.push(`${b.name} ${kind} v${variant}`)
    }
    expect(plain).toEqual([])
  })
})
