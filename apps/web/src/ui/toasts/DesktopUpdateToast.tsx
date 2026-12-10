import { useEffect, useState } from 'react'
import { getDesktop } from '../../shared/desktop'
import type { UpdateInfo } from '../../shared/desktop'
import { t } from '../../i18n'

type State =
  { kind: 'idle' } | { kind: 'available'; info: UpdateInfo } | { kind: 'downloaded'; info: UpdateInfo }

export function DesktopUpdateToast() {
  const desktop = getDesktop()
  const [state, setState] = useState<State>({ kind: 'idle' })
  const [dismissed, setDismissed] = useState(false)
  const [installing, setInstalling] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!desktop) return
    const offAvailable = desktop.on('updater:available', (info) => {
      if (!info) return
      setState({ kind: 'available', info: info as UpdateInfo })
    })
    const offDownloaded = desktop.on('updater:downloaded', (info) => {
      if (!info) return
      setState({ kind: 'downloaded', info: info as UpdateInfo })
      setDismissed(false)
      setError(null)
    })
    // Surface updater failures instead of leaving the app silently stuck.
    const offError = desktop.on('updater:error', (payload) => {
      if (!payload?.message) return
      setError(t('dialogs.toast.updateFailed', { message: payload.message }))
      setInstalling(false)
      setDismissed(false)
    })
    return () => {
      offAvailable()
      offDownloaded()
      offError()
    }
  }, [desktop])

  if (!desktop) return null
  if (state.kind === 'idle') return null
  if (dismissed) return null

  const isReady = state.kind === 'downloaded'
  const title = isReady ? t('dialogs.toast.updateReady') : t('dialogs.toast.updateAvailable')
  const subtitle = isReady
    ? t('dialogs.toast.updateReadySub', { version: state.info.version })
    : t('dialogs.toast.updateDownloading', { version: state.info.version })

  return (
    <div style={wrap} role="status" aria-live="polite">
      <div style={left}>
        <div style={titleStyle}>{title}</div>
        <div style={subStyle}>{subtitle}</div>
        {error && (
          <div style={errorStyle} role="alert">
            {error}
          </div>
        )}
      </div>
      <div style={{ display: 'flex', gap: 6 }}>
        {isReady && (
          <button
            style={primaryBtn}
            disabled={installing}
            onClick={() => {
              setInstalling(true)
              setError(null)
              desktop.app
                .installUpdate()
                .then((result) => {
                  // A plain "downloaded" result means the app is restarting. A deferred or
                  // failed install can still come back as "downloaded" with a message: show
                  // it and re-enable the button, keeping the update held.
                  if (result.status === 'downloaded' && !result.message) return
                  setInstalling(false)
                  setError(result.message ?? t('dialogs.toast.updateNotReady'))
                })
                .catch((err: unknown) => {
                  setInstalling(false)
                  setError(err instanceof Error ? err.message : t('dialogs.toast.restartFailed'))
                })
            }}
            title={t('dialogs.toast.restartTitle')}
          >
            {installing ? t('dialogs.toast.restarting') : t('dialogs.toast.restart')}
          </button>
        )}
        <button style={dismissBtn} onClick={() => setDismissed(true)} aria-label={t('dialogs.toast.dismiss')}>
          ✕
        </button>
      </div>
    </div>
  )
}

const wrap: React.CSSProperties = {
  position: 'fixed',
  bottom: 'var(--toast-clearance)',
  right: 16,
  // Under the dialog backdrop (100), like the other toasts: an update never covers an open dialog's controls.
  zIndex: 95,
  display: 'flex',
  alignItems: 'center',
  gap: 12,
  background: 'rgba(20, 17, 13, 0.96)',
  border: '1px solid #5e5648',
  borderLeft: '3px solid #f0c860',
  borderRadius: 6,
  padding: '10px 12px',
  maxWidth: 320,
  fontFamily: 'monospace',
  color: '#d8d2c4',
  boxShadow: '0 8px 28px rgba(0,0,0,0.55)',
}

const left: React.CSSProperties = { flex: 1, minWidth: 0 }

const titleStyle: React.CSSProperties = {
  fontSize: 12,
  fontWeight: 700,
  color: '#f0c860',
  letterSpacing: '0.04em',
  marginBottom: 2,
}

const subStyle: React.CSSProperties = {
  fontSize: 10,
  color: '#999',
}

const errorStyle: React.CSSProperties = {
  fontSize: 10,
  color: '#ff7a68',
  marginTop: 4,
}

const primaryBtn: React.CSSProperties = {
  background: 'rgba(240, 200, 96, 0.15)',
  border: '1px solid rgba(240, 200, 96, 0.55)',
  color: '#f0c860',
  padding: '4px 10px',
  borderRadius: 3,
  fontSize: 10,
  letterSpacing: '0.08em',
  textTransform: 'uppercase',
  cursor: 'pointer',
  fontFamily: 'inherit',
}

const dismissBtn: React.CSSProperties = {
  background: 'transparent',
  border: 'none',
  color: 'var(--px-muted)',
  fontSize: 14,
  cursor: 'pointer',
  padding: '2px 6px',
  fontFamily: 'inherit',
}
