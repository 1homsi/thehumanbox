import { describe, expect, it } from 'vitest'
import {
  PAIR_TOOLS,
  SANDBOX_CATEGORIES,
  canPlaceAlongDrag,
  canSendSandboxCommand,
  isSandboxViewControlActive,
  type SandboxTool,
} from './sandbox'

const TOOLS = SANDBOX_CATEGORIES.flatMap((c) => c.tools)
const toolNamed = (id: string) => TOOLS.find((t) => t.id === id)

describe('dragging a placement tool', () => {
  it('places a single-place tool along the drag', () => {
    expect(canPlaceAlongDrag(toolNamed('smite'))).toBe(true)
  })

  it('does not place pair tools, which need two clicks', () => {
    expect(canPlaceAlongDrag(toolNamed('marry'))).toBe(false)
    expect(Object.keys(PAIR_TOOLS).every((id) => !canPlaceAlongDrag(toolNamed(id)))).toBe(true)
  })

  it('does not place follow or name, which act on the person under one point', () => {
    expect(canPlaceAlongDrag(toolNamed('follow'))).toBe(false)
    expect(canPlaceAlongDrag(toolNamed('name'))).toBe(false)
  })

  it('does not place instant tools, view toggles, or no tool', () => {
    const instant = TOOLS.find((t) => t.mode === 'instant')
    expect(instant).toBeDefined()
    expect(canPlaceAlongDrag(instant)).toBe(false)
    expect(canPlaceAlongDrag(null)).toBe(false)
    expect(canPlaceAlongDrag(undefined)).toBe(false)
    const noBuild: SandboxTool = { id: 'x', label: 'x', icon: 'x', mode: 'point' }
    expect(canPlaceAlongDrag(noBuild)).toBe(false)
  })
})

describe('sandbox command permission', () => {
  it('allows commands for a browser-owned world', () => {
    expect(canSendSandboxCommand('wasm', false, false)).toBe(true)
  })

  it('allows commands for a desktop app connected to its local simulation', () => {
    expect(canSendSandboxCommand('native', true, true)).toBe(true)
  })

  it('rejects commands for the shared remote world in every renderer', () => {
    expect(canSendSandboxCommand('native', false, false)).toBe(false)
    expect(canSendSandboxCommand('native', true, false)).toBe(false)
  })
})

describe('sandbox map controls', () => {
  it('marks only the selected data overlay active', () => {
    const population = { control: 'overlay' as const, value: 'density' as const }
    expect(isSandboxViewControlActive(population, 'density', {})).toBe(true)
    expect(isSandboxViewControlActive(population, 'hazard', {})).toBe(false)
    expect(isSandboxViewControlActive(population, null, {})).toBe(false)
  })

  it('reads map flags independently from overlays', () => {
    const borders = { control: 'flag' as const, value: 'territory' as const }
    expect(isSandboxViewControlActive(borders, null, { territory: true })).toBe(true)
    expect(isSandboxViewControlActive(borders, 'density', { territory: false })).toBe(false)
  })
})

describe('tribe tools', () => {
  it('merge takes two clicks and sends both places as one command', () => {
    const cmd = PAIR_TOOLS.merge_tribes.build({ x: 10, y: 12 }, { x: 40, y: 41 })
    expect(cmd).toEqual({ cmd: 'merge_tribes', ax: 10, ay: 12, bx: 40, by: 41 })
  })

  it('split founds a tribe from the people near the click, a bigger brush takes more', () => {
    const life = SANDBOX_CATEGORIES.find((c) => c.id === 'life')?.tools ?? []
    const split = life.find((t) => t.id === 'split_tribe')
    expect(split?.build?.(30, 31, 1)).toEqual({ cmd: 'split_tribe', x: 30, y: 31, radius: 4 })
    expect(split?.build?.(30, 31, 3)).toEqual({ cmd: 'split_tribe', x: 30, y: 31, radius: 6 })
  })
})
