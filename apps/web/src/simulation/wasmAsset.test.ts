import { describe, expect, it, vi } from 'vitest'
import { engineDownloadFailed, initEngineAsset, staleEngineAsset, StaleEngineAssetError } from './wasmAsset'

const URL = '/assets/sim_core_bg-deadbeef.wasm'
const html = () =>
  new Response('<!doctype html><html></html>', { status: 200, headers: { 'content-type': 'text/html' } })
const wasm = () =>
  new Response(new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]), {
    status: 200,
    headers: { 'content-type': 'application/wasm' },
  })
const magicError = () =>
  new Error('WebAssembly.instantiate(): expected magic word 00 61 73 6d, found 3c 21 64 6f @+0')

describe('staleEngineAsset', () => {
  it('names the status and content type when the page shell is served for the engine file', async () => {
    const stale = await staleEngineAsset(URL, vi.fn(async () => html()) as typeof fetch)
    expect(stale).toBeInstanceOf(StaleEngineAssetError)
    expect(stale).toMatchObject({ status: 200, contentType: 'text/html' })
    expect(stale?.message).toContain('text/html')
    expect(stale?.message).toContain('200')
  })

  it('treats a missing engine file as an older build', async () => {
    const missing = new Response('not found', { status: 404, headers: { 'content-type': 'text/plain' } })
    const stale = await staleEngineAsset(URL, vi.fn(async () => missing) as typeof fetch)
    expect(stale).toMatchObject({ status: 404 })
  })

  it('does not blame the build when the engine file is real', async () => {
    expect(await staleEngineAsset(URL, vi.fn(async () => wasm()) as typeof fetch)).toBeNull()
  })

  it('does not blame the build for a server error or a dropped connection', async () => {
    const broken = new Response('oops', { status: 503 })
    expect(await staleEngineAsset(URL, vi.fn(async () => broken) as typeof fetch)).toBeNull()
    const offline = vi.fn(async () => {
      throw new TypeError('Failed to fetch')
    }) as typeof fetch
    expect(await staleEngineAsset(URL, offline)).toBeNull()
  })
})

describe('initEngineAsset', () => {
  it('starts a healthy engine without asking for the file a second time', async () => {
    const fetcher = vi.fn(async () => wasm()) as typeof fetch
    const init = vi.fn(async () => {})
    await initEngineAsset(URL, init, fetcher)
    expect(init).toHaveBeenCalledWith(URL)
    expect(fetcher).not.toHaveBeenCalled()
  })

  it('turns a compile error on the page shell into a stale build error', async () => {
    const fetcher = vi.fn(async () => html()) as typeof fetch
    const init = vi.fn(async () => {
      throw magicError()
    })
    await expect(initEngineAsset(URL, init, fetcher)).rejects.toBeInstanceOf(StaleEngineAssetError)
  })

  it('keeps the original error when the engine file itself is fine', async () => {
    const fetcher = vi.fn(async () => wasm()) as typeof fetch
    const init = vi.fn(async () => {
      throw new Error('out of memory')
    })
    await expect(initEngineAsset(URL, init, fetcher)).rejects.toThrow('out of memory')
    expect(init).toHaveBeenCalledTimes(1)
  })

  it.each([
    'Load failed',
    'Failed to fetch',
    'Could not download wasm module',
    'WebAssembly compilation aborted: Network error: Response body loading was aborted',
  ])('downloads the engine again after a dropped connection: %s', async (message) => {
    const fetcher = vi.fn(async () => {
      throw new TypeError('Failed to fetch')
    }) as typeof fetch
    const init = vi.fn().mockRejectedValueOnce(new TypeError(message)).mockResolvedValueOnce(undefined)
    await initEngineAsset(URL, init, fetcher, 0)
    expect(init).toHaveBeenCalledTimes(2)
  })

  it('reports a stale build when the second download gets the page shell', async () => {
    let calls = 0
    const fetcher = vi.fn(async () => {
      calls += 1
      if (calls === 1) throw new TypeError('Failed to fetch')
      return new Response('<!doctype html>', { status: 200, headers: { 'content-type': 'text/html' } })
    }) as typeof fetch
    const init = vi
      .fn()
      .mockRejectedValueOnce(new TypeError('Load failed'))
      .mockRejectedValueOnce(new Error('expected magic word 00 61 73 6d'))
    await expect(initEngineAsset(URL, init, fetcher, 0)).rejects.toBeInstanceOf(StaleEngineAssetError)
    expect(init).toHaveBeenCalledTimes(2)
  })

  it('gives up after the second dropped connection', async () => {
    const fetcher = vi.fn(async () => wasm()) as typeof fetch
    const init = vi.fn(async () => {
      throw new TypeError('Load failed')
    })
    await expect(initEngineAsset(URL, init, fetcher, 0)).rejects.toThrow('Load failed')
    expect(init).toHaveBeenCalledTimes(2)
  })
})

describe('engineDownloadFailed', () => {
  it('does not treat a compile or memory failure as a dropped connection', () => {
    expect(engineDownloadFailed(new Error('out of memory'))).toBe(false)
    expect(engineDownloadFailed(magicError())).toBe(false)
    expect(engineDownloadFailed(new Error("invalid value type 'externref'"))).toBe(false)
  })
})
