import { describe, expect, it } from 'vitest'
import { PAIR_TOOLS, SANDBOX_CATEGORIES } from '../../simulation/sandbox'
import { DOCK_TABS, TIME_CATEGORY_ID, groupsFor, resolveGroup, resolveTab, speedTools } from './dock-tabs'
import { fxForCommand } from '../../game/render/action-fx/fx-kinds'

const dockCategories = SANDBOX_CATEGORIES.filter((c) => c.id !== TIME_CATEGORY_ID)
const dockTools = dockCategories.flatMap((c) => c.tools)

describe('dock layout stays complete as tools are added', () => {
  it('places every tool category in exactly one tab', () => {
    for (const category of dockCategories) {
      const tabs = DOCK_TABS.filter((tab) => tab.groups.includes(category.id))
      expect(
        tabs.map((t) => t.id),
        `category ${category.id}`,
      ).toHaveLength(1)
    }
  })

  it('only references categories that exist', () => {
    for (const tab of DOCK_TABS) {
      expect(groupsFor(tab.id)).toHaveLength(tab.groups.length)
    }
  })

  it('makes every tool do something when used', () => {
    // Follow is a camera action, and the pair tools take two clicks, so neither builds a command here.
    const clientOnly = new Set(['follow', 'marry', 'name', 'merge_tribes', 'trade_gift'])
    for (const tool of dockTools) {
      if (tool.mode === 'point') {
        if (!clientOnly.has(tool.id)) {
          const command = tool.build?.(120, 80, 2)
          expect(command, `point tool ${tool.id} builds a command`).toBeDefined()
          expect(command).toMatchObject({ x: 120, y: 80 })
          expect(fxForCommand(command!), `point tool ${tool.id} plays an effect`).not.toBeNull()
        } else if (PAIR_TOOLS[tool.id]) {
          const command = PAIR_TOOLS[tool.id].build({ x: 1, y: 2 }, { x: 3, y: 4 })
          expect(fxForCommand(command), `pair tool ${tool.id} plays an effect`).toMatchObject({ x: 3, y: 4 })
        }
      } else {
        expect(tool.fire ?? tool.time ?? tool.view, `instant tool ${tool.id} has an action`).toBeDefined()
      }
    }
  })

  it('offers gift food and gift tool as life tools that send a gift to the person nearest the click', () => {
    const life = SANDBOX_CATEGORIES.find((c) => c.id === 'life')?.tools ?? []
    expect(life.find((t) => t.id === 'gift_food')?.build?.(10, 20, 2)).toEqual({
      cmd: 'gift',
      x: 10,
      y: 20,
      radius: 4,
      what: 'food',
    })
    expect(life.find((t) => t.id === 'gift_tool')?.build?.(10, 20, 2)).toEqual({
      cmd: 'gift',
      x: 10,
      y: 20,
      radius: 4,
      what: 'tool',
    })
  })

  it('offers every speed time tool in the time control, and nothing else', () => {
    const time = SANDBOX_CATEGORIES.find((c) => c.id === TIME_CATEGORY_ID)?.tools ?? []
    const speeds = time.filter((t) => t.time?.control === 'speed')
    expect(new Set(speedTools().map((t) => t.id))).toEqual(new Set(speeds.map((t) => t.id)))
  })

  it('opens a tab on its remembered group, or its first while that group is not in the tab', () => {
    expect(resolveGroup('life', 'animals')).toBe('animals')
    expect(resolveGroup('life', 'sky')).toBe('life')
    expect(resolveGroup('nature', undefined)).toBe('terrain')
    expect(resolveGroup('deadly', null)).toBe('bad')
  })

  it('restores tabs saved by older docks', () => {
    expect(resolveTab('animals')).toBe('life')
    expect(resolveTab('wild')).toBe('life')
    expect(resolveTab('birds')).toBe('life')
    expect(resolveTab('terrain')).toBe('nature')
    expect(resolveTab('heavens')).toBe('nature')
    expect(resolveTab('miracles')).toBe('nature')
    expect(resolveTab('helpful')).toBe('helpful')
    expect(resolveTab('powers')).toBe('helpful')
    expect(resolveTab('good')).toBe('helpful')
    expect(resolveGroup('resources', 'good')).toBe('resources')
    expect(resolveTab('disasters')).toBe('deadly')
    expect(resolveTab('tribes')).toBe('world')
    expect(resolveTab('maps')).toBe('world')
    expect(resolveTab('nonsense')).toBe('life')
    expect(resolveTab(null)).toBe('life')
  })
})
