import { create } from 'zustand'
const key = 'thb-placement-haptics'
function load() {
  try {
    return localStorage.getItem(key) === '1'
  } catch {
    return false
  }
}
export const useHaptics = create<boolean>(() => load())
useHaptics.subscribe((on) => {
  try {
    localStorage.setItem(key, on ? '1' : '0')
  } catch {
    /* Session only. */
  }
})
let last = -Infinity
export function placementPulse(now = performance.now()) {
  if (!useHaptics.getState() || now - last < 150 || typeof navigator.vibrate !== 'function') return
  last = now
  try {
    navigator.vibrate(12)
  } catch {
    /* Vibration may be disabled by the browser. */
  }
}
