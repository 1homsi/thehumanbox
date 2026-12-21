import { useEffect, useState } from 'react'
import { formatNumber, t } from '../../i18n'
import { askConfirm } from '../../shared/confirm'
import { trackEvent } from '../../shared/observability'
import { exportName } from '../../simulation/export-name'
import { lowQuota } from '../../simulation/quota-warning'
import { unpackSave } from '../../simulation/saveContainer'
import { deleteWorld, listRecoveryWorlds, loadWorld, type RecoveryWorld } from '../../simulation/wasmDb'
import {
  IMPORT_LIMIT_MIB,
  inspectWorldFile,
  WorldImportError,
  type ImportFailure,
} from '../../simulation/worldImport'
import {
  OWN_WORLD_ID,
  requestOwnWorldCheckpoint,
  requestOwnWorldImport,
  requestOwnWorldRecovery,
} from '../../simulation/worldSource'
import { eventDate } from '../event-date'

export interface StorageNote {
  text: string
  error?: boolean
}

const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error))

function importFailureText(reason: ImportFailure): string {
  const why =
    reason === 'tooBig'
      ? t('settings.web.importError.tooBig', { mb: IMPORT_LIMIT_MIB })
      : t(`settings.web.importError.${reason}`)
  return `${why} ${t('settings.web.importUnchanged')}`
}

/** The browser's saved worlds: the list of recovery saves and what a player can do with them. */
export function useSavedWorlds(enabled: boolean) {
  const [recoveries, setRecoveries] = useState<RecoveryWorld[]>([])
  const [message, setMessage] = useState<StorageNote | null>(null)
  const [remaining, setRemaining] = useState<number | null>(null)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    if (!enabled) return
    let active = true
    async function check() {
      try {
        const estimate = await navigator.storage?.estimate?.()
        if (active && estimate) setRemaining(lowQuota(estimate))
      } catch {
        /* Some browsers restrict estimates. */
      }
    }
    void check()
    return () => {
      active = false
    }
  }, [enabled, recoveries])

  useEffect(() => {
    if (!enabled) return
    void listRecoveryWorlds(OWN_WORLD_ID)
      .then(setRecoveries)
      .catch((error) =>
        setMessage({ text: t('settings.web.listFailed', { error: String(error) }), error: true }),
      )
  }, [enabled])

  async function exportWorld(id: string) {
    const kind = id === OWN_WORLD_ID ? 'own' : 'recovery'
    setBusy(true)
    setMessage(null)
    try {
      if (id === OWN_WORLD_ID && !(await requestOwnWorldCheckpoint())) {
        throw new Error(t('settings.web.checkpointFailed'))
      }
      const saved = await loadWorld(id)
      if (!saved) throw new Error(t('settings.web.saveGone'))
      const bytes = new Uint8Array(await unpackSave(saved.blob)).buffer
      const url = URL.createObjectURL(new Blob([bytes], { type: 'application/json' }))
      const link = document.createElement('a')
      link.href = url
      link.download = exportName(saved.seed, saved.tick, kind === 'recovery')
      link.click()
      setTimeout(() => URL.revokeObjectURL(url), 1000)
      setMessage({
        text: t('settings.web.exported', { when: eventDate(saved.tick) }) + ' · ' + link.download,
      })
      trackEvent('world_export', { kind, ok: true })
    } catch (error) {
      trackEvent('world_export', { kind, ok: false })
      setMessage({ text: t('settings.web.exportFailed', { error: errorText(error) }), error: true })
    } finally {
      setBusy(false)
    }
  }

  async function importWorld(file: File) {
    const failed = (reason: ImportFailure) => {
      trackEvent('world_import', { ok: false, reason })
      setMessage({ text: importFailureText(reason), error: true })
    }
    setBusy(true)
    setMessage({ text: t('settings.web.importChecking', { name: file.name }) })
    try {
      const world = await inspectWorldFile(file)
      setMessage(null)
      const confirmed = await askConfirm({
        title: t('settings.web.importTitle'),
        body: [
          file.name,
          `${eventDate(world.tick)} · ${t('dialogs.tree.aliveCount', { count: formatNumber(world.population ?? 0) })}`,
          t('settings.web.importBody'),
        ].join('\n\n'),
        confirmLabel: t('settings.web.importConfirm'),
      })
      if (!confirmed) return
      setMessage({ text: t('settings.web.importSwitching') })
      const failure = await requestOwnWorldImport(world)
      if (failure) failed(failure)
      else trackEvent('world_import', { ok: true }, { send_instantly: true })
    } catch (error) {
      failed(error instanceof WorldImportError ? error.reason : 'storage')
    } finally {
      setBusy(false)
    }
  }

  async function restore(recovery: RecoveryWorld) {
    const confirmed = await askConfirm({
      title: t('settings.web.restoreTitle'),
      body: t('settings.web.restoreBody', { when: eventDate(recovery.tick) }),
      confirmLabel: t('settings.web.restoreConfirm'),
    })
    if (!confirmed) return
    const ok = requestOwnWorldRecovery(recovery.id)
    trackEvent('world_restore', { kind: 'recovery', ok }, { send_instantly: true })
  }

  async function removeSaves(saves: readonly RecoveryWorld[], done: string) {
    setBusy(true)
    try {
      for (const { id } of saves) {
        await deleteWorld(id)
        setRecoveries((items) => items.filter((item) => item.id !== id))
      }
      setMessage({ text: done })
    } catch (error) {
      setMessage({ text: t('settings.web.deleteFailed', { error: errorText(error) }), error: true })
    } finally {
      setBusy(false)
    }
  }

  async function remove(recovery: RecoveryWorld) {
    const confirmed = await askConfirm({
      title: t('settings.web.deleteTitle'),
      body: t('settings.web.deleteBody', { when: eventDate(recovery.tick) }),
      confirmLabel: t('settings.web.deleteConfirm'),
      danger: true,
    })
    if (confirmed) await removeSaves([recovery], t('settings.web.recoveryDeleted'))
  }

  async function removeAll() {
    const confirmed = await askConfirm({
      title: t('settings.web.deleteAllTitle'),
      body: t('settings.web.deleteAllBody', { count: formatNumber(recoveries.length) }),
      confirmLabel: t('settings.web.deleteAllConfirm'),
      danger: true,
    })
    if (confirmed) await removeSaves(recoveries, t('settings.web.allDeleted'))
  }

  return { recoveries, message, remaining, busy, exportWorld, importWorld, restore, remove, removeAll }
}

export type SavedWorlds = ReturnType<typeof useSavedWorlds>
