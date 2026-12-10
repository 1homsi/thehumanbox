import clsx from 'clsx'
import { useEffect, useRef, useState } from 'react'
import { typingTarget } from '../../game/model/shortcuts'
import type { SandboxTool } from '../../simulation/sandbox'
import { formatAchievedSpeed, formatSpeed, nextSpeedStep } from '../../simulation/speedSteps'
import { useAchievedSpeed } from '../../state/achievedSpeed'
import { t } from '../../i18n'
import { speedTools } from './dock-tabs'
import { ToolSprite } from './ToolSprite'
import { Tooltip } from './Tooltip'

/** A word beside the odd speeds in the list; the rest speak for themselves. */
function speedNote(mult: number): string | undefined {
  if (mult < 1) return t('dock.time.slowNote')
  if (mult === 1) return t('dock.time.normalNote')
  if (mult >= 500) return t('dock.time.flatOutNote')
  return undefined
}

/** The share of the asked speed under which the readout says the world is falling behind. */
const LAGGING_SHARE = 0.8

const MAXED_NOTE_MS = 4000

/** Keys that step the speed. `[` and `]` already walk through people, so these sit beside them. */
const SLOWER_KEY = ','
const FASTER_KEY = '.'

function Tip({ title, body, how }: { title: string; body?: string; how?: string }) {
  return (
    <span className="tip-card">
      <span className="tip-title">{title}</span>
      {body && <span className="tip-body">{body}</span>}
      {how && <span className="tip-how">{how}</span>}
    </span>
  )
}

const speedTool = (mult: number, direction: 1 | -1): SandboxTool => ({
  id: `speed-${direction > 0 ? 'faster' : 'slower'}`,
  label: formatSpeed(mult),
  icon: direction > 0 ? '⏩' : '🐢',
  mode: 'instant',
  time: { control: 'speed', mult },
})

interface Props {
  paused: boolean
  speed: number
  onPick: (tool: SandboxTool) => void
}

/**
 * The bar's one time control: pause or play, then the speed with an arrow either side that steps
 * it. The speed itself opens the list of every speed.
 */
export function TimeControl({ paused, speed, onPick }: Props) {
  const [listOpen, setListOpen] = useState(false)
  const root = useRef<HTMLDivElement>(null)
  const speedButton = useRef<HTMLButtonElement>(null)
  const speedList = useRef<HTMLDivElement>(null)
  const achieved = useAchievedSpeed(paused, speed)
  // Short of what was asked, at any speed: say what the world is really doing, so a press of faster that
  // the machine cannot follow is not taken for a press that did nothing.
  const lagging = !paused && achieved !== null && achieved < speed * LAGGING_SHARE
  const slower = nextSpeedStep(speed, -1)
  const faster = nextSpeedStep(speed, 1)
  // Already behind the speed asked for: a faster step would only raise a target the machine cannot reach, so the
  // press would look like it did nothing. Faster is held back, and a press of it points at the real speed instead.
  // The speed list still takes any speed for someone who wants to try.
  const maxed = lagging && faster !== null
  const [nudges, setNudges] = useState(0)
  const [noteShown, setNoteShown] = useState(false)
  const noteTimer = useRef<number | null>(null)
  useEffect(
    () => () => {
      if (noteTimer.current !== null) window.clearTimeout(noteTimer.current)
    },
    [],
  )

  const togglePause = () =>
    onPick({
      id: paused ? 'play' : 'pause',
      label: paused ? t('dock.time.play') : t('dock.time.pause'),
      icon: paused ? '▶️' : '⏸️',
      mode: 'instant',
      time: { control: paused ? 'resume' : 'pause' },
    })
  const step = (direction: 1 | -1) => {
    if (direction > 0 && maxed) {
      setNudges((n) => n + 1)
      setNoteShown(true)
      if (noteTimer.current !== null) window.clearTimeout(noteTimer.current)
      noteTimer.current = window.setTimeout(() => setNoteShown(false), MAXED_NOTE_MS)
      return
    }
    const next = direction > 0 ? faster : slower
    if (next !== null) onPick(speedTool(next, direction))
  }

  // The step keys read this render's speed, so the listener is renewed each render.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey || typingTarget(event.target)) return
      if (event.key !== SLOWER_KEY && event.key !== FASTER_KEY) return
      event.preventDefault()
      step(event.key === FASTER_KEY ? 1 : -1)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })

  // The list closes on a click anywhere else, or on Escape. Escape is taken on the document, ahead of the
  // window, where the app's own Escape (which disarms the held tool) listens: a key that closes the list
  // must not also disarm the tool.
  useEffect(() => {
    if (!listOpen) return
    const onDown = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) setListOpen(false)
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      event.preventDefault()
      setListOpen(false)
      if (speedList.current?.contains(document.activeElement)) speedButton.current?.focus()
    }
    document.addEventListener('pointerdown', onDown)
    document.addEventListener('keydown', onKey)
    const items = speedList.current?.querySelectorAll<HTMLElement>('[role="menuitemradio"]')
    const checked = speedList.current?.querySelector<HTMLElement>('[aria-checked="true"]')
    ;(checked ?? items?.[0])?.focus()
    return () => {
      document.removeEventListener('pointerdown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  }, [listOpen])

  const lagNote = lagging
    ? t('dock.time.lag', {
        asked: formatSpeed(speed),
        actual: formatAchievedSpeed(achieved ?? 0),
      })
    : undefined
  const maxedNote =
    maxed && noteShown ? t('dock.time.maxedNote', { actual: formatAchievedSpeed(achieved ?? 0) }) : undefined

  return (
    <div className={clsx('time-control', paused && 'paused', lagging && 'lagging')} ref={root}>
      <Tooltip
        tip={
          <Tip
            title={paused ? t('dock.time.resume') : t('dock.time.pause')}
            body={paused ? t('dock.time.resumeTip') : t('dock.time.pauseTip', { speed: formatSpeed(speed) })}
            how="space"
          />
        }
      >
        <button
          type="button"
          className="time-pause"
          onClick={togglePause}
          aria-label={paused ? t('dock.time.resumeAria') : t('dock.time.pauseAria')}
        >
          <ToolSprite icon={paused ? '▶️' : '⏸️'} size={18} />
        </button>
      </Tooltip>
      <Tooltip
        tip={
          <Tip
            title={
              slower === null
                ? t('dock.time.slower')
                : t('dock.time.slowerTo', { speed: formatSpeed(slower) })
            }
            body={slower === null ? t('dock.time.slowest') : undefined}
            how={SLOWER_KEY}
          />
        }
      >
        <button
          type="button"
          className="time-step ph-no-rageclick"
          aria-label={t('dock.time.slower')}
          aria-keyshortcuts={SLOWER_KEY}
          disabled={slower === null}
          onClick={() => step(-1)}
        >
          ‹
        </button>
      </Tooltip>
      <Tooltip
        tip={
          <Tip
            title={
              paused
                ? t('dock.time.pausedAt', { speed: formatSpeed(speed) })
                : t('dock.time.speedAt', { speed: formatSpeed(speed) })
            }
            body={lagNote ?? t('dock.time.chooseAny')}
          />
        }
      >
        <button
          type="button"
          className="time-speed-value"
          aria-label={
            lagNote
              ? `${t('dock.time.speedAria', { speed: formatSpeed(speed) })}. ${lagNote}`
              : t('dock.time.speedAria', { speed: formatSpeed(speed) })
          }
          ref={speedButton}
          aria-haspopup="menu"
          aria-expanded={listOpen}
          onClick={() => setListOpen((open) => !open)}
        >
          {/* Keyed by the speed, so each change replays its highlight. */}
          <span key={speed} className="time-speed-number">
            {formatSpeed(speed)}
          </span>
          {lagging && (
            // Keyed by the held-back presses, so each one replays the readout's flash.
            <small key={nudges} className={clsx('time-actual', nudges > 0 && 'nudged')} aria-hidden="true">
              ≈{formatAchievedSpeed(achieved ?? 0)}
            </small>
          )}
        </button>
      </Tooltip>
      <Tooltip
        tip={
          <Tip
            title={
              faster === null || maxed
                ? t('dock.time.faster')
                : t('dock.time.fasterTo', { speed: formatSpeed(faster) })
            }
            body={
              faster === null
                ? t('dock.time.fastest')
                : maxed
                  ? t('dock.time.maxed', { actual: formatAchievedSpeed(achieved ?? 0) })
                  : undefined
            }
            how={FASTER_KEY}
          />
        }
      >
        <button
          type="button"
          className={clsx('time-step', maxed ? 'maxed' : 'ph-no-rageclick')}
          aria-label={t('dock.time.faster')}
          aria-keyshortcuts={FASTER_KEY}
          // Not `disabled`: the tip saying why has to stay reachable by hover, long press and focus.
          aria-disabled={maxed || undefined}
          disabled={faster === null}
          onClick={() => step(1)}
        >
          ›
        </button>
      </Tooltip>
      {/* Says when the world falls behind or catches up, without moving focus. */}
      <span className="time-sr" role="status" aria-live="polite">
        {maxedNote ?? lagNote ?? ''}
      </span>
      {maxedNote && !listOpen && (
        <span className="time-maxed-note" aria-hidden="true">
          {maxedNote}
        </span>
      )}
      {listOpen && (
        <div
          ref={speedList}
          className="time-speed-list"
          role="menu"
          aria-label={t('dock.time.speedsAria')}
          onKeyDown={(event) => {
            const items = [...event.currentTarget.querySelectorAll<HTMLElement>('[role="menuitemradio"]')]
            const at = items.indexOf(document.activeElement as HTMLElement)
            const to =
              event.key === 'ArrowDown'
                ? (at + 1) % items.length
                : event.key === 'ArrowUp'
                  ? (at - 1 + items.length) % items.length
                  : event.key === 'Home'
                    ? 0
                    : event.key === 'End'
                      ? items.length - 1
                      : null
            if (to === null || items.length === 0) return
            event.preventDefault()
            items[to]!.focus()
          }}
        >
          {speedTools().map((tool) => {
            const mult = tool.time?.mult ?? 1
            const on = Math.abs(mult - speed) < 1e-6
            const note = speedNote(mult)
            return (
              <button
                key={tool.id}
                type="button"
                role="menuitemradio"
                aria-checked={on}
                aria-label={t('dock.time.speedItemAria', { speed: formatSpeed(mult) })}
                className={clsx(on && 'active')}
                onClick={() => {
                  onPick(tool)
                  setListOpen(false)
                }}
              >
                <span>{formatSpeed(mult)}</span>
                {note && <small>{note}</small>}
              </button>
            )
          })}
        </div>
      )}
    </div>
  )
}
