const ASKED_KEY = 'thb-storage-persist-asked'
/** Firefox answers persist() with a permission prompt, so it waits until there is a world worth keeping. */
export const PLAY_BEFORE_ASKING_MS = 3 * 60_000

/** Whether the browser has promised not to clear this site's saves on its own; null when it cannot say. */
export async function savesProtected(): Promise<boolean | null> {
  try {
    return (await navigator.storage?.persisted?.()) ?? null
  } catch {
    return null
  }
}

/** Called after each successful save: asks the browser, once ever, to keep the saves. */
export async function askToKeepSaves(playedMs: number): Promise<void> {
  if (!(playedMs >= PLAY_BEFORE_ASKING_MS) || document.visibilityState !== 'visible') return
  if (navigator.userActivation?.hasBeenActive === false) return
  if (typeof navigator.storage?.persist !== 'function') return
  try {
    if (window.localStorage.getItem(ASKED_KEY) !== null) return
    // Written first, so a prompt the player closes or ignores is never shown again.
    window.localStorage.setItem(ASKED_KEY, '1')
    if ((await savesProtected()) !== true) await navigator.storage.persist()
  } catch {
    /* Without storage to remember the question, it is not asked. */
  }
}
