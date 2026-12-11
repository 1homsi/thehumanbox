const key = 'thb-recent-tools'
export function recentTools(): string[] {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(value) ? value.filter((id): id is string => typeof id === 'string').slice(0, 5) : []
  } catch {
    return []
  }
}
export function rememberTool(id: string) {
  const ids = [id, ...recentTools().filter((old) => old !== id)].slice(0, 5)
  try {
    localStorage.setItem(key, JSON.stringify(ids))
  } catch {
    /* Storage is optional. */
  }
}
