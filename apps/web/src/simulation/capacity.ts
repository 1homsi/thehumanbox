export const capacityOptions = [350, 500, 1000, 2000, 3000, 3500, 5000]
export const capacityEvent = 'humanbox:population-limit'
const key = 'humanbox.populationLimit'

export function readCapacity() {
  try {
    const limit = Number(localStorage.getItem(key))
    if (capacityOptions.includes(limit)) return limit
  } catch {
    // Storage can be disabled for a private session.
  }
  return 1000
}

export function saveCapacity(limit: number) {
  if (!capacityOptions.includes(limit)) return
  try {
    localStorage.setItem(key, String(limit))
  } catch {
    // Still apply the choice to this running world.
  }
  window.dispatchEvent(new CustomEvent(capacityEvent, { detail: limit }))
}
