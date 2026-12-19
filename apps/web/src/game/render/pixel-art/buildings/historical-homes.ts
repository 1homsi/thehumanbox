import type { Art } from '../art.ts'
import { C, INK } from '../palette.ts'
import type { HistoricalStyle } from '../../../model/historical-styles.ts'
import { fixtureColours, litFixtureColours, spaceFixtures } from './space-fixtures.ts'
import { longFixtures } from './long-fixtures.ts'

const longNight = { ...litFixtureColours, W: C.gold5, S: C.grey5, s: C.grey3, Y: C.gold4 }

// Small fixtures against the wall. Preserve the footprint, door and tribe-coloured roof.
export function historicalHome(a: Art, style: HistoricalStyle, variant: number, night: number) {
  const x = variant % 2 ? a.w - 6 : 1
  const y = a.h - 2
  // Some late homes crop to twelve pixels; the six-column stamp still fits.
  const late = longFixtures[style.name]
  if (late && a.w >= 7 && y + 1 >= late.length) {
    const top = y + 1 - late.length
    // Separate small moving parts from the wall without filling sky or gaps.
    for (const [j, row] of late.entries()) {
      for (let i = 0; i < row.length; i++) {
        if (row[i] === '.') continue
        const edge = x + i + (variant % 2 ? -1 : 1)
        if (a.get(edge, top + j)) a.set(edge, top + j, INK)
        if (night && row[i] === '*' && a.get(x + i, top + j - 1)) a.set(x + i, top + j - 1, C.gold4)
      }
    }
    return a.stamp(late, x, top, night ? longNight : fixtureColours)
  }
  if (a.w < 14 || y < 9) return a
  const rows = spaceFixtures[style.name]
  if (rows) return a.stamp(rows, x, y + 1 - rows.length, night ? litFixtureColours : fixtureColours)
  const lamp = night ? C.gold5 : C.blue4
  // Small working fixtures, anchored to the entrance rather than the roof.
  switch (style.name) {
    case 'Granaries':
      return a
        .rect(x, y - 5, 6, 5, INK)
        .rect(x + 1, y - 4, 4, 3, C.tan3)
        .hline(x, y - 5, 6, C.gold4)
        .dots(x + 1, y - 6, 4, 2, C.gold5)
        .set(x + 1, y, C.tan1)
        .set(x + 4, y, C.tan1)
    case 'Caravans':
      return a
        .rect(x, y - 4, 6, 3, C.tan1)
        .rect(x + 1, y - 6, 4, 3, C.tan5)
        .hline(x, y - 3, 6, C.red4)
        .rect(x, y - 1, 2, 2, INK)
        .rect(x + 4, y - 1, 2, 2, INK)
    case 'Aqueducts':
      return a
        .rect(x, y - 5, 6, 2, C.grey5)
        .vline(x, y - 3, 4, C.grey7)
        .vline(x + 5, y - 3, 4, C.grey7)
        .hline(x, y - 6, 6, C.blue4)
        .vline(x + 3, y - 4, 4, C.blue4)
        .hline(x + 1, y, 4, C.blue2)
    case 'Guilds':
      return a
        .vline(x, y - 8, 9, INK)
        .hline(x, y - 8, 6, C.tan1)
        .rect(x + 1, y - 7, 5, 5, C.red3)
        .hline(x + 2, y - 6, 3, C.gold5)
        .vline(x + 3, y - 5, 2, C.gold5)
    case 'Universities':
      return a
        .rect(x, y - 4, 6, 4, C.tan1)
        .rect(x, y - 5, 6, 3, C.tan5)
        .vline(x + 3, y - 5, 3, C.tan3)
        .hline(x, y - 1, 6, INK)
        .set(x + 4, y - 2, C.red4)
    case 'Sanitation':
      return a
        .rect(x + 1, y - 6, 2, 7, INK)
        .vline(x + 2, y - 5, 5, C.green4)
        .hline(x, y - 7, 5, C.tan1)
        .hline(x + 3, y - 4, 3, C.grey7)
        .set(x + 5, y - 2, C.blue4)
        .hline(x + 3, y, 3, C.blue2)
    case 'Mass Transit':
      return a
        .vline(x + 2, y - 8, 9, INK)
        .rect(x, y - 8, 5, 4, C.red4)
        .hline(x + 1, y - 7, 3, C.tan5)
        .hline(x + 1, y - 2, 5, C.grey6)
        .set(x + 5, y - 1, INK)
    case 'Telemedicine':
      return a
        .rect(x, y - 6, 6, 6, INK)
        .rect(x + 1, y - 5, 4, 4, C.green2)
        .vline(x + 2, y - 5, 3, lamp)
        .hline(x + 1, y - 4, 3, lamp)
    case 'Earth Observation':
      return a
        .vline(x + 2, y - 5, 6, INK)
        .hline(x, y - 4, 5, C.grey7)
        .hline(x + 1, y - 3, 3, C.grey5)
        .set(x, y - 5, C.grey8)
        .set(x + 4, y - 5, C.grey8)
        .set(x + 2, y - 7, lamp)
    case 'Mission Control':
      return a
        .rect(x, y - 4, 6, 5, INK)
        .rect(x + 1, y - 3, 4, 2, C.blue2)
        .dots(x + 1, y - 3, 4, 2, lamp)
        .vline(x + 4, y - 8, 4, C.grey6)
        .set(x + 4, y - 9, C.red4)
  }
  if (style.name === 'Commerce') {
    // Stall, striped awning and baskets at the street edge.
    a.rect(x, y - 6, 6, 7, INK)
      .rect(x + 1, y - 4, 4, 3, C.tan1)
      .hline(x, y - 6, 6, C.red4)
    a.dots(x, y - 6, 6, 2, C.tan5)
      .dots(x, y - 5, 6, 2, C.gold4)
      .hline(x, y - 1, 6, C.tan3)
    a.set(x + 1, y - 2, C.green4)
      .set(x + 3, y - 2, C.red4)
      .set(x + 4, y - 2, C.gold5)
    return a
  }
  if (style.name === 'Public Works') {
    // Masonry arcade and paved threshold.
    const edge = a.w - 2
    a.hline(1, y, a.w - 2, C.grey5).dots(1, y, a.w - 2, 3, C.grey3)
    for (const side of [1, edge - 2]) {
      a.rect(side, y - 7, 3, 7, INK)
        .vline(side + 1, y - 6, 6, C.grey7)
        .hline(side, y - 7, 3, C.grey8)
      a.hline(side, y - 1, 3, C.grey6)
    }
    return a
  }
  if (style.name === 'Power Grid') {
    a.vline(x + 2, y - 10, 11, INK)
      .vline(x + 3, y - 9, 9, C.grey5)
      .hline(x, y - 9, 6, INK)
    a.set(x + 1, y - 10, C.blue4).set(x + 4, y - 10, C.blue4)
    a.rect(x + 3, y - 8, 3, 4, INK).rect(x + 4, y - 7, 1, 2, lamp)
    if (night) a.hline(x + 3, y - 4, 3, C.gold4)
    return a
  }
  switch (style.station) {
    case 'garden':
      a.rect(x, y - 2, 5, 3, INK).hline(x + 1, y - 1, 3, C.tan3)
      for (const i of [0, 2, 4])
        a.vline(x + i, y - 4 - (i === 2 ? 2 : 0), i === 2 ? 4 : 2, C.green2).set(
          x + i,
          y - 4 - (i === 2 ? 2 : 0),
          style.step === 1 ? C.gold5 : C.green5,
        )
      break
    case 'pottery':
      a.rect(x, y - 3, 5, 4, INK)
        .rect(x + 1, y - 3, 3, 3, C.red4)
        .hline(x + 1, y - 4, 3, C.tan4)
        .set(x + 1, y - 2, C.gold5)
      break
    case 'loom':
      a.rect(x, y - 5, 5, 6, INK)
        .rect(x + 1, y - 4, 3, 4, C.tan5)
        .dots(x + 1, y - 4, 3, 2, C.red3)
        .hline(x + 1, y - 2, 3, C.red4)
      break
    case 'archive':
      a.rect(x, y - 6, 5, 7, INK)
        .rect(x + 1, y - 5, 3, 4, C.tan5)
        .hline(x + 1, y - 4, 2, C.tan1)
        .set(x + 2, y - 2, C.red3)
      break
    case 'press':
      a.rect(x, y - 6, 4, 7, INK).rect(x + 1, y - 5, 2, 5, style.step >= 6 ? C.grey4 : C.red2)
      a.hline(x, y - 7, 4, C.grey2).hline(x + 1, y - 2, 2, night ? C.gold4 : C.gold2)
      break
    case 'radio':
      a.vline(x + 2, y - 8, 8, INK)
        .hline(x, y - 7, 5, C.grey7)
        .hline(x + 1, y - 5, 3, C.grey6)
      a.rect(x, y - 3, 5, 4, INK)
        .rect(x + 1, y - 2, 3, 2, lamp)
        .set(x + 3, y - 1, C.blue2)
      break
    case 'console':
      a.rect(x, y - 6, 5, 7, INK).rect(x + 1, y - 5, 3, 5, C.blue2)
      for (const dy of [2, 4]) a.hline(x + 1, y - dy, 3, lamp).set(x + 2, y - dy, C.blue3)
      break
    case 'orrery':
      a.vline(x + 2, y - 5, 6, INK).hline(x, y, 5, INK)
      if (style.step < 8)
        a.hline(x, y - 4, 3, C.tan2)
          .hline(x + 1, y - 5, 3, C.gold4)
          .hline(x + 3, y - 6, 2, C.blue4)
      else
        a.hline(x + 1, y - 4, 3, C.grey5)
          .hline(x, y - 5, 5, C.grey8)
          .set(x, y - 6, C.grey7)
          .set(x + 4, y - 6, C.grey7)
          .set(x + 2, y - 7, lamp)
      break
  }
  return a
}
