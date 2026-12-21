/// <reference types="node" />
import { existsSync, readFileSync } from 'node:fs'
import { gunzipSync, gzipSync } from 'node:zlib'
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { packSave, SAVE_CONTAINER_VERSION, SAVE_MAGIC, sameBytes, unpackSave } from './saveContainer'
import { readSaveSummary } from './saveSummary'
import type { SimClass } from './wasmEngine'
import { checkWorldFile, WorldImportError, type ImportCheckFailure, type ImportLimits } from './worldImport'

const fixtureGz = new Uint8Array(readFileSync(new URL('./fixtures/legacy-world-v7.save.gz', import.meta.url)))
const fixture = new Uint8Array(gunzipSync(fixtureGz))
const text = (value: string) => new TextEncoder().encode(value)
const file = (bytes: Uint8Array | string) =>
  new Blob([typeof bytes === 'string' ? bytes : new Uint8Array(bytes)])

const noEngine = () => Promise.reject(new Error('the engine must not be started for this file'))

async function reasonFor(
  bytes: Uint8Array | string,
  engine: () => Promise<SimClass> = noEngine,
  limits?: ImportLimits,
): Promise<ImportCheckFailure | 'accepted'> {
  try {
    await checkWorldFile(file(bytes), engine, limits)
    return 'accepted'
  } catch (error) {
    if (!(error instanceof WorldImportError)) throw error
    return error.reason
  }
}

afterEach(() => vi.unstubAllGlobals())

describe('files turned down before the engine starts', () => {
  it.each([
    ['an empty file', ''],
    ['plain text', 'hello'],
    ['a picture', Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3])],
    ['an empty object, which the engine would open as a new world', '{}'],
    ['an empty list', '[]'],
    ['another JSON file', '{"name":"client","version":"1.0.0"}'],
    ['a gzipped file of something else', new Uint8Array(gzipSync('not a world'))],
  ])('%s is not a world', async (_name, bytes) => {
    expect(await reasonFor(bytes)).toBe('notWorld')
  })

  it('calls a cut-off or altered save damaged', async () => {
    const packed = await packSave(fixture)
    const flipped = packed.slice()
    flipped.fill(0xff, 2000, 2400)
    expect(await reasonFor(fixture.subarray(0, 100_000))).toBe('damaged')
    expect(await reasonFor(fixtureGz.subarray(0, fixtureGz.byteLength / 2))).toBe('damaged')
    expect(await reasonFor(packed.subarray(0, packed.byteLength - 20))).toBe('damaged')
    expect(await reasonFor(flipped)).toBe('damaged')
    expect(await reasonFor(text('THBSAVE\x02\x92'))).toBe('damaged')
  })

  it('calls a container or a save form it does not know newer', async () => {
    expect(await reasonFor(Uint8Array.from([...SAVE_MAGIC, SAVE_CONTAINER_VERSION + 1, 1, 0]))).toBe('newer')
    expect(await reasonFor(text('THBSAVE\x03anything'))).toBe('newer')
  })

  it('stops at the file limit without reading the file', async () => {
    const big = file('x'.repeat(100))
    const read = vi.spyOn(big, 'arrayBuffer')
    await expect(checkWorldFile(big, noEngine, { fileBytes: 99, unpackedBytes: 1000 })).rejects.toMatchObject(
      { reason: 'tooBig' },
    )
    expect(read).not.toHaveBeenCalled()
  })

  it('reports a file the browser cannot read', async () => {
    const gone = file('x')
    vi.spyOn(gone, 'arrayBuffer').mockRejectedValue(new DOMException('gone', 'NotReadableError'))
    await expect(checkWorldFile(gone, noEngine)).rejects.toMatchObject({ reason: 'unreadable' })
  })

  it('reports an engine that cannot start', async () => {
    expect(await reasonFor(fixture)).toBe('engine')
  })
})

describe.each(['browser streams', 'the fallback'])('gzip bombs, unpacked with %s', (kind) => {
  const limits = { fileBytes: 1 << 20, unpackedBytes: 1 << 20 }
  const bomb = new Uint8Array(gzipSync(new Uint8Array(200 << 20)))

  it('stops as soon as the unpacked limit is passed', async () => {
    if (kind === 'the fallback') {
      vi.stubGlobal('CompressionStream', undefined)
      vi.stubGlobal('DecompressionStream', undefined)
    }
    expect(bomb.byteLength).toBeLessThan(limits.fileBytes)
    expect(await reasonFor(bomb, noEngine, limits)).toBe('tooBig')
    expect(await reasonFor(Uint8Array.from([...SAVE_MAGIC, 1, 1, ...bomb]), noEngine, limits)).toBe('tooBig')
  })

  it('still unpacks a save under the limit, and spots one cut short', async () => {
    if (kind === 'the fallback') {
      vi.stubGlobal('CompressionStream', undefined)
      vi.stubGlobal('DecompressionStream', undefined)
    }
    expect(sameBytes(await unpackSave(fixtureGz, 1 << 24), fixture)).toBe(true)
    for (const cut of [1, 9, 5000]) {
      await expect(unpackSave(fixtureGz.subarray(0, -cut), 1 << 24)).rejects.toThrow('decompressed')
    }
  })
})

// The engine build is not in the repository; CI builds it before these run.
const engineDir = new URL('../wasm/sim-core/', import.meta.url)
describe.skipIf(!existsSync(new URL('sim_core_bg.wasm', engineDir)))(
  'with the real engine',
  { timeout: 60_000 },
  () => {
    let Sim: SimClass
    let exported: Uint8Array
    let seedOfExport: bigint
    const engine = async () => Sim

    beforeAll(async () => {
      const built = (await import('../wasm/sim-core/sim_core.js')) as {
        default: (options: { module_or_path: BufferSource }) => Promise<unknown>
        Sim: SimClass
      }
      await built.default({ module_or_path: readFileSync(new URL('sim_core_bg.wasm', engineDir)) })
      Sim = built.Sim
      seedOfExport = 13140519938601842689n
      const world = new Sim(seedOfExport)
      world.tickN(120)
      exported = world.serialize()
      world.free()
    }, 60_000)

    it('takes an exported world back exactly, whether raw, gzipped or packed', async () => {
      for (const bytes of [exported, new Uint8Array(gzipSync(exported)), await packSave(exported)]) {
        const world = await checkWorldFile(file(bytes), engine)
        expect(world).toMatchObject({ seed: String(seedOfExport), tick: 120 })
        expect(world.population).toBeGreaterThan(0)
        expect(sameBytes(await unpackSave(world.blob), exported)).toBe(true)
      }
    })

    it('takes an old JSON save, with its seed kept to the last digit', async () => {
      const seed = /"world_seed":(\d+)/.exec(new TextDecoder().decode(fixture))![1]
      expect(await checkWorldFile(file(fixtureGz), engine)).toMatchObject({
        seed,
        tick: 9538,
        population: 25,
      })
    })

    it('reads the same summary the engine loads', () => {
      expect(readSaveSummary(exported)).toMatchObject({
        version: 7,
        tick: 120,
        seed: String(seedOfExport),
        tiles: 800 * 400,
      })
    })

    it('calls a later schema newer', async () => {
      expect(await reasonFor('{"version":99,"tick_count":5,"organisms":[]}', engine)).toBe('newer')
    })

    it('refuses a save the engine cannot load, and terrain of the wrong size', async () => {
      expect(await reasonFor('{"version":7,"tick_count":5,"organisms":[{"x":"no"}]}', engine)).toBe('refused')
      expect(
        await reasonFor('{"version":7,"tick_count":5,"organisms":[],"grid":{"tiles":[1]}}', engine),
      ).toBe('damaged')
    })

    it('refuses a world the engine quietly swapped for a new one', async () => {
      const swapping = {
        blank: (seed: bigint) => Sim.blank(seed),
        fromSerialized: (seed: bigint) => new Sim(seed),
      } as unknown as SimClass
      expect(await reasonFor(exported, async () => swapping)).toBe('refused')
    })

    it('never crashes on a save cut at any point', async () => {
      for (let part = 1; part < 12; part += 1) {
        const cut = exported.subarray(0, Math.floor((exported.byteLength * part) / 12))
        expect(await reasonFor(cut, engine)).toBe('damaged')
      }
    })
  },
)
