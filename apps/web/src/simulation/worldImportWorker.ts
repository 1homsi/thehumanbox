import { startSingleEngine } from './wasmEngine'
import { checkWorldFile, WorldImportError, type ImportCheckReply } from './worldImport'

const scope = self as unknown as Worker

self.onmessage = (event: MessageEvent<Blob>) => {
  checkWorldFile(event.data, async () => (await startSingleEngine()).Sim).then(
    (world) => {
      const reply: ImportCheckReply = { ok: true, world }
      scope.postMessage(reply, [world.blob.buffer as ArrayBuffer])
    },
    (error: unknown) => {
      const reply: ImportCheckReply = {
        ok: false,
        reason: error instanceof WorldImportError ? error.reason : 'engine',
        detail: error instanceof Error ? error.message : String(error),
      }
      scope.postMessage(reply)
    },
  )
}
