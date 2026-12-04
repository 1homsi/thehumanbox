import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { ErrorBoundary } from './ui/ErrorBoundary'
import { initAnalytics, refreshAnalyticsContext } from './shared/observability'
import { reloadAppSafely } from './simulation/worldSource'
import { isDesktopStartupPending } from './shared/desktopStartup'
import { getLocale, initI18n } from './i18n'
import { openEmptyWorldTabFromUrl } from './shared/empty-world'
import { visitInfo } from './shared/visits'

openEmptyWorldTabFromUrl(window.location.search)
// Before anything marks the game as seen (the welcome card does on its first click), so a first visit reads as one.
visitInfo()
initAnalytics()

// The chosen language loads before the first render; it never blocks for long
// and falls back to English.
void initI18n()
  .then(() => {
    refreshAnalyticsContext()
    // The desktop shell's menus, tray and dialogs follow the language the game
    // shows. A failed report only leaves the shell in its last language.
    window.thbDesktop?.app?.setLocale?.(getLocale())?.catch(() => {})
  })
  .finally(() => {
    createRoot(document.getElementById('root')!).render(
      <ErrorBoundary>
        <App />
      </ErrorBoundary>,
    )
  })

function hideSplash() {
  const splash = document.getElementById('thb-splash')
  if (!splash) return
  splash.classList.add('hide')
  setTimeout(() => splash.parentNode?.removeChild(splash), 400)
}
window.addEventListener('thb-world-ready', hideSplash, { once: true })
// A local WebAssembly world routinely needs several seconds to boot, so the
// reload hint waits long enough that it only appears when startup is stuck.
setTimeout(() => {
  const hint = document.getElementById('thb-splash-hint')
  const reload = document.getElementById('thb-splash-reload')
  if (hint && !document.getElementById('thb-splash')?.classList.contains('hide')) {
    hint.classList.add('show')
  }
  const startupPending = isDesktopStartupPending(!!window.thbDesktop, window.location.search)
  if (startupPending && reload) reload.hidden = true
  if (!startupPending) reload?.addEventListener('click', () => reloadAppSafely())
}, 15_000)
// No timer hides the splash: it goes when the world is ready or its start failed (App dispatches thb-world-ready
// for both). Hiding it early only swapped it for a bare "starting your world…" screen (#923); a stuck start keeps
// the splash with the hint and reload button above.

type SnapshotProgress = { loaded: number; total: number | null }
window.addEventListener('thb-snapshot-progress', (e: Event) => {
  const detail = (e as CustomEvent<SnapshotProgress>).detail
  const bar = document.getElementById('thb-progress-bar')
  const text = document.getElementById('thb-progress-text')
  const wrap = bar?.parentElement
  if (!bar || !text || !wrap) return

  const kb = (n: number) => (n / 1024).toFixed(0)
  // The word comes from the splash table in index.html, so it matches the language the splash shows.
  const word =
    (window as Window & { thbSplash?: { downloading?: string } }).thbSplash?.downloading ?? 'downloading'
  if (detail.total) {
    wrap.classList.remove('indeterminate')
    const pct = Math.min(100, Math.round((detail.loaded / detail.total) * 100))
    bar.style.width = pct + '%'
    text.textContent = `${word} · ${kb(detail.loaded)} / ${kb(detail.total)} kb`
  } else {
    text.textContent = `${word} · ${kb(detail.loaded)} kb`
  }
})
