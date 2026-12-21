import { useEffect, useRef, useState } from 'react'
import clsx from 'clsx'
import { formatDateTime, formatNumber, t } from '../../i18n'
import { savesProtected } from '../../simulation/storageProtection'
import type { RecoveryWorld } from '../../simulation/wasmDb'
import { eventDate } from '../event-date'
import type { SavedWorlds, StorageNote } from './useSavedWorlds'
import './world-storage.css'

const FIRST_SHOWN = 8

export function ImportWorldButton({ storage }: { storage: SavedWorlds }) {
  const picker = useRef<HTMLInputElement>(null)
  return (
    <>
      <button className="lang-btn" disabled={storage.busy} onClick={() => picker.current?.click()}>
        ↑ {t('settings.web.importSave')}
      </button>
      {/* No `accept`: phones grey out files whose ending they do not know, and the content is checked anyway. */}
      <input
        ref={picker}
        type="file"
        hidden
        onChange={(event) => {
          const file = event.currentTarget.files?.[0]
          // Cleared so picking the same file again still counts as a change.
          event.currentTarget.value = ''
          if (file) void storage.importWorld(file)
        }}
      />
    </>
  )
}

export function StorageMessage({ message }: { message: StorageNote | null }) {
  return (
    <div role="status" className={clsx('world-storage-message', message?.error && 'error')}>
      {message?.text}
    </div>
  )
}

/** Says whether the browser may clear the saves on its own, and what to do about it. */
export function StorageProtection() {
  const [kept, setKept] = useState<boolean | null | undefined>(undefined)
  useEffect(() => {
    let active = true
    void savesProtected().then((value) => {
      if (active) setKept(value)
    })
    return () => {
      active = false
    }
  }, [])
  if (kept === undefined) return null
  return (
    <p className={clsx('settings-note', 'world-storage-kept', kept && 'yes')}>
      {t(
        kept
          ? 'settings.web.protected'
          : kept === false
            ? 'settings.web.notProtected'
            : 'settings.web.protectionUnknown',
      )}
    </p>
  )
}

const mib = (bytes: number) =>
  formatNumber(bytes / 1024 / 1024, { minimumFractionDigits: 1, maximumFractionDigits: 1 })

function RecoveryRow({ recovery, storage }: { recovery: RecoveryWorld; storage: SavedWorlds }) {
  const { busy } = storage
  const details = [
    recovery.population !== undefined
      ? t('dialogs.tree.aliveCount', { count: formatNumber(recovery.population) })
      : null,
    recovery.version ? 'v' + recovery.version : null,
  ].filter(Boolean)
  return (
    <li className="world-storage-row">
      <span className="world-storage-row-text">
        {t('settings.web.recoveryLine', {
          when: eventDate(recovery.tick),
          date: formatDateTime(recovery.savedAt),
          size: mib(recovery.bytes),
        })}
        {details.length > 0 && <strong>{details.join(' · ')}</strong>}
      </span>
      <button className="lang-btn" disabled={busy} onClick={() => void storage.exportWorld(recovery.id)}>
        {t('common.export')}
      </button>
      <button className="lang-btn" disabled={busy} onClick={() => void storage.restore(recovery)}>
        {t('common.restore')}
      </button>
      <button className="lang-btn" disabled={busy} onClick={() => void storage.remove(recovery)}>
        {t('common.delete')}
      </button>
    </li>
  )
}

export function RecoverySaves({ storage }: { storage: SavedWorlds }) {
  const [showAll, setShowAll] = useState(false)
  const { recoveries, busy } = storage
  if (recoveries.length === 0) return null
  const shown = showAll ? recoveries : recoveries.slice(0, FIRST_SHOWN)
  const total = recoveries.reduce((sum, recovery) => sum + recovery.bytes, 0)
  return (
    <div className="world-storage">
      <h4 className="world-storage-title">{t('settings.web.recoverySaves')}</h4>
      <div className="settings-note">{t('settings.web.recoveryNote')}</div>
      <div className="settings-note">
        {t('settings.web.recoveryTotal', { count: formatNumber(recoveries.length), size: mib(total) })}
      </div>
      <ul className="world-storage-list">
        {shown.map((recovery) => (
          <RecoveryRow key={recovery.id} recovery={recovery} storage={storage} />
        ))}
      </ul>
      {recoveries.length > 1 && (
        <div className="world-storage-actions">
          {recoveries.length > FIRST_SHOWN && (
            <button className="lang-btn" aria-expanded={showAll} onClick={() => setShowAll(!showAll)}>
              {showAll
                ? t('settings.web.recoveryShowFewer')
                : t('settings.web.recoveryShowAll', { count: formatNumber(recoveries.length) })}
            </button>
          )}
          <button className="lang-btn danger" disabled={busy} onClick={() => void storage.removeAll()}>
            {t('settings.web.deleteAll')}
          </button>
        </div>
      )}
    </div>
  )
}
