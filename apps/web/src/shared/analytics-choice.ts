/** Whether the player lets the game send analytics. On until they turn it off in settings. */
export const ANALYTICS_KEY = 'thb-analytics'

export function readAnalyticsChoice(): boolean {
  try {
    return window.localStorage.getItem(ANALYTICS_KEY) !== 'off'
  } catch {
    return true
  }
}

/** Remembers the choice; false when this browser would forget it. */
export function saveAnalyticsChoice(on: boolean): boolean {
  try {
    if (on) window.localStorage.removeItem(ANALYTICS_KEY)
    else window.localStorage.setItem(ANALYTICS_KEY, 'off')
    return true
  } catch {
    return false
  }
}

const SDK_KEY = /^(__)?ph_/

/** Removes what the analytics SDK keeps in this browser: its random visitor id, session and own opt-out note. */
export function forgetAnalyticsId(): void {
  for (const area of ['localStorage', 'sessionStorage'] as const) {
    try {
      const store = window[area]
      const keys = Array.from({ length: store.length }, (_, i) => store.key(i))
      for (const key of keys) if (key && SDK_KEY.test(key)) store.removeItem(key)
    } catch {
      /* storage is off, so nothing was kept in it */
    }
  }
  const host = window.location.hostname
  const domains = ['', ...host.split('.').map((_, i, parts) => `; domain=.${parts.slice(i).join('.')}`)]
  for (const pair of document.cookie.split(';')) {
    const name = pair.split('=')[0]!.trim()
    if (!SDK_KEY.test(name)) continue
    for (const domain of domains) document.cookie = `${name}=; path=/; max-age=0${domain}`
  }
}
