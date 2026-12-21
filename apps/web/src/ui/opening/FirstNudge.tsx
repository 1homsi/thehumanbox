import { useEffect, useRef, useState } from 'react'
import { t } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { trackEvent } from '../../shared/observability'
import { firstSession } from '../../shared/visits'
import { useOpeningGuide } from '../../state/opening-guide'
import { useUIStore } from '../../state/store'
import { useTutorial } from '../../state/tutorial'
import { chronicleCounts } from '../modals/chronicles-tab'
import { screenBusy } from '../toasts/screenBusy'

export const FIRST_NUDGE_KEY = 'thb-first-nudge-seen-v1'
export const FIRST_NUDGE_AFTER_SECONDS = 180
export const FIRST_NUDGE_SECONDS = 30

const SELF = '.first-nudge'

function seen(): boolean {
  try {
    return window.localStorage.getItem(FIRST_NUDGE_KEY) === '1'
  } catch {
    return true
  }
}

function markSeen() {
  try {
    window.localStorage.setItem(FIRST_NUDGE_KEY, '1')
  } catch {
    return
  }
}

function openedHistory(): boolean {
  const s = useUIStore.getState()
  return s.showChronicles || s.showStats
}

interface Props {
  world: WorldState | null
  firstVisit?: boolean
}

export function FirstNudge({ world, firstVisit = firstSession() }: Props) {
  const [eligible] = useState(() => firstVisit && !seen() && !openedHistory())
  const [opened, setOpened] = useState(false)
  const [shown, setShown] = useState(false)
  const [closed, setClosed] = useState(false)
  const worldRef = useRef(world)
  worldRef.current = world

  useEffect(() => {
    if (!eligible) return
    return useUIStore.subscribe(() => {
      if (!openedHistory()) return
      // Kept, so a reload later in the first session does not point at a screen already found.
      markSeen()
      setOpened(true)
    })
  }, [eligible])

  const waiting = eligible && !opened && !shown
  useEffect(() => {
    if (!waiting) return
    let played = 0
    const id = window.setInterval(() => {
      if (document.hidden) return
      played += 1
      if (played < FIRST_NUDGE_AFTER_SECONDS) return
      if (useOpeningGuide.getState().beat !== null || useTutorial.getState().step !== null) return
      const w = worldRef.current
      if (!w || screenBusy(SELF)) return
      const { lives, history } = chronicleCounts(w.story_history, w.headlines)
      if (lives + history === 0) return
      markSeen()
      setShown(true)
      trackEvent('first_nudge_shown', { screen: 'chronicles', played_seconds: played })
    }, 1000)
    return () => window.clearInterval(id)
  }, [waiting])

  const showing = shown && !closed
  useEffect(() => {
    if (!showing) return
    let seconds = 0
    const id = window.setInterval(() => {
      if (screenBusy(SELF)) return
      seconds += 1
      if (seconds < FIRST_NUDGE_SECONDS) return
      setClosed(true)
      trackEvent('first_nudge_closed', { how: 'timeout' })
    }, 1000)
    return () => window.clearInterval(id)
  }, [showing])

  useEffect(() => {
    if (!showing || !opened) return
    setClosed(true)
    trackEvent('first_nudge_closed', { how: 'opened' })
  }, [showing, opened])

  if (!showing) return null

  const close = () => {
    setClosed(true)
    trackEvent('first_nudge_closed', { how: 'close' })
  }
  const open = () => {
    setClosed(true)
    trackEvent('first_nudge_used', { screen: 'chronicles' })
    useUIStore.getState().openChronicles()
  }

  return (
    <div className="update-toast first-nudge" role="status" aria-live="polite">
      <div className="update-toast__body">
        <div className="update-toast__title">{t('panels.firstNudge.title')}</div>
        <div className="update-toast__sub">{t('panels.firstNudge.body')}</div>
      </div>
      <button type="button" className="update-toast__cta" onClick={open}>
        {t('panels.firstNudge.open')}
      </button>
      <button
        type="button"
        className="update-toast__close"
        onClick={close}
        aria-label={t('panels.firstNudge.dismiss')}
      >
        ×
      </button>
    </div>
  )
}
