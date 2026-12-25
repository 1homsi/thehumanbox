/** One flat face covering `du` by `dv` voxels: `key` is whatever the caller coloured it with. */
export type EmitFace = (
  axis: number,
  sign: number,
  x: number,
  y: number,
  z: number,
  du: number,
  dv: number,
  key: number,
) => void

/**
 * Faces of a voxel solid, neighbours of one colour joined into the largest rectangles that fit (greedy meshing).
 * `solid` says what is filled, `keyOf` colours a face. Faces turned down are left out: nobody looks from below.
 * The rectangle's u axis is x (z for faces turned sideways) and its v axis is y (z for faces turned up).
 */
export function meshVoxels(
  dims: readonly [number, number, number],
  solid: (x: number, y: number, z: number) => boolean,
  keyOf: (x: number, y: number, z: number, axis: number, sign: number) => number,
  emit: EmitFace,
  /** The side nobody sees: the underside, or the back of a model that is laid on its back. */
  unseen: 'under' | 'back' = 'under',
): void {
  const q = [0, 0, 0]
  for (let axis = 0; axis < 3; axis++) {
    const u = axis === 0 ? 2 : 0
    const v = axis === 1 ? 2 : 1
    const U = dims[u]
    const V = dims[v]
    const mask = new Float64Array(U * V)
    for (const sign of axis === (unseen === 'under' ? 1 : 2) ? [1] : [1, -1]) {
      for (let d = 0; d < dims[axis]; d++) {
        q[axis] = d
        let any = false
        for (let b = 0; b < V; b++)
          for (let a = 0; a < U; a++) {
            q[u] = a
            q[v] = b
            const [x, y, z] = q
            const open =
              solid(x, y, z) &&
              !solid(x + (axis === 0 ? sign : 0), y + (axis === 1 ? sign : 0), z + (axis === 2 ? sign : 0))
            mask[b * U + a] = open ? keyOf(x, y, z, axis, sign) : 0
            any ||= open
          }
        if (!any) continue
        for (let b = 0; b < V; b++)
          for (let a = 0; a < U;) {
            const key = mask[b * U + a]
            if (!key) {
              a++
              continue
            }
            let du = 1
            while (a + du < U && mask[b * U + a + du] === key) du++
            let dv = 1
            grow: for (; b + dv < V; dv++)
              for (let k = 0; k < du; k++) if (mask[(b + dv) * U + a + k] !== key) break grow
            for (let j = 0; j < dv; j++) mask.fill(0, (b + j) * U + a, (b + j) * U + a + du)
            q[u] = a
            q[v] = b
            emit(axis, sign, q[0], q[1], q[2], du, dv, key)
            a += du
          }
      }
    }
  }
}

/** The four corners of a face, counter-clockwise from outside; `top[k]` says whether corner k is on its v edge. */
export function faceCorners(
  axis: number,
  sign: number,
  x: number,
  y: number,
  z: number,
  du: number,
  dv: number,
): { p: number[][]; top: boolean[] } {
  const u = axis === 0 ? 2 : 0
  const v = axis === 1 ? 2 : 1
  const o = [x, y, z]
  if (sign > 0) o[axis]++
  const at = (a: number, b: number) => {
    const p = o.slice()
    p[u] += a
    p[v] += b
    return p
  }
  return (axis === 2 ? 1 : -1) * sign > 0
    ? { p: [at(0, 0), at(du, 0), at(du, dv), at(0, dv)], top: [false, false, true, true] }
    : { p: [at(0, 0), at(0, dv), at(du, dv), at(du, 0)], top: [false, true, true, false] }
}
