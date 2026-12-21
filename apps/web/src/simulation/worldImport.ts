import { packSave, SaveFormatError, SaveTooLargeError, unpackSave } from './saveContainer'
import { fromNewerBuild, NotAWorldError, readSaveSummary, type SaveSummary } from './saveSummary'
import type { SavedWorld } from './wasmDb'
import type { SimClass } from './wasmEngine'

/** Why a chosen file was turned down before anything was touched. */
export type ImportCheckFailure =
  'tooBig' | 'notWorld' | 'damaged' | 'newer' | 'refused' | 'unreadable' | 'engine'

/** Why the swap itself did not happen. The world that was running still is. */
export type ImportSwitchFailure = 'checkpoint' | 'quota' | 'storage' | 'unavailable'

export type ImportFailure = ImportCheckFailure | ImportSwitchFailure

export class WorldImportError extends Error {
  readonly reason: ImportCheckFailure

  constructor(reason: ImportCheckFailure, detail: unknown = reason) {
    super(detail instanceof Error ? detail.message : String(detail))
    this.name = 'WorldImportError'
    this.reason = reason
  }
}

export interface ImportLimits {
  fileBytes: number
  unpackedBytes: number
}

const MIB = 1024 * 1024
// The desktop app's own limit. An export is not compressed, so both sizes need the same room.
export const IMPORT_LIMITS: ImportLimits = { fileBytes: 256 * MIB, unpackedBytes: 256 * MIB }
export const IMPORT_LIMIT_MIB = IMPORT_LIMITS.fileBytes / MIB

/** Worlds from before the map grew; the engine centres them on the larger one. */
const OLD_MAP_TILES = 600 * 300

async function readPayload(file: Blob, limits: ImportLimits): Promise<Uint8Array> {
  if (file.size > limits.fileBytes) throw new WorldImportError('tooBig')
  if (file.size === 0) throw new WorldImportError('notWorld', 'the file is empty')
  let bytes: Uint8Array
  try {
    bytes = new Uint8Array(await file.arrayBuffer())
  } catch (error) {
    throw new WorldImportError('unreadable', error)
  }
  try {
    return await unpackSave(bytes, limits.unpackedBytes)
  } catch (error) {
    if (error instanceof SaveTooLargeError) throw new WorldImportError('tooBig', error)
    throw new WorldImportError(error instanceof SaveFormatError && error.newer ? 'newer' : 'damaged', error)
  }
}

function summarize(payload: Uint8Array): SaveSummary {
  if (fromNewerBuild(payload)) throw new WorldImportError('newer')
  try {
    return readSaveSummary(payload)
  } catch (error) {
    throw new WorldImportError(error instanceof NotAWorldError ? 'notWorld' : 'damaged', error)
  }
}

/** Loads the save, checks the engine really took this world, and runs it for a moment. Returns what it holds. */
function tryWorld(Sim: SimClass, payload: Uint8Array, given: SaveSummary): { seed: string; people: number } {
  const blank = Sim.blank(1n)
  const current = readSaveSummary(blank.serialize())
  blank.free()
  if (given.version > current.version) throw new WorldImportError('newer')
  if (given.tiles !== null && given.tiles !== current.tiles && given.tiles !== OLD_MAP_TILES) {
    throw new WorldImportError('damaged', `the terrain has ${given.tiles} tiles, not ${current.tiles}`)
  }
  try {
    const world = Sim.fromSerialized(BigInt(given.seed ?? 0), payload)
    const loaded = readSaveSummary(world.serialize())
    if (loaded.tick !== given.tick || loaded.people !== given.people || loaded.seed === null) {
      throw new Error(
        `the save has ${given.people} people at tick ${given.tick}, but the engine loaded ${loaded.people} at ${loaded.tick}`,
      )
    }
    const people = world.livingPopulation()
    world.tickN(1)
    world.fullFrameBytes(1, 0)
    world.free()
    return { seed: loaded.seed, people }
  } catch (error) {
    throw new WorldImportError('refused', error)
  }
}

/**
 * Checks a file a player picked and turns it into a save record. Nothing in storage is read or written. Runs in a
 * worker of its own, so a file that crashes the engine or fills its memory never reaches the running world.
 */
export async function checkWorldFile(
  file: Blob,
  loadEngine: () => Promise<SimClass>,
  limits: ImportLimits = IMPORT_LIMITS,
): Promise<SavedWorld> {
  const payload = await readPayload(file, limits)
  const given = summarize(payload)
  let Sim: SimClass
  try {
    Sim = await loadEngine()
  } catch (error) {
    throw new WorldImportError('engine', error)
  }
  const { seed, people } = tryWorld(Sim, payload, given)
  return { blob: await packSave(payload), seed, tick: given.tick, savedAt: Date.now(), population: people }
}

export type ImportCheckReply =
  { ok: true; world: SavedWorld } | { ok: false; reason: ImportCheckFailure; detail: string }

const CHECK_TIMEOUT_MS = 3 * 60_000

/** Runs checkWorldFile in its worker. Rejects with a WorldImportError. */
export function inspectWorldFile(file: Blob): Promise<SavedWorld> {
  return new Promise<SavedWorld>((resolve, reject) => {
    const worker = new Worker(new URL('./worldImportWorker.ts', import.meta.url), { type: 'module' })
    const finish = (settle: () => void) => {
      clearTimeout(timer)
      worker.terminate()
      settle()
    }
    const timer = setTimeout(
      () => finish(() => reject(new WorldImportError('engine', 'checking the file took too long'))),
      CHECK_TIMEOUT_MS,
    )
    worker.onmessage = (event: MessageEvent<ImportCheckReply>) => {
      const reply = event.data
      finish(() =>
        reply.ok ? resolve(reply.world) : reject(new WorldImportError(reply.reason, reply.detail)),
      )
    }
    worker.onerror = (event) =>
      finish(() => reject(new WorldImportError('engine', event.message || 'the check stopped')))
    worker.postMessage(file)
  })
}
