// Quotas are estimates for this origin, not free disk space.
export function lowQuota({ usage, quota }: StorageEstimate) {
  if (
    usage === undefined ||
    quota === undefined ||
    !Number.isFinite(usage) ||
    !Number.isFinite(quota) ||
    quota <= 0 ||
    usage < 0
  )
    return null
  const remaining = Math.max(0, quota - usage) / 1048576
  return remaining < 32 || usage >= quota * 0.9 ? Math.floor(remaining) : null
}
