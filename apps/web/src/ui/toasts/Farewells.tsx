import { Suspense, useCallback, useEffect, useRef, useState } from 'react'
import {
  FarewellWatch,
  heirOf,
  joinQueue,
  livingPeople,
  rememberedPerson,
  type Farewell,
} from '../../game/model/farewell'
import { API_BASE } from '../../shared/config'
import { lazyWithRetry } from '../../shared/lazyWithRetry'
import { personName } from '../../shared/personName'
import type { OrgDetail, OrgLife } from '../../shared/types'
import { requestFreshFrame } from '../../simulation/fresh-frame'
import { FAST_FORWARD_SPEED } from '../../simulation/runtimeControls'
import { useSimulationData } from '../../simulation/simulationData'
import { getOwnWorldSeed } from '../../simulation/worldSource'
import { useCurrentScene, useSceneStore } from '../../state/scene'
import { useUIStore } from '../../state/store'
import { tourPick } from '../../state/tour-pick'
import { useWorldReplaced } from '../../state/world-replaced'
import { useWorldStore } from '../../state/worldStore'
import { farewellBusy } from './farewellBusy'

const FarewellCard = lazyWithRetry(() => import('./FarewellCard').then((m) => ({ default: m.FarewellCard })))
const LifeModal = lazyWithRetry(() => import('../modals/LifeModal').then((m) => ({ default: m.LifeModal })))

/** Seconds on a free screen before a card goes away on its own; pointing at it or focusing it holds it. */
export const FAREWELL_SHOW_SECONDS = 25
/** A starred person's card that waited this long for a free screen is old news; the closer bonds wait it out. */
export const FAREWELL_STALE_MS = 120_000
/** While the world races, starred people get at most one card in this time. */
export const RACING_QUIET_MS = 60_000
const ASK_AGAIN_MS = 2_000
const MAX_ASKS = 2

async function fetchJson<T>(path: string): Promise<T | null> {
  try {
    const response = await fetch(`${API_BASE}${path}`)
    return response.ok ? ((await response.json()) as T) : null
  } catch {
    return null
  }
}

/**
 * A small farewell when someone the player follows, has selected or has starred dies. A person missing
 * from a frame is looked up before anything is said, since frames carry neither the dead nor why they died.
 */
export function Farewells({ speed }: { speed: number }) {
  const { apiEnabled, loadLocalOrgDetail, loadLocalOrgLife } = useSimulationData()
  const [queue, setQueue] = useState<Farewell[]>([])
  const [reading, setReading] = useState<{ id: string; name: string; life: OrgLife | null } | null>(null)
  const [, setLook] = useState(0)
  const watch = useRef(new FarewellWatch())
  const asked = useRef(new Map<string, { times: number; waiting: boolean; at: number }>())
  const namesAsked = useRef(new Set<string>())
  const epoch = useRef(0)
  const lastAt = useRef(-Infinity)
  const held = useRef(false)
  const scene = useCurrentScene()
  useUIStore((s) => s.viewFlags)

  const loadDetail = (id: string) =>
    apiEnabled ? fetchJson<OrgDetail>(`/org/${id}`) : loadLocalOrgDetail(id).catch(() => null)
  const loadLife = (id: string) =>
    apiEnabled ? fetchJson<OrgLife>(`/org/${id}/life`) : loadLocalOrgLife(id).catch(() => null)

  const forget = () => {
    epoch.current += 1
    asked.current.clear()
    namesAsked.current.clear()
    lastAt.current = -Infinity
    setQueue([])
    setReading(null)
  }

  const confirm = async ({ id, bond, person }: Pick<Farewell, 'id' | 'bond' | 'person'>) => {
    const now = Date.now()
    if (speed >= FAST_FORWARD_SPEED && bond === 'starred' && now - lastAt.current < RACING_QUIET_MS) {
      watch.current.settle(id)
      return
    }
    const before = asked.current.get(id)
    if (before && (before.waiting || now - before.at < ASK_AGAIN_MS)) return
    const ask = { times: (before?.times ?? 0) + 1, waiting: true, at: now }
    asked.current.set(id, ask)
    const started = epoch.current
    const [detail, life] = await Promise.all([loadDetail(id), loadLife(id)])
    if (started !== epoch.current) return
    ask.waiting = false
    ask.at = Date.now()
    if (watch.current.isAlive(id) || detail?.alive || (!detail && ask.times < MAX_ASKS)) return
    asked.current.delete(id)
    watch.current.settle(id)
    const next: Farewell = {
      id,
      bond,
      person: rememberedPerson(person, detail),
      events: detail?.life_log ?? [],
      life,
      at: Date.now(),
    }
    lastAt.current = next.at
    setQueue((q) => joinQueue(q, next, speed >= FAST_FORWARD_SPEED))
    // Bring the map and the open sheet up to date too: until a complete frame they still show the person.
    requestFreshFrame()
  }

  const keepStarredNames = () => {
    const { starredOrgIds, starredNames, rememberStarredNames } = useUIStore.getState()
    const seen = starredOrgIds.flatMap((id) => {
      const person = watch.current.person(id)
      return person ? [{ id, name: personName(person) }] : []
    })
    rememberStarredNames(seen)
    // Stars from before names were kept: the simulation may still remember who they were.
    for (const id of starredOrgIds) {
      if (starredNames[id] || watch.current.isAlive(id) || namesAsked.current.has(id)) continue
      namesAsked.current.add(id)
      const started = epoch.current
      void loadDetail(id).then((detail) => {
        if (detail && started === epoch.current) rememberStarredNames([{ id, name: personName(detail) }])
      })
    }
  }

  const check = () => {
    const world = useWorldStore.getState().world
    if (!world) return
    const { followOrgId, selectedOrgId, starredOrgIds } = useUIStore.getState()
    const toured = tourPick(selectedOrgId, followOrgId)
    const { restarted, missing } = watch.current.look(world, getOwnWorldSeed(), {
      followed: followOrgId === toured ? null : followOrgId,
      selected: selectedOrgId === toured ? null : selectedOrgId,
      starred: starredOrgIds,
    })
    if (restarted) forget()
    // Raised from the dead: nothing to say goodbye to.
    setQueue((q) =>
      q.some((f) => watch.current.isAlive(f.id)) ? q.filter((f) => !watch.current.isAlive(f.id)) : q,
    )
    for (const person of missing) void confirm(person)
    keepStarredNames()
  }

  const latest = useRef({ check, forget })
  useEffect(() => {
    latest.current = { check, forget }
  })
  useEffect(() => {
    latest.current.check()
    const stops = [
      useWorldStore.subscribe((s, prev) => {
        if (s.world !== prev.world) latest.current.check()
      }),
      useUIStore.subscribe((s, prev) => {
        const changed =
          s.followOrgId !== prev.followOrgId ||
          s.selectedOrgId !== prev.selectedOrgId ||
          s.starredOrgIds !== prev.starredOrgIds
        if (changed) latest.current.check()
      }),
      useWorldReplaced.subscribe(() => {
        watch.current.forget()
        latest.current.forget()
      }),
    ]
    const generation = epoch
    return () => {
      generation.current += 1
      stops.forEach((stop) => stop())
    }
  }, [])

  const current = queue[0]
  const currentId = current?.id
  const readingId = reading?.id
  const world = useWorldStore((s) => (currentId ? s.world : null))
  const busy = readingId === undefined && (scene !== null || farewellBusy())
  const close = useCallback((id: string) => setQueue((q) => q.filter((f) => f.id !== id)), [])

  // A paused world sends no frames, so the screen is looked at again on a timer.
  const left = useRef(FAREWELL_SHOW_SECONDS)
  useEffect(() => {
    left.current = FAREWELL_SHOW_SECONDS
    held.current = false
  }, [currentId])
  useEffect(() => {
    if (!currentId) return
    const timer = window.setInterval(() => {
      setLook((n) => n + 1)
      const hidden = readingId === undefined && (scene !== null || farewellBusy())
      const now = Date.now()
      setQueue((q) => {
        const kept = q.filter(
          (f, i) => (i === 0 && !hidden) || f.bond !== 'starred' || now - f.at < FAREWELL_STALE_MS,
        )
        return kept.length === q.length ? q : kept
      })
      if (hidden || held.current || readingId !== undefined) return
      left.current -= 1
      if (left.current <= 0) close(currentId)
    }, 1000)
    return () => window.clearInterval(timer)
  }, [currentId, readingId, scene, close])

  return (
    <Suspense fallback={null}>
      {current && !busy && world && (
        <FarewellCard
          key={current.id}
          farewell={current}
          living={livingPeople(world)}
          heir={heirOf(current.person, livingPeople(world))}
          onHold={(on) => {
            held.current = on
          }}
          onRead={() => setReading({ id: current.id, name: personName(current.person), life: current.life })}
          onFollow={(id) => {
            useSceneStore.getState().exit()
            useUIStore.getState().followOrg(id)
            close(current.id)
          }}
          onClose={() => close(current.id)}
        />
      )}
      {reading && (
        <LifeModal
          orgId={reading.id}
          orgName={reading.name}
          known={reading.life}
          onClose={() => setReading(null)}
        />
      )}
    </Suspense>
  )
}
