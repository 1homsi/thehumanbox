/**
 * The key a keyboard event names, lowercased, or null when there is none to act on. Safari sends
 * some key events with no `key` at all (autofill, input-method composition, synthetic events), and
 * a key pressed while an input method is composing belongs to that input method.
 */
export function keyName(event: { key?: string | null; isComposing?: boolean }): string | null {
  if (event.isComposing || typeof event.key !== 'string' || event.key === '') return null
  return event.key.toLowerCase()
}

/**
 * The key a key-up releases, lowercased, or null when it names none. Unlike `keyName` it does not skip
 * a key released while an input method is composing: a key held from before the composition began
 * still has to be let go.
 */
export function releasedKeyName(event: { key?: string | null }): string | null {
  if (typeof event.key !== 'string' || event.key === '') return null
  return event.key.toLowerCase()
}

/** What a game key does, or null for keys the game does not use. */
export type ShortcutAction =
  | { kind: 'speed'; tool: 'normal' | 'fast2' | 'fast4' | 'fast10' }
  | { kind: 'prayer' }
  | { kind: 'brink' }
  | { kind: 'brush'; delta: 1 | -1 }
  | { kind: 'help' }
  | { kind: 'mute' }

const SPEEDS = { '1': 'normal', '2': 'fast2', '3': 'fast4', '4': 'fast10' } as const

export function shortcutFor(event: {
  key?: string | null
  isComposing?: boolean
  metaKey?: boolean
  ctrlKey?: boolean
  altKey?: boolean
}): ShortcutAction | null {
  if (event.metaKey || event.ctrlKey || event.altKey) return null
  const key = keyName(event)
  if (key === null) return null
  if (key in SPEEDS) return { kind: 'speed', tool: SPEEDS[key as keyof typeof SPEEDS] }
  if (key === 'p') return { kind: 'prayer' }
  if (key === 'b') return { kind: 'brink' }
  if (key === '-') return { kind: 'brush', delta: -1 }
  if (key === '=' || key === '+') return { kind: 'brush', delta: 1 }
  if (key === '?') return { kind: 'help' }
  if (key === 'm') return { kind: 'mute' }
  return null
}

/**
 * The shortcut a game key should run, or null. The key list and the sound are
 * not sandbox tools, so `?` and `M` still answer when the sandbox controls are
 * off (a hosted world, or a desktop profile that changed while the list was
 * open); every other game key needs them.
 */
export function gameKeyAction(
  event: {
    key?: string | null
    isComposing?: boolean
    metaKey?: boolean
    ctrlKey?: boolean
    altKey?: boolean
  },
  sandboxControlsEnabled: boolean,
): ShortcutAction | null {
  const action = shortcutFor(event)
  if (!action) return null
  if (action.kind !== 'help' && action.kind !== 'mute' && !sandboxControlsEnabled) return null
  return action
}

/**
 * Keys typed into a field or a dialog belong to it, not to the game. A button is not a field: it keeps
 * focus after a click, and the game keys (? and the tool hotkeys) must still answer after one.
 */
export function typingTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null
  return (
    !!el &&
    (!!el.closest?.('input, textarea, select, dialog, [role="dialog"]') || el.isContentEditable === true)
  )
}

export function viewKeyAction(event: {
  key?: string | null
  isComposing?: boolean
  metaKey?: boolean
  ctrlKey?: boolean
  altKey?: boolean
  target: EventTarget | null
}): 'hide' | 'previous' | 'next' | null {
  if (event.metaKey || event.ctrlKey || event.altKey || typingTarget(event.target)) return null
  const key = keyName(event)
  if (key === 'h') return 'hide'
  if (key === '[') return 'previous'
  if (key === ']') return 'next'
  return null
}

/**
 * Escape that something else already used: a Radix dialog or the palette (they `preventDefault`), a field,
 * a dialog the player is typing in, or the open key help. It must not also disarm the tool or leave photo mode.
 */
export function escapeHandledElsewhere(
  event: { defaultPrevented: boolean; target: EventTarget | null },
  helpOpen: boolean,
): boolean {
  if (event.defaultPrevented || helpOpen || typingTarget(event.target)) return true
  return !!(event.target as HTMLElement | null)?.closest?.('dialog')
}

/**
 * With the map itself focused (a button inside it is not the map) its camera takes `+`, `=` and `-` as zoom, so the brush keys leave them alone;
 * anywhere else they resize the brush.
 */
export function mapOwnsZoomKeys(target: EventTarget | null): boolean {
  return !!(target as HTMLElement | null)?.classList?.contains('map2d-world')
}

export const SHORTCUT_HELP: ReadonlyArray<[string, string]> = [
  ['1 2 3 4', 'speed 1× 2× 4× 10×'],
  [', .', 'slower or faster'],
  ['space', 'pause or play'],
  ['/', 'find a tool'],
  ['⌘S', 'save the world (Ctrl+S off a Mac)'],
  ['P', 'answer the most urgent prayer'],
  ['B', 'go to the next tribe on the brink'],
  ['[ ]', 'previous or next person'],
  ['- =', 'smaller or larger brush (zoom out or in while the map has focus)'],
  ['M', 'turn the sound off or on'],
  ['?', 'show or hide this list'],
  ['H', 'hide the interface'],
  ['W A S D ← ↑ → ↓', 'move the map (while the map has focus)'],
  ['0', 'fit the world'],
  ['double-click', 'zoom in on that spot (with Shift, zoom out)'],
  ['Q E R T Y U I O F G', 'pick the first ten tools on the bar'],
]

/**
 * Whether a right-click should put the held tool down instead of opening the browser's menu: only
 * on the map itself (not its own controls), and only while a tool is held. Anywhere else, or with no tool, the menu is
 * left alone.
 */
export function rightClickDisarms(target: EventTarget | null, toolArmed: boolean): boolean {
  const node = target as { closest?: (selector: string) => unknown } | null
  if (!toolArmed || typeof node?.closest !== 'function') return false
  // The map's own controls (zoom, fit, hover cards) sit inside it but are not the map.
  return node.closest('.map2d-world') !== null && node.closest('[data-map-ui]') === null
}
