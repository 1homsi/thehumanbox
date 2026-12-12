import type { EraLife } from '../../model/era-life'

const ink = '#201c29',
  rim = '#aa9882',
  ivory = '#fff0c9'
export function futurePalette({ panel, accent }: EraLife) {
  return {
    wall: panel,
    wallShade: '#191e32',
    wallHighlight: accent,
    floor: '#394050',
    floorPlank: '#313748',
    floorShade: '#212636',
    outside: '#10111d',
  }
}

// A working household station sits in the back left alcove, clear of the people.
export function paintStation(c: CanvasRenderingContext2D, style: EraLife, t: number, day: boolean) {
  const { station, accent: a, panel: p, material } = style
  const tick = Math.floor(t / (180 * style.pace))
  const wave = Math.round(3 * Math.sin(tick * 0.55))
  const box = (x: number, y: number, w: number, h: number, color: string) => {
    c.fillStyle = color
    c.fillRect(32 + x, 29 + y, w, h)
  }
  const lit = day ? a : rim
  box(-1, 29, 35, 4, '#211a2390')
  box(1, 22, 30, 10, ink)
  box(3, 23, 26, 7, p)
  box(1, 22, 30, 2, rim)
  for (let i = 0; i < 2; i++) {
    box(4 + i * 13, 25, 11, 5, ink)
    box(7 + i * 13, 26, 5, 1, a)
  }
  switch (station) {
    case 'pottery':
      for (const [x, h] of [
        [2, 10],
        [13, 16],
        [24, 8],
      ]) {
        box(x + 2, 22 - h, 4, h, p)
        box(x, 25 - h, 8, h - 4, '#ba6541')
        box(x, 22 - h, 8, 2, a)
        box(x, 27 - h, 8, 2, a)
        box(x + 1, 26 - h, 1, 3, ivory)
      }
      break
    case 'loom':
      box(1, 1, 30, 20, ink)
      box(3, 3, 26, 16, p)
      for (let i = 0; i < 8; i++) box(5 + i * 3, 2, 1, 16, ivory)
      for (let i = 0; i < 4; i++) box(4, 12 + i * 2, 24, 2, i % 2 ? a : '#bb4949')
      box(11 + (day ? wave * 3 : 0), 9, 9, 3, a)
      break
    case 'archive':
      box(0, 0, 32, 22, ink)
      for (let j = 0; j < 2; j++)
        for (let i = 0; i < 7; i++) {
          const h = 6 + ((i + j) % 4),
            x = 2 + i * 4,
            y = 10 + j * 10 - h
          box(x, y, 3, h, [p, a, '#6a9a88', '#ad5c48'][(i + j) % 4])
          box(x, y + 2, 3, 1, ivory)
        }
      break
    case 'press':
      box(3, 1, 5, 21, ink)
      box(4, 2, 24, 4, p)
      box(7, 2, 21, 1, a)
      box(17, 6, 4, 7 + wave, rim)
      box(12, 12 + wave, 14, 4, ink)
      box(11, 19, 16, 3, a)
      box(3, 7, 6, 6, rim)
      box(5, 9, 2, 2, ink)
      break
    case 'radio':
      box(3, 5, 26, 17, ink)
      box(5, 7, 22, 13, p)
      for (let i = 0; i < 5; i++) box(7, 9 + i * 2, 9, 1, ink)
      box(18, 9, 7, 4, ivory)
      box(21 + wave, 9, 1, 4, '#cc4934')
      box(19, 15, 4, 4, a)
      break
    case 'console':
      box(13, 16, 6, 6, rim)
      box(1, 0, 30, 18, ink)
      box(3, 2, 26, 13, '#172e39')
      for (let i = 0; i < 6; i++) {
        const h = day ? 3 + Math.round(3 * Math.sin(tick + i)) + (i % 4) : 1
        box(5 + i * 4, 14 - h, 2, h, lit)
      }
      box(5, 20, 22, 2, ivory)
      break
    case 'garden':
      box(1, 1, 30, 21, '#172e39')
      box(2, 2, 28, 2, a)
      box(2, 18, 28, 3, p)
      for (let i = 0; i < 3; i++) {
        const x = 7 + i * 9,
          y = 10 - (i % 2) * 3
        box(x, y, 1, 18 - y, '#9ccc72')
        box(x - 3, y + 2, 3, 3, '#5fba67')
        box(x + 1, y + 1, 3, 2, '#93dd70')
        box(x - 1, y - 2, 3, 3, a)
        box(x, 4 + ((tick + 3 * i) % 10), 1, 2, '#93ebff')
      }
      break
    case 'orrery':
    case 'portal': {
      const ring = station === 'portal'
      box(14, 15, 4, 7, rim)
      box(8, 20, 16, 2, p)
      for (let i = 0; i < 32; i++) {
        const u = (i * Math.PI) / 16
        box(
          15 + Math.round(13 * Math.cos(u)),
          10 + Math.round((ring ? 10 : 5) * Math.sin(u)),
          2,
          2,
          i === tick % 32 ? ivory : ring ? a : rim,
        )
      }
      box(12, 7, 8, 8, ring ? ink : a)
      box(14 + wave, 9, 3, 3, ivory)
      if (!ring)
        box(14 + Math.round(12 * Math.cos(tick * 0.22)), 9 + Math.round(5 * Math.sin(tick * 0.22)), 4, 4, a)
      break
    }
    case 'shrine':
      for (let i = -3; i <= 3; i++) box(15 + i * 2, 9 + Math.abs(i) * 2, 2, 14 - Math.abs(i) * 4, a)
      for (const x of [3, 26]) {
        box(x, 15, 3, 7, ivory)
        box(x + 1, 11 + (tick % 2), 2, 4, '#ffac42')
      }
      break
  }
  // A pair of ceramic vessels or a bank of inset lockers.
  if (material === 'laser' || material === 'crystal' || material === 'motor') {
    box(129, 4, 30, 31, ink)
    for (const x of [131, 145]) {
      box(x, 6, 12, 27, p)
      box(x + 2, 8, 8, 3, a)
      box(x + 2, 21, 8, 1, ink)
      box(x + 5, 18, 2, 2, ivory)
    }
    // Lit work surface and upholstered seat
    box(48, 67, 48, 14, ink)
    box(50, 69, 44, 9, p)
    box(51, 78, 42, 1, a)
    for (let i = 0; i < 3; i++) {
      box(113 + i * 15, 83, 14, 10, p)
      box(113 + i * 15, 83, 14, 2, a)
    }
    if (day) for (let i = 0; i < 4; i++) box(60 + i * 5, 73, 3, 1 + ((tick + i) % 4), a)
  } else {
    for (const x of [134, 148]) {
      box(x, 1, 6, 7, p)
      box(x - 1, 3, 8, 4, a)
      box(x, 0, 6, 2, ink)
    }
  }
  // Matching woven runner, pillow and wall inlay.
  box(47, 5, 50, 12, ink)
  box(48, 6, 48, 10, p)
  box(50, 7, 10, 7, ivory)
  for (let i = 0; i < 5; i++) box(65 + i * 6, 6, 2, 10, a)
  box(50, -24, 44, 6, p)
  style.motif.forEach((note, i) => box(53 + i * 10, -24, 5, 1 + (note % 6), a))
  if (material === 'laser' || material === 'crystal' || material === 'motor') {
    // A luminous cooktop replaces the open hearth.
    box(0, 83, 32, 31, ink)
    box(2, 85, 28, 26, p)
    for (const x of [5, 18]) {
      box(x, 88, 9, 8, a)
      box(x + 2, 90, 5, 4, ink)
    }
    box(5, 99, 22, 10, ink)
    box(7, 101, 18, 2, rim)
    box(8 + (tick % 13), 105, 4, 1, a)
  }
}
