type Listener = () => void

export const STALE_ENGINE_RELOAD_KEY = 'thb-stale-engine-reload'
const BUILD = (import.meta.env.VITE_GIT_SHA ?? 'dev') as string

let missedChunks = 0
const listeners = new Set<Listener>()

export function reportStaleBuild(): void {
  missedChunks += 1
  for (const listener of listeners) listener()
}

export function staleBuildCount(): number {
  return missedChunks
}

export function subscribeStaleBuild(listener: Listener): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

function claimStaleEngineReload(build: string): boolean {
  try {
    if (window.sessionStorage.getItem(STALE_ENGINE_RELOAD_KEY) === build) return false
    window.sessionStorage.setItem(STALE_ENGINE_RELOAD_KEY, build)
    return window.sessionStorage.getItem(STALE_ENGINE_RELOAD_KEY) === build
  } catch {
    return false
  }
}

export function recoverFromStaleEngine(reload: () => void, build: string = BUILD): void {
  if (claimStaleEngineReload(build)) reload()
  else reportStaleBuild()
}
