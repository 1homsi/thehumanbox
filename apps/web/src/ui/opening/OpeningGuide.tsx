import { useEffect, useMemo, useRef, useState } from 'react'
import { t } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { tribeHome } from '../../game/model/tribe-peril'
import { useCameraFocus } from '../../state/camera-focus'
import { useFirstLook } from '../../state/first-look'
import { largestTribe, openingLine } from './opening-lines'
import { OPENING_TOOL, openingHides, useOpeningGuide, type OpeningBeat } from '../../state/opening-guide'
import { toolById, type SandboxTool } from '../../simulation/sandbox'
import { tribeStatus } from '../../game/model/tribe-status'
import { ToolSprite } from '../toolbar/ToolSprite'
import { toolName } from '../toolbar/tool-tips'
import { trackEvent } from '../../shared/observability'
import { screenBusy } from '../toasts/screenBusy'
import { FIRST_LOOK_ZOOM } from './FirstLook'
import { getWorldSource } from '../../simulation/worldSource'

/** How close the camera sits on the followed tribe: near enough to see people at work. */
const MEET_ZOOM = FIRST_LOOK_ZOOM

/**
 * Seconds each beat stays before the next one. The powers beat waits for the player to try a power or answer a
 * prayer, and moves on by itself after its time only if they never do.
 */
const BEAT_SECONDS: Record<OpeningBeat, number> = {
  meet: 4,
  work: 5,
  need: 6,
  powers: 45,
  history: 12,
  world: 15,
}
/** The powers beat moves on this long after the player first acts, so they can read what their power did. */
const AFTER_ACTING_SECONDS = 8

interface Props {
  world: WorldState | null
  /** The tool the player holds, so the powers beat can tell them what to do with the one it suggested. */
  armedToolId?: string | null
  /** Picks up a dock tool. Without it (no powers to use) the powers beat suggests no tool. */
  onPickTool?: (tool: SandboxTool) => void
}

/**
 * A first game's opening: the camera close on one tribe, one line at a time about what it is doing, and the rest
 * of the screen brought in step by step (powers, then the history screens, then the whole world). It runs once,
 * after the welcome card, and can be skipped at any point.
 */
export function OpeningGuide({ world, armedToolId = null, onPickTool }: Props) {
  const beat = useOpeningGuide((s) => s.beat)
  const tribe = useOpeningGuide((s) => s.tribe)
  const beatSeconds = useOpeningGuide((s) => s.beatSeconds)
  const acted = useOpeningGuide((s) => s.acted)
  const actedAt = useOpeningGuide((s) => s.actedAt)
  const result = useOpeningGuide((s) => s.result)

  // Pick the tribe once the world has people, and pick again if it dies out during the opening.
  const alive = useMemo(
    () => !!(world && tribe && world.organisms.some((o) => o.alive !== false && o.lineage_id === tribe)),
    [world, tribe],
  )
  useEffect(() => {
    if (!beat || !world || alive) return
    // The tribe the first look opened on, while it lives, so the camera does not jump to another one.
    const framed = useFirstLook.getState().tribe
    const next =
      framed && world.organisms.some((o) => o.alive !== false && o.lineage_id === framed)
        ? framed
        : largestTribe(world)
    if (!next) return
    useOpeningGuide.getState().setTribe(next)
    const home = tribeHome(world, next)
    if (home) useCameraFocus.getState().focusTile(Math.round(home.x), Math.round(home.y), MEET_ZOOM)
  }, [beat, world, alive])

  // The clock runs only while the player can see the opening: not behind the welcome card, a dialog or a hidden tab.
  const running = !!beat
  useEffect(() => {
    if (!running) return
    const id = window.setInterval(() => {
      if (!screenBusy('.opening-caption')) useOpeningGuide.getState().tick()
    }, 1000)
    return () => window.clearInterval(id)
  }, [running])

  // Answering a prayer counts as acting: one answered since the powers beat began, not one from before (a replayed
  // opening on an older world has answered some already).
  const answered = world?.faith?.answered ?? 0
  const [answeredBefore, setAnsweredBefore] = useState<number | null>(null)
  if (beat === 'powers' && answeredBefore === null) setAnsweredBefore(answered)
  if (beat !== 'powers' && answeredBefore !== null) setAnsweredBefore(null)
  const answeredNow = beat === 'powers' && answeredBefore !== null && answered > answeredBefore
  useEffect(() => {
    if (answeredNow) useOpeningGuide.getState().noteAction()
  }, [answeredNow])

  useEffect(() => {
    if (!beat) return
    // After acting, the powers beat stays long enough to read what the power did, counted from the action.
    const due = beat === 'powers' && acted ? (actedAt ?? 0) + AFTER_ACTING_SECONDS : BEAT_SECONDS[beat]
    if (beatSeconds >= due) useOpeningGuide.getState().advance()
  }, [beat, beatSeconds, acted, actedAt])

  useEffect(() => {
    if (!beat) return
    trackEvent('opening_beat', { beat })
    if (beat === 'world') useCameraFocus.getState().fitWorld()
  }, [beat])

  // The powers beat suggests one tool until the player acts, while the tribe it follows has people to give it to,
  // unless that tribe is praying: then the prayer is the one thing to do.
  const praying = !!(world && tribe && tribeStatus(world, tribe)?.prayer)
  const tool = onPickTool ? toolById(OPENING_TOOL) : undefined
  const suggesting = beat === 'powers' && !acted && alive && !praying && !!tool
  useEffect(() => {
    useOpeningGuide.getState().suggest(suggesting ? OPENING_TOOL : null)
  }, [suggesting])
  useEffect(() => () => useOpeningGuide.getState().suggest(null), [])

  // Whether a first-time player sees the one action the opening offers, and whether they take it (issue #1255).
  // Each is sent once per opening; a replay from Settings counts again.
  const promptKind = praying ? 'prayer' : suggesting ? 'tool' : 'bar'
  const shownSent = useRef(false)
  const usedSent = useRef(false)
  useEffect(() => {
    if (beat === 'meet') shownSent.current = usedSent.current = false
  }, [beat])
  const showing = beat === 'powers' && alive && !acted
  useEffect(() => {
    if (!showing || shownSent.current) return
    shownSent.current = true
    trackEvent('first_prompt_shown', { kind: promptKind, tool: promptKind === 'tool' ? OPENING_TOOL : null })
  }, [showing, promptKind])
  const usedWith = result ? 'tool' : answeredNow ? 'prayer' : null
  useEffect(() => {
    if (!usedWith || usedSent.current) return
    usedSent.current = true
    trackEvent('first_prompt_used', {
      kind: usedWith,
      tool: result?.tool ?? null,
      suggested: result?.tool === OPENING_TOOL,
      outcome: result?.code ?? null,
    })
  }, [usedWith, result])

  useEffect(() => {
    const body = document.body
    const hidden = [
      openingHides(beat, 'powers') && 'powers',
      openingHides(beat, 'header') && 'header',
    ].filter(Boolean)
    if (hidden.length) body.dataset.opening = hidden.join(' ')
    else delete body.dataset.opening
    return () => {
      delete body.dataset.opening
    }
  }, [beat])

  if (!beat || !world || !tribe || !alive) return null
  const held = !!tool && armedToolId === tool.id
  const line = openingLine(
    beat,
    world,
    tribe,
    suggesting && tool ? { tool: toolName(tool), held } : undefined,
    beat === 'powers' ? result : null,
  )
  if (!line) return null
  // The last beat says the world keeps: a reason to come back to this one (issue #1255). Only a browser world saves
  // here; a shared server world is not the player's to keep.
  const text =
    beat === 'world' && getWorldSource() === 'wasm' ? `${line} ${t('dialogs.opening.worldSaved')}` : line

  const skip = () => {
    trackEvent('opening_skip', { beat })
    useOpeningGuide.getState().finish()
  }

  return (
    <div className="opening-caption" role="status" aria-live="polite">
      {/* Keyed by the beat, so each new beat's line fades in (a live count changing in it does not). */}
      <p
        key={result && beat === 'powers' ? 'powers-done' : suggesting ? `${beat}-${held}` : beat}
        className="opening-line"
      >
        {text}
      </p>
      {suggesting && tool && onPickTool && !held && (
        <button
          type="button"
          className="lang-btn primary opening-try"
          onClick={() => {
            trackEvent('first_prompt_picked', { tool: tool.id })
            onPickTool(tool)
          }}
        >
          <ToolSprite icon={tool.icon} size={16} />
          {toolName(tool)}
        </button>
      )}
      <button type="button" className="opening-skip" onClick={skip}>
        {beat === 'world' ? t('dialogs.opening.done') : t('dialogs.opening.skip')}
      </button>
    </div>
  )
}
