/**
 * Where on the ground an effect stands. The flat map draws a flame or a banner "up the
 * screen" from its foot; the 3D view needs to know the foot to stand it up. Painters say so with `anchor`,
 * which only the sprite recorder understands: on a plain canvas it does nothing.
 */
export class AnchorTrack {
  x = new Float32Array(256).fill(NaN)
  y = new Float32Array(256).fill(NaN)
  lift = new Float32Array(256)
  /** The vehicles drawn this frame: the 3D view builds each as a solid of its own. */
  readonly rides: Ride[] = []

  set(i: number, x: number, y: number, lift: number): void {
    if (i >= this.x.length) {
      const grow = (old: Float32Array) => {
        const next = new Float32Array(Math.max(i + 1, old.length * 2))
        next.set(old)
        return next
      }
      this.x = grow(this.x)
      this.y = grow(this.y)
      this.lift = grow(this.lift)
    }
    this.x[i] = x
    this.y[i] = y
    this.lift[i] = lift
  }
}

/** A vehicle on the map: its middle in map pixels and the way it is heading, in radians. */
export interface Ride {
  kind: 'car' | 'bus' | 'truck' | 'wagon' | 'cart' | 'train'
  x: number
  y: number
  dir: number
  /** CSS colours: the body, what it pulls or carries, and its trim. */
  paint?: string
  load?: string
  trim?: string
  loaded?: boolean
  steam?: boolean
  moving?: boolean
}

interface Anchorable {
  ride?: (ride: Ride) => void
  anchor?: (x: number, y: number) => void
  hover?: (height: number) => void
}

/** What is drawn from here on stands upright on this map point. */
export const anchor = (ctx: unknown, x: number, y: number) => (ctx as Anchorable).anchor?.(x, y)
/** What is drawn from here on lies on the ground where it is drawn. */
export const unanchor = (ctx: unknown) => (ctx as Anchorable).anchor?.(NaN, NaN)
/** What is drawn from here on lies flat this many voxels up in the air (wires, birds). */
export const hover = (ctx: unknown, height: number) => (ctx as Anchorable).hover?.(height)
/** What is drawn from here on is only for the flat map: the 3D view has its own (a volcano, its smoke). */
export const flatOnly = (ctx: unknown) => hover(ctx, -1)
/** What is drawn from here on is this vehicle, which the 3D view builds itself. */
export const travel = (ctx: unknown, ride: Ride) => {
  ;(ctx as Anchorable).ride?.(ride)
  flatOnly(ctx)
}
