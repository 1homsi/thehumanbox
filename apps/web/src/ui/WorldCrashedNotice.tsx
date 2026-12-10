import * as Dialog from '@radix-ui/react-dialog'
import { useState } from 'react'
import { t } from '../i18n'
import { reloadAppSafely } from '../simulation/worldSource'

interface Props {
  detail?: string
}

export function WorldCrashedNotice({ detail }: Props) {
  const [opener] = useState(() =>
    document.activeElement instanceof HTMLElement ? document.activeElement : null,
  )
  return (
    <Dialog.Root open>
      <Dialog.Portal>
        <Dialog.Content
          role="alertdialog"
          onEscapeKeyDown={(e) => e.preventDefault()}
          onInteractOutside={(e) => e.preventDefault()}
          onCloseAutoFocus={(e) => {
            e.preventDefault()
            if (opener?.isConnected) opener.focus()
          }}
          style={{
            position: 'fixed',
            inset: 0,
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 16,
            padding: 24,
            background: 'rgba(12, 10, 8, 0.88)',
            color: '#c8c0b0',
            fontFamily: 'ui-sans-serif, system-ui, sans-serif',
            zIndex: 99998,
          }}
        >
          <Dialog.Title asChild>
            <h1 style={{ fontSize: 22, margin: 0, letterSpacing: '0.12em', textTransform: 'uppercase' }}>
              {t('dialogs.worldNotice.crashedTitle')}
            </h1>
          </Dialog.Title>
          <Dialog.Description asChild>
            <p style={{ fontSize: 13, color: '#9a9080', maxWidth: 480, textAlign: 'center', margin: 0 }}>
              {t('dialogs.worldNotice.crashedBody')}
            </p>
          </Dialog.Description>
          {detail && (
            <p
              style={{
                fontSize: 11,
                color: 'var(--px-muted)',
                maxWidth: 560,
                maxHeight: 96,
                overflow: 'auto',
                textAlign: 'center',
                margin: 0,
                fontFamily: 'ui-monospace, monospace',
                whiteSpace: 'pre-wrap',
              }}
            >
              {detail}
            </p>
          )}
          <button
            autoFocus
            onClick={() => reloadAppSafely()}
            style={{
              background: '#3a2618',
              color: '#d8d2c4',
              border: '1px solid #5a3a20',
              borderRadius: 4,
              padding: '8px 18px',
              fontSize: 12,
              letterSpacing: '0.10em',
              textTransform: 'uppercase',
              cursor: 'pointer',
            }}
          >
            {t('dialogs.worldNotice.crashedReload')}
          </button>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
