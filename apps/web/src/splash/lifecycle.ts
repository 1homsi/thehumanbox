import { reloadAppSafely } from '../simulation/worldSource'
import { isDesktopStartupPending } from '../shared/desktopStartup'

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
  const text = document.getElementById('thb-progress-text')
  if (!text) return

  const kb = (n: number) => (n / 1024).toFixed(0)
  // The word comes from the splash locale table, so it matches the language the splash shows.
  const word =
    (window as Window & { thbSplash?: { downloading?: string } }).thbSplash?.downloading ?? 'downloading'
  if (detail.total) {
    const pct = Math.min(100, Math.round((detail.loaded / detail.total) * 100))
    text.textContent = `${word} · ${pct}%`
  } else {
    text.textContent = `${word} · ${kb(detail.loaded)} kb`
  }
})
