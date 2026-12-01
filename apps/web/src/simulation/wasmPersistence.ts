export type StorageRetry<SavedWorld> =
  | { kind: 'read' }
  | { kind: 'reset'; seed: string; empty?: boolean; headStart?: boolean }
  | { kind: 'restore'; recoveryId: string }
  // `restored`: the world kept running is the one read from this save (it was migrated), not a fresh one.
  | { kind: 'preserve'; world: SavedWorld; recoveryId: string; restored?: boolean }

const RETRY_PRIORITY: Record<StorageRetry<unknown>['kind'], number> = {
  read: 1,
  preserve: 2,
  restore: 3,
  reset: 4,
}

export function rememberStorageRetry<SavedWorld>(
  current: StorageRetry<SavedWorld> | null,
  next: StorageRetry<SavedWorld>,
): StorageRetry<SavedWorld> {
  if (current && RETRY_PRIORITY[current.kind] >= RETRY_PRIORITY[next.kind]) return current
  return next
}

export interface StorageRetryOperations<SavedWorld> {
  persist: () => Promise<boolean>
  read: () => Promise<boolean>
  reset: (seed: string, empty?: boolean, headStart?: boolean) => Promise<boolean>
  restore: (recoveryId: string) => Promise<boolean>
  preserve: (world: SavedWorld, recoveryId: string, restored?: boolean) => Promise<boolean>
}

export function runStorageRetry<SavedWorld>(
  storageReady: boolean,
  retry: StorageRetry<SavedWorld> | null,
  operations: StorageRetryOperations<SavedWorld>,
): Promise<boolean> {
  if (storageReady) return operations.persist()
  if (!retry) return Promise.resolve(false)

  switch (retry.kind) {
    case 'read':
      return operations.read()
    case 'reset':
      return retry.headStart
        ? operations.reset(retry.seed, retry.empty === true, true)
        : operations.reset(retry.seed, retry.empty)
    case 'restore':
      return operations.restore(retry.recoveryId)
    case 'preserve':
      return retry.restored
        ? operations.preserve(retry.world, retry.recoveryId, true)
        : operations.preserve(retry.world, retry.recoveryId)
  }
}

/**
 * Where the original of a save this build migrated on load is kept: beside the world's other recovery copies, so
 * Settings can bring it back if the migrated world turns out wrong. The next autosave replaces the save itself.
 */
export function beforeUpdateCopyId(recoveryPrefix: string, savedAt: number): string {
  return `${recoveryPrefix}${savedAt}:before-update`
}

export function localSaveWorkerRequest(status: {
  phase: string
  retryable?: boolean
}): 'save' | 'retry_storage' {
  return status.phase === 'error' && status.retryable === true ? 'retry_storage' : 'save'
}

export function findRequestedRecovery<T extends { id: string }>(
  recoveryId: string,
  recoveries: readonly T[],
): T | null {
  return recoveries.find((recovery) => recovery.id === recoveryId) ?? null
}

/**
 * A reload checkpoint may finish after the renderer has already timed out and
 * told the player that reload was cancelled. In that case the worker must stay
 * alive instead of releasing its lock and leaving the current page frozen.
 */
export function canFinalizeReloadCheckpoint(
  saveSucceeded: boolean,
  deadlineAt: number,
  now = Date.now(),
): boolean {
  return saveSucceeded && Number.isFinite(deadlineAt) && now <= deadlineAt
}

export interface ReloadCheckpointOperations {
  quiesce: () => void
  persist: () => Promise<boolean>
  resume: () => void
}

export async function runReloadCheckpoint(
  deadlineAt: number,
  operations: ReloadCheckpointOperations,
  now: () => number = Date.now,
): Promise<boolean> {
  operations.quiesce()
  let saved: boolean
  try {
    saved = await operations.persist()
  } catch {
    operations.resume()
    return false
  }
  const canFinalize = canFinalizeReloadCheckpoint(saved, deadlineAt, now())
  if (!canFinalize) operations.resume()
  return canFinalize
}
