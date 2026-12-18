import { useEffect, useRef, useState } from 'react'
import { REPO_URL } from '../../shared/links'
import { trackEvent } from '../../shared/observability'
import { shareWorldCard } from '../../shared/shareWorld'
import type { WorldState } from '../../shared/types'
import { freshWorldUsesHeadStart, type WorldStartMode } from '../../simulation/worldStart'
import { ToolSprite } from '../toolbar/ToolSprite'
import { panelOpen, screenBusy, TOAST_RETRY_MS } from './screenBusy'
import { rememberStarPromptTrigger } from './starPromptSession'
import { t } from '../../i18n'

export const STAR_PROMPT_KEY = 'thb-star-prompt-v2'
/** v1 stored a bare 'shown' | 'dismissed' | 'starred'; a star or a dismissal is carried over. */
export const LEGACY_STAR_PROMPT_KEY = 'thb-star-prompt-v1'
// A one-minute floor keeps the prompt off the opening beat. After that, a first settlement may
// ask at once; one that happens sooner waits for the floor. Otherwise the timer asks at five
// minutes, around the median session length, and borrows the title of a first invented word,
// coup or war if one happened. Those come too early and too often to own the only ask: a first
// word nearly always beat the first camp to it.
export const STAR_MIN_PLAY_MS = 60_000
export const STAR_DELAY_MIN_MS = 5 * 60_000
// One ask per player, kept in localStorage. A dismissal, a star, or a prompt that was
// already shown is not repeated, across world restarts, new worlds, reloads and tabs.
export const STAR_MAX_ASKS = 1

export type StarPromptTrigger =
  'first_settlement' | 'first_word' | 'first_war' | 'first_coup' | 'timer' | 'panel_closed'
const PLAY_KEY = 'thb-star-visible-ms'

type StarPromptState = {
  asks: number
  starred?: boolean
  dismissedAt?: number
}

type ReadResult = { ok: true; state: StarPromptState | null } | { ok: false }

type SignatureSet = Set<string>

type MomentWatch = {
  tick: number
  hasSettlementData: boolean
  seenSettlement: boolean
  startingLineages: Set<string>
  words: { hasData: boolean; starting: SignatureSet }
  wars: { hasData: boolean; starting: SignatureSet }
  coups: { hasData: boolean; starting: SignatureSet }
}

function writeState(state: StarPromptState): boolean {
  try {
    window.localStorage.setItem(STAR_PROMPT_KEY, JSON.stringify(state))
    return true
  } catch {
    return false
  }
}

function remember(state: StarPromptState): ReadResult {
  if (!writeState(state)) return { ok: false }
  return { ok: true, state }
}

function readState(): ReadResult {
  try {
    const raw = window.localStorage.getItem(STAR_PROMPT_KEY)
    const legacy = window.localStorage.getItem(LEGACY_STAR_PROMPT_KEY)
    if (!raw) {
      // Players who already starred or dismissed under v1 are not asked again.
      if (legacy === 'starred') return remember({ asks: 1, starred: true })
      if (legacy === 'dismissed') return remember({ asks: 1, dismissedAt: Date.now() })
      return { ok: true, state: null }
    }
    const parsed = JSON.parse(raw) as StarPromptState
    if (typeof parsed.asks !== 'number') return { ok: true, state: null }
    // A tab still on the v1 bundle can record a star or a dismissal after v2 state exists.
    if (!parsed.starred && legacy === 'starred') return remember({ ...parsed, starred: true })
    if (!parsed.starred && parsed.dismissedAt === undefined && legacy === 'dismissed') {
      return remember({ ...parsed, asks: Math.max(parsed.asks, 1), dismissedAt: Date.now() })
    }
    return { ok: true, state: parsed }
  } catch {
    return { ok: false }
  }
}

/** True when the prompt must stay hidden: already handled, or storage is unusable. */
function alreadyAsked(): boolean {
  const read = readState()
  if (!read.ok) return true
  const state = read.state
  if (!state) return false
  if (state.starred || state.dismissedAt !== undefined) return true
  // A previous show still counts: re-asking people who already saw it would dilute clicks.
  return state.asks >= STAR_MAX_ASKS
}

function hasSettlement(world: WorldState): boolean {
  return world.settlements?.some((settlement) => settlement.tier >= 1) ?? false
}

/** Tribes with a standing camp (tier one or more). The census holds one settlement per tribe. */
function settlementLineages(world: WorldState): Set<string> {
  return new Set(
    (world.settlements ?? [])
      .filter((settlement) => settlement.tier >= 1)
      .map((settlement) => settlement.lineage_id),
  )
}

/**
 * A camp standing for a tribe that had none when the session began: a new tribe founding one,
 * or a starting tribe that opened without a camp building its first.
 */
function hasNewSettlement(world: WorldState, startingLineages: Set<string>): boolean {
  return (
    world.settlements?.some(
      (settlement) => settlement.tier >= 1 && !startingLineages.has(settlement.lineage_id),
    ) ?? false
  )
}

const wordSignatureCache = new WeakMap<object, SignatureSet>()
const coupSignatureCache = new WeakMap<object, SignatureSet>()
let lastWarSources: {
  battles: WorldState['battles']
  chronicle: WorldState['tribe_chronicle']
  nations: WorldState['nations']
  keys: SignatureSet
} | null = null
const newSignatureCache = new WeakMap<SignatureSet, WeakMap<SignatureSet, boolean>>()

function wordSignatures(world: WorldState): SignatureSet | null {
  const source = world.lineage_words
  if (source === undefined) return null
  const cached = wordSignatureCache.get(source)
  if (cached) return cached
  const keys = new Set<string>()
  for (const [lineage, vocab] of Object.entries(source)) {
    for (const word of Object.keys(vocab)) keys.add(`${lineage}:${word}`)
  }
  wordSignatureCache.set(source, keys)
  return keys
}

function warSignatures(world: WorldState): SignatureSet | null {
  if (world.battles === undefined && world.tribe_chronicle === undefined && world.nations === undefined) {
    return null
  }
  const last = lastWarSources
  if (
    last &&
    last.battles === world.battles &&
    last.chronicle === world.tribe_chronicle &&
    last.nations === world.nations
  ) {
    return last.keys
  }
  const keys = new Set<string>()
  for (const battle of world.battles ?? []) keys.add(`battle:${battle.id}`)
  for (const [lineage, rows] of Object.entries(world.tribe_chronicle ?? {})) {
    for (const row of rows) {
      if (row.kind === 'war' || row.kind === 'raid') {
        keys.add(`chr:${lineage}:${row.tick}:${row.kind}:${row.other ?? ''}`)
      }
    }
  }
  for (const nation of world.nations ?? []) {
    for (const relation of nation.relations) {
      if (relation.status === 'war') keys.add(`nation:${nation.id}:${relation.with}`)
    }
  }
  lastWarSources = {
    battles: world.battles,
    chronicle: world.tribe_chronicle,
    nations: world.nations,
    keys,
  }
  return keys
}

function coupSignatures(world: WorldState): SignatureSet | null {
  const source = world.headlines
  if (source === undefined) return null
  const cached = coupSignatureCache.get(source)
  if (cached) return cached
  const keys = new Set<string>()
  for (const headline of source) {
    if (/coup/i.test(headline.text)) keys.add(`${headline.tick}:${headline.text}`)
  }
  coupSignatureCache.set(source, keys)
  return keys
}

function hasNewSignature(current: SignatureSet, starting: SignatureSet): boolean {
  if (current === starting) return false
  let byStarting = newSignatureCache.get(current)
  const cached = byStarting?.get(starting)
  if (cached !== undefined) return cached
  let found = false
  for (const item of current) {
    if (!starting.has(item)) {
      found = true
      break
    }
  }
  if (!byStarting) {
    byStarting = new WeakMap()
    newSignatureCache.set(current, byStarting)
  }
  byStarting.set(starting, found)
  return found
}

function snapshotMoments(world: WorldState): MomentWatch {
  const words = wordSignatures(world)
  const wars = warSignatures(world)
  const coups = coupSignatures(world)
  return {
    tick: world.tick,
    hasSettlementData: world.settlements !== undefined,
    seenSettlement: hasSettlement(world),
    startingLineages: settlementLineages(world),
    words: { hasData: words !== null, starting: words ?? new Set() },
    wars: { hasData: wars !== null, starting: wars ?? new Set() },
    coups: { hasData: coups !== null, starting: coups ?? new Set() },
  }
}

/** The one moment that may ask before the timer. */
function isFirstSettlement(
  world: WorldState,
  previous: MomentWatch,
  startMode: WorldStartMode | null,
): boolean {
  const headStart = startMode !== null && freshWorldUsesHeadStart(startMode)
  return headStart
    ? hasNewSettlement(world, previous.startingLineages)
    : previous.hasSettlementData && !previous.seenSettlement && hasSettlement(world)
}

type FallbackTrigger = 'first_word' | 'first_coup' | 'first_war'

/** Moments that only title the timer's ask. The game's own hook (a first word) ranks first. */
const FALLBACK_RANK: Record<FallbackTrigger, number> = { first_word: 3, first_coup: 2, first_war: 1 }

function fallbackTrigger(world: WorldState, previous: MomentWatch): FallbackTrigger | null {
  const words = wordSignatures(world)
  if (previous.words.hasData && words && hasNewSignature(words, previous.words.starting)) return 'first_word'
  const coups = coupSignatures(world)
  if (previous.coups.hasData && coups && hasNewSignature(coups, previous.coups.starting)) return 'first_coup'
  const wars = warSignatures(world)
  if (previous.wars.hasData && wars && hasNewSignature(wars, previous.wars.starting)) return 'first_war'
  return null
}

function startModeProps(startMode: WorldStartMode | null): { start_mode?: WorldStartMode } {
  return startMode ? { start_mode: startMode } : {}
}

function titleKey(
  trigger: StarPromptTrigger,
):
  | 'dialogs.toast.starSettlementTitle'
  | 'dialogs.toast.starWordTitle'
  | 'dialogs.toast.starWarTitle'
  | 'dialogs.toast.starCoupTitle'
  | 'dialogs.toast.starTitle' {
  if (trigger === 'first_settlement') return 'dialogs.toast.starSettlementTitle'
  if (trigger === 'first_word') return 'dialogs.toast.starWordTitle'
  if (trigger === 'first_war') return 'dialogs.toast.starWarTitle'
  if (trigger === 'first_coup') return 'dialogs.toast.starCoupTitle'
  return 'dialogs.toast.starTitle'
}

/**
 * Asks once per player for a star on GitHub. After a one-minute floor, the first settlement may
 * ask; otherwise a timer asks at five minutes, titled by a first invented word, coup or war seen
 * this world, if any. The ask is written to localStorage before the toast appears and checked
 * before every new world, so a restart, a new world, a reload or another tab never asks again.
 * Nothing is shown before the floor, before a world exists, or while another card is on screen.
 * A head-start world opens with settlements already standing, so there the settlement moment is
 * a camp for any tribe that had none when the session began.
 */
export function StarToast({
  world = null,
  startMode = null,
}: {
  world?: WorldState | null
  startMode?: WorldStartMode | null
}) {
  const [visible, setVisible] = useState(false)
  const [shown, setShown] = useState<{ trigger: StarPromptTrigger; playMs: number } | null>(null)
  const requestMoment = useRef<(trigger: StarPromptTrigger) => void>(() => undefined)
  const momentWatch = useRef<MomentWatch | null>(null)
  const fallbackMoment = useRef<FallbackTrigger | null>(null)
  const startModeRef = useRef(startMode)
  // Declared before the effects that read it, so they see this render's mode.
  useEffect(() => {
    startModeRef.current = startMode
  }, [startMode])
  const inWorld = world != null

  useEffect(() => {
    if (!inWorld || alreadyAsked()) return
    let played = 0
    try {
      const saved = Number(window.sessionStorage.getItem(PLAY_KEY))
      if (Number.isFinite(saved)) played = Math.min(STAR_DELAY_MIN_MS, Math.max(0, saved))
    } catch {
      /* The current world can still use its own clock. */
    }
    let since = document.hidden ? null : Date.now()
    const elapsed = () => played + (since === null ? 0 : Math.max(0, Date.now() - since))
    const checkpoint = () => {
      played = elapsed()
      since = document.hidden ? null : Date.now()
      try {
        window.sessionStorage.setItem(PLAY_KEY, String(played))
      } catch {
        /* optional */
      }
    }
    let timer: number | null = null
    let disposed = false
    let settled = false
    let pending: StarPromptTrigger | null = null

    const show = () => {
      timer = null
      const trigger = pending
      if (disposed || settled || !trigger) return
      const playMs = elapsed()
      if (playMs < STAR_MIN_PLAY_MS) {
        timer = window.setTimeout(show, STAR_MIN_PLAY_MS - playMs)
        return
      }
      if (screenBusy()) {
        timer = window.setTimeout(show, TOAST_RETRY_MS)
        return
      }
      // Another window may have handled the prompt while this one waited.
      if (alreadyAsked()) {
        settled = true
        return
      }
      const read = readState()
      if (!read.ok) {
        settled = true
        return
      }
      const asks = (read.state?.asks ?? 0) + 1
      settled = true
      // Record the ask before showing it, and show it only if storage really kept it:
      // storage that drops the write would otherwise ask again in the next world.
      if (!writeState({ ...read.state, asks }) || !alreadyAsked()) return
      const shownPlayMs = Math.max(0, Math.round(playMs))
      setShown({ trigger, playMs: shownPlayMs })
      setVisible(true)
      rememberStarPromptTrigger(trigger)
      trackEvent('star_prompt_shown', {
        trigger,
        play_ms: shownPlayMs,
        ask_number: asks,
        ...startModeProps(startModeRef.current),
      })
    }

    const request = (trigger: StarPromptTrigger) => {
      // The first due trigger owns this visit, even if its toast has to wait behind a modal.
      if (disposed || settled || pending !== null) return
      pending = trigger
      if (timer !== null) {
        window.clearTimeout(timer)
        timer = null
      }
      show()
    }

    // Another tab that records the ask (or a star or dismissal) settles this one at once.
    const onStorage = (event: StorageEvent) => {
      if (event.key !== null && event.key !== STAR_PROMPT_KEY) return
      if (!alreadyAsked()) return
      settled = true
      if (timer !== null) {
        window.clearTimeout(timer)
        timer = null
      }
    }

    const schedule = () => {
      if (timer !== null) window.clearTimeout(timer)
      timer = null
      if (settled || disposed || document.hidden) return
      if (pending) show()
      else
        timer = window.setTimeout(
          () => request(fallbackMoment.current ?? 'timer'),
          Math.max(0, STAR_DELAY_MIN_MS - elapsed()),
        )
    }
    const visibility = () => {
      checkpoint()
      schedule()
    }
    // Observe the panel before React handles the click, then check again
    // after it closes. Ordinary map clicks never trigger an early prompt.
    let pause: number | undefined
    const beforeClose = (event: Event) => {
      if (event instanceof KeyboardEvent && event.key !== 'Escape') return
      if (settled || elapsed() < 150_000 || !panelOpen()) return
      window.clearTimeout(pause)
      pause = window.setTimeout(() => {
        if (!panelOpen()) request(fallbackMoment.current ?? 'panel_closed')
      }, 350)
    }
    requestMoment.current = request
    window.addEventListener('storage', onStorage)
    window.addEventListener('pagehide', checkpoint)
    document.addEventListener('visibilitychange', visibility)
    const closeEvents = ['pointerdown', 'click', 'keydown']
    for (const event of closeEvents) document.addEventListener(event, beforeClose, true)
    schedule()
    return () => {
      checkpoint()
      window.clearTimeout(pause)
      window.removeEventListener('pagehide', checkpoint)
      document.removeEventListener('visibilitychange', visibility)
      for (const event of closeEvents) document.removeEventListener(event, beforeClose, true)
      disposed = true
      requestMoment.current = () => undefined
      window.removeEventListener('storage', onStorage)
      if (timer !== null) window.clearTimeout(timer)
    }
  }, [inWorld])

  useEffect(() => {
    if (!world) {
      momentWatch.current = null
      fallbackMoment.current = null
      return
    }
    const previous = momentWatch.current
    const settlements = world.settlements
    const found = hasSettlement(world)
    // The first census is a baseline, not news. This is what keeps a loaded save (and a world
    // that was already running when the page opened) from immediately producing a star prompt.
    if (previous === null || world.tick < previous.tick) {
      momentWatch.current = snapshotMoments(world)
      fallbackMoment.current = null
      return
    }
    const next: MomentWatch = {
      ...previous,
      tick: world.tick,
      hasSettlementData: previous.hasSettlementData || settlements !== undefined,
      seenSettlement: previous.seenSettlement || found,
      startingLineages: previous.hasSettlementData ? previous.startingLineages : settlementLineages(world),
    }
    const words = wordSignatures(world)
    if (!previous.words.hasData && words !== null) next.words = { hasData: true, starting: words }
    const wars = warSignatures(world)
    if (!previous.wars.hasData && wars !== null) next.wars = { hasData: true, starting: wars }
    const coups = coupSignatures(world)
    if (!previous.coups.hasData && coups !== null) next.coups = { hasData: true, starting: coups }

    const settled = isFirstSettlement(world, previous, startModeRef.current)
    const fallback = fallbackTrigger(world, previous)
    // Once a field has been seen, later arrivals still use the original baseline.
    if (previous.words.hasData && words) next.words = previous.words
    if (previous.wars.hasData && wars) next.wars = previous.wars
    if (previous.coups.hasData && coups) next.coups = previous.coups
    momentWatch.current = next
    const kept = fallbackMoment.current
    if (fallback && (!kept || FALLBACK_RANK[fallback] > FALLBACK_RANK[kept]))
      fallbackMoment.current = fallback
    if (settled) requestMoment.current('first_settlement')
  }, [world])

  if (!visible || !shown) return null
  const trigger = shown.trigger
  const outcomeProps = { trigger, play_ms: shown.playMs, ...startModeProps(startMode) }
  const dismiss = () => {
    const read = readState()
    // A star recorded in another tab wins: closing the stale toast must not clear it.
    if (!read.ok || !read.state?.starred) {
      const asks = read.ok ? (read.state?.asks ?? 1) : 1
      writeState({ asks, dismissedAt: Date.now() })
    }
    setVisible(false)
    trackEvent('star_prompt_dismissed', outcomeProps)
  }

  const href = `${REPO_URL}?utm_source=thehumanbox&utm_medium=star_toast&utm_campaign=star_prompt_${trigger}`
  return (
    <div className="desktop-toast star-toast" role="status" aria-live="polite">
      <button className="desktop-toast-close" aria-label={t('dialogs.toast.dismiss')} onClick={dismiss}>
        ×
      </button>
      <div className="star-toast-head">
        <span className="star-toast-star" aria-hidden="true">
          <ToolSprite icon="⭐" size={28} />
        </span>
        <div className="desktop-toast-title">{t(titleKey(trigger))}</div>
      </div>
      <div className="desktop-toast-sub">{t('dialogs.toast.starSub')}</div>
      <div className="desktop-toast-actions">
        <a
          className="desktop-toast-primary"
          href={href}
          target="_blank"
          rel="noreferrer"
          onClick={() => {
            const read = readState()
            const asks = read.ok ? (read.state?.asks ?? 1) : 1
            writeState({ asks, starred: true })
            setVisible(false)
            trackEvent('star_prompt_clicked', outcomeProps)
          }}
        >
          <span className="star-toast-glyph" aria-hidden="true">
            ★
          </span>{' '}
          {t('dialogs.toast.starCta')}
        </a>
        <button className="desktop-toast-secondary" onClick={dismiss}>
          {t('dialogs.toast.starLater')}
        </button>
      </div>
      {trigger === 'first_settlement' && world && (
        <button
          className="star-toast-share"
          onClick={() => {
            setVisible(false)
            void shareWorldCard(world)
          }}
        >
          ↗ {t('share.shareWorld')}
        </button>
      )}
    </div>
  )
}
