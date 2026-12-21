import type { StateCreator } from 'zustand'
import type { UIState } from '../types'
import { personName } from '../../../shared/personName'
import { loadJson, saveJson } from '../../persistence'
import { useWorldStore } from '../../worldStore'

const STARRED_KEY = 'thb-starred-orgs'

interface StarredRecord {
  /** The world the stars were made in: the simulation's world seed, or '' when there is none. */
  world: string
  ids: string[]
  /** The last known name of each starred person, so one who is long gone can still be named. */
  names?: Record<string, string>
}

function readNames(raw: unknown, ids: readonly string[]): Record<string, string> {
  if (!raw || typeof raw !== 'object') return {}
  const starred = new Set(ids)
  return Object.fromEntries(
    Object.entries(raw).filter(
      (entry): entry is [string, string] => starred.has(entry[0]) && typeof entry[1] === 'string',
    ),
  )
}

/**
 * Stars are kept with the world they belong to. Ids are unique to one world, so a star from an
 * earlier world would otherwise read as a person who vanished from this one. Older saves held a
 * bare list of ids; those have no world yet and are adopted by the first world that starts. Saves
 * without names get them as the people are next seen (see `rememberStarredNames`).
 */
function loadStarred(): Required<StarredRecord> {
  const raw = loadJson<unknown>(STARRED_KEY, [])
  if (Array.isArray(raw)) {
    return { world: '', ids: raw.filter((x): x is string => typeof x === 'string'), names: {} }
  }
  if (raw && typeof raw === 'object') {
    const rec = raw as Partial<StarredRecord>
    const ids = Array.isArray(rec.ids) ? rec.ids.filter((x): x is string => typeof x === 'string') : []
    return {
      world: typeof rec.world === 'string' ? rec.world : '',
      ids,
      names: readNames(rec.names, ids),
    }
  }
  return { world: '', ids: [], names: {} }
}

function saveStarred({ world, ids, names = {} }: StarredRecord): void {
  saveJson(STARRED_KEY, Object.keys(names).length > 0 ? { world, ids, names } : { world, ids })
}

export interface StarredSlice {
  starredOrgIds: string[]
  /** Last known names by id; a starred person never seen since names were kept has none. */
  starredNames: Record<string, string>
  /** The world the starred people belong to. */
  starredWorld: string
  showStarredOnly: boolean
  toggleStar: (id: string) => void
  toggleShowStarredOnly: () => void
  /** Keeps the names of starred people; anyone not starred, and names already kept, are ignored. */
  rememberStarredNames: (people: ReadonlyArray<{ id: string; name: string }>) => void
  /** Called when a world starts: keeps the stars if they were made in it, and clears them otherwise. */
  bindStarredWorld: (world: string) => void
}

export const createStarredSlice: StateCreator<UIState, [], [], StarredSlice> = (set, get) => {
  const initial = loadStarred()
  return {
    starredOrgIds: initial.ids,
    starredNames: initial.names,
    starredWorld: initial.world,
    showStarredOnly: false,
    toggleStar: (id) =>
      set((s) => {
        const has = s.starredOrgIds.includes(id)
        const next = has ? s.starredOrgIds.filter((x) => x !== id) : [...s.starredOrgIds, id]
        const names = { ...s.starredNames }
        delete names[id]
        const person = has ? undefined : useWorldStore.getState().byId.get(id)
        if (person) names[id] = personName(person)
        saveStarred({ world: s.starredWorld, ids: next, names })
        return { starredOrgIds: next, starredNames: names }
      }),
    rememberStarredNames: (people) => {
      const { starredOrgIds, starredNames, starredWorld } = get()
      const starred = new Set(starredOrgIds)
      const fresh = people.filter((p) => p.name && starred.has(p.id) && starredNames[p.id] !== p.name)
      if (fresh.length === 0) return
      const names = { ...starredNames, ...Object.fromEntries(fresh.map((p) => [p.id, p.name])) }
      saveStarred({ world: starredWorld, ids: starredOrgIds, names })
      set({ starredNames: names })
    },
    toggleShowStarredOnly: () => set((s) => ({ showStarredOnly: !s.showStarredOnly })),
    bindStarredWorld: (world) => {
      const { starredWorld, starredOrgIds, starredNames } = get()
      if (world === starredWorld) return
      // Stars saved before any world was recorded (world '') belong to the first world that starts.
      if (starredWorld === '') {
        saveStarred({ world, ids: starredOrgIds, names: starredNames })
        set({ starredWorld: world })
        return
      }
      saveStarred({ world, ids: [] })
      set({ starredWorld: world, starredOrgIds: [], starredNames: {} })
    },
  }
}
