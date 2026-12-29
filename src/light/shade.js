import { FloatType, NearestFilter, RGFormat, WebGLRenderTarget } from 'three';
import { pass, v, v2, v4, VIEW, GRAIN } from './pass.js';
import { FACE } from './chunks.js';

const PHASE = `ivec2 phasePixel(ivec2 c, ivec2 size, bool toScreen) {
  ivec2 tile = c & ~31, p = c - tile;
  if (any(greaterThan(tile + 32, size))) return c;
  return tile + (toScreen ? (p & 7) * 4 + (p >> 3) : (p & 3) * 8 + (p >> 2));
}`;

/**
 * How open each spot is, along two slices through the picture (after Jimenez, "Practical Realtime Strategies for Accurate Indirect Occlusion"), and whether the last hand's breadth of its way to the sun is free.
 * Writes r: open, g: contact shadow of the sun, b: depth in metres, a: packed indirect light. `tick` turns the slices from picture to picture, so that the picture that remembers (steady.js) sees many of them.
 */
export const openness = () => {
  const centres = new WebGLRenderTarget(1, 1, { format: RGFormat, type: FloatType, minFilter: NearestFilter, magFilter: NearestFilter, depthBuffer: false });
  const coordinates = pass({}, 'void main() { gl_FragColor = vec4(u, 0., 1.); }');
  const shade = pass({ tC: v(null), bounce: v(0), tUV: v(null), tZ: v(null), tF: v(null), P: v4(), res: v2(), sun: v4(), tick: v(0) }, `uniform highp sampler2D tUV, tZ; uniform sampler2D tF, tC; uniform float bounce; uniform vec2 res; uniform vec4 sun; uniform float tick; ${VIEW} ${GRAIN} ${FACE} ${PHASE}
  float lz(vec2 q) { return texture2D(tZ, q).r; }
  vec3 facing(ivec2 c, vec2 u, vec3 p, float z, vec2 e) {
    vec4 f = texelFetch(tF, c * 2, 0); if (f.b > 0.) return unocta(f.xy);
    float zl = lz(u - vec2(e.x, 0.)), zr = lz(u + vec2(e.x, 0.)), zd = lz(u - vec2(0., e.y)), zu = lz(u + vec2(0., e.y));
    vec3 dx = abs(zl - z) < abs(zr - z) ? p - vp(u - vec2(e.x, 0.), zl) : vp(u + vec2(e.x, 0.), zr) - p, dy = abs(zd - z) < abs(zu - z) ? p - vp(u - vec2(0., e.y), zd) : vp(u + vec2(0., e.y), zu) - p; return normalize(cross(dx, dy));
  }
  void main() {
    ivec2 c = phasePixel(ivec2(gl_FragCoord.xy), ivec2(res), true);
    vec2 e = 1. / res, u = texelFetch(tUV, c, 0).xy;
    float z = lz(u); if (z > 220.) { gl_FragColor = vec4(1., 1., min(z, 6e4), 0.); return; }
    vec3 p = vp(u, z), w = normalize(-p), n = facing(c, u, p, z, e); if (dot(n, w) < .02) n = normalize(n + w * (.02 - dot(n, w)));
    float turn = fract(float((((c.x + c.y) & 3) << 2) + (c.x & 3)) / 16. + tick * .618034), off = fract(float((c.y - c.x) & 3) * .25 + .125 + tick * .381966);
    vec3 indirect = vec3(0.);
    float R = clamp(z * .16, .7, 3.4), sr = min(R / (P.y * z) * .5, .3), open = 0.; vec2 asp = vec2(P.y / P.x, 1.);
    for (int s = 0; s < 2; s++) {
      float a = (float(s) + turn) * 1.5707963; vec2 d = vec2(cos(a), sin(a)); vec3 sd = vec3(d, 0.), od = sd - dot(sd, w) * w, ax = normalize(cross(sd, w)), pn = n - ax * dot(n, ax); float pl = length(pn), cn = clamp(dot(pn, w) / max(pl, 1e-4), -1., 1.), na = sign(dot(od, pn)) * acos(cn); float h[2]; h[0] = h[1] = -1.;
      for (int k = 0; k < 2; k++) { float sg = k == 0 ? -1. : 1.; for (int i = 0; i < 5; i++) { float t = (float(i) + off) / 5.; t = t * t * sr + 1.2 * e.y; vec2 q = u + d * asp * t * sg; vec3 o = vp(q, lz(q)) - p; float l = length(o), f = clamp(1. - (l - R * .55) / (R * .6), 0., 1.); // One rotating sample per half-slice, sharing the horizon depth lookup.
        // Reject unrelated depths, grazing receivers and sources facing away.
        if (i == 3 && bounce > 0. && z < 40. && f > 0. && dot(n, o) > .04 * l && all(equal(q, clamp(q, 0., 1.)))) {
          vec3 ray = o / max(.001, l);
          vec4 source = texture2D(tF, q);
          float emit = source.b > 0. ? max(0., dot(unocta(source.xy), -ray)) : .45;
          float weight = max(0., dot(n, ray) - .04) * emit * f / (1. + l * l * .35);
          vec3 light = max(texture2D(tC, q).rgb, vec3(0.));
          indirect += light * (weight / (1. + max(light.r, max(light.g, light.b)) * .45));
        }
        float c = mix(-1., dot(o, w) / l, f); h[k] = c > h[k] ? c : mix(h[k], c, .3); } }
      float h0 = na + max(-acos(h[0]) - na, -1.5707963), h1 = na + min(acos(h[1]) - na, 1.5707963); open += pl * .25 * (cn * 2. + 2. * (h0 + h1) * sin(na) - cos(2. * h0 - na) - cos(2. * h1 - na));
    }
    float con = 1., face = smoothstep(.03, .2, dot(n, sun.xyz));
    if (sun.w > .1 && z < 60. && face > 0.) {
      float len = clamp(z * .04, .12, .9), b = .012 + z * .0035;
      for (int i = 0; i < 10; i++) { vec3 q = p + n * b * .6 + sun.xyz * len * (float(i) + off) / 10.; float g = -q.z - lz(at(q)); if (g > b * .7 && g < .22 + z * .01) { con = smoothstep(.7, 1., float(i) / 10.); break; } }
      con = mix(1., con, face * smoothstep(60., 38., z));
    }
    // RGB 4:3:4 fits exactly in a half float integer. Square root favours dim light.
    vec3 code = floor(sqrt(min(indirect * (.25 * bounce * (1. - smoothstep(25., 40., z))), vec3(1.))) * vec3(15., 7., 15.) + .5);
    gl_FragColor = vec4(clamp(open * .5, 0., 1.), con, z, dot(code, vec3(128., 16., 1.)));
  }`);
  shade.onBeforeRender = (renderer, scene, camera, geometry, mesh) => {
    const target = renderer.getRenderTarget();
    if (shade.uniforms.tUV.value && centres.width === target.width && centres.height === target.height) return;
    centres.setSize(target.width, target.height);
    renderer.setRenderTarget(centres);
    try { renderer.renderBufferDirect(camera, scene, geometry, coordinates, mesh, null); }
    finally { renderer.setRenderTarget(target); }
    shade.uniforms.tUV.value = centres.texture;
  };
  shade.addEventListener('dispose', () => { centres.dispose(); coordinates.dispose(); });
  return shade;
};

/** Takes the scatter out of openness(): the mean of four by four dots that lie as deep as this one. */
export const calm = () => pass({ tA: v(null) }, `uniform sampler2D tA; ${PHASE}
  vec4 shade(ivec2 c, ivec2 size) { return texelFetch(tA, phasePixel(c, size, false), 0); }
  void main() {
    ivec2 c = ivec2(gl_FragCoord.xy), size = textureSize(tA, 0); vec4 o = shade(c, size); vec2 s = vec2(0.); float w = 0.;
    for (int y = -2; y < 2; y++) for (int x = -2; x < 2; x++) { vec4 q = shade(clamp(c + ivec2(x, y), ivec2(0), size - 1), size); float k = max(0., 1. - abs(q.b - o.b) / (o.b * .035 + .03)) + 1e-3; s += q.rg * k; w += k; }
    gl_FragColor = vec4(s / w, o.ba);
  }`);
