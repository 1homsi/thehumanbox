import * as THREE from 'three'

export const uniforms = {
  uPop: { value: 0 },
  uNight: { value: 0 },
  uTime: { value: 0 },
  /** The same clock for what is only decoration: it stands still for players who want less motion. */
  uMotion: { value: 0 },
  /** Lightning lighting up the land. */
  uFlash: { value: 0 },
  /** Voxel seams and tones: off on weak devices. */
  uSeams: { value: 1 },
  /** 0 people are their map sprites, 1 they are solid figures. */
  uMorph: { value: 0 },
  uTintMul: { value: new THREE.Vector3(1, 1, 1) },
  uTintAdd: { value: new THREE.Vector3(0, 0, 0) },
  uFog: { value: new THREE.Color(0.07, 0.12, 0.17) },
  uFocus: { value: new THREE.Vector4(0, 0, 400, 700) },
}

export const COMMON = /* glsl */ `
uniform float uPop, uNight, uTime, uFlash, uSeams, uMorph;
float screenHash() { return fract(52.9829189 * fract(dot(floor(gl_FragCoord.xy), vec2(.06711056, .00583715)))); }
uniform vec3 uTintMul, uTintAdd, uFog;
uniform vec4 uFocus;
varying vec3 vCell, vCellN, vWorldP;
float vhash(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
/** Faint tone per voxel and a thin seam between voxels, once they are big enough to see. */
vec3 voxelise(vec3 c, float amount) {
  if (uSeams < .5) return c;
  vec3 cell = floor(vCell - vCellN * .5 + .001);
  c *= 1. + (vhash(cell + 7.) - .5) * .09 * amount;
  vec3 f = abs(fract(vCell + .001) - .5), w = fwidth(vCell);
  vec3 seam = smoothstep(.5 - w * 1.2, vec3(.5), f) * (1. - abs(vCellN));
  float big = 1. - smoothstep(.12, .3, max(w.x, max(w.y, w.z)));
  return c * (1. - .13 * max(seam.x, max(seam.y, seam.z)) * big * amount);
}
vec3 finish(vec3 flatC, vec3 lit, float ground, float glow) {
  vec3 c = mix(flatC, lit, uPop);
  vec3 graded = c * uTintMul + uTintAdd;
  c = mix(c, graded, mix(uPop, 1., ground));
  c *= mix(vec3(1.), vec3(.62, .68, .9), uNight * uPop);
  float g = max(step(1.5, glow), min(glow, 1.) * uNight) * uPop;
  c += uFlash * vec3(.55, .6, .7);
  c = mix(c, flatC * 1.12, g);
  float d = length((vWorldP.xz - uFocus.xy) * vec2(1., 1.15));
  return mix(c, uFog, smoothstep(uFocus.z, uFocus.w, d) * uPop);
}
`

type Shader = { uniforms: Record<string, unknown>; vertexShader: string; fragmentShader: string }

/** `where` the model's points are: round its own foot, or already on the map (many small things in one mesh). */
type Placed = 'foot' | 'map'

function patchModelVertex(shader: Shader, varyings: boolean, where: Placed) {
  shader.vertexShader =
    /* glsl */ `attribute float aGround; attribute vec4 aCol2;\nuniform float uPopV;\n` +
    (varyings
      ? /* glsl */ `attribute vec4 aCol;
varying vec3 vCol, vFlat, vCell, vCellN, vWorldP; varying float vGlow;\n`
      : '') +
    shader.vertexShader.replace(
      '#include <begin_vertex>',
      /* glsl */ `#include <begin_vertex>
      transformed.${where === 'map' ? 'y' : 'z'} *= uPopV;
      transformed.y += (aGround + floor(aCol2.a * 255. + .5)) * uPopV;
      ${
        varyings
          ? `vFlat = aCol.rgb; vCol = mix(aCol.rgb, aCol2.rgb, min(1., uPopV * 2.)); vGlow = aCol.a * 2.; vCell = position + vec3(0., floor(aCol2.a * 255. + .5), 0.); vCellN = normal;
      vWorldP = (modelMatrix * instanceMatrix * vec4(transformed, 1.)).xyz;`
          : ''
      }`,
    )
  shader.uniforms.uPopV = uniforms.uPop
}

/** Everything that stands on the ground: instanced voxel models. */
export function modelMaterial(people = false, where: Placed = 'foot'): THREE.MeshLambertMaterial {
  const m = new THREE.MeshLambertMaterial()
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniforms)
    patchModelVertex(shader, true, where)
    shader.fragmentShader =
      COMMON +
      'varying vec3 vCol, vFlat; varying float vGlow;\n' +
      shader.fragmentShader
        .replace(
          '#include <color_fragment>',
          (people ? 'if (screenHash() < uMorph) discard;\n' : '') +
            'diffuseColor.rgb = voxelise(vCol, uPop);',
        )
        .replace(
          '#include <opaque_fragment>',
          'outgoingLight = finish(vFlat, outgoingLight, 0., vGlow);\n#include <opaque_fragment>',
        )
  }
  m.customProgramCacheKey = () => `voxel-model-${people}-${where}`
  return m
}

export function modelDepthMaterial(where: Placed = 'foot'): THREE.MeshDepthMaterial {
  const m = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking })
  m.onBeforeCompile = (shader) => patchModelVertex(shader, false, where)
  m.customProgramCacheKey = () => `voxel-depth-${where}`
  return m
}

/** The land: the map's own ground picture on top, strata down the sides. */
export function groundMaterial(map: THREE.Texture): THREE.MeshLambertMaterial {
  const m = new THREE.MeshLambertMaterial({ map })
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniforms)
    shader.vertexShader =
      /* glsl */ `attribute vec2 aSide; varying vec2 vSide; varying vec3 vCell, vCellN, vWorldP;\n` +
      shader.vertexShader.replace(
        '#include <begin_vertex>',
        `#include <begin_vertex>
        vSide = aSide; vCell = position; vCellN = normal; vWorldP = (modelMatrix * vec4(position, 1.)).xyz;`,
      )
    shader.fragmentShader =
      COMMON +
      /* glsl */ `varying vec2 vSide;\n` +
      shader.fragmentShader
        .replace(
          '#include <map_fragment>',
          /* glsl */ `#include <map_fragment>
          vec3 flatC = diffuseColor.rgb;
          bool water = vSide.y > 1.5 && vSide.y < 2.5;
          if (vCellN.y < .5) {
            // Down the side: turf, then earth or stone in bands of whole voxels.
            float deep = vSide.x - vCell.y;
            vec3 cell = floor(vCell - vCellN * .5 + .001);
            float r = vhash(cell);
            if (vSide.y > 2.5) diffuseColor.rgb *= .97;
            else if (vSide.y > .5) diffuseColor.rgb *= .8 + .16 * r;
            else if (deep > 2. + floor(vhash(vec3(cell.xz, 3.)) * 2.)) {
              vec3 earth = mix(vec3(.47, .32, .22), vec3(.36, .24, .18), smoothstep(3., 9., deep));
              diffuseColor.rgb = earth * (.86 + .24 * r);
            } else diffuseColor.rgb *= .88;
          } else if (water) {
            vec2 p = floor(vCell.xz);
            float wave = sin(p.x * .22 + p.y * .5 + uTime * 1.1) + sin(p.x * .11 - p.y * .31 + uTime * .7);
            float glint = step(1.72, wave) * step(.45, vhash(vec3(floor(p / vec2(3., 1.)), 1.)));
            diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 1.12 + .1, glint * uPop * .8);
          }
          if (vSide.y > .5 && vSide.y < 1.5) {
            float cap = vSide.x + vhash(vec3(floor(vCell.xz / 2.), 5.)) * 14.;
            diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.9, .93, .97), smoothstep(62., 72., cap) * step(vSide.x - vCell.y, 5.) * uPop);
          }
          diffuseColor.rgb = voxelise(diffuseColor.rgb, uPop * (water ? .35 : 1.));`,
        )
        .replace(
          '#include <opaque_fragment>',
          'if (vSide.y > 2.5) outgoingLight = diffuseColor.rgb * mix(.92, .7, uNight);\noutgoingLight = finish(flatC, outgoingLight, 1., 0.);\n#include <opaque_fragment>',
        )
  }
  return m
}

/** For clicks: every pixel says what it is instead of its colour (see `VoxelScene.probe`). */
export const pickUniforms = { uAt: { value: new THREE.Vector2() }, uPop: uniforms.uPop }
const PICK_FRAG = 'varying vec4 vHit; void main() { gl_FragColor = vHit; }'

/**
 * Building: the sprite pixel it was made from. A mountainside: the very spot, on the flat map or in 3D.
 * Anything else that stands: its foot.
 */
const HIT = {
  building: 'vec4(w.x - uAt.x, foot.y - position.y, min(w.z - uAt.y, foot.y - 1.), -2.)',
  slope: 'vec4(w.x - uAt.x, vec2(mix(foot.y - position.y, w.z - uAt.y, uPop)), -1.)',
  foot: 'vec4(foot, foot.y, -1.)',
}
export const modelPickMaterial = (what: keyof typeof HIT) =>
  new THREE.ShaderMaterial({
    uniforms: pickUniforms,
    fragmentShader: PICK_FRAG,
    vertexShader: /* glsl */ `
      attribute float aGround; attribute vec4 aCol2;
      uniform float uPop; uniform vec2 uAt; varying vec4 vHit;
      void main() {
        vec3 p = position;
        p.z *= uPop;
        p.y += (aGround + floor(aCol2.a * 255. + .5)) * uPop;
        vec4 w = instanceMatrix * vec4(p, 1.);
        vec2 foot = instanceMatrix[3].xz - uAt;
        vHit = ${HIT[what]};
        gl_Position = projectionMatrix * viewMatrix * w;
      }`,
  })

export const groundPickMaterial = () =>
  new THREE.ShaderMaterial({
    uniforms: pickUniforms,
    fragmentShader: PICK_FRAG,
    vertexShader: /* glsl */ `
      uniform vec2 uAt; varying vec4 vHit;
      void main() {
        vec4 w = modelMatrix * vec4(position - normal * .01, 1.);
        vHit = vec4(w.xz - uAt, w.z - uAt.y, -1.);
        gl_Position = projectionMatrix * viewMatrix * w;
      }`,
  })

/**
 * Frees an instanced copy of a geometry that is being replaced, but not the attributes named in `shared`:
 * the replacement still draws with those.
 */
export function retire(geometry: THREE.BufferGeometry, shared: Iterable<string>) {
  for (const name of shared) geometry.deleteAttribute(name)
  geometry.setIndex(null)
  geometry.dispose()
}
