const WASM_MAGIC = [0x00, 0x61, 0x73, 0x6d]

export class StaleEngineAssetError extends Error {
  status: number
  contentType: string

  constructor(status: number, contentType: string) {
    super(`the engine file came back as ${contentType || 'an unknown type'} (HTTP ${status})`)
    this.name = 'StaleEngineAssetError'
    this.status = status
    this.contentType = contentType
  }
}

function startsWithWasmMagic(bytes: Uint8Array): boolean {
  return WASM_MAGIC.every((byte, index) => bytes[index] === byte)
}

export async function staleEngineAsset(
  url: string,
  fetcher: typeof fetch = fetch,
): Promise<StaleEngineAssetError | null> {
  try {
    const response = await fetcher(url)
    const contentType = response.headers.get('content-type') ?? ''
    if (response.status === 404 || response.status === 410) {
      return new StaleEngineAssetError(response.status, contentType)
    }
    if (!response.ok) return null
    const bytes = new Uint8Array(await response.arrayBuffer())
    return startsWithWasmMagic(bytes) ? null : new StaleEngineAssetError(response.status, contentType)
  } catch {
    return null
  }
}

export async function initEngineAsset(
  url: string,
  init: (url: string) => Promise<unknown>,
  fetcher: typeof fetch = fetch,
): Promise<void> {
  try {
    await init(url)
  } catch (error) {
    throw (await staleEngineAsset(url, fetcher)) ?? error
  }
}
