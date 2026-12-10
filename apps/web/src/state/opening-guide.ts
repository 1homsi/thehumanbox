import { create } from 'zustand'

const DONE_KEY = 'thb-opening-done-v1'
const BEAT_KEY = 'thb-opening-beat-v1'

/**
 * The beats of a first game, in order. Each one shows a little more of the screen:
 * - powers: the dock and the prayer chip come in, and the player is invited to act;
 * - history: the header's screens come in (the chronicle, stats, search);
 * - world: the camera pulls back to the whole map and everything is on screen.
 */
const OPENING_BEATS = ['meet', 'work', 'need', 'powers', 'history', 'world'] as const
export type OpeningBeat = (typeof OPENING_BEATS)[number]

/**
 * The one power the powers beat suggests, so a new player meets a single tool with a reason to use it instead of
 * the whole bar. Giving food helps any tribe and shows at once; the rest of the bar is theirs to explore after.
 */
export const OPENING_TOOL = 'gift_food'

function wasDone(): boolean {
  try {
    return window.localStorage.getItem(DONE_KEY) === '1'
  } catch {
    // No storage: the opening would replay on every visit, so treat it as seen.
    return true
  }
}

function readBeat(): OpeningBeat | null {
  try {
    if (window.localStorage.getItem(DONE_KEY) === '1') return null
    const raw = window.localStorage.getItem(BEAT_KEY)
    return OPENING_BEATS.find((b) => b === raw) ?? null
  } catch {
    return null
  }
}

function writeBeat(beat: OpeningBeat) {
  try {
    window.localStorage.setItem(BEAT_KEY, beat)
  } catch {
    return
  }
}

function saveDone() {
  try {
    window.localStorage.removeItem(BEAT_KEY)
    window.localStorage.setItem(DONE_KEY, '1')
  } catch {
    // Nothing to keep it in; it simply ends for this visit.
  }
}

/** What a power did when the player used it during the powers beat, as the simulation reported it. */
export interface OpeningResult {
  tool: string
  /** The outcome code (see command-outcome.ts), e.g. `gifted_food`. */
  code: string
  /** Who it reached, when it reached one person. */
  name: string | null
}

interface OpeningGuideState {
  /** The beat on screen, or null when no opening is running. */
  beat: OpeningBeat | null
  /** The tribe the opening follows. */
  tribe: string | null
  /** Seconds spent in the current beat (counted only while the page is visible and nothing covers it). */
  beatSeconds: number
  /** The player used a power since the powers beat began. */
  acted: boolean
  /** The beat's second count when the player first acted, so the beat can stay a while after it; null before. */
  actedAt: number | null
  /** The tool the opening points at right now, for the dock to show; null when it points at none. */
  suggested: string | null
  /** What the player's first power in the powers beat did, so the caption can name it. */
  result: OpeningResult | null
  /** Starts the opening, unless the player has had it before. */
  start: () => void
  /** Starts it again from the top (Settings, command palette). */
  replay: () => void
  setTribe: (tribe: string | null) => void
  tick: () => void
  advance: () => void
  noteAction: () => void
  /** Keeps the first power that changed the world during the powers beat; later ones do not replace it. */
  noteResult: (result: OpeningResult) => void
  suggest: (tool: string | null) => void
  /** Ends it for good: everything is shown again. */
  finish: () => void
}

export const useOpeningGuide = create<OpeningGuideState>((set, get) => ({
  beat: readBeat(),
  tribe: null,
  beatSeconds: 0,
  acted: false,
  actedAt: null,
  suggested: null,
  result: null,
  start: () => {
    if (get().beat || wasDone()) return
    writeBeat('meet')
    set({
      beat: 'meet',
      tribe: null,
      beatSeconds: 0,
      acted: false,
      actedAt: null,
      suggested: null,
      result: null,
    })
  },
  replay: () => {
    writeBeat('meet')
    set({
      beat: 'meet',
      tribe: null,
      beatSeconds: 0,
      acted: false,
      actedAt: null,
      suggested: null,
      result: null,
    })
  },
  setTribe: (tribe) => set({ tribe }),
  tick: () => set((s) => (s.beat ? { beatSeconds: s.beatSeconds + 1 } : s)),
  advance: () => {
    const { beat } = get()
    if (!beat) return
    const next = OPENING_BEATS[OPENING_BEATS.indexOf(beat) + 1]
    if (!next) return get().finish()
    writeBeat(next)
    set({ beat: next, beatSeconds: 0, actedAt: null })
  },
  noteAction: () => set((s) => (s.beat ? { acted: true, actedAt: s.actedAt ?? s.beatSeconds } : s)),
  noteResult: (result) =>
    set((s) =>
      s.beat === 'powers' && !s.result ? { acted: true, actedAt: s.actedAt ?? s.beatSeconds, result } : s,
    ),
  suggest: (tool) => set((s) => (s.suggested === tool ? s : { suggested: tool })),
  finish: () => {
    saveDone()
    set({ beat: null, beatSeconds: 0, suggested: null })
  },
}))

export function openingHides(beat: OpeningBeat | null, part: 'powers' | 'header'): boolean {
  if (!beat) return false
  const shownFrom: OpeningBeat = part === 'powers' ? 'powers' : 'history'
  return OPENING_BEATS.indexOf(beat) < OPENING_BEATS.indexOf(shownFrom)
}
