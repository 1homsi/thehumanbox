import { t } from '../i18n'
import { showNotice } from '../shared/confirm'
import { forgetSavedCameraForReload } from '../game/model/saved-camera'
import { openEmptyWorldTab } from '../shared/empty-world'
import type { ImportSwitchFailure } from './worldImport'
import type { SavedWorld } from './wasmDb'

export type WorldSource = 'native' | 'wasm'
export type PlayerWorldKind = 'local'
export type DesktopWorldMode = 'local' | null | undefined

const SOURCE_KEY = 'thb-world-source'
const SEED_KEY = 'thb-wasm-seed'
const RESET_KEY = 'thb-wasm-reset-pending'
const RECOVERY_KEY = 'thb-wasm-recovery-pending'
const EMPTY_KEY = 'thb-wasm-reset-empty'
const HEAD_START_KEY = 'thb-wasm-reset-head-start'
export const LOCAL_WORLD_CHECKPOINT_EVENT = 'thb:local-world-checkpoint'
export const LOCAL_WORLD_RELOAD_EVENT = 'thb:local-world-safe-reload'
export const LOCAL_WORLD_IMPORT_EVENT = 'thb:local-world-import'
export const OWN_WORLD_ID = 'browser-own'

type LocalWorldReloadOperation = 'reload' | 'reset' | 'recovery'

export interface LocalWorldReloadDetail {
  operation: LocalWorldReloadOperation
  onFailure?: () => void
  failureMessage?: string
}

interface AppReloadOptions extends Partial<LocalWorldReloadDetail> {
  /** Destructive local-world operations must never reload without a live worker. */
  requireLocalWorld?: boolean
  unavailableMessage?: string
}

interface LocalWorldRequestSnapshot {
  seed: string | null
  reset: string | null
  recovery: string | null
  empty: string | null
  headStart: string | null
}

function readLocalWorldRequestSnapshot(): LocalWorldRequestSnapshot | null {
  try {
    return {
      seed: window.localStorage.getItem(SEED_KEY),
      reset: window.localStorage.getItem(RESET_KEY),
      recovery: window.localStorage.getItem(RECOVERY_KEY),
      empty: window.localStorage.getItem(EMPTY_KEY),
      headStart: window.localStorage.getItem(HEAD_START_KEY),
    }
  } catch {
    return null
  }
}

function restoreStorageValue(key: string, value: string | null): void {
  if (value === null) window.localStorage.removeItem(key)
  else window.localStorage.setItem(key, value)
}

function restoreLocalWorldRequestSnapshot(snapshot: LocalWorldRequestSnapshot): void {
  try {
    restoreStorageValue(SEED_KEY, snapshot.seed)
    restoreStorageValue(RESET_KEY, snapshot.reset)
    restoreStorageValue(RECOVERY_KEY, snapshot.recovery)
    restoreStorageValue(EMPTY_KEY, snapshot.empty)
    restoreStorageValue(HEAD_START_KEY, snapshot.headStart)
  } catch {
    // Storage becoming unavailable mid-operation is not recoverable here, but
    // the worker checkpoint still prevents destructive reload from proceeding.
  }
}

export function resolveWorldSource(stored: string | null, desktop: boolean): WorldSource {
  void stored
  // Electron talks only to its bundled native simulation. A standalone
  // browser always runs the simulation worker and ignores legacy preferences.
  return desktop ? 'native' : 'wasm'
}

export function resolvePlayerWorldKind(
  source: WorldSource,
  options: {
    desktop: boolean
    desktopMode?: DesktopWorldMode
    localServer: boolean
    fellBackToLocal?: boolean
  },
): PlayerWorldKind {
  void source
  void options
  return 'local'
}

export function shouldUseSimulationApi(source: WorldSource): boolean {
  return source === 'native'
}

export function getWorldSource(): WorldSource {
  if (typeof window === 'undefined') return 'wasm'
  try {
    return resolveWorldSource(window.localStorage.getItem(SOURCE_KEY), !!window.thbDesktop)
  } catch {
    return resolveWorldSource(null, !!window.thbDesktop)
  }
}

/**
 * Give an active browser-local worker the first chance to durably save and
 * release its Web Lock. Native pages have no listener and reload immediately.
 * This also catches temporary WASM fallback worlds.
 */
export function reloadAppSafely(options: AppReloadOptions = {}): boolean {
  const detail: LocalWorldReloadDetail = {
    operation: options.operation ?? 'reload',
    onFailure: options.onFailure,
    failureMessage: options.failureMessage,
  }
  const event = new CustomEvent<LocalWorldReloadDetail>(LOCAL_WORLD_RELOAD_EVENT, {
    cancelable: true,
    detail,
  })
  if (!window.dispatchEvent(event)) return true

  if (options.requireLocalWorld) {
    options.onFailure?.()
    void showNotice(
      t('dialogs.worldNotice.worldLoading'),
      options.unavailableMessage ?? t('dialogs.worldNotice.loadingRefresh'),
    )
    return false
  }

  window.location.reload()
  return true
}

/** Makes `seed` this browser's world seed: a recovery can bring back a world made with another seed. */
export function setOwnWorldSeed(seed: string): void {
  if (!/^\d+$/.test(seed)) return
  try {
    window.localStorage.setItem(SEED_KEY, seed)
  } catch {
    /* noop */
  }
}

/** This browser's world seed as stored, without making one up: null before a world exists or after a reset. */
export function readOwnWorldSeed(): string | null {
  try {
    const seed = window.localStorage.getItem(SEED_KEY)
    return seed && /^\d+$/.test(seed) ? seed : null
  } catch {
    return null
  }
}

export function getOwnWorldSeed(): string {
  if (typeof window === 'undefined') return '42'
  try {
    const existing = window.localStorage.getItem(SEED_KEY)
    if (existing && /^\d+$/.test(existing)) return existing
  } catch {
    return '42'
  }
  const words = new Uint32Array(2)
  crypto.getRandomValues(words)
  const seed = ((BigInt(words[0]!) << 32n) | BigInt(words[1]!)).toString()
  try {
    window.localStorage.setItem(SEED_KEY, seed)
  } catch {
    /* noop */
  }
  return seed
}

export function requestOwnWorldReset(
  seed?: string,
  options: { empty?: boolean; headStart?: boolean } = {},
): boolean {
  const snapshot = readLocalWorldRequestSnapshot()
  if (!snapshot) {
    void showNotice(t('dialogs.worldNotice.storageUnavailable'), t('dialogs.worldNotice.notReset'))
    return false
  }
  try {
    window.localStorage.setItem(RESET_KEY, '1')
    window.localStorage.removeItem(RECOVERY_KEY)
    if (options.empty) {
      window.localStorage.setItem(EMPTY_KEY, '1')
      window.localStorage.removeItem(HEAD_START_KEY)
    } else if (options.headStart) {
      window.localStorage.setItem(HEAD_START_KEY, '1')
      window.localStorage.removeItem(EMPTY_KEY)
    } else {
      window.localStorage.removeItem(EMPTY_KEY)
      window.localStorage.removeItem(HEAD_START_KEY)
    }
    if (seed && /^\d+$/.test(seed)) window.localStorage.setItem(SEED_KEY, seed)
    else window.localStorage.removeItem(SEED_KEY)
  } catch {
    restoreLocalWorldRequestSnapshot(snapshot)
    void showNotice(t('dialogs.worldNotice.storageUnavailable'), t('dialogs.worldNotice.notReset'))
    return false
  }
  if (options.empty) openEmptyWorldTab()
  // The new world opens whole, not on the old one's saved view.
  const camera = forgetSavedCameraForReload()
  return reloadAppSafely({
    operation: 'reset',
    onFailure: () => {
      camera.resume()
      restoreLocalWorldRequestSnapshot(snapshot)
    },
    failureMessage: t('dialogs.worldNotice.checkpointReset'),
    requireLocalWorld: true,
    unavailableMessage: t('dialogs.worldNotice.loadingReset'),
  })
}

export function hasOwnWorldResetRequest(): boolean {
  try {
    return window.localStorage.getItem(RESET_KEY) === '1'
  } catch {
    return false
  }
}

export function hasOwnWorldEmptyRequest(): boolean {
  try {
    return window.localStorage.getItem(RESET_KEY) === '1' && window.localStorage.getItem(EMPTY_KEY) === '1'
  } catch {
    return false
  }
}

export function hasOwnWorldHeadStartRequest(): boolean {
  try {
    return (
      window.localStorage.getItem(RESET_KEY) === '1' &&
      window.localStorage.getItem(HEAD_START_KEY) === '1' &&
      window.localStorage.getItem(EMPTY_KEY) !== '1'
    )
  } catch {
    return false
  }
}

export function clearOwnWorldResetRequest() {
  try {
    window.localStorage.removeItem(RESET_KEY)
    window.localStorage.removeItem(EMPTY_KEY)
    window.localStorage.removeItem(HEAD_START_KEY)
  } catch {
    /* noop */
  }
}

export function requestOwnWorldRecovery(recoveryId: string): boolean {
  if (!recoveryId.startsWith(`${OWN_WORLD_ID}:recovery:`)) {
    void showNotice(t('dialogs.worldNotice.badSaveTitle'), t('dialogs.worldNotice.badSaveBody'))
    return false
  }
  const snapshot = readLocalWorldRequestSnapshot()
  if (!snapshot) {
    void showNotice(t('dialogs.worldNotice.storageUnavailable'), t('dialogs.worldNotice.notRecovered'))
    return false
  }
  try {
    window.localStorage.setItem(RECOVERY_KEY, recoveryId)
    window.localStorage.removeItem(RESET_KEY)
  } catch {
    restoreLocalWorldRequestSnapshot(snapshot)
    void showNotice(t('dialogs.worldNotice.storageUnavailable'), t('dialogs.worldNotice.notRecovered'))
    return false
  }
  const camera = forgetSavedCameraForReload(true)
  return reloadAppSafely({
    operation: 'recovery',
    onFailure: () => {
      camera.resume()
      restoreLocalWorldRequestSnapshot(snapshot)
    },
    failureMessage: t('dialogs.worldNotice.checkpointRestore'),
    requireLocalWorld: true,
    unavailableMessage: t('dialogs.worldNotice.loadingRestore'),
  })
}

export function requestOwnWorldCheckpoint(): Promise<boolean> {
  return new Promise((resolve) => {
    let settled = false
    const finish = (ok: boolean) => {
      if (settled) return
      settled = true
      clearTimeout(timer)
      resolve(ok)
    }
    const timer = window.setTimeout(() => finish(false), 8_000)
    const event = new CustomEvent<{ resolve: (ok: boolean) => void }>(LOCAL_WORLD_CHECKPOINT_EVENT, {
      cancelable: true,
      detail: { resolve: finish },
    })
    if (window.dispatchEvent(event)) finish(false)
  })
}

export interface LocalWorldImportDetail {
  world: SavedWorld
  resolve: (failure: ImportSwitchFailure | null) => void
}

/**
 * Replaces this browser's world with an imported one and reloads into it. The running world is kept in recovery
 * saves. Resolves with the reason when nothing was changed.
 */
export async function requestOwnWorldImport(world: SavedWorld): Promise<ImportSwitchFailure | null> {
  const failure = await new Promise<ImportSwitchFailure | null>((resolve) => {
    const event = new CustomEvent<LocalWorldImportDetail>(LOCAL_WORLD_IMPORT_EVENT, {
      cancelable: true,
      detail: { world, resolve },
    })
    if (window.dispatchEvent(event)) resolve('unavailable')
  })
  if (failure) return failure
  // The import is the active save now: a reset or restore still asked for would replace it.
  clearOwnWorldResetRequest()
  clearOwnWorldRecoveryRequest()
  forgetSavedCameraForReload(true)
  setOwnWorldSeed(world.seed)
  window.location.reload()
  return null
}

export function getOwnWorldRecoveryRequest(): string | null {
  try {
    return window.localStorage.getItem(RECOVERY_KEY)
  } catch {
    return null
  }
}

export function clearOwnWorldRecoveryRequest() {
  try {
    window.localStorage.removeItem(RECOVERY_KEY)
  } catch {
    /* noop */
  }
}
