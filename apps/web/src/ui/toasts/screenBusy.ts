import { useUIStore } from '../../state/store'

/** How often a due toast looks again while something else holds the screen. */
export const TOAST_RETRY_MS = 5_000
/** Cards a first-visit toast waits behind: the welcome, the opening, the tour, any dialog, and the other toasts. */
const BUSY =
  '.welcome-modal, .opening-caption, .thb-shepherd, .thb-modal, .desktop-toast, .update-toast, .mobile-banner'

let cards: Element[] | null = null
let watcher: MutationObserver | null = null

function isElement(node: Node): node is Element {
  return node.nodeType === 1
}

function touchesCards(records: MutationRecord[], known: Element[]): boolean {
  for (const record of records) {
    if (record.type === 'attributes') {
      const target = record.target
      if (isElement(target) && (known.includes(target) || target.matches(BUSY))) return true
      continue
    }
    for (const node of record.addedNodes) {
      if (isElement(node) && (node.matches(BUSY) || node.querySelector(BUSY) !== null)) return true
    }
    if (record.removedNodes.length > 0 && known.some((card) => !card.isConnected)) return true
  }
  return false
}

function busyCards(): Element[] {
  if (!watcher && typeof MutationObserver !== 'undefined') {
    watcher = new MutationObserver((records) => {
      if (cards && touchesCards(records, cards)) cards = null
    })
    watcher.observe(document, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ['class'],
    })
    cards = null
  }
  if (!watcher) return [...document.querySelectorAll(BUSY)]
  const pending = watcher.takeRecords()
  if (cards && pending.length > 0 && touchesCards(pending, cards)) cards = null
  if (!cards) cards = [...document.querySelectorAll(BUSY)]
  return cards
}

/**
 * True while a toast should hold off: something else is up, the tab is hidden, or the player is in photo mode or hid
 * the UI. A card that is already showing passes its own selector as `self`, so it does not count as something else.
 */
export function screenBusy(self?: string): boolean {
  const { photoMode, hideUI } = useUIStore.getState().viewFlags
  if (document.hidden || photoMode || hideUI) return true
  const up = busyCards()
  if (!self) return up.length > 0
  return up.some((card) => !card.matches(self))
}
