import { useEffect } from 'react'
import { create } from 'zustand'
import { WASM_BASE_TICK_MS } from '../simulation/runtimeControls'
import { useWorldStore } from './worldStore'

const WINDOW_MS = 3000
const MIN_SPAN_MS = 1000

const useSpeedStore = create<{ speed: number | null }>(() => ({ speed: null }))

let samples: [number, number][] = []
let sampling = true
let lastTick: number | null = null

function currentTick(): number {
  return useWorldStore.getState().world?.tick ?? 0
}

function forget(): void {
  if (useSpeedStore.getState().speed !== null) useSpeedStore.setState({ speed: null })
}

function stopSampling(): void {
  sampling = false
  samples = []
  forget()
}

function restartSampling(): void {
  sampling = true
  lastTick = currentTick()
  samples = [[performance.now(), lastTick]]
  forget()
}

useWorldStore.subscribe((state) => {
  if (!sampling) return
  const tick = state.world?.tick ?? 0
  if (tick === lastTick) return
  lastTick = tick
  const now = performance.now()
  samples.push([now, tick])
  while (samples.length > 2 && now - samples[0]![0] > WINDOW_MS) samples.shift()
  const [t0, k0] = samples[0]!
  if (now - t0 >= MIN_SPAN_MS && tick > k0) {
    useSpeedStore.setState({ speed: ((tick - k0) / ((now - t0) / 1000)) * (WASM_BASE_TICK_MS / 1000) })
  }
})

export function useAchievedSpeed(paused: boolean, target: number): number | null {
  const speed = useSpeedStore((s) => s.speed)
  useEffect(() => {
    if (paused) stopSampling()
    else restartSampling()
  }, [paused, target])
  return paused ? null : speed
}
