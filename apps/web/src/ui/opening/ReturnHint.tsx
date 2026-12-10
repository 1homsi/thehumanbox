import { useEffect, useRef, useState } from 'react'
import { formatNumber, t } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { calendarAt } from '../../game/model/calendar'
import { returnHint, type ReturnHint as Hint } from '../../game/model/return-hint'
import { tribeHome } from '../../game/model/tribe-peril'
import { useCameraFocus } from '../../state/camera-focus'
import { useOpeningGuide } from '../../state/opening-guide'
import { useUIStore } from '../../state/store'
import { useTutorial } from '../../state/tutorial'
import { toolById } from '../../simulation/sandbox'
import { trackEvent } from '../../shared/observability'
import { visitInfo } from '../../shared/visits'
import { screenBusy } from '../toasts/screenBusy'
import { ToolSprite } from '../toolbar/ToolSprite'
import { toolName } from '../toolbar/tool-tips'
import { returnHintLine, returnPeopleLine } from './opening-lines'

/** Away at least this long counts as coming back; a reload or a language change does not. */
export const RETURN_GAP_HOURS = 1
/** Visible seconds the line stays before it goes by itself. */
export const RETURN_HINT_SECONDS = 40
/** How often it looks for a clear screen, and the wait that lets the resumed world's first frames arrive. */
const CHECK_MS = 1_500

const SELF = '.return-hint'

interface Props {
  world: WorldState | null
  /** The world was loaded from this browser's save, not made fresh. */
  resumed: boolean
  /** Picks up a dock tool while looking at a spot; without it (no powers) a tribe in peril gets "go to" instead. */
  onPickToolAt?: (toolId: string, at: { x: number; y: number }) => void
  /** Hours since the game was last on screen; null on a first visit. */
  hoursAway?: number | null
}

/**
 * A returning player's world opens where they left it, with one line low over the map: the year, and the one
 * thing worth doing next, with a button that does it. It waits for anything else on screen, shows once per
 * visit, and goes when used, closed, or after its time.
 */
export function ReturnHint({ world, resumed, onPickToolAt, hoursAway = visitInfo().hoursSinceLast }: Props) {
  const [hint, setHint] = useState<Hint | null>(null)
  const [closed, setClosed] = useState(false)
  /** Where the hint's tribe lived when the hint appeared, for "go to" after they have died out. */
  const [savedHome, setSavedHome] = useState<{ x: number; y: number } | null>(null)
  const [seconds, setSeconds] = useState(0)
  const opening = useOpeningGuide((s) => s.beat !== null)
  const tutorial = useTutorial((s) => s.step !== null)
  const worldRef = useRef(world)
  worldRef.current = world

  const away = hoursAway !== null && hoursAway >= RETURN_GAP_HOURS
  const waiting = resumed && away && !closed && !hint && !!world && !opening && !tutorial
  useEffect(() => {
    if (!waiting) return
    const id = window.setInterval(() => {
      const w = worldRef.current
      if (!w || screenBusy(SELF)) return
      const picked = returnHint(w)
      if (!picked) return
      setHint(picked)
      setSavedHome('tribe' in picked ? tribeHome(w, picked.tribe) : null)
      trackEvent('return_hint_shown', { kind: picked.kind, hours_away: Math.round(hoursAway ?? 0) })
    }, CHECK_MS)
    return () => window.clearInterval(id)
  }, [waiting, hoursAway])

  const showing = !!hint && !closed
  useEffect(() => {
    if (!showing) return
    const id = window.setInterval(() => {
      if (!screenBusy(SELF)) setSeconds((s) => s + 1)
    }, 1000)
    return () => window.clearInterval(id)
  }, [showing])

  // An opening replayed from Settings, or the tutorial, takes over the same spot: the hint gives way for good.
  useEffect(() => {
    if (!hint || closed || !(opening || tutorial)) return
    setClosed(true)
    trackEvent('return_hint_closed', { kind: hint.kind, how: 'replaced' })
  }, [hint, closed, opening, tutorial])

  useEffect(() => {
    if (!hint || closed || seconds < RETURN_HINT_SECONDS) return
    setClosed(true)
    trackEvent('return_hint_closed', { kind: hint.kind, how: 'timeout' })
  }, [hint, closed, seconds])

  if (!hint || closed || !world) return null

  const close = () => {
    setClosed(true)
    trackEvent('return_hint_closed', { kind: hint.kind, how: 'close' })
  }
  const use = (go: () => void, extra?: { action: string }) => {
    trackEvent('return_hint_used', { kind: hint.kind, ...extra })
    setClosed(true)
    go()
  }
  const goTo = (tribe: string) => {
    const w = worldRef.current
    const home = (w ? tribeHome(w, tribe) : null) ?? savedHome
    useUIStore.getState().setFocus(`lineage:${tribe}`)
    if (home) useCameraFocus.getState().focusTile(Math.round(home.x), Math.round(home.y))
  }

  const people = returnPeopleLine(world)
  let action: { label: string; icon?: string; run: () => void } | null = null
  if (hint.kind === 'peril') {
    const tool = onPickToolAt ? toolById(hint.tool) : undefined
    action = tool
      ? {
          label: toolName(tool),
          icon: tool.icon,
          run: () => {
            // The tribe may have died out since the line appeared: then there is nobody to help, so the button
            // only goes to where they lived (or does nothing when nothing is left of them).
            const w = worldRef.current
            const living = !!w?.organisms.some((o) => o.alive !== false && o.lineage_id === hint.tribe)
            const home = w && living ? tribeHome(w, hint.tribe) : null
            if (!home) return goTo(hint.tribe)
            useUIStore.getState().setFocus(`lineage:${hint.tribe}`)
            onPickToolAt!(tool.id, { x: Math.round(home.x), y: Math.round(home.y) })
          },
        }
      : { label: t('dialogs.returning.show', { tribe: hint.name }), run: () => goTo(hint.tribe) }
  } else if (hint.kind === 'goal') {
    action = { label: t('dialogs.goals.title'), run: () => useUIStore.getState().openGoals() }
  } else if (hint.kind !== 'empty') {
    action = { label: t('dialogs.returning.show', { tribe: hint.name }), run: () => goTo(hint.tribe) }
  }

  return (
    <div className="opening-caption return-hint" role="status" aria-live="polite">
      <p className="opening-line">
        <strong className="return-hint-year">
          {t('dialogs.returning.title', { year: formatNumber(calendarAt(world.tick).year) })}
        </strong>{' '}
        {people && `${people} `}
        {returnHintLine(hint)}
      </p>
      {action && (
        <button type="button" className="lang-btn primary opening-try" onClick={() => use(action.run)}>
          {action.icon && <ToolSprite icon={action.icon} size={16} />}
          {action.label}
        </button>
      )}
      <button
        type="button"
        className="lang-btn return-hint-chronicles"
        onClick={() => use(() => useUIStore.getState().openChronicles(), { action: 'chronicles' })}
      >
        {t('dialogs.chronicles.title')}
      </button>
      <button type="button" className="opening-skip" onClick={close}>
        {t('dialogs.opening.done')}
      </button>
    </div>
  )
}
