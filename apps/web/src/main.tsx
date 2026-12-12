import './splash/lifecycle'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { ErrorBoundary } from './ui/ErrorBoundary'
import { initAnalytics, refreshAnalyticsContext } from './shared/observability'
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
