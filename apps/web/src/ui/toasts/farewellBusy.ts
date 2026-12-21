import { isPhoneViewport } from '../../shared/phone'
import { useUIStore } from '../../state/store'
import { panelOpen } from './screenBusy'

/** Cards that share the farewell's corner, or that a new player should finish first. */
const AHEAD =
  '.welcome-modal, .opening-caption, .thb-shepherd, .desktop-toast:not(.farewell-card), .mobile-banner'
/** The card and its margins, in CSS pixels. */
const CARD_ROOM = 372

/** Whether the panels open at the sides leave the card a place of its own over the map. */
function roomBesidePanels(): boolean {
  const left = document.querySelector('.panel-left.open')
  const right = [...document.querySelectorAll('.person-drawer, .panel-right.open')]
  if (!left && right.length === 0) return true
  const from = left?.getBoundingClientRect().right ?? 0
  const to = Math.min(window.innerWidth, ...right.map((panel) => panel.getBoundingClientRect().left))
  return to - from >= CARD_ROOM
}

/**
 * True while a farewell should wait. The prayer hint gives way to it, and on a wide screen the update
 * notice sits in the other corner, so neither holds it back.
 */
export function farewellBusy(): boolean {
  const { photoMode, hideUI } = useUIStore.getState().viewFlags
  if (document.hidden || photoMode || hideUI || panelOpen() || !roomBesidePanels()) return true
  if (isPhoneViewport() && document.querySelector('.update-toast:not(.prayer-hint)')) return true
  return document.querySelector(AHEAD) !== null
}
