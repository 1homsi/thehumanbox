import { readCapacity, capacityEvent } from './capacity'
import { useCallback, useEffect, useRef, useState } from 'react'
import type { WorldState, GridState, OrganismState, AnimalState, OrgDetail, OrgLife } from '../shared/types'
import { WS_BASE, API_BASE, IS_LOCAL_SERVER, sandboxHeaders } from '../shared/config'
import { FAILED_OUTCOME, parseCommandOutcome, type CommandOutcome } from './command-outcome'
import { useWorldStore } from '../state/worldStore'
import { useUIStore } from '../state/store'
import { useWorldReplaced } from '../state/world-replaced'
import { clearSavedCamera, flushSavedCamera } from '../game/model/saved-camera'
import { binaryFramesReady, fetchSnapshotWithProgress, loadBinaryFrameDecoder, parseWorldFrame } from './wire'
import { mergeFrame, type MergeCaches } from './merge'
import { forgetWorldMods, receiveWorldMods } from './actions/world-mods'
import { signalSimFrame } from './frame-signal'
import { onFreshFrameRequest } from './fresh-frame'
import { t } from '../i18n'
import { logger } from '../shared/logger'
import { showNotice } from '../shared/confirm'
import { judgeHandshake, type HandshakeVerdict } from './wire-protocol'
import {
  type LocalWorldImportDetail,
  type LocalWorldReloadDetail,
  type WorldSource,
  LOCAL_WORLD_CHECKPOINT_EVENT,
  LOCAL_WORLD_IMPORT_EVENT,
  LOCAL_WORLD_RELOAD_EVENT,
  OWN_WORLD_ID,
  clearOwnWorldRecoveryRequest,
  clearOwnWorldResetRequest,
  getOwnWorldSeed,
  setOwnWorldSeed,
  getOwnWorldRecoveryRequest,
  hasOwnWorldEmptyRequest,
  hasOwnWorldHeadStartRequest,
  hasOwnWorldResetRequest,
} from './worldSource'
import {
  freshWorldUsesHeadStart,
  readWorldStartMode,
  resolveWorldStart,
  type WorldStartMode,
} from './worldStart'
import { canSendSandboxCommand, type SandboxCommand } from './sandbox'
import { isDesktop } from '../shared/desktop'
import { isDesktopStartupPending } from '../shared/desktopStartup'
import { readRunInBackground, RUN_IN_BACKGROUND_EVENT } from '../shared/run-in-background'
import { localSaveWorkerRequest } from './wasmPersistence'
import { FrameSequence } from './frameSequence'
import { readStartup, reportWorldStartup } from './startup-timing'
import { workerErrorText } from './worker-errors'
import { askToKeepSaves } from './storageProtection'
import type { ImportSwitchFailure } from './worldImport'
import { recoverFromStaleEngine } from '../shared/staleBuild'
import { captureException, trackEvent } from '../shared/observability'
import { noteRefusal } from '../state/choice-events'
import {
  fetchRuntimeControlState,
  WASM_BASE_TICK_MS,
  wasmSpeedConfig,
  nextRuntimeState,
  reconcileRuntimeState,
  type RuntimeControl,
  type RuntimeControlResult,
  type RuntimeState,
} from './runtimeControls'

const RELOAD_CHECKPOINT_DEADLINE_MS = 6_000
const RELOAD_CHECKPOINT_TIMEOUT_MS = 7_000
const COMMAND_TIMEOUT_MS = 5_000
const COMMAND_DEADLINE_MS = 4_500

const WS_URL = `${WS_BASE}/ws`
const SNAPSHOT_URL = `${API_BASE}/snapshot`

export interface InterpRefs {
  prev: React.MutableRefObject<WorldState | null>
  current: React.MutableRefObject<WorldState | null>
  prevServerAt: React.MutableRefObject<number>
  currentServerAt: React.MutableRefObject<number>
  currentReceivedAt: React.MutableRefObject<number>
}

export type ConnectionStatus = 'connecting' | 'connected' | 'reconnecting' | 'unreachable'
export type LocalSaveStatus =
  | { phase: 'inactive' }
  | { phase: 'loading' }
  | { phase: 'ready'; restored: boolean; tick: number }
  | { phase: 'retrying'; tick: number }
  | { phase: 'saving'; tick: number }
  | { phase: 'saved'; tick: number; savedAt: number }
  | { phase: 'error'; message: string; retryable?: boolean; fatal?: boolean; code?: string }

export function useSimulation(source: WorldSource = 'native'): {
  world: WorldState | null
  connected: boolean
  status: ConnectionStatus
  failedAttempts: number
  interp: InterpRefs
  idleParked: boolean
  resume: () => Promise<boolean>
  sandboxAvailable: boolean
  sendCommand: (cmd: SandboxCommand) => Promise<CommandOutcome>
  pauseSim: () => Promise<boolean>
  setSpeed: (mult: number) => Promise<boolean>
  runtimeState: RuntimeState
  localSaveStatus: LocalSaveStatus
  saveLocalWorld: () => Promise<boolean>
  loadLocalOrgDetail: (id: string) => Promise<OrgDetail | null>
  loadLocalOrgLife: (id: string) => Promise<OrgLife | null>
  /** How the local world opened this session; null until the worker says, and after the world is replaced. */
  startMode: WorldStartMode | null
} {
  const [world, setWorld] = useState<WorldState | null>(null)
  const [connected, setConnected] = useState(false)
  const [failedAttempts, setFailedAttempts] = useState(0)
  const [idleParked, setIdleParked] = useState(false)
  const [runtimeState, setRuntimeState] = useState<RuntimeState>({ paused: false, speed: 1 })
  const [startMode, setStartMode] = useState<WorldStartMode | null>(null)
  const [localSaveStatus, setLocalSaveStatus] = useState<LocalSaveStatus>(
    source === 'wasm' ? { phase: 'loading' } : { phase: 'inactive' },
  )
  const effectiveSource = source
  const sandboxAvailable = canSendSandboxCommand(effectiveSource, isDesktop(), IS_LOCAL_SERVER)
  const wsRef = useRef<WebSocket | null>(null)
  const wasmWorkerRef = useRef<Worker | null>(null)
  const runtimeControlQueueRef = useRef<Promise<void>>(Promise.resolve())
  const runtimeHydrationRef = useRef<() => Promise<void>>(async () => {})
  const runtimeSourceGenerationRef = useRef(0)
  const nextWorkerRequestRef = useRef(1)
  const pendingWorkerRequestsRef = useRef(
    new Map<
      number,
      { resolve: (result: RuntimeControlResult) => void; timer: ReturnType<typeof setTimeout> }
    >(),
  )
  const pendingWorkerDataRequestsRef = useRef(
    new Map<number, { resolve: (json: string | null) => void; timer: ReturnType<typeof setTimeout> }>(),
  )
  const organismCache = useRef<Map<string, OrganismState>>(new Map())
  const animalCache = useRef<Map<number, AnimalState>>(new Map())
  const queuedMsgs = useRef<Array<ArrayBuffer | Uint8Array | string>>([])
  const rafPending = useRef<number | null>(null)
  const gridCache = useRef<GridState | null>(null)
  const prevWorldRef = useRef<WorldState | null>(null)
  const currentWorldRef = useRef<WorldState | null>(null)
  const prevServerAtRef = useRef<number>(0)
  const currentServerAtRef = useRef<number>(0)
  const currentReceivedAtRef = useRef<number>(0)
  const frameSequenceRef = useRef(new FrameSequence())
  const snapshotPendingRef = useRef(false)
  const bootstrapPendingRef = useRef(true)
  const mergeBaseResetRef = useRef(false)

  const REACT_THROTTLE_MS = 500
  const lastSetWorldAtRef = useRef<number>(0)
  const pendingSetWorldRef = useRef<WorldState | null>(null)
  const setWorldTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const snapshotFetchTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const resumeRef = useRef<() => void>(() => {})
  const idleParkedRef = useRef(false)
  useEffect(() => {
    idleParkedRef.current = idleParked
  }, [idleParked])

  useEffect(() => {
    // The splash renderer is loaded before Electron starts its local sim. Do
    // not try the browser-default localhost:8000 endpoint during that window.
    if (isDesktopStartupPending(isDesktop(), window.location.search)) return
    runtimeSourceGenerationRef.current += 1
    runtimeControlQueueRef.current = Promise.resolve()
    setRuntimeState({ paused: false, speed: 1 })
    const MAX_BUFFERED_MESSAGES = 32
    const SNAPSHOT_FETCH_GRACE_MS = 250

    function scheduleFlush() {
      if (rafPending.current === null) {
        rafPending.current = requestAnimationFrame(flushUpdate)
      }
    }

    function enqueueMessage(raw: ArrayBuffer | Uint8Array | string) {
      // A hidden or minimized window gets no animation frames, so nothing drains the queue
      // while a local server keeps broadcasting. Buffering would overflow it and re-download
      // the snapshot in a loop; drop the frame and let the visibility handler resync once
      // (the wasm worker pauses, or stops sending frames, while hidden and never fetches snapshots).
      if (effectiveSource !== 'wasm' && document.hidden) {
        frameSequenceRef.current.markAwaitingFullFrame()
        return
      }
      if (queuedMsgs.current.length >= MAX_BUFFERED_MESSAGES) {
        queuedMsgs.current.shift()
        markAwaitingFullFrame()
      }
      queuedMsgs.current.push(raw)
      if (!bootstrapPendingRef.current) {
        scheduleFlush()
      }
    }

    function markAwaitingFullFrame() {
      if (effectiveSource === 'wasm') return
      frameSequenceRef.current.markAwaitingFullFrame()
      if (snapshotFetchTimerRef.current !== null) return
      snapshotFetchTimerRef.current = setTimeout(() => {
        snapshotFetchTimerRef.current = null
        if (destroyed) return
        if (!frameSequenceRef.current.awaitingFullFrame) return
        requestSnapshotResync()
      }, SNAPSHOT_FETCH_GRACE_MS)
    }

    function cancelPendingSnapshotFetch() {
      if (snapshotFetchTimerRef.current !== null) {
        clearTimeout(snapshotFetchTimerRef.current)
        snapshotFetchTimerRef.current = null
      }
    }

    let snapshotAbort: AbortController | null = null

    function requestSnapshotResync(force = false) {
      if (effectiveSource === 'wasm') return
      if (destroyed) return
      if (versionRefused) return
      if (snapshotPendingRef.current) {
        if (!force) return
        if (snapshotAbort) snapshotAbort.abort()
        snapshotPendingRef.current = false
      }
      snapshotPendingRef.current = true
      bootstrapPendingRef.current = true
      const ctl = new AbortController()
      snapshotAbort = ctl
      frameSequenceRef.current.beginSnapshotRequest()
      const scheduleSnapshotRetry = () => {
        const retryMs = 600 + Math.round(Math.random() * 600)
        setTimeout(() => {
          if (destroyed) return
          if (snapshotPendingRef.current) return
          if (!frameSequenceRef.current.shouldRetrySnapshot(currentWorldRef.current !== null)) return
          requestSnapshotResync(true)
        }, retryMs)
      }
      fetchSnapshotWithProgress(SNAPSHOT_URL, ctl.signal)
        .then((buf) => {
          if (destroyed || ctl.signal.aborted) return
          if (buf == null) {
            frameSequenceRef.current.failSnapshotRequest()
            if (bootstrapPendingRef.current) {
              bootstrapPendingRef.current = false
              scheduleFlush()
            }
            scheduleSnapshotRetry()
            return
          }
          queuedMsgs.current.unshift(buf)
          bootstrapPendingRef.current = false
          scheduleFlush()
        })
        .catch(() => {
          if (ctl.signal.aborted) return
          frameSequenceRef.current.failSnapshotRequest()
          if (bootstrapPendingRef.current) {
            bootstrapPendingRef.current = false
            scheduleFlush()
          }
          scheduleSnapshotRetry()
        })
        .finally(() => {
          // A forced resync aborts this request and starts its replacement; the
          // replacement owns the pending flag now, so it must not be cleared here.
          if (snapshotAbort !== null && snapshotAbort !== ctl) return
          snapshotAbort = null
          snapshotPendingRef.current = false
        })
    }

    function flushUpdate() {
      rafPending.current = null
      // Binary frames need their decoder; fetch it and come back, leaving the frames queued.
      if (!binaryFramesReady() && queuedMsgs.current.some((raw) => typeof raw !== 'string')) {
        void loadBinaryFrameDecoder().then(
          () => {
            if (!destroyed) scheduleFlush()
          },
          (error: unknown) => logger.warn('ws', 'could not load the binary frame decoder:', error),
        )
        return
      }
      const pending = queuedMsgs.current.splice(0, queuedMsgs.current.length)
      let latest: WorldState | null = null
      for (const raw of pending) {
        const parseResult = parseWorldFrame(raw)
        if (parseResult.isErr()) {
          const e = parseResult.error
          if (e.kind === 'json') logger.warn('ws', 'bad json:', e.message)
          else logger.warn('ws', 'schema mismatch:', e.issues)
          continue
        }
        try {
          const parsed = parseResult.value
          if (frameSequenceRef.current.isStale(parsed.frame_id)) {
            continue
          }
          if (
            frameSequenceRef.current.lastFrameId > 0 &&
            parsed.frame_id > frameSequenceRef.current.lastFrameId + 1
          ) {
            const gap = parsed.frame_id - frameSequenceRef.current.lastFrameId - 1
            if (gap > 2 && !frameSequenceRef.current.awaitingFullFrame) {
              markAwaitingFullFrame()
            }
          }

          const caches: MergeCaches = {
            organisms: organismCache.current,
            animals: animalCache.current,
            grid: gridCache.current,
            prevWorld: mergeBaseResetRef.current ? null : currentWorldRef.current,
          }
          const { next, grid } = mergeFrame(parsed, caches)
          if (parsed.world_mods !== undefined) receiveWorldMods(parsed.world_mods)
          mergeBaseResetRef.current = false
          organismCache.current = caches.organisms
          animalCache.current = caches.animals
          gridCache.current = grid

          prevWorldRef.current = currentWorldRef.current
          prevServerAtRef.current = currentServerAtRef.current
          currentWorldRef.current = next
          currentServerAtRef.current = parsed.server_sent_at_ms
          currentReceivedAtRef.current = performance.now()
          frameSequenceRef.current.acceptFrame(parsed.frame_id, parsed.frame_kind === 'full')
          if (parsed.frame_kind === 'full') {
            cancelPendingSnapshotFetch()
          }
          latest = next
        } catch (e) {
          // Don't swallow merge failures silently - a malformed
          // organism record was previously taking down the whole
          // frame with zero signal. Logging surfaces real bugs;
          // the loop continues so a single bad frame doesn't kill
          // the world.
          logger.warn('ws', 'frame merge failed:', e)
        }
      }

      if (latest === null) return
      signalSimFrame()

      pendingSetWorldRef.current = latest
      const sinceLast = performance.now() - lastSetWorldAtRef.current
      const publish = (w: WorldState) => {
        lastSetWorldAtRef.current = performance.now()
        useWorldStore.getState().setWorld(w)
        setWorld(w)
        onFirstWorld?.()
        onFirstWorld = undefined
      }
      if (sinceLast >= REACT_THROTTLE_MS) {
        publish(latest)
        if (setWorldTimerRef.current) {
          clearTimeout(setWorldTimerRef.current)
          setWorldTimerRef.current = null
        }
      } else if (setWorldTimerRef.current === null) {
        const delay = REACT_THROTTLE_MS - sinceLast
        setWorldTimerRef.current = setTimeout(() => {
          setWorldTimerRef.current = null
          const w = pendingSetWorldRef.current
          if (w) publish(w)
        }, delay)
      }
    }

    let onFirstWorld: (() => void) | undefined
    let destroyed = false

    if (effectiveSource === 'wasm') {
      setIdleParked(false)
      setLocalSaveStatus({ phase: 'loading' })
      const pendingWorkerRequests = pendingWorkerRequestsRef.current
      const pendingWorkerDataRequests = pendingWorkerDataRequestsRef.current
      bootstrapPendingRef.current = false
      const started = performance.now()
      const attempt_id = crypto.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
      trackEvent('world_startup_attempt', { attempt_id }, { send_instantly: true })
      let finished = false
      const finish = (event: string, details: Record<string, unknown> = {}) => {
        if (finished) return
        finished = true
        trackEvent(
          event,
          { attempt_id, elapsed_ms: Math.round(performance.now() - started), ...details },
          { send_instantly: true },
        )
      }
      onFirstWorld = () => finish('world_playable', { page_ms: Math.round(performance.now()) })
      let announced = false
      let workerFailed = false
      let worldReady = false
      let readyAt = Infinity
      let importResolve: LocalWorldImportDetail['resolve'] | null = null
      const finishImport = (failure: ImportSwitchFailure | null) => {
        importResolve?.(failure)
        importResolve = null
      }
      let failureReported = false
      const reportWorkerFailure = (message: string, code: string, phase?: string, operation?: string) => {
        if (failureReported) return
        failureReported = true
        const metadata = { code, phase: phase ?? null, operation: operation ?? null }
        captureException(new Error(message), { source: 'wasm_worker', ...metadata })
        finish('world_startup_failed', metadata)
      }
      let worker: Worker
      try {
        worker = new Worker(new URL('./wasmWorker.ts', import.meta.url), { type: 'module' })
      } catch {
        reportWorkerFailure('Could not create simulation worker', 'worker_stopped', 'engine', 'worker_create')
        setConnected(false)
        setLocalSaveStatus({
          phase: 'error',
          fatal: true,
          message: workerErrorText('worker_stopped', undefined, ''),
        })
        return
      }
      wasmWorkerRef.current = worker
      worker.onmessage = (e: MessageEvent) => {
        if (destroyed) return
        const m = e.data as {
          type: string
          frame?: string | Uint8Array
          message?: string
          restored?: boolean
          tick?: number
          savedAt?: number
          requestId?: number
          ok?: boolean
          json?: string
          persistenceReady?: boolean
          retryable?: boolean
          fatal?: boolean
          paused?: boolean
          tickMs?: number
          speed?: number
          seed?: string
          outcome?: unknown
          startup?: unknown
          startMode?: string
          code?: string
          detail?: string
          phase?: string
          operation?: string
          failure?: ImportSwitchFailure | null
        }
        if (m.type === 'frame' && (typeof m.frame === 'string' || m.frame instanceof Uint8Array)) {
          if (!announced) {
            announced = true
            setConnected(true)
          }
          enqueueMessage(m.frame)
        } else if (m.type === 'ready' || m.type === 'storage_ready') {
          if (m.type === 'ready') {
            worldReady = true
            readyAt = performance.now()
            if (m.paused === true) setRuntimeState((current) => ({ ...current, paused: true }))
            setStartMode(readWorldStartMode(m.startMode))
            const startup = readStartup(m.startup)
            if (startup) {
              reportWorldStartup(
                startup,
                performance.now(),
                undefined,
                typeof m.startMode === 'string' ? m.startMode : undefined,
              )
            }
          }
          if (!announced) {
            announced = true
            setConnected(true)
          }
          if (m.persistenceReady !== false) {
            setLocalSaveStatus({
              phase: 'ready',
              restored: m.restored === true,
              tick: m.tick ?? 0,
            })
          }
        } else if (m.type === 'world_replaced') {
          forgetWorldMods()
          // The replacement is not the world this session opened with.
          setStartMode(null)
          queuedMsgs.current = []
          organismCache.current = new Map()
          animalCache.current = new Map()
          gridCache.current = null
          mergeBaseResetRef.current = true
          // Flush the previous seed before controllers read the replacement view.
          flushSavedCamera()
          if (m.seed) setOwnWorldSeed(m.seed)
          else clearSavedCamera()
          useWorldReplaced.getState().bump()
        } else if (m.type === 'reset_done') {
          clearOwnWorldResetRequest()
          if (m.paused === true) setRuntimeState((current) => ({ ...current, paused: true }))
        } else if (m.type === 'recovery_done') {
          // The restored world may have another seed; the word-split and other per-world watches read it from here.
          if (typeof m.seed === 'string') {
            setOwnWorldSeed(m.seed)
            useUIStore.getState().bindStarredWorld(m.seed)
          }
          clearOwnWorldRecoveryRequest()
        } else if (m.type === 'recovery_cancelled') {
          clearOwnWorldRecoveryRequest()
        } else if (m.type === 'storage_retrying') {
          setLocalSaveStatus({ phase: 'retrying', tick: m.tick ?? 0 })
        } else if (m.type === 'saving') {
          setLocalSaveStatus({ phase: 'saving', tick: m.tick ?? 0 })
        } else if (m.type === 'saved') {
          setLocalSaveStatus({ phase: 'saved', tick: m.tick ?? 0, savedAt: m.savedAt ?? Date.now() })
          void askToKeepSaves(performance.now() - readyAt)
        } else if (m.type === 'import_result') {
          finishImport(m.ok === true ? null : (m.failure ?? 'storage'))
        } else if (
          (m.type === 'command_result' ||
            m.type === 'save_result' ||
            m.type === 'storage_retry_result' ||
            m.type === 'reload_result' ||
            m.type === 'runtime_result') &&
          m.requestId !== undefined
        ) {
          const pending = pendingWorkerRequests.get(m.requestId)
          if (pending) {
            clearTimeout(pending.timer)
            pendingWorkerRequests.delete(m.requestId)
            pending.resolve({
              ok: m.ok === true,
              outcome: m.outcome && typeof m.outcome === 'object' ? (m.outcome as CommandOutcome) : undefined,
              paused: typeof m.paused === 'boolean' ? m.paused : undefined,
              speed:
                typeof m.speed === 'number' && Number.isFinite(m.speed) && m.speed > 0
                  ? m.speed
                  : typeof m.tickMs === 'number' && Number.isFinite(m.tickMs) && m.tickMs > 0
                    ? WASM_BASE_TICK_MS / m.tickMs
                    : undefined,
            })
          }
        } else if (
          (m.type === 'org_detail_result' || m.type === 'org_life_result') &&
          m.requestId !== undefined
        ) {
          const pending = pendingWorkerDataRequests.get(m.requestId)
          if (pending) {
            clearTimeout(pending.timer)
            pendingWorkerDataRequests.delete(m.requestId)
            pending.resolve(m.json || null)
          }
        } else if (m.type === 'error' && m.message) {
          logger.warn('wasm', m.message)
          if (m.fatal === true) {
            reportWorkerFailure(m.message, m.code ?? 'unknown', m.phase, m.operation)
          }
          workerFailed ||= m.fatal === true
          if (workerFailed) setConnected(false)
          if (m.fatal === true && m.code === 'stale_build') {
            recoverFromStaleEngine(() => window.location.reload())
          }
          setLocalSaveStatus({
            phase: 'error',
            message: workerErrorText(m.code, m.detail, m.message),
            code: m.code,
            retryable: m.retryable === true,
            fatal: workerFailed,
          })
        }
      }
      worker.onerror = (e: ErrorEvent) => {
        if (destroyed) return
        workerFailed = true
        finishImport('unavailable')
        setConnected(false)
        logger.warn('wasm', 'worker error:', e.message)
        reportWorkerFailure(
          e.message || 'the local simulation worker stopped unexpectedly',
          'worker_stopped',
          worldReady ? 'ready' : undefined,
        )
        setLocalSaveStatus({
          phase: 'error',
          fatal: true,
          message: workerErrorText('worker_stopped', e.message, e.message),
        })
      }
      const postVisibility = () =>
        worker.postMessage({
          type: 'visibility',
          hidden: document.visibilityState === 'hidden',
          keepRunning: readRunInBackground(),
        })
      // A page opened in a background tab gets no visibilitychange, so say where it starts.
      postVisibility()
      const ownSeed = getOwnWorldSeed()
      // Stars belong to the world they were made in; a world that starts with another seed is a new one.
      useUIStore.getState().bindStarredWorld(ownSeed)
      // The worker resumes a save when one exists. This only chooses the world to plant when it does not.
      const freshStart = resolveWorldStart({
        search: window.location.search,
        referrer: document.referrer,
        hasSavedWorld: false,
        explicitReset: hasOwnWorldResetRequest(),
        explicitEmpty: hasOwnWorldEmptyRequest(),
        explicitHeadStart: hasOwnWorldHeadStartRequest(),
      })
      worker.postMessage({
        type: 'start',
        populationLimit: readCapacity(),
        id: OWN_WORLD_ID,
        seed: ownSeed,
        reset: hasOwnWorldResetRequest(),
        empty: hasOwnWorldEmptyRequest(),
        headStart: freshWorldUsesHeadStart(freshStart),
        redditHeadStart: freshStart === 'head_start_reddit',
        recoveryId: getOwnWorldRecoveryRequest(),
        touch: navigator.maxTouchPoints > 1,
      })

      const checkpointWorker = (): Promise<boolean> => {
        const requestId = nextWorkerRequestRef.current++
        return new Promise<boolean>((resolve) => {
          const timer = setTimeout(() => {
            pendingWorkerRequests.delete(requestId)
            resolve(false)
          }, 7_000)
          pendingWorkerRequests.set(requestId, { resolve: (result) => resolve(result.ok), timer })
          worker.postMessage({ type: 'save', requestId })
        })
      }
      let reloadPreparation: Promise<boolean> | null = null
      let reloadPreparationRequiresLocalWorld = false
      const prepareWorkerReload = (requireLocalWorld: boolean): Promise<boolean> => {
        if (reloadPreparation) {
          if (requireLocalWorld && !reloadPreparationRequiresLocalWorld) return Promise.resolve(false)
          return reloadPreparation
        }
        const requestId = nextWorkerRequestRef.current++
        const deadlineAt = Date.now() + RELOAD_CHECKPOINT_DEADLINE_MS
        const preparation = new Promise<boolean>((resolve) => {
          const timer = setTimeout(() => {
            pendingWorkerRequests.delete(requestId)
            resolve(false)
          }, RELOAD_CHECKPOINT_TIMEOUT_MS)
          pendingWorkerRequests.set(requestId, { resolve: (result) => resolve(result.ok), timer })
          worker.postMessage({ type: 'prepare_reload', requestId, deadlineAt, requireLocalWorld })
        })
        reloadPreparation = preparation
        reloadPreparationRequiresLocalWorld = requireLocalWorld
        void preparation.then((ok) => {
          if (!ok && reloadPreparation === preparation) {
            reloadPreparation = null
            reloadPreparationRequiresLocalWorld = false
          }
        })
        return preparation
      }
      const onCheckpointRequest = (event: Event) => {
        const request = event as CustomEvent<{ resolve?: (ok: boolean) => void }>
        if (typeof request.detail?.resolve !== 'function') return
        event.preventDefault()
        if (workerFailed) {
          request.detail.resolve(false)
          return
        }
        void checkpointWorker().then(request.detail.resolve)
      }
      const onSafeReloadRequest = (event: Event) => {
        const request = event as CustomEvent<LocalWorldReloadDetail>
        event.preventDefault()
        // No in-memory world remains after a fatal worker failure, so there is
        // nothing left to checkpoint. Reload the last durable save directly
        // instead of trapping every retry behind a request the worker cannot
        // answer.
        if (workerFailed) {
          window.location.reload()
          return
        }
        void prepareWorkerReload(request.detail?.operation !== 'reload').then((ok) => {
          if (ok) {
            window.location.reload()
          } else {
            request.detail?.onFailure?.()
            setLocalSaveStatus({
              phase: 'error',
              retryable: true,
              message: request.detail?.failureMessage ?? t('dialogs.worldNotice.checkpointRefresh'),
            })
          }
        })
      }
      window.addEventListener(LOCAL_WORLD_CHECKPOINT_EVENT, onCheckpointRequest)
      window.addEventListener(LOCAL_WORLD_RELOAD_EVENT, onSafeReloadRequest)
      const onImportRequest = (event: Event) => {
        const { world: imported, resolve } = (event as CustomEvent<LocalWorldImportDetail>).detail
        event.preventDefault()
        if (workerFailed || importResolve) {
          resolve('unavailable')
          return
        }
        // No timeout: the worker always answers, and giving up early could leave its swap unnoticed.
        importResolve = resolve
        worker.postMessage({
          type: 'import_world',
          requestId: nextWorkerRequestRef.current++,
          world: imported,
        })
      }
      window.addEventListener(LOCAL_WORLD_IMPORT_EVENT, onImportRequest)
      const onCapacity = (event: Event) =>
        worker.postMessage({ type: 'population_limit', limit: (event as CustomEvent<number>).detail })
      window.addEventListener(capacityEvent, onCapacity)
      const stopFreshFrameRequests = onFreshFrameRequest(() => worker.postMessage({ type: 'full_frame' }))

      const onVisibility = () => {
        if (document.visibilityState === 'hidden') worker.postMessage({ type: 'save' })
        postVisibility()
      }
      const onPageHide = (event: PageTransitionEvent) => {
        if (!event.persisted) finish('world_startup_exit')
        worker.postMessage({ type: 'save' })
      }
      document.addEventListener('visibilitychange', onVisibility)
      window.addEventListener(RUN_IN_BACKGROUND_EVENT, postVisibility)
      window.addEventListener('pagehide', onPageHide)
      resumeRef.current = () => {
        setIdleParked(false)
        worker.postMessage({ type: 'resume' })
      }

      return () => {
        destroyed = true
        document.removeEventListener('visibilitychange', onVisibility)
        window.removeEventListener(RUN_IN_BACKGROUND_EVENT, postVisibility)
        window.removeEventListener('pagehide', onPageHide)
        window.removeEventListener(LOCAL_WORLD_CHECKPOINT_EVENT, onCheckpointRequest)
        window.removeEventListener(LOCAL_WORLD_RELOAD_EVENT, onSafeReloadRequest)
        window.removeEventListener(LOCAL_WORLD_IMPORT_EVENT, onImportRequest)
        finishImport('unavailable')
        window.removeEventListener(capacityEvent, onCapacity)
        stopFreshFrameRequests()
        if (rafPending.current !== null) {
          cancelAnimationFrame(rafPending.current)
          rafPending.current = null
        }
        if (setWorldTimerRef.current !== null) {
          clearTimeout(setWorldTimerRef.current)
          setWorldTimerRef.current = null
        }
        queuedMsgs.current = []
        for (const pending of pendingWorkerRequests.values()) {
          clearTimeout(pending.timer)
          pending.resolve({ ok: false })
        }
        pendingWorkerRequests.clear()
        for (const pending of pendingWorkerDataRequests.values()) {
          clearTimeout(pending.timer)
          pending.resolve(null)
        }
        pendingWorkerDataRequests.clear()
        worker.postMessage({ type: 'stop' })
        const forceTerminate = setTimeout(() => worker.terminate(), 1500)
        worker.onmessage = (event: MessageEvent) => {
          if ((event.data as { type?: string }).type !== 'stopped') return
          clearTimeout(forceTerminate)
          worker.terminate()
        }
        wasmWorkerRef.current = null
      }
    }

    setLocalSaveStatus({ phase: 'inactive' })
    // The native server sends binary frames: fetch their decoder now, ahead of the first one.
    void loadBinaryFrameDecoder().catch(() => undefined)
    const runtimeHydrationAbort = new AbortController()
    if (isDesktop()) {
      const hydrateRuntimeState = async (): Promise<void> => {
        const request = () =>
          fetchRuntimeControlState(`${API_BASE}/runtime`, {
            signal: runtimeHydrationAbort.signal,
          })
        let result = await request()
        if (!result.ok && !runtimeHydrationAbort.signal.aborted) {
          await new Promise<void>((resolve) => setTimeout(resolve, 250))
          if (!runtimeHydrationAbort.signal.aborted) result = await request()
        }
        if (!destroyed) setRuntimeState((current) => reconcileRuntimeState(current, result))
      }
      const queueRuntimeHydration = (): Promise<void> => {
        const pending = runtimeControlQueueRef.current.then(hydrateRuntimeState, hydrateRuntimeState)
        runtimeControlQueueRef.current = pending.then(
          () => undefined,
          () => undefined,
        )
        return pending
      }
      runtimeHydrationRef.current = queueRuntimeHydration
    }

    let reconnectDelayMs = 1000
    let reconnectTimer: ReturnType<typeof setTimeout> | null = null
    let healthyTimer: ReturnType<typeof setTimeout> | null = null
    let attempts = 0
    // Set once a server has been refused for speaking another protocol: reconnecting would only refuse it again.
    let versionRefused = false
    // The socket whose hello was accepted. Only it may fetch a snapshot or resync from the window events.
    let acceptedSocket: WebSocket | null = null
    // A socket only counts as reachable once it has stayed open this long; a server that
    // accepts and immediately closes (overload shedding, proxy idle kill) keeps its backoff.
    const HEALTHY_AFTER_MS = 5_000

    function scheduleReconnect() {
      if (destroyed) return
      if (reconnectTimer !== null) return
      // Jittered backoff: a server restart sees hundreds of clients
      // synchronise their retries at exactly 1s/2s/4s and re-crash the
      // recovering server. Multiply by [0.5, 1.0] randomly so the
      // herd disperses.
      const jitter = 0.5 + Math.random() * 0.5
      reconnectTimer = setTimeout(
        () => {
          reconnectTimer = null
          connect()
        },
        Math.round(reconnectDelayMs * jitter),
      )
      reconnectDelayMs = Math.min(reconnectDelayMs * 2, 15000)
    }

    function connect() {
      if (destroyed) return
      if (versionRefused) return
      const existing = wsRef.current
      if (
        existing &&
        (existing.readyState === WebSocket.OPEN || existing.readyState === WebSocket.CONNECTING)
      ) {
        return
      }
      const ws = new WebSocket(WS_URL)
      ws.binaryType = 'arraybuffer'
      // Detach the outgoing socket before adopting a new one. Without this
      // its `onclose` can still fire afterwards and flip `connected` back to
      // false, discard the new socket's buffered frames, and set
      // `bootstrapPendingRef = true` — which nothing clears except a resync
      // that has already been consumed, leaving the world frozen until a
      // tab hide/show. `parkSocket` nulls its handlers for the same reason.
      if (existing) {
        existing.onopen = null
        existing.onclose = null
        existing.onmessage = null
        existing.onerror = null
        try {
          existing.close()
        } catch {
          /* noop */
        }
      }
      wsRef.current = ws

      ws.onopen = () => {
        if (destroyed) return
        setConnected(true)
        if (isDesktop()) void runtimeHydrationRef.current()
        if (healthyTimer !== null) clearTimeout(healthyTimer)
        healthyTimer = setTimeout(() => {
          healthyTimer = null
          if (destroyed || wsRef.current !== ws) return
          reconnectDelayMs = 1000
          attempts = 0
          setFailedAttempts(0)
        }, HEALTHY_AFTER_MS)
      }
      ws.onclose = () => {
        if (destroyed) return
        // Ignore a close event from a socket we have already replaced.
        if (wsRef.current !== ws) return
        if (healthyTimer !== null) {
          clearTimeout(healthyTimer)
          healthyTimer = null
        }
        setConnected(false)
        if (versionRefused) return
        attempts += 1
        setFailedAttempts(attempts)
        if (rafPending.current !== null) {
          cancelAnimationFrame(rafPending.current)
          rafPending.current = null
        }
        queuedMsgs.current = []
        bootstrapPendingRef.current = true
        scheduleReconnect()
      }
      ws.onerror = () => {
        try {
          ws.close()
        } catch {
          /* noop */
        }
      }
      // The first message must be the server's hello. Until it has been judged, nothing is decoded.
      let handshaken = false
      ws.onmessage = (e) => {
        if (destroyed) return
        if (!handshaken) {
          const verdict = judgeHandshake(e.data)
          if (!verdict.ok) {
            refuseServer(ws, verdict)
            return
          }
          // Only a server that has said hello gets a snapshot fetch or its frames; the fetch is what brings
          // the world in, so a refused server cannot feed the window either.
          handshaken = true
          acceptedSocket = ws
          requestSnapshotResync()
          return
        }
        enqueueMessage(e.data)
      }
    }

    /** A server that cannot be read: say so once, stop the socket, and do not reconnect to it. */
    function refuseServer(ws: WebSocket, verdict: Extract<HandshakeVerdict, { ok: false }>) {
      versionRefused = true
      // A snapshot still downloading from an earlier connection must not land after the refusal.
      if (snapshotAbort) snapshotAbort.abort()
      logger.error('ws', 'simulation server refused: it speaks another wire protocol', verdict)
      const server =
        verdict.reason === 'protocol'
          ? t('dialogs.worldNotice.versionNumber', { version: verdict.server.version })
          : t('dialogs.worldNotice.versionOlder')
      void showNotice(t('dialogs.worldNotice.versionTitle'), t('dialogs.worldNotice.versionBody', { server }))
      try {
        ws.close()
      } catch {
        /* noop */
      }
    }

    connect()

    const IDLE_HIDDEN_MS = 30_000
    const IDLE_AFK_MS = 10 * 60_000
    let hiddenTimer: ReturnType<typeof setTimeout> | null = null
    let lastInteractionAt = Date.now()
    let afkTimer: ReturnType<typeof setTimeout> | null = null

    function parkSocket() {
      if (IS_LOCAL_SERVER) return
      if (reconnectTimer !== null) {
        clearTimeout(reconnectTimer)
        reconnectTimer = null
      }
      if (rafPending.current !== null) {
        cancelAnimationFrame(rafPending.current)
        rafPending.current = null
      }
      queuedMsgs.current = []
      const ws = wsRef.current
      if (ws) {
        ws.onclose = null
        ws.onmessage = null
        try {
          ws.close()
        } catch {
          /* noop */
        }
        wsRef.current = null
      }
      setConnected(false)
      setIdleParked(true)
    }

    resumeRef.current = () => {
      setIdleParked(false)
      lastInteractionAt = Date.now()
      scheduleAfkCheck()
      reconnectDelayMs = 1000
      bootstrapPendingRef.current = true
      frameSequenceRef.current.markAwaitingFullFrame()
      connect()
    }

    function scheduleAfkCheck() {
      if (afkTimer !== null) clearTimeout(afkTimer)
      afkTimer = setTimeout(() => {
        if (Date.now() - lastInteractionAt >= IDLE_AFK_MS) parkSocket()
        else scheduleAfkCheck()
      }, IDLE_AFK_MS)
    }
    scheduleAfkCheck()

    function onInteraction() {
      lastInteractionAt = Date.now()
    }
    window.addEventListener('mousemove', onInteraction, { passive: true })
    window.addEventListener('keydown', onInteraction, { passive: true })
    window.addEventListener('pointerdown', onInteraction, { passive: true })

    function onVisibilityChange() {
      if (document.visibilityState === 'hidden') {
        if (hiddenTimer !== null) clearTimeout(hiddenTimer)
        hiddenTimer = setTimeout(parkSocket, IDLE_HIDDEN_MS)
        return
      }
      if (hiddenTimer !== null) {
        clearTimeout(hiddenTimer)
        hiddenTimer = null
      }
      lastInteractionAt = Date.now()
      if (idleParkedRef.current) return
      if (rafPending.current !== null) {
        cancelAnimationFrame(rafPending.current)
        rafPending.current = null
      }
      queuedMsgs.current = []
      frameSequenceRef.current.markAwaitingFullFrame()
      const ws = wsRef.current
      const dead = !ws || ws.readyState === WebSocket.CLOSING || ws.readyState === WebSocket.CLOSED
      if (dead) {
        if (reconnectTimer !== null) {
          clearTimeout(reconnectTimer)
          reconnectTimer = null
        }
        reconnectDelayMs = 1000
        connect()
      } else if (ws && ws.readyState === WebSocket.OPEN && ws === acceptedSocket) {
        // A socket that has not said hello yet gets its snapshot from the hello path, not from here.
        requestSnapshotResync(true)
      }
    }
    document.addEventListener('visibilitychange', onVisibilityChange)
    window.addEventListener('online', onVisibilityChange)

    return () => {
      destroyed = true
      runtimeHydrationAbort.abort()
      runtimeHydrationRef.current = async () => {}
      document.removeEventListener('visibilitychange', onVisibilityChange)
      window.removeEventListener('online', onVisibilityChange)
      window.removeEventListener('mousemove', onInteraction)
      window.removeEventListener('keydown', onInteraction)
      window.removeEventListener('pointerdown', onInteraction)
      if (hiddenTimer !== null) {
        clearTimeout(hiddenTimer)
        hiddenTimer = null
      }
      if (afkTimer !== null) {
        clearTimeout(afkTimer)
        afkTimer = null
      }
      if (reconnectTimer !== null) {
        clearTimeout(reconnectTimer)
        reconnectTimer = null
      }
      if (healthyTimer !== null) {
        clearTimeout(healthyTimer)
        healthyTimer = null
      }
      if (snapshotAbort) {
        snapshotAbort.abort()
        snapshotAbort = null
      }
      if (rafPending.current !== null) {
        cancelAnimationFrame(rafPending.current)
        rafPending.current = null
      }
      if (setWorldTimerRef.current !== null) {
        clearTimeout(setWorldTimerRef.current)
        setWorldTimerRef.current = null
      }
      if (snapshotFetchTimerRef.current !== null) {
        clearTimeout(snapshotFetchTimerRef.current)
        snapshotFetchTimerRef.current = null
      }
      queuedMsgs.current = []
      const ws = wsRef.current
      if (ws) {
        ws.onclose = null
        ws.onmessage = null
        ws.close()
        wsRef.current = null
      }
    }
  }, [effectiveSource])

  const requestCommandFromWasm = useCallback((json: string): Promise<CommandOutcome> => {
    const worker = wasmWorkerRef.current
    if (!worker) return Promise.resolve(FAILED_OUTCOME)
    const requestId = nextWorkerRequestRef.current++
    const deadlineAt = Date.now() + COMMAND_DEADLINE_MS
    return new Promise<CommandOutcome>((resolve) => {
      const timer = setTimeout(() => {
        pendingWorkerRequestsRef.current.delete(requestId)
        resolve(FAILED_OUTCOME)
      }, COMMAND_TIMEOUT_MS)
      pendingWorkerRequestsRef.current.set(requestId, {
        resolve: (result) =>
          resolve(
            result.outcome ??
              (result.ok ? { applied: true, code: 'applied', count: 0, name: null } : FAILED_OUTCOME),
          ),
        timer,
      })
      worker.postMessage({ type: 'command', json, requestId, deadlineAt })
    })
  }, [])

  const requestFromWasm = useCallback(
    (
      payload:
        | { type: 'save' }
        | { type: 'retry_storage' }
        | { type: 'pause' }
        | { type: 'resume' }
        | { type: 'speed'; tickMs: number; stepsPerEmit: number; speed: number },
    ): Promise<boolean> => {
      const worker = wasmWorkerRef.current
      if (!worker) return Promise.resolve(false)
      const requestId = nextWorkerRequestRef.current++
      return new Promise<boolean>((resolve) => {
        const timer = setTimeout(() => {
          pendingWorkerRequestsRef.current.delete(requestId)
          resolve(false)
        }, 5000)
        pendingWorkerRequestsRef.current.set(requestId, {
          resolve: (result) => resolve(result.ok),
          timer,
        })
        worker.postMessage({ ...payload, requestId })
      })
    },
    [],
  )

  const requestRuntimeFromWasm = useCallback(
    (
      payload:
        | { type: 'pause' }
        | { type: 'resume' }
        | { type: 'speed'; tickMs: number; stepsPerEmit: number; speed: number },
    ): Promise<RuntimeControlResult> => {
      const worker = wasmWorkerRef.current
      if (!worker) return Promise.resolve({ ok: false })
      const requestId = nextWorkerRequestRef.current++
      return new Promise<RuntimeControlResult>((resolve) => {
        const timer = setTimeout(() => {
          pendingWorkerRequestsRef.current.delete(requestId)
          resolve({ ok: false })
        }, 5000)
        pendingWorkerRequestsRef.current.set(requestId, { resolve, timer })
        worker.postMessage({ ...payload, requestId })
      })
    },
    [],
  )

  const requestDataFromWasm = useCallback(
    <T>(payload: { type: 'org_detail' | 'org_life'; id: string }): Promise<T | null> => {
      const worker = wasmWorkerRef.current
      if (!worker) return Promise.resolve(null)
      const requestId = nextWorkerRequestRef.current++
      return new Promise<string | null>((resolve) => {
        const timer = setTimeout(() => {
          pendingWorkerDataRequestsRef.current.delete(requestId)
          resolve(null)
        }, 5000)
        pendingWorkerDataRequestsRef.current.set(requestId, { resolve, timer })
        worker.postMessage({ ...payload, requestId })
      }).then((json) => {
        if (!json) return null
        try {
          return JSON.parse(json) as T
        } catch (error) {
          logger.warn('wasm', 'invalid local organism data:', error)
          return null
        }
      })
    },
    [],
  )

  const loadLocalOrgDetail = useCallback(
    (id: string) => requestDataFromWasm<OrgDetail>({ type: 'org_detail', id }),
    [requestDataFromWasm],
  )
  const loadLocalOrgLife = useCallback(
    (id: string) => requestDataFromWasm<OrgLife>({ type: 'org_life', id }),
    [requestDataFromWasm],
  )

  const controlDesktopRuntime = useCallback(
    async (control: RuntimeControl, mult?: number): Promise<RuntimeControlResult> => {
      if (!isDesktop()) return { ok: false }
      return fetchRuntimeControlState(`${API_BASE}/runtime`, {
        method: 'POST',
        headers: sandboxHeaders({ 'content-type': 'application/json' }),
        body: JSON.stringify({ control, mult }),
      })
    },
    [],
  )

  const applyRuntimeControl = useCallback(
    (control: RuntimeControl, mult?: number): Promise<boolean> => {
      const sourceGeneration = runtimeSourceGenerationRef.current
      const run = async (): Promise<boolean> => {
        if (sourceGeneration !== runtimeSourceGenerationRef.current) return false
        let result: RuntimeControlResult
        if (wasmWorkerRef.current) {
          if (control === 'pause') result = await requestRuntimeFromWasm({ type: 'pause' })
          else if (control === 'resume') result = await requestRuntimeFromWasm({ type: 'resume' })
          else if (typeof mult === 'number' && Number.isFinite(mult) && mult > 0) {
            const speed = wasmSpeedConfig(mult)
            result = speed ? await requestRuntimeFromWasm({ type: 'speed', ...speed }) : { ok: false }
          } else {
            result = { ok: false }
          }
        } else if (isDesktop()) {
          result = await controlDesktopRuntime(control, mult)
        } else if (control === 'resume') {
          resumeRef.current()
          result = { ok: true, paused: false }
        } else {
          result = { ok: false }
        }

        if (!result.ok || sourceGeneration !== runtimeSourceGenerationRef.current) return false
        if (control === 'resume') setIdleParked(false)
        setRuntimeState((current) => nextRuntimeState(current, control, mult, result))
        return true
      }

      const pending = runtimeControlQueueRef.current.then(run, run)
      runtimeControlQueueRef.current = pending.then(
        () => undefined,
        () => undefined,
      )
      return pending
    },
    [controlDesktopRuntime, requestRuntimeFromWasm],
  )

  const resume = useCallback(() => applyRuntimeControl('resume'), [applyRuntimeControl])
  const pauseSim = useCallback(() => applyRuntimeControl('pause'), [applyRuntimeControl])
  const setSpeed = useCallback((mult: number) => applyRuntimeControl('speed', mult), [applyRuntimeControl])

  const saveLocalWorld = useCallback(async (): Promise<boolean> => {
    if (wasmWorkerRef.current) {
      return requestFromWasm({ type: localSaveWorkerRequest(localSaveStatus) })
    }
    if (!isDesktop()) return false
    const tick = currentWorldRef.current?.tick ?? 0
    setLocalSaveStatus({ phase: 'saving', tick })
    try {
      const response = await fetch(`${API_BASE}/save`, { method: 'POST', headers: sandboxHeaders() })
      if (!response.ok) throw new Error(`HTTP ${response.status}`)
      const result = (await response.json()) as { tick?: number; saved_at?: number }
      setLocalSaveStatus({
        phase: 'saved',
        tick: result.tick ?? tick,
        savedAt: result.saved_at ?? Date.now(),
      })
      return true
    } catch (error) {
      setLocalSaveStatus({
        phase: 'error',
        message: workerErrorText(
          'save_failed',
          error instanceof Error ? error.message : undefined,
          'save failed',
        ),
      })
      return false
    }
  }, [localSaveStatus, requestFromWasm])

  const status: ConnectionStatus = connected
    ? 'connected'
    : failedAttempts >= 3
      ? 'unreachable'
      : failedAttempts > 0
        ? 'reconnecting'
        : 'connecting'

  // A fresh object here would change identity on every publish, and the
  // 2D renderer's rAF effect depends on it - restarting that loop (and
  // redoing per-frame setup) twice a second for no reason.
  const interpRef = useRef<InterpRefs | null>(null)
  if (interpRef.current === null) {
    interpRef.current = {
      prev: prevWorldRef,
      current: currentWorldRef,
      prevServerAt: prevServerAtRef,
      currentServerAt: currentServerAtRef,
      currentReceivedAt: currentReceivedAtRef,
    }
  }

  return {
    world,
    connected,
    status,
    failedAttempts,
    interp: interpRef.current,
    idleParked,
    resume,
    sandboxAvailable,
    runtimeState,
    localSaveStatus,
    saveLocalWorld,
    loadLocalOrgDetail,
    loadLocalOrgLife,
    startMode,
    sendCommand: async (cmd: SandboxCommand): Promise<CommandOutcome> => {
      if (!sandboxAvailable) return FAILED_OUTCOME
      if (effectiveSource === 'wasm') {
        const outcome = await requestCommandFromWasm(JSON.stringify(cmd))
        noteRefusal(cmd.cmd, outcome)
        return outcome
      }
      try {
        const res = await fetch(`${API_BASE}/command`, {
          method: 'POST',
          headers: sandboxHeaders({ 'content-type': 'application/json' }),
          body: JSON.stringify(cmd),
        })
        const outcome = parseCommandOutcome(await res.text())
        if (outcome) {
          noteRefusal(cmd.cmd, outcome)
          return outcome
        }
        return res.ok ? { applied: true, code: 'applied', count: 0, name: null } : FAILED_OUTCOME
      } catch {
        return FAILED_OUTCOME
      }
    },
    pauseSim,
    setSpeed,
  }
}
