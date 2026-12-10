import { useEffect, useRef, useState } from 'react'
import { getDesktop } from '../../shared/desktop'
import { trackEvent } from '../../shared/observability'
import { screenBusy, TOAST_RETRY_MS } from './screenBusy'
import { t } from '../../i18n'

const RELEASES_URL = 'https://github.com/1homsi/thehumanbox/releases/latest'
const INSTALL_CMD =
  'curl -fsSL https://raw.githubusercontent.com/1homsi/thehumanbox/main/scripts/install-desktop.sh | bash'
const STORAGE_KEY = 'thb-desktop-toast-dismissed-at'
const COOLDOWN_MS = 7 * 24 * 60 * 60 * 1000
// Well after the star prompt (3-5 min), so a first visit meets at most one ask at a time.
export const FIRST_DELAY_MIN_MS = 6 * 60_000
const FIRST_DELAY_MAX_MS = 10 * 60_000

function isMac(): boolean {
  if (typeof navigator === 'undefined') return false
  const p = navigator.platform ?? ''
  const ua = navigator.userAgent ?? ''
  return /Mac|iPhone|iPad|iPod/.test(p) || /Macintosh/.test(ua)
}

function isMobile(): boolean {
  if (typeof navigator === 'undefined') return false
  return /Mobi|Android|iPhone|iPad|iPod/.test(navigator.userAgent ?? '')
}

function shouldShow(): boolean {
  if (getDesktop()) return false
  if (isMobile()) return false
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return true
    const last = parseInt(raw, 10)
    if (!Number.isFinite(last)) return true
    return Date.now() - last >= COOLDOWN_MS
  } catch {
    return true
  }
}

export function DesktopDownloadToast() {
  const [visible, setVisible] = useState(false)
  const [copied, setCopied] = useState(false)
  const copiedTimer = useRef(0)
  useEffect(() => () => window.clearTimeout(copiedTimer.current), [])

  useEffect(() => {
    if (!shouldShow()) return
    let timer = 0
    const show = () => {
      if (screenBusy()) timer = window.setTimeout(show, TOAST_RETRY_MS)
      else setVisible(true)
    }
    timer = window.setTimeout(
      show,
      FIRST_DELAY_MIN_MS + Math.random() * (FIRST_DELAY_MAX_MS - FIRST_DELAY_MIN_MS),
    )
    return () => window.clearTimeout(timer)
  }, [])

  function dismiss() {
    setVisible(false)
    try {
      localStorage.setItem(STORAGE_KEY, String(Date.now()))
    } catch {
      /* noop */
    }
  }

  function onCopy() {
    if (typeof navigator === 'undefined' || !navigator.clipboard) return
    navigator.clipboard
      .writeText(INSTALL_CMD)
      .then(() => {
        setCopied(true)
        window.clearTimeout(copiedTimer.current)
        copiedTimer.current = window.setTimeout(() => setCopied(false), 1800)
      })
      .catch(() => {
        /* noop */
      })
  }

  if (!visible) return null

  const mac = isMac()

  return (
    <div className="desktop-toast" role="status" aria-live="polite">
      <button className="desktop-toast-close" aria-label={t('dialogs.toast.dismiss')} onClick={dismiss}>
        ×
      </button>
      <div className="desktop-toast-title">{t('dialogs.toast.desktopTitle')}</div>
      <div className="desktop-toast-sub">{t('dialogs.toast.desktopSub')}</div>
      {mac ? (
        <div className="desktop-toast-cmd-row">
          <code className="desktop-toast-cmd">{INSTALL_CMD}</code>
          <button className="desktop-toast-copy" onClick={onCopy}>
            {copied ? t('dialogs.toast.copied') : t('dialogs.toast.copy')}
          </button>
        </div>
      ) : null}
      <div className="desktop-toast-actions">
        <a
          className="desktop-toast-primary"
          href={RELEASES_URL}
          target="_blank"
          rel="noreferrer"
          onClick={() => {
            trackEvent('desktop_toast_download_clicked', { mac })
          }}
        >
          {t('dialogs.toast.download')}
        </a>
        <button className="desktop-toast-secondary" onClick={dismiss}>
          {t('dialogs.toast.notNow')}
        </button>
      </div>
    </div>
  )
}
