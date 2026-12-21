import { afterEach, describe, expect, it, vi } from 'vitest'

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('IndexedDB connection lifecycle', () => {
  it('closes a late connection after a blocked open was already rejected', async () => {
    vi.resetModules()
    const close = vi.fn()
    const request = {
      result: null as unknown as IDBDatabase,
      error: null,
      onupgradeneeded: null,
      onsuccess: null,
      onerror: null,
      onblocked: null,
    } as unknown as IDBOpenDBRequest
    vi.stubGlobal('indexedDB', { open: vi.fn(() => request) })

    const { loadWorld } = await import('./wasmDb')
    const loading = loadWorld('browser-own')
    request.onblocked?.(new Event('blocked') as IDBVersionChangeEvent)

    await expect(loading).rejects.toThrow('indexedDB open blocked by another tab')

    Object.defineProperty(request, 'result', { value: { close }, configurable: true })
    request.onsuccess?.(new Event('success'))
    expect(close).toHaveBeenCalledOnce()
  })
})

/** Just enough IndexedDB for one store: requests answer in order, and an aborted transaction undoes its writes. */
function memoryDb(records: Map<string, unknown>, failPut?: (key: string) => DOMException | null) {
  const open = () => {
    const request = {} as IDBOpenDBRequest & { result: unknown }
    const transaction = () => {
      const before = new Map(records)
      const queue: (() => void)[] = []
      const tx = { error: null as DOMException | null } as Record<string, unknown> & { error: unknown }
      const call = (name: string) => (tx[name] as (() => void) | undefined)?.()
      let stopped = false
      const abort = (error: DOMException | null) => {
        stopped = true
        tx.error = error
        records.clear()
        for (const [key, value] of before) records.set(key, value)
        call('onabort')
      }
      const ask = (run: () => unknown) => {
        const asked = {} as { result?: unknown; onsuccess?: () => void }
        queue.push(() => {
          asked.result = run()
          if (!stopped) asked.onsuccess?.()
        })
        return asked
      }
      tx.abort = () => abort(null)
      tx.objectStore = () => ({
        get: (key: string) => ask(() => records.get(key)),
        delete: (key: string) => ask(() => void records.delete(key)),
        put: (value: unknown, key: string) =>
          ask(() => {
            const error = failPut?.(key)
            if (error) abort(error)
            else records.set(key, value)
          }),
        openCursor: (range: { lower: string; upper: string }) => {
          const keys = [...records.keys()]
            .filter((key) => key >= range.lower && key <= range.upper)
            .sort()
            .reverse()
          let at = 0
          const asked = {} as { result?: unknown; onsuccess?: () => void }
          const step = () => {
            const key = keys[at++]
            asked.result = key && { key, value: records.get(key), continue: () => queue.push(step) }
            asked.onsuccess?.()
          }
          queue.push(step)
          return asked
        },
      })
      const drain = () => {
        if (stopped) return
        const next = queue.shift()
        if (!next) return call('oncomplete')
        next()
        queueMicrotask(drain)
      }
      queueMicrotask(drain)
      return tx
    }
    request.result = { transaction, close: () => {} } as unknown as IDBDatabase
    queueMicrotask(() => request.onsuccess?.(new Event('success')))
    return request
  }
  vi.stubGlobal('indexedDB', { open })
  vi.stubGlobal('IDBKeyRange', { bound: (lower: string, upper: string) => ({ lower, upper }) })
}

const world = (tick: number) => ({ blob: new Uint8Array(tick), seed: String(tick), tick, savedAt: tick })

describe('recovery saves', () => {
  it('lists every one of them, newest first, and nothing else', async () => {
    vi.resetModules()
    const records = new Map<string, unknown>([
      ['own', world(1)],
      ['own2:recovery:100', world(2)],
      ['migrating:own:recovery:100', world(3)],
    ])
    for (let i = 10; i < 45; i += 1) records.set(`own:recovery:${i}`, world(i))
    memoryDb(records)
    const { listRecoveryWorlds } = await import('./wasmDb')
    const listed = await listRecoveryWorlds('own')
    expect(listed).toHaveLength(35)
    expect(listed[0]).toMatchObject({ id: 'own:recovery:44', tick: 44, bytes: 44 })
    expect(listed.at(-1)).toMatchObject({ id: 'own:recovery:10' })
  })
})

describe('replacing the active save with an import', () => {
  it('keeps the save it replaces', async () => {
    vi.resetModules()
    const records = new Map<string, unknown>([['own', world(1)]])
    memoryDb(records)
    const { replaceWorldKeepingRecovery } = await import('./wasmDb')
    const kept = await replaceWorldKeepingRecovery('own', world(9))
    expect(kept).toMatch(/^own:recovery:\d+:before-import$/)
    expect(records.get('own')).toMatchObject({ tick: 9 })
    expect(records.get(kept)).toMatchObject({ tick: 1 })
  })

  it.each(['own', 'own:recovery:'])('changes nothing when writing %s runs out of room', async (full) => {
    vi.resetModules()
    const records = new Map<string, unknown>([['own', world(1)]])
    memoryDb(records, (key) =>
      key === full || (full !== 'own' && key.startsWith(full))
        ? new DOMException('full', 'QuotaExceededError')
        : null,
    )
    const { replaceWorldKeepingRecovery } = await import('./wasmDb')
    await expect(replaceWorldKeepingRecovery('own', world(9))).rejects.toMatchObject({
      name: 'QuotaExceededError',
    })
    expect([...records]).toEqual([['own', world(1)]])
  })

  it('stops when there is no active save to keep', async () => {
    vi.resetModules()
    const records = new Map<string, unknown>()
    memoryDb(records)
    const { replaceWorldKeepingRecovery } = await import('./wasmDb')
    await expect(replaceWorldKeepingRecovery('own', world(9))).rejects.toThrow('could not be kept')
    expect(records.size).toBe(0)
  })
})
