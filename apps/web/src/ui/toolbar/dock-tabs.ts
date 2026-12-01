import { t, type MessageKey } from '../../i18n'
import type { BrushSize, TabDef } from '../../simulation/actions/manifest'
import { BUILTIN_ACTIONS, REGISTRY, subscribeRegistry } from '../../simulation/actions/registry'
import { SANDBOX_CATEGORIES, type SandboxCategory, type SandboxTool } from '../../simulation/sandbox'

/**
 * Layout of the world dock. Each tab is a category word on the bar and lists the sandbox
 * categories it holds; every one of those becomes a group chip, and the open group's tools fill
 * the bar's single row.
 */
export interface DockTab {
  id: string
  /** A `dock.tabs` key: the word on the bar. */
  label: MessageKey
  icon: string
  /** A `dock.tabTips` key: the tooltip. */
  tip: MessageKey
  groups: string[]
}

function dockTab(tab: TabDef): DockTab {
  return {
    id: tab.id,
    label: tab.name as MessageKey,
    icon: tab.icon,
    tip: tab.tip as MessageKey,
    groups: tab.groups,
  }
}

export const DOCK_TABS: DockTab[] = REGISTRY.tabs.map(dockTab)

subscribeRegistry(() => {
  DOCK_TABS.splice(0, DOCK_TABS.length, ...REGISTRY.tabs.map(dockTab))
})

/** Time controls live in the bar's time control rather than in a tab. */
export const TIME_CATEGORY_ID = 'time'

/** Every speed the time tools offer, slowest first: the time control's list. */
export function speedTools(): SandboxTool[] {
  const time = SANDBOX_CATEGORIES.find((c) => c.id === TIME_CATEGORY_ID)?.tools ?? []
  return time
    .filter((t) => t.time?.control === 'speed' && typeof t.time.mult === 'number')
    .sort((a, b) => (a.time?.mult ?? 0) - (b.time?.mult ?? 0))
}

/**
 * Brush sizes: the size shown (tiles from the centre to the edge, counting the centre) and the brush
 * value it sets. Each has its own button, and − and + step between them, so every press of either
 * lands on a size the bar lights up.
 */
export const BRUSH_SIZES: ReadonlyArray<BrushSize> = BUILTIN_ACTIONS.brush?.sizes ?? []

export const LARGE_BRUSH_SIZES: ReadonlyArray<BrushSize> = BUILTIN_ACTIONS.brush?.largeSizes ?? []

export function isLargeBrush(value: number): boolean {
  return LARGE_BRUSH_SIZES.some(([, v]) => v === value) || value > (BRUSH_SIZES.at(-1)?.[1] ?? 0)
}

export function brushTiles(value: number): number {
  return [...BRUSH_SIZES, ...LARGE_BRUSH_SIZES].find(([, v]) => v === value)?.[0] ?? value + 1
}

/**
 * The brush value one step from `value` in `direction` (+1 bigger), or null at the end of the sizes.
 * A value between two sizes steps to the nearest size in the direction asked for.
 */
export function nextBrush(value: number, direction: 1 | -1): number | null {
  const values = [...BRUSH_SIZES, ...LARGE_BRUSH_SIZES].map(([, v]) => v)
  if (direction > 0) return values.find((v) => v > value) ?? null
  const below = values.filter((v) => v < value)
  return below.length ? below[below.length - 1] : null
}

export function groupsFor(tabId: string): SandboxCategory[] {
  const tab = DOCK_TABS.find((t) => t.id === tabId) ?? DOCK_TABS[0]
  return tab.groups.flatMap((id) => SANDBOX_CATEGORIES.filter((c) => c.id === id))
}

/** A tab's word in the active language. */
export function tabLabel(id: string): string {
  const tab = DOCK_TABS.find((x) => x.id === id)
  return tab ? t(tab.label) : id
}

/** A group's name in the active language. The life group's name is only its chip's: see groupLabel. */
export function groupName(group: SandboxCategory): string {
  const key = group.name ?? (`dock.groups.${group.id}` as MessageKey)
  const text = t(key)
  // t() hands back the key itself when no text exists for it.
  return text === key ? group.label : text
}

/** What a group's chip on the bar says. The life tab's own group is its people. */
export function groupLabel(group: SandboxCategory): string {
  return group.id === 'life' ? t('dock.peopleGroup') : groupName(group)
}

/** The tab and group a tool sits in on the bar, or null for a tool the bar does not show. */
export function toolPlace(toolId: string): { tab: string; group: string } | null {
  for (const tab of DOCK_TABS) {
    const group = groupsFor(tab.id).find((g) => g.tools.some((tool) => tool.id === toolId))
    if (group) return { tab: tab.id, group: group.id }
  }
  return null
}

/** The group a tab opens on: the remembered one while it is still in the tab, else its first. */
export function resolveGroup(tabId: string, remembered: string | null | undefined): string {
  const groups = groupsFor(tabId)
  return groups.find((g) => g.id === remembered)?.id ?? groups[0]?.id ?? ''
}

const GROUP_STORAGE_KEY = 'thb-sandbox-groups'

/** The last group opened in each tab, from browser storage (empty when storage is unavailable). */
export function readRememberedGroups(): Record<string, string> {
  try {
    const raw: unknown = JSON.parse(window.localStorage.getItem(GROUP_STORAGE_KEY) ?? '{}')
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {}
    return Object.fromEntries(
      Object.entries(raw).filter((entry): entry is [string, string] => typeof entry[1] === 'string'),
    )
  } catch {
    return {}
  }
}

/** Remembers the group opened in a tab, and returns the updated record. */
export function rememberGroup(
  remembered: Readonly<Record<string, string>>,
  tabId: string,
  groupId: string,
): Record<string, string> {
  const next = { ...remembered, [tabId]: groupId }
  try {
    window.localStorage.setItem(GROUP_STORAGE_KEY, JSON.stringify(next))
  } catch {
    // The bar still works when browser storage is unavailable; it just forgets on reload.
  }
  return next
}

/**
 * Tools added since the last release. A tab and a group that hold one the player has not seen
 * show a "new" mark; opening the group marks its new tools seen. Remove an id once it is old news.
 */
export const NEW_TOOL_IDS: readonly string[] = [
  'ice',
  'mineral',
  'ash',
  'raise_land',
  'lower_land',
  'biome_volcanic',
  'bless_soil',
  'spring',
  'bountiful_hunt',
  'era_iron',
  'era_classical',
  'era_industrial',
  'nuke',
  'black_hole',
  'sinkhole',
  'acid_rain',
  'horde',
  'heat_wave',
  'owl',
  'eagle',
  'snake',
  'crocodile',
  'bless_river',
  'bless_forest',
  'talent',
  'era_stone',
  'era_bronze',
  'era_medieval',
  'era_modern',
  'tribe_food',
  'tribe_tools',
  'migrate_tribe',
  'trade_gift',
  'goat',
  'elephant',
  'monkey',
  'lava',
  'lion',
  'zebra',
  'polar_bear',
  'kangaroo',
  'frost',
  'boat',
]

const SEEN_NEW_STORAGE_KEY = 'thb-seen-new-tools'

function unseenIn(groups: readonly SandboxCategory[], seen: ReadonlySet<string>): string[] {
  const here = new Set(groups.flatMap((c) => c.tools.map((t) => t.id)))
  return NEW_TOOL_IDS.filter((id) => here.has(id) && !seen.has(id))
}

/** The new tools a tab holds that the player has not seen yet. */
export function unseenNewTools(tabId: string, seen: ReadonlySet<string>): string[] {
  return unseenIn(groupsFor(tabId), seen)
}

/** The new tools one group holds that the player has not seen yet. */
export function unseenNewToolsInGroup(groupId: string, seen: ReadonlySet<string>): string[] {
  return unseenIn(
    SANDBOX_CATEGORIES.filter((c) => c.id === groupId),
    seen,
  )
}

/**
 * The new tools seen so far, from browser storage. A player with no record has never seen the dock
 * before, so nothing in it is new to them: the current new tools start out seen, and the marks only
 * appear for tools added after that. Without storage the marks are hidden too, since they could
 * never be cleared.
 */
export function readSeenNewTools(): Set<string> {
  try {
    const raw = window.localStorage.getItem(SEEN_NEW_STORAGE_KEY)
    if (raw === null) {
      const first = new Set(NEW_TOOL_IDS)
      window.localStorage.setItem(SEEN_NEW_STORAGE_KEY, JSON.stringify([...first]))
      return first
    }
    const ids: unknown = JSON.parse(raw)
    return new Set(Array.isArray(ids) ? ids.filter((id): id is string => typeof id === 'string') : [])
  } catch {
    return new Set(NEW_TOOL_IDS)
  }
}

/** Marks the new tools in a group as seen, and returns the updated set. */
export function markNewToolsSeen(groupId: string, seen: ReadonlySet<string>): Set<string> {
  const next = new Set(seen)
  for (const id of unseenNewToolsInGroup(groupId, seen)) next.add(id)
  if (next.size === seen.size) return next
  try {
    window.localStorage.setItem(SEEN_NEW_STORAGE_KEY, JSON.stringify([...next]))
  } catch {
    // The mark simply shows again next visit when storage is unavailable.
  }
  return next
}

/**
 * Tab ids and groups older docks used, mapped to the tab that now holds their tools.
 * The dock went from many small tabs to five; the old one-tab-per-category dock is covered too.
 */
const RETIRED_GROUPS: Record<string, string> = {
  powers: 'resources',
  divine: 'resources',
  helpful: 'resources',
  disasters: 'deadly',
  // Tab ids that were merged: their groups now sit in the tabs named here.
  animals: 'life',
  wild: 'life',
  safari: 'life',
  heavens: 'nature',
  miracles: 'nature',
  tribes: 'world',
  maps: 'world',
}

/** Resolve a stored tab id, accepting the category ids older saves used. */
export function resolveTab(saved: string | null): string {
  const id = saved !== null ? (RETIRED_GROUPS[saved] ?? saved) : null
  const tab = DOCK_TABS.find((t) => t.id === id || (id !== null && t.groups.includes(id)))
  return tab ? tab.id : DOCK_TABS[0].id
}
