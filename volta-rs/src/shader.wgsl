// Everything is measured from the camera, so that ten kilometres from the origin nothing trembles. Depth runs from 1 (near) to 0 (far).
struct G { vp: mat4x4<f32>, inv: mat4x4<f32>, shadow: array<mat4x4<f32>, 2>, cam: vec4<f32>, sun: vec4<f32>, sunc: vec4<f32>, zen: vec4<f32>, hor: vec4<f32>, glow: vec4<f32>, m: vec4<f32>, n: vec4<f32>, lamps: array<vec4<f32>, 32>, before: mat4x4<f32>, rx: vec4<f32>, ry: vec4<f32>, rz: vec4<f32>, dcam: vec4<f32>, dhero: vec4<f32>, rt: vec4<f32>, size: vec4<f32>, air: vec4<f32>, moon: vec4<f32>, day: vec4<f32>, sky: vec4<f32>, bolt: vec4<f32>, year: vec4<f32>, leaf: array<vec4<f32>, 48> };
// before: the last frame's vp. rx, ry, rz: the way through a dot of the picture; their fourth numbers, where the rider is. dcam: how far the camera moved, frame number. dhero: the rider, and 1 if there is a last frame.
// rt: level (0 none, 1 light, 2 and mirrors), rays a dot, frames to gather over, 1 to look at what the rays see. size: the picture in dots; 1 if post.rs develops it; the wind, from .3 to 1.5
// air: 1 below the street, how wet it is, share of shops that are open
// year: snow that lies, leaves that lie, dry grass, spring. leaf: for each kind of tree (the fourth number of its tint) how many leaves hang, how far they have turned, what is in flower, how young they are; see year.rs
// m: time, night, fog per metre, exposure. n: lamps in use, cloud, near half width of the shadow, far half width
@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var tShadow: texture_depth_2d_array;
@group(0) @binding(2) var sShadow: sampler_comparison;
@group(0) @binding(3) var tLeaf: texture_2d<f32>;
@group(0) @binding(4) var sLeaf: sampler;
@group(0) @binding(5) var tWall: texture_2d_array<f32>;
@group(0) @binding(6) var sWall: sampler;
@group(0) @binding(7) var tLook: texture_2d<f32>;
@group(0) @binding(8) var tBody: texture_2d_array<f32>;
@group(1) @binding(0) var<uniform> pass_: vec4<u32>;

fn h21(p: vec2<f32>) -> f32 { var q = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn vnoise(p: vec2<f32>) -> f32 { let i = floor(p); let f = fract(p); let u = f * f * (3. - 2. * f); return mix(mix(h21(i), h21(i + vec2(1., 0.)), u.x), mix(h21(i + vec2(0., 1.)), h21(i + vec2(1., 1.)), u.x), u.y); }
fn fbm(p0: vec2<f32>) -> f32 { var p = p0; var a = .5; var s = 0.; for (var i = 0; i < 4; i++) { s += a * vnoise(p); p = p * 2.03 + 17.1; a *= .5; } return s; }
fn turn(p: vec3<f32>, y: f32) -> vec3<f32> { let c = cos(y); let s = sin(y); return vec3(p.x * c - p.z * s, p.y, p.x * s + p.z * c); }

struct IV { @location(0) pos: vec3<f32>, @location(1) nm: vec4<f32>, @location(2) mat: vec4<u32>, @location(3) col: vec4<f32>, @location(4) uv: vec2<f32> };
struct II { @location(8) at: vec3<f32>, @location(9) yaw: f32, @location(10) s: vec2<f32>, @location(11) tint: vec4<f32>, @location(12) phase: f32 };
struct VO { @builtin(position) p: vec4<f32>, @location(0) r: vec3<f32>, @location(1) n: vec3<f32>, @location(2) col: vec4<f32>, @location(3) uv: vec2<f32>, @location(4) @interpolate(flat) mat: u32, @location(5) l: vec3<f32>, @location(6) @interpolate(flat) lf: vec4<f32>, @location(7) @interpolate(flat) kin: vec2<f32> };

/// What the wind does to a leaf. Gusts run through the city, so that one tree after another takes them; a palm frond nods about its foot.
fn blown(at: vec3<f32>, i: II, uv: vec2<f32>) -> vec3<f32> {
  let run = vnoise((i.at.xz - vec2(.86, .5) * g.m.x * 5.) / 17.); let how = gale(i.tint.a); let w = g.size.w * (.45 + 1.1 * run) * how; let to = turn(vec3(.86, 0., .5), -i.yaw); let t = g.m.x;
  if (uv.x > .25 && uv.x < .5 && uv.y > 4. / ROWS && uv.y < 5. / ROWS) { // the picture of palm leaves
    let k = min(length(at.xz) / 3., 1.3); let q = dot(normalize(at.xz + 1e-4), vec2(3.1, 5.3)) + i.phase * 40.; let nod = .6 * sin(t * 1.6 + q) + .3 * sin(t * 3.9 + q * 2.3) + .12 * sin(t * 9. + q * 5. + at.y * 3.); return k * k * w * (to * (.20 + .16 * nod) + vec3(0., .26 * nod - .05, 0.)); }
  let q = t * 1.3 + i.phase * 40. + dot(at, vec3(1.7, .9, 2.3)); return (vec3(sin(q), .4 * sin(q * 1.7), cos(q * .9)) * (.012 + .022 * w) + to * w * (.03 + .03 * sin(t * 1.1 + i.phase * 40.))) * min(at.y * i.s.y * .15, 1.) + select(vec3(0.), vec3(sin(t * 8.3 + dot(at, vec3(23., 17., 9.))), .6 * sin(t * 10.1 + dot(at, vec3(11., 29., 19.))), cos(t * 7.1 + dot(at, vec3(13., 21., 27.)))) * .016 * w * min(at.y * 2., 1.), how > 1.2);
}
/// How the wind takes a plant: stiff leaves hardly, thin ones on long stalks at every breath. year.rs gives it in the two upper bits of the code.
fn gale(a: f32) -> f32 { let k = u32(a * 255. + .5); if (code_of(a) == 0u) { return 1.; } return array<f32, 4>(1., .42, 1., 1.75)[k >> 6u]; }
// ---------- the year in the trees
const ROWS = 10.; const KINDS = 42u;
const TURNED = array<vec3<f32>, 42>(vec3(.3), vec3(.50, .235, .035), vec3(.56, .39, .045), vec3(.40, .31, .05), vec3(.56, .41, .05), vec3(.62, .43, .035), vec3(.44, .34, .05), vec3(.66, .42, .02), vec3(.17, .16, .07), vec3(.2, .2, .05), vec3(.26, .17, .06), vec3(.50, .38, .15),
  vec3(.62, .46, .05), vec3(.62, .25, .03), vec3(.60, .46, .06), vec3(.56, .44, .07), vec3(.17, .16, .07), vec3(.60, .44, .06), vec3(.42, .10, .04), vec3(.58, .38, .05), vec3(.42, .05, .03), vec3(.60, .16, .03), vec3(.84, .60, .02), vec3(.17, .16, .07), vec3(.17, .16, .07), vec3(.56, .42, .06), vec3(.17, .16, .07),
  vec3(.3, .25, .08), vec3(.2), vec3(.2), vec3(.3, .25, .08), vec3(.2), vec3(.52, .03, .02), vec3(.58, .44, .06), vec3(.2), vec3(.2), vec3(.2), vec3(.50, .40, .16), vec3(.2), vec3(.52, .41, .20), vec3(.56, .07, .03), vec3(.58, .44, .06));
/// The colour of a tree in flower from afar, and how much of it is flowers.
const BLOOM = array<vec4<f32>, 42>(vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.84, .54, .02, 0.42), vec4(.58, .56, .38, 0.42), vec4(.55, .54, .22, 0.42), vec4(.34, .24, .62, 0.8), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.80, .78, .72, 0.42), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.74, .72, .60, 0.36), vec4(.80, .56, .06, 0.4), vec4(.46, .36, .62, 0.34), vec4(.6, .6, .6, 0), vec4(.66, .64, .48, 0.34), vec4(.70, .15, .42, 0.8), vec4(.76, .56, .62, 0.8), vec4(.80, .70, .72, 0.8), vec4(.80, .78, .74, 0.8), vec4(.78, .26, .46, 0.5), vec4(.6, .6, .6, 0), vec4(.76, .74, .66, 0.24), vec4(.84, .60, .03, 0.62), vec4(.76, .34, .52, 0.56), vec4(.78, .30, .02, 0.28), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.6, .6, .6, 0), vec4(.72, .05, .03, .3));
/// Those that flower on bare wood.
fn early(code: u32) -> bool { return code == 6u || (code > 16u && code < 21u); }
/// The pictures on the leaf sheet that show flowers: the plants of the later kinds wear them only while they bloom.
fn flowery(uv: vec2<f32>) -> bool { let t = u32(uv.y * ROWS) * 4u + u32(uv.x * 4.); return t == 12u || t == 13u || (t > 32u && t < 39u); }
/// The leaves of one tree: some are a little ahead of the others of their kind.
fn leaves(code: u32, own: f32) -> vec4<f32> { if (code == 0u || code >= KINDS) { return vec4(1., 0., 1., 0.); } let y = g.leaf[code]; return vec4(clamp(y.xyz + (own - .5) * vec3(-2.4, 2.8, select(0., 2., code > 11u)) * y.xyz * (1. - y.xyz), vec3(0.), vec3(1.)), y.w); }
fn code_of(a: f32) -> u32 { let k = u32(a * 255. + .5) & 63u; return select(0u, k, k < KINDS); }
/// The colour of a leaf on its day. m: whether this one turns early (0) or late (1).
fn hue(c: vec3<f32>, code: u32, y: vec4<f32>, m: f32) -> vec3<f32> {
  if (code == 0u) { return c; } let l = dot(c, vec3(.32, .62, .06)); var o = mix(c, select(select(c * vec3(1.42, 1.30, .60), l * vec3(.62, 1.15, .20), code == 11u), l * vec3(2.9, .13, .13), code == 38u), y.w); let k = clamp(y.y * 1.9 - m * .9, 0., 1.);
  return mix(o, mix(TURNED[code], vec3(.24, .095, .03), clamp(y.y * 2.4 - 1.5 - m * .7, 0., 1.) * .6) * min(l * 5.2, 1.5), k);
}
/// Whether a dot of a leaf picture shows a leaf (1), the twig that it hung on (2) or nothing. px: how much of the picture lies under one dot.
fn hangs(uv: vec2<f32>, l: vec3<f32>, y: vec4<f32>, kin: vec2<f32>, px: f32) -> f32 {
  let code = u32(kin.x); if (code == 0u) { return 1.; } let q = fract(uv * vec2(4., ROWS)); let seed = kin.y * 17.; let m = vnoise(q * 13. + seed);
  if (code > 11u && flowery(uv)) { return step(smoothstep(.15, .85, m), y.z * 1.1 - .05); }
  if (code == 6u && uv.x < .25 && uv.y > 3. / ROWS && uv.y < 4. / ROWS) { return step(smoothstep(.15, .85, m), y.z * 1.1 - .05); } // the flowers of a jacaranda come before its leaves
  if (y.x > .995 || smoothstep(.2, .8, mix(m, clump(l, .9), .4)) < y.x * 1.1 - .05) { return 1.; } if (code > 7u && (code < 12u || code == 16u || code == 23u || code == 24u || code > 25u && code < 40u && code != 32u && code != 33u)) { return 0.; }
  if (px > .06) { return 2. * step(h21(floor(q * 30.) + seed), .034); } // far off a haze of twigs
  let p = vec2(q.x - .5, 1. - q.y); let bend = (vnoise(q * 4. + seed) - .5) * .16; let x = p.x + bend; let v = p.y - abs(x) * .95; let s = v * 5. + select(0., .5, x > 0.) + bend * 3.; let f = v * 17. + select(0., .5, fract(s) > .5) - abs(x) * 9.;
  var d = abs(x) + step(.93, p.y); if (v > .08 && abs(x) < .40 * (1.12 - p.y) + .03) { d = min(d, min(abs(fract(s) - .5) * .145, abs(fract(f) - .5) * .05 + step(h21(floor(vec2(s, f)) + seed), .72))); }
  return 2. * step(d + step(.52, clump(l + seed, 2.3)), max(.0045, px * .30));
}
fn twig(l: vec3<f32>) -> vec3<f32> { return vec3(.185, .155, .125) * (.65 + .7 * vnoise(l.xz * 3. + l.y)); }
/// A crown that is drawn as something round. Bare, it is a haze of twigs.
fn round_(c: vec3<f32>, code: u32, y: vec4<f32>, q: vec3<f32>) -> vec3<f32> { if (code == 0u) { return c; } let m = clump(q, 1.7); let o = hue(select(c, c * vec3(1.9, .42, .9), code == 18u), code, y, m); let f = BLOOM[code]; let bare = early(code); return mix(vec3(.15, .128, .105) * (.7 + .5 * m), mix(o, f.rgb * min(dot(c, vec3(.32, .62, .06)) * 6., 1.2), y.z * step(vnoise(q.xz * 5. + q.y * 3.), f.a)), smoothstep(.0, .55, max(y.x, select(0., y.z * .8, bare)))); }
// A small light on a string: u its place in the row, q.x its group, q.y a number of its own, ph that of the string. lights.rs has the names of what they do.
fn bulb(what: u32, u: f32, q: vec2<f32>, ph: f32) -> f32 {
  let t = g.m.x; switch what {
    case 0u: { return 0.; }
    case 2u: { return .16 + 1.35 * pow(fract(t * .42 - u * 3. + ph), 4.); }
    case 3u: { return .12 + 1.1 * smoothstep(-.3, .3, cos(6.2832 * (t * .36 + q.x + ph))); }
    case 4u: { return .24 + 1.7 * pow(1. - fract(t * (.35 + .5 * q.y) + q.y * 37.), 5.); }
    case 5u: { let k = fract(t * .13 + ph) * 2.5 - .1; return .07 + 1.05 * smoothstep(u - .05, u + .05, k) * (1. - smoothstep(u - .05, u + .05, k - 1.3)); }
    case 6u: { return .34 + .80 * (.5 + .5 * sin(t * 1.3 + 6.2832 * (ph + q.x * .5))); }
    case 7u: { return .20 + 1.9 * pow(fract(u * .8 - t * .55 - q.x - ph), 7.); }
    default: { return .82 + 1.1 * pow(max(sin(t * (1.1 + 2.2 * q.y) + q.y * 90.), 0.), 22.); }
  }
}
fn place(v: IV, i: II) -> VO {
  var o: VO; o.lf = vec4(1., 0., 1., 0.); o.kin = vec2(0.); var p = v.pos * vec3(i.s.x, i.s.y, i.s.x); let mat = v.mat.w;
  if (mat == 10u) { p += blown(v.pos, i, v.uv); }
  if (i.phase > 8.) { p.y -= p.z * (i.phase - 10.); } // on a slope
  o.r = turn(p, i.yaw) + (i.at - g.cam.xyz); o.p = g.vp * vec4(o.r, 1.); o.n = turn(v.nm.xyz, i.yaw); o.l = p;
  var c = v.col.rgb * v.col.rgb; let t = i.tint.rgb * i.tint.rgb;
  if (mat == 9u) { c *= t; } else if (mat == 10u || mat == 12u) { c *= t * 2.; let own = fract(i.phase * 7.31); let k = code_of(i.tint.a); o.kin = vec2(f32(k), own); o.lf = leaves(k, own); }
  if (mat == 30u) { let own = u32(v.col.b * 255. + .5) + 256u * u32(v.col.a * 255. + .5); let row = select(u32(i.tint.r * 255. + .5) + 256u * u32(i.tint.g * 255. + .5), own, own > 0u); let worn = textureLoad(tLook, vec2<i32>(i32(v.col.r * 255. + .5), i32(max(row, 1u)) - 1), 0); if (worn.a < .5) { o.p = vec4(0., 0., -1., 1.); } c = worn.rgb; c *= c; o.col = vec4(c, v.col.g * 255. + select(0., 128., u32(v.col.r * 255. + .5) == 2u)); o.uv = v.uv; o.mat = mat; return o; }
  if (mat == 34u) { o.r += o.n * length(o.r) * .0006; o.p = g.vp * vec4(o.r, 1.); c *= t * bulb(u32(i.tint.a * 255. + .5), v.col.a, v.uv, i.phase); } // far away a bulb is still a dot
  o.col = vec4(c, v.col.a); o.uv = v.uv; o.mat = mat; return o;
}
@vertex fn vs_model(v: IV, i: II) -> VO { return place(v, i); }
// For scale.wgsl: how far what moves by itself went over the picture since the last one. was: where the thing stood and how it was turned; or where this corner of the rider was.
struct MO { @builtin(position) p: vec4<f32>, @location(0) now: vec4<f32>, @location(1) was: vec4<f32> };
fn moved(now: vec4<f32>, was: vec3<f32>) -> MO { var o: MO; o.p = now; o.p.z *= 1.002; o.now = vec4(now.xy - vec2(g.sunc.w, g.zen.w) * now.w, now.zw); o.was = g.before * vec4(was + g.dcam.xyz, 1.); return o; }
@vertex fn vs_moved(v: IV, i: II, @location(13) was: vec4<f32>) -> MO { let q = place(v, i); return moved(q.p, turn(q.r - (i.at - g.cam.xyz), was.w - i.yaw) + (was.xyz - g.cam.xyz)); }
@vertex fn vs_moved_hero(v: IV, i: II, @location(14) was: vec3<f32>) -> MO { let q = place(v, i); return moved(q.p, was + (i.at - g.cam.xyz) - g.dhero.xyz); }
@fragment fn fs_moved(i: MO) -> @location(0) vec4<f32> { return vec4((i.was.xy / i.was.w - i.now.xy / i.now.w) * vec2(.5, -.5), 0., 1.); }

// ---------- light
fn shade(r: vec3<f32>, n: vec3<f32>, at: vec4<f32>) -> f32 {
  let d = length(r.xz); var k = 0; var p = (g.shadow[0] * vec4(r + n * .05, 1.)).xyz; let e = max(abs(p.x), abs(p.y));
  if (e > .96 || abs(p.z - .5) > .5) { k = 1; p = (g.shadow[1] * vec4(r + n * .28, 1.)).xyz; }
  if (max(abs(p.x), abs(p.y)) > .98 || p.z < 0. || p.z > 1.) { return 1.; }
  let uv = vec2(p.x * .5 + .5, .5 - p.y * .5);
  if (g.rt.x > 1.5) { // the farther what is in the way, the softer the edge: leaves above the street, and the bin beside one
    let wide = select(76., 460., k == 1); let a = fract(52.9829189 * fract(dot(at.xy, vec2(.06711056, .00583715)))) * 6.283; let reach = min(.42 / wide, 14. / 2048.); var hit = 0.; var deep = 0.;
    for (var j = 0; j < 8; j++) { let t = f32(j) * 2.399963 + a; let q = uv + vec2(cos(t), sin(t)) * sqrt((f32(j) + .5) / 8.) * reach; let z = textureLoad(tShadow, clamp(vec2<i32>(q * 2048.), vec2(0), vec2(2047)), k, 0); if (z < p.z - .00010) { hit += 1.; deep += z; } }
    if (hit < .5) { return 1.; } let gap = (p.z - deep / hit) * 840.; let soft = clamp(gap * .0056 / wide, .8 / 2048., 14. / 2048.); let up = clamp(dot(n, g.sun.xyz), .25, 1.); let z = p.z - soft * wide * sqrt(1. - up * up) / up * .8 / 840. - .00003; var o = 0.; let m = select(18, 9, k == 1);
    for (var j = 0; j < m; j++) { let t = f32(j) * 2.399963 + a; o += textureSampleCompareLevel(tShadow, sShadow, uv + vec2(cos(t), sin(t)) * sqrt((f32(j) + .5) / f32(m)) * soft, k, z); }
    return mix(o / f32(m), 1., select(0., smoothstep(.8, .98, max(abs(p.x), abs(p.y))), k == 1));
  }
  let a = h21(at.xy) * 6.283; let ro = vec2(cos(a), sin(a)) / 2048. * select(1.3, 1.1, k == 1); var s = 0.;
  s += textureSampleCompareLevel(tShadow, sShadow, uv + ro, k, p.z); s += textureSampleCompareLevel(tShadow, sShadow, uv - ro, k, p.z);
  s += textureSampleCompareLevel(tShadow, sShadow, uv + vec2(-ro.y, ro.x), k, p.z); s += textureSampleCompareLevel(tShadow, sShadow, uv + vec2(ro.y, -ro.x), k, p.z);
  let fade = select(0., smoothstep(.8, .98, max(abs(p.x), abs(p.y))), k == 1); return mix(s * .25, 1., fade);
}
/// Clouds with a lit side and a base: how thick they are is asked twice more on the way to the sun. High above them, thin streaks of ice.
fn heap(p: vec2<f32>) -> f32 { let q = p * 1.6 + fbm(p * 3.) * .5; return fbm(q) + (vnoise(q * 13.) - .5) * .045 + (vnoise(q * 27. + 5.) - .5) * .022; }
var<private> airy: bool = false; // the clouds are drawn after, as things in the air (cloud.wgsl)
fn clouds_(d: vec3<f32>, under: vec3<f32>, s: f32, day: f32) -> vec3<f32> {
  var c = under; let far = smoothstep(.012, .17, d.y); let w = g.m.x * .0022; let ice = d.xz / (d.y + .22); let e = vec2(ice.x * .8 + ice.y * .6, ice.y * .8 - ice.x * .6); let streak = smoothstep(.52, .95, fbm(vec2(e.x * .9 + fbm(e * 1.3) * .9, e.y * 5.) + w * .6) * (.62 + .75 * vnoise(e * .8 + 3.)));
  c = mix(c, g.hor.rgb * .75 + g.sunc.rgb * .16, streak * .55 * far);
  if (airy) { return c; } let p = d.xz / (d.y + .12) * 1.1 + w; let f = heap(p); let k = smoothstep(g.n.y + .02, g.n.y + .20, f) * far; if (k < .004) { return c; }
  let to = g.sun.xz / max(g.sun.y + .35, .35); let thick = max(f - g.n.y, 0.); let over = max(heap(p + to * .05) - g.n.y, 0.) + .8 * max(heap(p + to * .13) - g.n.y, 0.); let lit = exp(-over * 5.5) * (1. - exp(-thick * 26.) * .25); let base = smoothstep(.05, .42, thick);
  let shade_ = mix(g.zen.rgb * .55 + g.hor.rgb * .46, g.hor.rgb * .40 + g.zen.rgb * .16, base * .8); let edge = pow(s, 7.) * exp(-thick * 13.) * 1.1; return mix(c, shade_ + g.sunc.rgb * (lit * .36 + edge * .45 * day), k * mix(.94, .82, exp(-thick * 9.)));
}
fn sky(d: vec3<f32>, clouds: bool) -> vec3<f32> {
  let y = clamp(d.y, 0., 1.); var c = mix(g.hor.rgb, g.zen.rgb, 1. - pow(1. - y, 3.2)); let s = max(dot(d, g.sun.xyz), 0.);
  let day = 1. - smoothstep(.05, .6, g.m.y); let clear = 1. - smoothstep(.75, 1., g.n.y);
  c = mix(c, vec3(dot(c, vec3(.3, .5, .2))) * vec3(1.02, 1.02, 1.04) * 1.06, exp(-y * 11.) * .55 * day); // the haze over the roofs, thickest where one looks through most of it
  c += g.glow.rgb * (pow(s, 6.) * .22 + pow(s, 60.) * .35 + (pow(s, 2.5) * .09 + pow(s, 350.) * 1.1) * day * clear) * (1. - g.m.y * .7);
  if (clouds) { if (g.rt.x > 1.5 && d.y > .012) { c = clouds_(d, c, s, day); } else if (d.y > .015) { let p = d.xz / (d.y + .12) * 1.1 + g.m.x * .0022; let f = fbm(p * 1.6 + fbm(p * 3.) * .5); let k = smoothstep(g.n.y, g.n.y + .3, f) * smoothstep(.015, .16, d.y); let lit = mix(g.hor.rgb * .85, g.sunc.rgb * .12 + g.hor.rgb * .55, clamp(1.35 - f, 0., 1.)); c = mix(c, lit, k * .85); }
    let mo = dot(d, g.moon.xyz); if (g.moon.y > -.01 && mo > .9) { // the moon, a little larger than life, lit from where the sun really is
      let R = .0125; let x = normalize(cross(vec3(0., 1., 0.), g.moon.xyz)); let y2 = cross(g.moon.xyz, x); let q = vec2(dot(d, x), dot(d, y2)) / R; let rr = dot(q, q); let night = smoothstep(.15, .9, g.m.y); let up = smoothstep(-.01, .06, g.moon.y); let full = .5 - .5 * dot(g.moon.xyz, g.day.xyz);
      if (rr < 1.) { let n = normalize(x * q.x + y2 * q.y - g.moon.xyz * sqrt(1. - rr)); let l = smoothstep(-.06, .22, dot(n, g.day.xyz)); let sea = .72 + .42 * smoothstep(.32, .62, fbm(q * 1.7 + 4.)); let e = smoothstep(1., .93, rr); c = mix(c, c * mix(1., .35, night) + vec3(1., .97, .90) * mix(sea * sea, sea, night) * (l * mix(.22, .42, night) + .012 * night), e * up); }
      c += vec3(.55, .62, .80) * (exp(-max(sqrt(rr) - 1., 0.) * .55) * .10 + exp(-max(sqrt(rr) - 1., 0.) * .10) * .035) * night * up * full; }
    c += g.sunc.rgb * smoothstep(.99985, .99995, s) * select(6., 60., g.size.z > .5) * clear * smoothstep(.75, .45, g.m.y); if (g.m.y > .5 && d.y > 0.) { let p = d * 170.; let q = floor(p); let st = h21(q.xy + q.z * 7.); if (st > .994) { let u = (st - .994) / .006; let at = q + .3 + .4 * vec3(h21(q.yz + 3.), h21(q.zx + 5.), h21(q.xy + 9.)); c += mix(vec3(.75, .85, 1.), vec3(1., .9, .75), fract(u * 7.)) * (.25 + .9 * u * u) * smoothstep(.17, .03, length(p - at)) * smoothstep(0., .3, d.y) * g.m.y; } } }
  return c;
}
/// What a dot of the picture is given: its light as it is when post.rs develops it, and else what the screen shows.
fn done(c: vec3<f32>) -> vec3<f32> { if (g.size.z > .5) { return pack(c); } return tone(c, select(smoothstep(.1, .8, g.m.y), 1., g.air.x > .5)); }
/// Whether what is lit now has its own light, and need not be told that it lies below the street.
var<private> own_light: bool = false;
struct S { c: vec3<f32>, n: vec3<f32>, gloss: f32, metal: f32, glow: vec3<f32>, ao: f32, thin: f32, /** how much of the sun is kept off by what is drawn but not built */ dim: f32 };
/// The clouds go by, and their shadows with them.
fn drift(r: vec3<f32>) -> f32 { if (g.m.y > .5) { return 1.; } if (g.sky.z > .5) { return sun_under(r + g.cam.xyz); } let p = (r.xz + g.cam.xz - g.sun.xz / max(g.sun.y, .15) * r.y) / 210. + g.m.x * vec2(.021, .012); let k = vnoise(p) * .65 + vnoise(p * 2.3 + 9.) * .35; return 1. - .42 * smoothstep(g.n.y + .02, g.n.y + .22, k) * smoothstep(.5, .1, g.m.y); }
/// Below: rows of lamps, and no sky.
fn under_light(s: S, r: vec3<f32>) -> vec4<f32> {
    let room = g.air.x > 1.5;
    let d = length(r); let v = -r / max(d, .001); var c = s.c * (1. - s.metal * .6) * vec3(1., .965, .89) * select(.44 + .2 * s.n.y + .05 * s.n.x, .30 + .10 * s.n.y + .055 * s.n.x + .03 * s.n.z, room) * s.ao; let k = i32(g.n.x);
    for (var i = 0; i < k; i++) { let q = g.lamps[i].xyz - r; let dd = dot(q, q); let l = q / sqrt(max(dd, .01)); c += s.c * select(vec3(1., .95, .86) * 3.2, vec3(1., .90, .74) * 7.5, room) * max(dot(s.n, l) * .8 + .2, 0.) / (dd + select(5., 14., room)); if (s.gloss > .05) { let h = normalize(v + l); c += vec3(1., .96, .9) * s.gloss * s.gloss * pow(max(dot(s.n, h), 0.), 60.) * 9. / (dd + 6.); } }
    let fr = .04 + s.gloss * .5 * pow(1. - max(dot(s.n, v), 0.), 4.); c += vec3(.5, .48, .44) * fr * s.gloss + s.glow; return vec4(done(c * mix(.12, 1., exp(-max(d - 30., 0.) * select(.012, .004, room))) * 1.25), 1.);
}
fn light(s: S, r: vec3<f32>, face: vec3<f32>, at: vec4<f32>) -> vec4<f32> {
  if (g.air.x > .5) { return under_light(s, r); }
  if (g.air.w > 1.5 && !own_light) { let k = smoothstep(.1, 1.9, g.cam.w - g.cam.y - r.y); if (k > .99) { return under_light(s, r); } if (k > .01) { return mix(day_light(s, r, face, at), under_light(s, r), k); } }
  return day_light(s, r, face, at);
}
fn day_light(s: S, r: vec3<f32>, face: vec3<f32>, at: vec4<f32>) -> vec4<f32> {
  let d = length(r); let v = -r / max(d, .001); let nl = dot(s.n, g.sun.xyz); var sh = 0.; if (nl > 0. || s.thin > 0.) { sh = shade(r, face, at) * (1. - s.dim); } let traced = g.rt.x > .5; let leaf = dot(face, face) < .5;
  var amb = open_light(s.n); var known = 0.; var shut = 1.; // shut: how much less light arrives here than in the open
  if (traced && d < 520.) { let q = gathered(at.xy, r, select(face, vec3(0., 1., 0.), leaf), leaf); let far = smoothstep(380., 510., d); known = 1. - far; let few = amb * mix(.55, 1., smoothstep(40., 300., d)); let e = mix(few, q.rgb, q.w); shut = mix(clamp(lum(e) / max(lum(amb), .001) * 1.25, .12, 1.), 1., far); amb = mix(e, amb, far); if (g.rt.w > .5) { return vec4(done(q.rgb), 1.); } }
  if (leaf) { amb += g.sunc.rgb * max(g.sun.y, 0.) * vec3(.13, .115, .085) * smoothstep(.02, .5, g.sun.y) * (.55 - .45 * s.n.y); } // what the sunlit ground throws up into a crown
  amb *= s.ao; let sun = g.sunc.rgb * sh * drift(r); var c = s.c * (1. - s.metal) * (amb + sun * (max(nl, 0.) + s.thin * (.50 * max(-nl, 0.) + .14) * vec3(1.10, 1.05, .60)));
  let f0 = mix(vec3(.04), s.c, s.metal); let fr = f0 + (max(vec3(s.gloss), f0) - f0) * pow(1. - max(dot(s.n, v), 0.), 5.);
  if (s.gloss > .05) { let q = reflect(-v, s.n); var e: vec3<f32>; if (g.rt.x > 1.5 && s.gloss > .6 && d < 260.) { e = mirror(r, face, normalize(vec3(q.x, select(q.y, max(q.y, .01), face.y > .9), q.z)), at); } else { e = sky(vec3(q.x, abs(q.y) + .02, q.z), false) * mix(.45, 1., smoothstep(-.15, .3, q.y)) * shut; } c += e * fr * s.gloss * s.ao; let h = normalize(v + g.sun.xyz); let pw = exp2(4. + s.gloss * 7.); c += sun * fr * pow(max(dot(s.n, h), 0.), pw) * (pw * .04) * max(nl, 0.); }
  if (g.m.y > .02 && known < .99) { let k = i32(g.n.x); for (var i = 0; i < k; i++) { let q = g.lamps[i].xyz - r; let dd = dot(q, q); if (dd > 900.) { continue; } let l = q / sqrt(dd); let w = 1. - dd / 900.; c += (1. - known) * s.c * select(vec3(1., .62, .3), vec3(.8, .74, .64), abs(g.air.w - 1.) < .5) * g.m.y * 34. * w * w * max(dot(s.n, l) * .8 + .2, 0.) * smoothstep(-.1, .5, l.y) / (dd + 22.); } }
  if (traced) { var o = select(opened.x, min(opened.x, 1.), abs(g.air.w - 1.) < .5); if (leaf) { o = min(o, mix(1., o, .45)); } c *= o; } // the eye opens for the street, not for the crowns against the sky
  c += s.glow; let fog = 1. - exp(-d * g.m.z * exp(-max(g.cam.y + r.y, 0.) * .0022)); let dir = r / max(d, .001);
  c = mix(c, sky(vec3(dir.x, max(dir.y, .02), dir.z), false), fog); return vec4(done(c * g.m.w), 1.);
}

// ---------- what things are made of
fn fade(w: vec2<f32>, size: f32) -> f32 { return clamp(1.6 - max(w.x, w.y) / size * 2.2, 0., 1.); }
/// Leaves in clumps, the same on every side of a crown; and the light that falls on them from every way.
fn clump(q: vec3<f32>, k: f32) -> f32 { return .5 * (vnoise(q.xz * k) + vnoise(vec2(q.x * .8 + q.z * .6, q.y) * k + 7.)); }
fn lumpy(q: vec3<f32>, n: vec3<f32>, k: f32, by: f32) -> vec3<f32> { let e = .35; let a = clump(q, k); return normalize(n + vec3(a - clump(q + vec3(e, 0., 0.), k), a - clump(q + vec3(0., e, 0.), k), a - clump(q + vec3(0., 0., e), k)) * by * 3.); }
/// Snow. What lies on a leaf, a roof, a bench: the flatter the more, and in patches while there is little of it. bare_: it does not stay on this, for it is alive.
const SNOW = vec3(.74, .79, .86);
var<private> bare_: bool = false; var<private> unsnowed: vec3<f32>;
fn r_noise(q: vec3<f32>) -> f32 { return vnoise(q.xz * .8) * .55 + vnoise(q.xz * 3.7 + q.y) * .45; }
fn lies(up: f32, m: f32, k: f32) -> f32 { return smoothstep(.30, .70, up) * smoothstep(.95 - k * 1.05, 1.18 - k * 1.05, m + .12); }
fn snowy(c: vec3<f32>, n: vec3<f32>, m: f32) -> vec3<f32> { if (g.year.x < .01) { return c; } return mix(c, SNOW, lies(n.y, m, g.year.x)); }
fn material(mat: u32, base: vec3<f32>, a: f32, r: vec3<f32>, n: vec3<f32>, w2: vec2<f32>) -> S {
  var s: S; s.c = base; s.n = n; s.gloss = 0.; s.metal = 0.; s.glow = vec3(0.); s.ao = 1.; s.thin = 0.; let p = r.xz + g.cam.xz; let night = g.m.y;
  switch (mat) {
    case 1u: { let q = p + vec2(0., r.y + g.cam.y); s.c *= .9 + .2 * vnoise(q * 2.3); }
    case 2u: { s.gloss = .45; }
    case 3u: { s.gloss = .7; s.metal = .75; }
    case 4u: { s.c = mix(base, vec3(.02, .028, .032), .75); s.gloss = .95; }
    case 5u: { s.glow = base * mix(.12, 3.2, night); }
    case 34u: { s.c = vec3(.42); s.glow = base * mix(.12, 1.55, night); } // less, or their colours turn white
    case 6u: { s.glow = base * 1.6; }
    case 7u: { s.c *= .85 + .3 * vnoise(p * 3.); s.gloss = .1; }
    case 8u: { let t = g.m.x; let q = p * .35; let e = .35; let k = vnoise(q + t * .35) + .5 * vnoise(q * 2.7 - t * .5); let kx = vnoise(q + vec2(e, 0.) + t * .35) + .5 * vnoise((q + vec2(e, 0.)) * 2.7 - t * .5); let kz = vnoise(q + vec2(0., e) + t * .35) + .5 * vnoise((q + vec2(0., e)) * 2.7 - t * .5); let f = .13 / (1. + length(r) * .012); s.n = normalize(vec3((k - kx) * f / e, 1., (k - kz) * f / e)); s.c = vec3(.012, .045, .055); s.gloss = 1.; }
    case 9u: { s.gloss = .75; }
    case 11u: { s.c = mix(vec3(.19, .165, .125), vec3(.33, .31, .25), smoothstep(.45, .6, vnoise(vec2(p.x + p.y, r.y + g.cam.y) * 5.))) * (.5 + base); s.ao = a; }
    case 12u: { let q = r + g.cam.xyz; let f = fade(w2, .5); s.c *= .4 + .55 * clump(q, 1.1) + .5 * clump(q, 3.3) + (clump(q, 9.) - .4) * .8 * f; s.n = lumpy(q, n, 1.3, .9); s.ao = a; s.thin = .3; }
    case 13u: { let f = fade(w2, .012); let big = vnoise(p / 11.) * .55 + vnoise(p / 2.7) * .3 + vnoise(p * 1.9) * .15; s.c = vec3(.118, .116, .113) * (.78 + .36 * big + (vnoise(p * 46.) - .5) * .55 * f); s.c *= 1. - .16 * smoothstep(.62, .7, vnoise(p * .17 + 40.)); s.gloss = .05; if (g.rt.x > 1.5 && f > .02) { let e = .011; let q = p * 46.; let v = vnoise(q); s.n = normalize(n + vec3(v - vnoise(q + vec2(e * 46., 0.)), 0., v - vnoise(q + vec2(0., e * 46.))) * .55 * f); } }
    case 14u: { // panot: the four-petal tile of the Eixample, twenty centimetres to a side
      let q = vec2(p.x + p.y, p.x - p.y) * .70710678 / .2; let id = floor(q); let f = fract(q) - .5; let near = fade(w2, .1); let mid = fade(w2, .45); let joint = max(abs(f.x), abs(f.y));
      let petal = length(abs(f) - vec2(.2, 0.)) ; let petal2 = length(abs(f) - vec2(0., .2)); let ring = smoothstep(.03, .0, abs(min(petal, petal2) - .13)) + smoothstep(.05, .02, length(f)); let c = vec3(.30, .285, .255) * (.85 + .3 * vnoise(p * .4)) * (1. + (h21(id) - .5) * .16 * mid);
      s.c = c * (1. - .42 * smoothstep(.465, .49, joint) * mid * .8 - .26 * ring * near); }
    case 15u: { let big = vnoise(p * .7); let fine = vnoise(p * 6.); s.c = mix(vec3(.075, .105, .028), vec3(.14, .15, .05), big) * (.82 + .36 * fine);
      // the blades: a photograph of a lawn laid twice, turned and at two sizes, so that the eye finds no squares; far off its smaller copies are plain
      let q = vec2(p.x * .8 - p.y * .6, p.x * .6 + p.y * .8); let e = mat2x2(.8, .6, -.6, .8); let t = textureSampleGrad(tWall, sWall, p / 1.7, 3, du * g.sun.w / 1.7, dv * g.sun.w / 1.7); let t2 = textureSampleGrad(tWall, sWall, q / 4.3, 3, e * du * g.sun.w / 4.3, e * dv * g.sun.w / 4.3);
      let near = fade(w2, .05); s.c *= mix(vec3(1.), t.rgb * 3., 1.15) * mix(vec3(1.), t2.rgb * 3., .6); s.c = max(s.c, vec3(.004)); s.ao = mix(1., .7 + .5 * t.a, near); s.thin = .12 * near;
      if (base.r + base.g > .02) { // the floor of a wood: needles and leaves, and dry grass where light comes in
        let speck = mix(.5, h21(floor(p * 22.)), fade(w2, .05)); let litter = mix(vec3(.115, .075, .042), vec3(.17, .115, .065), vnoise(p * 1.9)) * (.62 + .75 * speck); let dry = mix(vec3(.17, .155, .062), vec3(.085, .11, .035), smoothstep(.35, .65, vnoise(p * .23))) * (.7 + .3 * fine + .3 * speck);
        let k = smoothstep(.25, .75, vnoise(p * .42 + 9.) * .7 + base.r * .55); s.c = mix(s.c, mix(dry, litter, k * base.r), clamp(base.r + base.g, 0., 1.)); }
      // straw in August, and in spring it is greener and in flower
      let l = dot(s.c, vec3(.32, .62, .06)); s.c = mix(s.c, vec3(1.75, 1.32, .52) * l, g.year.z * (.35 + .5 * smoothstep(.3, .7, big))); s.c *= mix(vec3(1.), vec3(.88, 1.16, .78), g.year.w);
      let q3 = p / .16; let id = floor(q3); let h = h21(id + 31.); let some = g.year.w * near * smoothstep(.45, .75, vnoise(p * .33 + 60.)); if (h < some * .16) { let o = fract(q3) - .5 - (vec2(h21(id + 1.), h21(id + 2.)) - .5) * .5; let kind_ = h21(floor(p * .4) + 3.); let c = select(select(vec3(.80, .80, .74), vec3(.78, .56, .02), kind_ > .5), vec3(.62, .03, .015), kind_ > .84); let d = length(o); s.c = mix(s.c, select(c, vec3(.75, .5, .02), d < .05 && kind_ < .5), step(d, .15)); } }
    case 26u: { let q = r + g.cam.xyz; let f = fade(w2, 1.2); s.c = base * mix(1., .4 + .65 * clump(q, 1.3) + .6 * clump(q, 3.9), f); s.c *= mix(vec3(1.), vec3(1.12, 1.16, .80), g.year.w) * mix(vec3(1.), vec3(1.14, 1.02, .92), g.year.z);
      if (a < .75) { s.c = mix(round_(s.c, 2u, leaves(2u, vnoise(p * .2)), q), s.c, .15); } s.n = lumpy(q, n, .75, 1.); s.thin = .25; }
    case 16u: { s.c = vec3(.36, .29, .19) * (.8 + .25 * vnoise(p * .8) + .34 * (grains(p) - .5) * fade(w2, .05)); }
    case 27u: { s.c *= .80 + .28 * vnoise(p * .55) + .16 * vnoise(p * 3.) + .34 * (grains(p) - .5) * fade(w2, .05); }
    case 17u: { s.c = vec3(.50, .41, .27) * (.85 + .2 * vnoise(p * .5) + .12 * vnoise(p * 5.)); }
    case 18u: { s.c *= .8 + .4 * vnoise(p * 4.); }
    case 19u: { s.c *= .62 + .45 * vnoise(p * 3.1) ; }
    case 20u: { s.c *= .75 + .5 * vnoise(p * .2); }
    case 21u: { let f = fade(w2, .3); let q = p / .3; let j = max(abs(fract(q.x) - .5), abs(fract(q.y) - .5)); s.c *= (.75 + .4 * vnoise(p * .35)) * (1. - .22 * smoothstep(.42, .48, j) * f); if (a > .5) { let u = fract((p.x * n.z - p.y * n.x) / max(length(n.xz), .05) * 4.5); s.c *= .75 + .4 * abs(u - .5) * 2. * f; } }
    case 22u: { let q = vec2(p.x + p.y, r.y + g.cam.y); s.c *= .93 + .1 * vnoise(q * 3.); if (abs(n.y) > .7) { let f = fade(w2, .25); let t = p / .4; let j = max(abs(fract(t.x) - .5), abs(fract(t.y) - .5)); s.c *= (1. - .2 * smoothstep(.47, .485, j) * f) * (.94 + .1 * vnoise(p * 1.3)); s.gloss = .3; } }
    case 23u: { let q = vec2((p.x * n.z - p.y * n.x) / max(length(n.xz), .05), r.y + g.cam.y) / vec2(.3, .15); let b = vec2(q.x + .5 * (floor(q.y) % 2.), q.y); let f = abs(fract(b) - .5); let k = fade(w2, .15); s.c *= (1. + (h21(floor(b)) - .5) * .14 * k) * (1. - .3 * max(step(.475, f.x), step(.45, f.y)) * k); s.gloss = .5; }
    case 24u: { s.glow = base * .55; }
    case 25u: { s.c = vec3(0.); s.glow = base * 1.5 / max(g.m.w, .1); } // fire: the same to the eye by day and by night
    default: {}
  }
  unsnowed = s.c; if (g.year.y > .02 && n.y > .8 && (mat == 13u || mat == 14u || mat == 15u || mat == 16u || mat == 21u || mat == 1u)) { // leaves that the wind has left
    let near = fade(w2, .10); if (near > .01) { let q = p / .19; let id = floor(q); let h = h21(id); let much = smoothstep(.46, .74, vnoise(p * .21 + 3.)) * g.year.y * select(.20, .42, mat == 15u); if (h < much) { let a = h21(id + 9.) * 6.283; let o = (fract(q) - .5 - (vec2(h21(id + 3.), h21(id + 5.)) - .5) * .5) * mat2x2(cos(a), sin(a), -sin(a), cos(a)); let d = length(o * vec2(1.7, 1.)) - .19 - .06 * cos(5. * atan2(o.x, o.y)); s.c = mix(s.c, mix(vec3(.36, .17, .03), vec3(.17, .075, .03), h21(id + 7.)) * (.8 + .5 * abs(o.x) * 4.), step(d, 0.) * near); s.gloss = 0.; } } }
  if (g.year.x > .01 && !bare_ && mat != 8u && mat != 5u && mat != 6u && (mat < 24u || mat == 27u)) { let road = mat == 13u; let m = r_noise(r + g.cam.xyz); let k = lies(n.y, m, g.year.x * select(1., .74, road)) * select(1., .6, mat == 4u); let fine = fade(w2, .06); s.c = mix(s.c, SNOW * select(1., .72 + .2 * m, road) * (1. - .10 * (vnoise(p * 9.) - .5) * fine), k); s.gloss = mix(s.gloss, .12, k); s.metal *= 1. - k; if (k > .3 && n.y > .7) { let e = .05; let v = vnoise(p * 5.); s.n = normalize(n + vec3(v - vnoise(p * 5. + vec2(e * 5., 0.)), 0., v - vnoise(p * 5. + vec2(0., e * 5.))) * 1.3 * fine * k); s.glow += SNOW * step(.9975, h21(floor(p * 140.))) * smoothstep(9., 2., length(r)) * k * g.sunc.rgb * .5; } }
  if (g.air.y > .01 && n.y > .7 && (mat == 13u || mat == 14u || mat == 21u || mat == 1u)) { let pud = smoothstep(.56, .68, vnoise(p * .31) * .7 + vnoise(p * 1.7) * .3); let k = g.air.y; s.c *= 1. - .5 * k; s.gloss = max(s.gloss, k * mix(.3, .97, pud * step(12.5, f32(mat)))); s.n = normalize(mix(s.n, vec3(0., 1., 0.), pud * k)); if (g.rt.x < .5) { s.ao *= 1. - .5 * pud * k; } // without rays nothing tells a puddle that there are houses round it
    let near = smoothstep(22., 6., length(r)) * smoothstep(.15, .5, k); if (near > .01) { for (var j = 0; j < 2; j++) { // rings where the drops fall
      let q = p * (3.1 + 1.3 * f32(j)) + f32(j) * 7.3; let c = floor(q); let h = h21(c + f32(j) * 13.); let u = g.m.x * (1.25 + .5 * h) + h * 9.; let at = c + .28 + .44 * vec2(h21(c + floor(u)), h21(c.yx + floor(u) + 5.)); let d = q - at; let l = length(d); let a = fract(u); let w = l - a * .42; s.n = normalize(s.n + vec3(d.x, 0., d.y) / max(l, .01) * sin(w * 46.) * exp(-w * w * 260.) * (1. - a) * near * (.16 + .5 * pud)); } } }
  return s;
}
/// Small stones with round edges, two sizes of them.
fn grains(p: vec2<f32>) -> f32 { let q = vec2(p.x * .8 - p.y * .6, p.x * .6 + p.y * .8); return clamp(.5 + 1.5 * (vnoise(p * 31.) * .6 + vnoise(q * 67.) * .4 - .5), 0., 1.); }
fn wide(p: vec3<f32>) -> vec2<f32> { let a = dpdx(p); let b = dpdy(p); return vec2(max(length(a.xz), length(b.xz)), length(a) + length(b)); }
@fragment fn fs_solid(i: VO) -> @location(0) vec4<f32> { if (i.mat == 8u && abs(g.air.w - 1.) < .5) { discard; } if (i.mat == 26u && dot(i.r, i.r) < 150. * 150. - 5500. * h21(i.p.xy)) { discard; } let w = wide(i.r); du = dpdx(i.r.xz); dv = dpdy(i.r.xz); var n = normalize(i.n); if (dot(n, i.r) > 0.) { n = -n; } if (i.mat == 8u && n.y > .7 && g.air.x < .5 && g.rt.w < .5) { return water(i.r, n, i.p, w); } return light(material(i.mat, i.col.rgb, i.col.a, i.r, n, w), i.r, n, i.p); }
/// Down in the entrance of a station: tiles and stone under its own lamps, which no light of the sky replaces.
fn lamplit(i: VO, n: vec3<f32>, w: vec2<f32>) -> S {
  var s: S; s.c = i.col.rgb; s.n = n; s.gloss = .12; s.metal = 0.; s.ao = 1.; s.thin = 0.; s.dim = smoothstep(-.6, -2.6, i.l.y); let p = i.l;
  if (i.col.a < .6) { let q = vec2((p.x + p.z) / .20, p.y / .10); let b = vec2(q.x + .5 * (floor(q.y) % 2.), q.y); let e = abs(fract(b) - .5); let k = fade(w, .12); s.c *= (1. + (h21(floor(b)) - .5) * .16 * k) * (1. - .45 * max(step(.475, e.x), step(.455, e.y)) * k); s.gloss = .45; }
  else if (i.col.a < .9) { let q = p.xz / .4; let e = abs(fract(q) - .5); let k = fade(w, .25); s.c *= (1. + (h21(floor(q)) - .5) * .14 * k) * (1. - .35 * step(.485, max(e.x, e.y)) * k); s.gloss = .5; }
  else { s.c *= .92 + .16 * vnoise(p.xz * 9. + p.y * 5.); }
  var l = 0.; for (var k = 0; k < 5; k++) { let q = array<vec2<f32>, 5>(vec2(-.35, 4.), vec2(-1., 6.), vec2(-1., 8.), vec2(-1., 10.), vec2(-1., 11.8))[k]; let d = vec3(p.x * .6, p.y - q.x, p.z - q.y); let dd = dot(d, d); l += (.55 + .45 * abs(n.y)) / (dd + .9); }
  s.glow = s.c * vec3(1., .93, .80) * (l * mix(1.5, .62, g.m.y) + .06 * smoothstep(0., -1.2, p.y)) / max(g.m.w, .1); s.ao = mix(1., .35, smoothstep(-.3, -2.4, p.y)); return s;
}
/// The entrance halls and passages of the stations: lit by the rows of lamps in their ceilings, every four metres, and the same whether the city is drawn or not.
fn lobby(i: VO, n: vec3<f32>, w: vec2<f32>) -> vec4<f32> {
  let k = u32(i.col.a * 255.); let wide_ = (k & 128u) > 0u; let how = (k >> 3u) & 15u; let gloss = f32(k & 7u) / 7.; let x = i.uv.x * 64. - 32.; let t = i.uv.y * 256. - 8.; let q = i.r + g.cam.xyz; let d = length(i.r); let v = -i.r / max(d, .001); var c = i.col.rgb; let flat_ = abs(n.y) > .7; let p = select(vec2(t, x), q.xz, flat_); var bump = 0.;
  if (how == 1u || how == 2u || how == 3u || how == 4u || how == 6u) { var s = vec2(.1, .1); if (how == 2u) { s = vec2(.6, .9); } else if (how == 3u) { s = vec2(.2, .1); } else if (how == 4u) { s = vec2(.6, .4); } else if (how == 6u) { s = vec2(1.2, 2.4); } var z = p / s; if (how == 3u || how == 4u) { z.x += .5 * (floor(z.y) % 2.); } let f = fade(w, min(s.x, s.y) * .8); let e = abs(fract(z) - .5) * s; let j = step(s.x * .5 - .006, e.x) + step(s.y * .5 - .006, e.y); let h = h21(floor(z)); c *= (1. + (h - .5) * select(.10, .17, how == 1u) * f) * (1. - .42 * min(j, 1.) * f); bump = (h - .5) * f; if (how == 2u || how == 4u) { c *= .93 + .14 * fbm(p * 3. + h * 9.) + .06 * (h21(floor(p * 160.)) - .5) * fade(w, .012); } }
  else if (how == 8u) { c *= .9 + .2 * h21(floor(p * 130.)) * fade(w, .015); } else { c *= .97 + .06 * vnoise(p * 1.7); }
  let pool = .84 - .16 * cos(t * 1.5708); var l = 1.; if (n.y > .7) { l = 1.02 * pool; } else if (n.y < -.7) { l = .60 + .10 * pool; } else { let h = clamp(x / 2.9, 0., 1.); l = mix(.60, 1.02, h * h * (3. - 2. * h)) * pool * (.72 + .28 * smoothstep(-.05, .45, x)) * (1. - .28 * smoothstep(2.55, 2.9, x)); }
  var o = (c * 1.45 + .012) * vec3(1., .965, .90) * l;
  if (gloss > .1) { let m = normalize(n + vec3(bump, 0., -bump) * .012); let r = reflect(-v, m); let fr = (.05 + .95 * pow(1. - max(dot(m, v), 0.), 5.)) * gloss; var lamp = 0.; // the lamps mirrored in a floor
    if (n.y > .7 && r.y > .02) { let a = dpdx(i.r.xz); let b = dpdy(i.r.xz); let ua = vec2(dpdx(x), dpdx(t)); let ub = vec2(dpdy(x), dpdy(t)); let det = a.x * b.y - a.y * b.x; let o2 = r.xz * (2.87 / r.y); if (abs(det) > 1e-12) { let s = vec2(o2.x * b.y - o2.y * b.x, a.x * o2.y - a.y * o2.x) / det; let z = vec2(x, t) + ua * s.x + ub * s.y; let blur = .05 + (1. - gloss) * .5 + length(o2) * .012; let u = select(abs(z.x), abs(abs(z.x) - 1.5), wide_); let e = abs(fract(z.y * .25) - .5) * 4.; lamp = (1. - smoothstep(.06, .10 + blur, u)) * (1. - smoothstep(.62, .75 + blur, e)) / (1. + blur * 2.5); } o += vec3(1., .97, .9) * lamp * fr * 2.2; o = mix(o, vec3(.42, .41, .38) * .8, fr * .45); }
    else { o += vec3(.5, .49, .45) * fr * .5 * pool; } }
  return vec4(done(o * mix(.2, 1., exp(-max(d - 45., 0.) * .010)) * 1.25), 1.);
}
@fragment fn fs_model(i: VO, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  let bend = fwidth(i.n); let w = wide(i.r); du = dpdx(i.r.xz); dv = dpdy(i.r.xz); let gx = dpdx(i.uv); let gy = dpdy(i.uv); var n = normalize(i.n); if (dot(n, i.r) > 0. && i.mat != 10u) { n = -n; }
  if (i.mat == 10u) {
    let t = textureSampleGrad(tLeaf, sLeaf, i.uv, gx * .7 * g.sun.w, gy * .7 * g.sun.w); if (t.a < .36 && i.lf.x > .995) { discard; } let code = u32(i.kin.x); let q = fract(i.uv * vec2(4., ROWS)); let px = max(length(gx * vec2(4., ROWS)), length(gy * vec2(4., ROWS))); let on = hangs(i.uv, i.l, i.lf, i.kin, px); if (on < .5 || on < 1.5 && t.a < .36) { discard; }
    var s: S; var tx = t.rgb; let w0 = min(tx.r, min(tx.g, tx.b)); let w1 = max(tx.r, max(tx.g, tx.b)); if (code == 10u && w0 > w1 * .55 && w1 > .2 && vnoise(q * 8. + i.kin.y * 9.) > i.lf.z * 1.2 - .1) { tx = vec3(.045, .095, .02) * (.5 + w1); } // no flower today
    let petal = code > 11u && flowery(i.uv); let leafy = petal && tx.g > tx.r * 1.06 && tx.g > tx.b * 1.7; if (leafy && i.lf.x < .3) { discard; }
    var dye = i.col.rgb * 2.; if (leafy) { dye = vec3(1., 1.04, .84); } else if (petal) { let most = max(dye.r, max(dye.g, dye.b)); dye = pow(dye / most, vec3(1.35)) * min(most, .58); } s.c = tx * dye; // no petal throws back more light than falls on it
    if (code > 0u && (!petal || leafy)) { let m = mix(vnoise(q * 9. + i.kin.y * 31.), clump(i.l, .8), .55); if (on > 1.5) { s.c = twig(i.l); } else if (!(code == 6u && w0 > w1 * .4 && i.uv.y < 4. / ROWS)) { s.c = hue(s.c, code, i.lf, smoothstep(.2, .8, m)); } if (i.lf.z > .02 && (code == 3u || code == 4u || code == 5u || code == 9u) && vnoise(q * 24. + i.kin.y * 5.) < i.lf.z * .46 * smoothstep(-.5, .6, i.n.y)) { s.c = BLOOM[code].rgb * (.5 + .6 * i.col.a); } } if (i.uv.x > .25 && i.uv.x < .5 && i.uv.y > 4. / ROWS && i.uv.y < 5. / ROWS) { s.c *= vec3(.70, .84, .74); } s.n = n; s.gloss = 0.; s.metal = 0.; s.glow = vec3(0.); s.ao = .42 + .58 * i.col.a; s.thin = select(1., .1, on > 1.5); if (g.year.x > .01) { let k = smoothstep(1.05 - g.year.x * .75, 1.25 - g.year.x * .75, vnoise(i.l.xz * 2.7 + i.l.y) * .5 + .5 * n.y + .45); s.c = mix(s.c, SNOW, k); s.thin *= 1. - k; } return light(s, i.r, vec3(0.), i.p);
  }
  if (i.mat == 30u) { // somebody: their own picture, coloured by what they wear
    let hair = i.col.a > 100.; let t = textureSampleGrad(tBody, sLeaf, i.uv, i32(i.col.a - select(0., 128., hair) + .5), gx * .6 * g.sun.w, gy * .6 * g.sun.w); if (t.a < select(.13, .4, hair)) { discard; } let k = select(clamp((t.a - .25) / .749, 0., 1.), 1., hair); // the rim of a gap in the hair is hair too
    bare_ = true; return light(material(0u, t.rgb * mix(vec3(1.), i.col.rgb, k), 1., i.r, n, w), i.r, n, i.p);
  }
  if (i.mat == 33u) { return lobby(i, n, w); }
  if (i.mat == 31u) { own_light = true; return light(lamplit(i, n, w), i.r, n, i.p); }
  if (i.mat == 12u) { let q = i.r + g.cam.xyz; let edge = abs(dot(normalize(i.n), normalize(i.r))); if (edge < .5 && clump(q, 2.6) * .7 + clump(q, 7.) * .3 > .22 + edge * 1.3) { discard; }
    if (i.lf.x < .995 && smoothstep(.2, .8, clump(q, 3.1) * .55 + clump(q, 8.) * .45) > .42 + .62 * max(i.lf.x, select(0., i.lf.z * .8, early(u32(i.kin.x))))) { discard; } var s = material(12u, i.col.rgb, i.col.a, i.r, n, w); if (i.kin.x > .5) { s.c = snowy(round_(unsnowed, u32(i.kin.x), i.lf, q), n, r_noise(q)); } return light(s, i.r, n, i.p); }
  if (i.mat == 0u && (n.y < .98 || bend.x + bend.y + bend.z > .0001)) { bare_ = true; } return light(material(i.mat, i.col.rgb, i.col.a, i.r, n, w), i.r, n, i.p);
}

// ---------- houses
struct WV { @location(0) pos: vec3<f32>, @location(1) nm: vec4<f32>, @location(2) uv: vec2<f32>, @location(3) size: vec2<f32>, @location(4) col: vec4<f32>, @location(5) par: u32 };
struct WO { @builtin(position) p: vec4<f32>, @location(0) r: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) @interpolate(flat) size: vec2<f32>, @location(4) @interpolate(flat) col: vec3<f32>, @location(5) @interpolate(flat) par: u32, @location(6) @interpolate(flat) fl: u32 };
@vertex fn vs_wall(v: WV, i: II) -> WO { var o: WO; var bent = v.nm.xyz; o.r = v.pos + (i.at - g.cam.xyz); if ((u32(v.col.a * 255. + .5) & 15u) == 8u && v.par > 0u) { let at = o.r.xz + g.cam.xz; let gust = vnoise((at - vec2(.86, .5) * g.m.x * 5.) / 17.); let w = g.size.w * (.25 + 1.35 * gust * gust); let t = g.m.x * (1.5 + w) + f32(v.par) * .7; let y = v.uv.y; let side = normalize(vec3(-v.nm.z, 0., v.nm.x) + vec3(0., .0001, 0.)); let sail = max(dot(v.nm.xz, vec2(-.86, -.5)), 0.); // the wind presses it to the wall on one side of the street, and lifts it on the other
  let belly = w * (.10 + .16 * (1. - sail)) * y; let run = sin(t * 2.1 - y * 2.6 + v.uv.x * 3.7 + at.x + at.y) * .6 + sin(t * 3.7 - y * 4.1 + v.uv.x * 7.3) * .4; o.r += v.nm.xyz * max(.02 * y + belly * (.62 + .5 * sin(t)) + run * .075 * w * y, 0.) + side * (sin(t * .9 + 1.) * .06 + run * .03) * w * y; o.r.y += y * y * w * .035; bent = v.nm.xyz + side * run * w * .34 * y - vec3(0., belly * .8, 0.); } o.p = g.vp * vec4(o.r, 1.); o.n = bent; o.uv = v.uv; o.size = v.size; o.col = v.col.rgb * v.col.rgb; o.par = v.par; o.fl = u32(v.col.a * 255. + .5); return o; }
fn boxd(p: vec2<f32>, b: vec2<f32>) -> f32 { let d = abs(p) - b; return max(d.x, d.y); }
const AWN = array<vec3<f32>, 6>(vec3(.30, .03, .03), vec3(.02, .09, .05), vec3(.03, .06, .16), vec3(.45, .30, .08), vec3(.03, .03, .035), vec3(.42, .39, .33));
/// One front: ground floor with shops, storeys of windows with their shutters, a cornice. par and size say how many of each.
// Which way along the front its measure runs, for looking into the rooms behind the glass.
var<private> along: vec3<f32>;
// How far the eye's ray, and the sun's, move over the front for each metre of depth; and how the front lies on the screen.
var<private> eye_: vec2<f32>; var<private> sun_: vec2<f32>; var<private> du: vec2<f32>; var<private> dv: vec2<f32>;
fn sheet(uv: vec2<f32>, size: vec2<f32>, k: i32) -> vec4<f32> { return textureSampleGrad(tWall, sWall, uv / size, k, du * g.sun.w / size, dv * g.sun.w / size); }
fn gap(p: vec2<f32>, h: vec2<f32>, arch: bool) -> f32 { if (arch && p.y > h.y - h.x) { return length(p - vec2(0., h.y - h.x)) - h.x; } return boxd(p, h); }
struct Sunk { q: vec2<f32>, side: vec2<f32>, deep: f32, dim: f32 };
/// An opening set back into the wall: what the eye meets, its pane at the depth d or the wall's own thickness at one side.
fn sink(p: vec2<f32>, h: vec2<f32>, arch: bool, d: f32) -> Sunk {
  var o: Sunk; o.q = p; o.side = vec2(0.); o.deep = 0.; o.dim = 0.; if (d < .01 || gap(p, h, arch) > 0.) { return o; } o.deep = d; o.q = p + eye_ * d;
  if (gap(o.q, h, arch) > 0.) { var lo = 0.; var hi = d; for (var i = 0; i < 6; i++) { let m = (lo + hi) * .5; if (gap(p + eye_ * m, h, arch) > 0.) { hi = m; } else { lo = m; } } o.deep = hi; o.q = p + eye_ * lo; let e = vec2(.004, 0.); let q = p + eye_ * hi; o.side = -normalize(vec2(gap(q + e, h, arch) - gap(q - e, h, arch), gap(q + e.yx, h, arch) - gap(q - e.yx, h, arch)) + vec2(1e-5, 0.)); }
  o.dim = smoothstep(-.015, .025, gap(o.q + sun_ * o.deep, h, arch)); return o;
}
/// The wall's own thickness, seen in an opening.
fn reveal(s0: S, k: Sunk, c: vec3<f32>, n: vec3<f32>) -> S { var s = s0; s.c = c; s.n = along * k.side.x + vec3(0., k.side.y, 0.); s.gloss = 0.; s.glow = vec3(0.); s.ao = .82 - .9 * k.deep; s.dim = k.dim; return s; }
/// The room behind a pane: where the eye's ray meets its back, sides, floor or ceiling. p: on the pane from the room's middle; h: half its width, floor and ceiling; d: how deep.
fn room(p: vec2<f32>, h: vec3<f32>, d: f32, r: vec3<f32>, n: vec3<f32>, id: f32) -> vec3<f32> {
  let v = normalize(r); let q = vec3(dot(v, along), v.y, max(-dot(v, n), .02)); let tx = (select(-h.x, h.x, q.x > 0.) - p.x) / select(q.x, 1e-4, abs(q.x) < 1e-4); let ty = (select(h.y, h.z, q.y > 0.) - p.y) / select(q.y, 1e-4, abs(q.y) < 1e-4); let tz = d / q.z; let t = min(min(abs(tx), abs(ty)), tz); let e = vec3(p + q.xy * t, q.z * t); let wall = array<vec3<f32>, 4>(vec3(.50, .46, .38), vec3(.36, .40, .40), vec3(.48, .36, .28), vec3(.42, .42, .36))[u32(fract(id * 9.7) * 4.)];
  var c = wall; if (t == abs(ty)) { c = select(vec3(.20, .13, .08), vec3(.55, .54, .50), q.y > 0.); } else { let u = select(e.x, e.z, t == abs(tx)); let g = floor(u * 1.1 + id * 5.); if (fract(id * 3.1 + g * .37) < .5 && abs(fract(u * 1.1 + id * 5.) - .5) < .34 && e.y - h.y < .9 + fract(g * .61 + id) * 1.3) { c = vec3(.13, .08, .05) + .22 * h21(vec2(g, id * 40. + floor(e.y * 4.))); } }
  return c * (1. - .55 * e.z / d);
}
fn front_(uv: vec2<f32>, size: vec2<f32>, col: vec3<f32>, par: u32, fl: u32, r: vec3<f32>, n: vec3<f32>, px: f32) -> S {
  var s: S; s.n = n; s.gloss = 0.; s.metal = 0.; s.glow = vec3(0.); s.ao = 1.; s.thin = 0.; let seed = f32(par & 65535u); let st = f32(par >> 16u & 255u); let bays = f32(par >> 24u); let mat = fl & 15u; let street = (fl & 16u) > 0u; let night = g.m.y; let wn = n; let deepish = clamp(1.6 - px / .05, 0., 1.);
  let h0 = h21(vec2(seed, 1.)); let h1 = h21(vec2(seed, 2.)); let h2 = h21(vec2(seed, 3.)); var c = col * (.86 + .2 * vnoise(uv * vec2(.5, .35) + seed) + .08 * vnoise(uv * 4.)); let see = clamp(1.5 - px * 2.2, 0., 1.);
  if (mat == 8u) { s.c = col; return s; }
  let close = clamp(1.5 - px / .035, 0., 1.); let wear = sheet(uv + seed * 1.7, vec2(9., 6.), 2); var brick = mat == 1u; let hewn = mat == 3u || mat == 6u || (street && uv.y < 4. && size.y > 7. && h1 < .7 && !brick); let old = smoothstep(.35, .95, h21(vec2(seed, 5.)));
  // where the plaster has come off, the brick shows
  if (!brick && !hewn && mat != 4u && old > .55) { let off = wear.g + .35 * smoothstep(2.2, 0., uv.y) - .82; if (off > 0.) { brick = true; c = vec3(.36, .19, .12); } else { c *= 1. - .3 * smoothstep(-.03, 0., off); } }
  var bump = vec2(0.); let e = .012;
  if (brick) { let z = vec2(6.4, 2.1); let t = sheet(uv, z, 0); c *= (.62 + .76 * t.r) * (1. + (t.g - .5) * .42); c = mix(vec3(.40, .37, .32) * (.7 + .5 * t.r), c, mix(1., t.b, .85)); if (close > 0.) { bump = vec2(sheet(uv + vec2(e, 0.), z, 0).a - t.a, sheet(uv + vec2(0., e), z, 0).a - t.a) * 1.5 + vec2(sheet(uv + vec2(e, 0.), z, 0).b - t.b, sheet(uv + vec2(0., e), z, 0).b - t.b) * .35; } }
  else if (hewn) { let z = vec2(7.2, 3.8); let t = sheet(uv + vec2(seed * .37, 0.), z, 1); c *= (.66 + .66 * t.r) * (1. + (t.g - .5) * .2); c *= mix(1., .45 + .55 * t.b, .8); if (close > 0.) { let a = sheet(uv + vec2(seed * .37 + e, 0.), z, 1); let b = sheet(uv + vec2(seed * .37, e), z, 1); bump = vec2(a.a - t.a, b.a - t.a) * 1.1 + vec2(a.b - t.b, b.b - t.b) * .45; } }
  else if (mat != 4u) { c *= .93 + .14 * wear.a * close + .07 * (1. - close); if (close > 0.) { bump = vec2(sheet(uv + seed * 1.7 + vec2(e, 0.), vec2(9., 6.), 2).a - wear.a, sheet(uv + seed * 1.7 + vec2(0., e), vec2(9., 6.), 2).a - wear.a) * .22; } let crack = wear.b * step(.45, old); c *= 1. - .5 * crack; }
  if (mat != 4u) { let t0 = select(max(size.y - uv.y, 0.), 9., par == 0u); c *= 1. - (.08 + .30 * old) * wear.r * (.35 + .65 * exp(-t0 * .45)); c *= .86 + .28 * wear.g; c = mix(c, c * vec3(.70, .68, .64), .55 * smoothstep(1.3, 0., uv.y) * (.4 + wear.g)); s.ao = (1. - .35 * smoothstep(.55, 0., t0)) * (1. - .25 * smoothstep(.5, 0., uv.y)); s.n = normalize(n - (along * bump.x + vec3(0., bump.y, 0.)) * close); }
  s.c = c; if (uv.y > size.y || uv.y < 0.) { s.c = c * .92; return s; }
  if ((fl & 128u) > 0u || bays < .5) { s.c = mix(c, vec3(.40, .33, .26), .25); return s; }
  let gf = select(0., 4., size.y > 7.); let u = uv.x / size.x * bays; let bay = floor(u); let bw = size.x / bays; var x = (fract(u) - .5) * bw; let aa = max(px * .6, .008);
  if (mat == 4u) { // glass from pavement to roof
    let fh = max(size.y - gf, 3.) / max(st, 1.); let v = (uv.y - gf) / fh; let y = fract(v); let id = vec2(bay * 2. + step(0., x), floor(v)); let line = max(smoothstep(.93 - aa / fh, .95, y), smoothstep(.04 + aa, .03, min(abs(x), bw * .5 - abs(x)))); s.c = mix(col * .12 + vec3(.015, .02, .025), col * .55, line * see); s.gloss = mix(.95, .2, line); s.glow = vec3(1., .82, .55) * step(.80, h21(id + seed)) * night * mix(.12, .30, h21(id * 1.3 + seed)) * (1. - line); return s; }
  if (uv.y < gf && street) { // the ground floor
    let shop = (fl & 32u) > 0u; let door = bay == floor(h0 * bays); var y = uv.y; let hx = select(bw * .5 - .28, min(bw * .5 - .28, .95), door); let half = vec2(hx, select(1.55, 1.75, shop)); let vault = !shop && h2 < .45 || door && h2 < .7; let lone = !shop && !door && h21(vec2(seed + bay, 11.)) < .72; let b0 = gap(vec2(x, y - 1.6), half, vault); let hole = smoothstep(aa, -aa, b0); let k = sink(vec2(x, y - 1.6), half, vault, select(select(.22, .42, door), 0., lone) * deepish); if (!lone) { x = k.q.x; y = k.q.y + 1.6; } let b = gap(vec2(x, y - 1.6), half, vault); let stone = mix(c, vec3(.38, .345, .29) * (.6 + .5 * dot(c / max(col, vec3(.02)), vec3(.333))), .55 * step(h1, .7)); let trim = smoothstep(.2 + aa, .2 - aa, b0) * step(.0, b0) * see; s.c = stone * (1. + .14 * trim); if (trim > .3 && b0 > .15 && !lone) { s.n = normalize(wn + along * sign(x) * .5 * step(abs(uv.y - 1.6), half.y)); }
    let kind = h21(vec2(seed + bay * 3., 7.)); let shut = kind > .04 + g.air.z * .96; let sc = vec3(.02, .02, .022);
    if (any(k.side != vec2(0.)) && !lone) { return reveal(s, k, stone * .95, wn); }
    if (hole > .5) { s.dim = k.dim; s.n = wn; }
    if (door && y > 2.45) { let bar = max(smoothstep(.05 + aa, .05 - aa, abs(y - 2.5)), smoothstep(.02 + aa, .02 - aa, abs(abs(x) - .3))); s.c = mix(s.c, mix(vec3(.03, .035, .04), vec3(.05, .045, .04), bar), hole); s.gloss = .7 * hole * (1. - bar); s.glow = vec3(1., .72, .42) * hole * (1. - bar) * night * .5; }
    else if (door) { let px2 = abs(vec2(abs(x) - half.x * .5, fract(y * .82 + .08) - .5)) - vec2(half.x * .5 - .14, .36); let pd = max(px2.x, px2.y); s.n = normalize(wn + (along * sign(abs(x) - half.x * .5) * sign(x) * step(px2.y, px2.x) + vec3(0., 1., 0.) * sign(fract(y * .82 + .08) - .5) * step(px2.x, px2.y)) * .7 * smoothstep(.04, .0, abs(pd)) * see); let knob = smoothstep(.035, .025, length(vec2(abs(x) - .1, y - 1.1))); s.gloss = .3 * hole; let leaf = smoothstep(.02 + aa, .0, abs(abs(x) - .02)); s.c = mix(s.c, mix(vec3(.10, .05, .025), vec3(.03, .045, .035), step(.5, h2)) * (.7 + .5 * step(.1, abs(fract(y * .9) - .5))) * (1. - .5 * leaf), hole); s.c = mix(s.c, vec3(.55, .42, .18), knob * hole); }
    else if (shop && !shut) { let frame = smoothstep(-.09, -.05, b); let gl = hole * (1. - frame); let shelf = floor(y * 2.2); let back = room(vec2(x, y), vec3(bw * .5 - .05, .1, 3.4), 4.2, r, n, h21(vec2(bay, seed))); let goods = h21(vec2(floor(uv.x * 4.5 + shelf * .37), shelf + seed)); let gx = abs(fract(uv.x * 4.5 + shelf * .37) - .5); let deep = clamp(.35 + .35 * vnoise(vec2(uv.x * .8 + seed, y * .9)) + (goods - .5) * .5 * smoothstep(.45, .3, gx) * step(.15, fract(y * 2.2)) * see, 0., 1.); s.c = mix(s.c, sc, hole); let ware = step(y, 1.5 + .5 * step(.6, kind)); let shown = mix(back * .5, mix(vec3(.10, .085, .07), AWN[u32(goods * 60.) % 6u] * .7 + .04, .35 * see) * deep * 1.3, max(ware * .75, 1. - see)); s.c = mix(s.c, shown, gl); s.gloss = gl * .85; let warm = mix(vec3(1., .78, .5), vec3(.85, .92, 1.), step(.7, kind)); s.glow = warm * mix(back * 1.6, vec3(deep), max(ware * .6, 1. - see)) * gl * mix(.10, .42, night);
      let sign = smoothstep(aa, -aa, boxd(vec2(x, y - 3.55), vec2(bw * .5 - .2, .24))); let sc2 = AWN[u32(kind * 71.) % 6u]; s.c = mix(s.c, sc2, sign); s.glow += sign * sc2 * night * .5; }
    else if (!shop && h21(vec2(seed + bay, 11.)) < .72) { // people live there: a window behind bars, or a small door
      let small = h21(vec2(seed + bay, 12.)) < .25; let q = select(vec2(x, y - 1.95), vec2(x, y - 1.12), small); let hw = select(min(.62, bw * .3), .46, small); let e = boxd(q, vec2(hw, select(.85, 1.1, small))); let hl = smoothstep(aa, -aa, e); let sur = smoothstep(.14 + aa, .14 - aa, e); s.c = mix(s.c, c * 1.15 + .02, sur * see * .8);
      if (small) { let pan = smoothstep(.03, .0, abs(boxd(vec2(x, fract(y * .95) - .5), vec2(.3, .36)))); s.c = mix(s.c, mix(vec3(.12, .06, .03), vec3(.05, .09, .07), step(.5, h1)) * (1. - .45 * pan * see), hl); }
      else { let id = h21(vec2(seed + bay, 13.)); let bars = max(step(abs(fract(x / .13) - .5), .07), step(abs(fract(y / .8) - .5), .02)) * see; let fr = smoothstep(-.08, -.05, e); let in = room(q, vec3(bw * .5, -1.6, 1.3), 3.2, r, n, id); s.c = mix(s.c, mix(mix(in * .22, vec3(.30, .28, .24), fr), vec3(.02), bars), hl); s.gloss = hl * (1. - fr) * (1. - bars) * .6; s.glow = in * vec3(1., .72, .42) * hl * (1. - fr) * (1. - bars) * step(.55, fract(id * 17. + floor(g.m.x / 900.) * .31)) * night * .7; } }
    else { let sl = .75 + .25 * sin(y * 45.) * clamp(1.3 - px / .05, 0., 1.); let tag = smoothstep(.55, .62, fbm(uv * 1.6 + seed)); s.c = mix(s.c, mix(vec3(.24, .25, .25), AWN[u32(h2 * 50.) % 6u] + .12, tag * .7) * sl, hole); }
    if (abs(uv.y - gf + .06) < .1) { s.c *= .82; } s.ao *= .85; return s; }
  // storeys
  let fh = max(size.y - gf - select(.3, 0., gf == 0.), 2.4) / max(st, 1.); let v = (uv.y - gf) / fh; let f = floor(v); if (f >= max(st, 1.) || v < 0.) { let co = step(size.y - .3, uv.y); s.c = c * (1. + .12 * co); return s; }
  var y = (v - f) * fh; let tall = h1 < .62 && street; let hw = select(.62, .55, tall) * min(1., bw / 2.2); let lo = select(.95, .06, tall); let hi = min(fh - .45, 2.45); let q = vec2(x, y - (lo + hi) * .5); let half = vec2(hw, (hi - lo) * .5); let arch = tall && h21(vec2(seed, 9.)) < .24; let b0 = gap(q, half, arch); let k = sink(q, half, arch, .2 * deepish); let hole = smoothstep(aa, -aa, b0); let outer = q; x = k.q.x; y = k.q.y + (lo + hi) * .5; let b = gap(k.q, half, arch); let id = vec2(bay + f * 17., seed); let rn = h21(id);
  let framed = h2 < .75; let sur = smoothstep(.17 + aa, .17 - aa, b0) * f32(framed); let lit = mix(c * 1.18, vec3(.46, .43, .37), .35); s.c = mix(c, lit, sur * see); if (framed && b0 > 0. && see > .3) { let rim = smoothstep(.03, .0, abs(b0 - .155)) - .6 * smoothstep(.03, .0, abs(b0 - .02)); let sidew = abs(outer.x) - half.x > abs(outer.y) - half.y; s.n = normalize(s.n + select(vec3(0., sign(outer.y), 0.), along * sign(outer.x), sidew) * rim * .8 * see); s.ao *= 1. - .28 * smoothstep(.10, .0, b0 - .17) * step(.17, b0); }
  // a lintel with its own shadow over every opening
  if (framed && h1 > .3 && h1 < .85) { let l = boxd(outer - vec2(0., half.y + .24), vec2(hw + .26, .075)); s.c = mix(s.c, lit * 1.06, smoothstep(aa, -aa, l) * see); s.c *= 1. - .42 * smoothstep(.17, .0, half.y + .165 - outer.y) * step(outer.y, half.y + .165) * step(abs(outer.x), hw + .24) * step(0., b0) * see; }
  let line = smoothstep(.05 + aa, .05 - aa, abs(y - .05)); s.c *= 1. + .14 * line * see * step(h0, .6);
  s.c *= 1. - .35 * smoothstep(.5, 0., q.y + (hi - lo) * .5 + .5) * smoothstep(hw + .3, hw, abs(x)) * step(q.y, -(hi - lo) * .5) * see; // rain marks under a sill
  if (any(k.side != vec2(0.))) { return reveal(s, k, select(c * .95, lit, framed), wn); } if (hole > .5) { s.dim = k.dim; s.n = wn; } let top = hi - y; let open = select(rn * 1.35, 1., rn > .74); let sh = step(top, (hi - lo) * (1. - open)); // the shutter comes down from above
  let wood = array<vec3<f32>, 4>(vec3(.035, .085, .05), vec3(.13, .065, .03), vec3(.30, .29, .26), vec3(.09, .11, .10))[u32(h0 * 40.) % 4u]; let sl = .72 + .28 * sin(y * 95.) * clamp(1.3 - px / .03, 0., 1.); let frame = max(smoothstep(-.09, -.06, b), smoothstep(.035 + aa, .02, abs(x))); let inside = mix(vec3(.018, .021, .024), vec3(.20, .185, .16), step(.45, fract(rn * 7.)) * smoothstep(hw * .35, hw * .4, abs(x)) * .8);
  let look = room(vec2(x, y), vec3(bw * .5 - .08, 0., fh - .25), 3.6, r, n, rn); let drawn = step(.45, fract(rn * 7.)) * smoothstep(hw * .35, hw * .4, abs(x)); let near = clamp(1.4 - px / .05, 0., 1.); let deep = smoothstep(.0, .22, top) * .5 + .5; let w = mix(mix(mix(inside, look * .2, near * (1. - drawn)) * deep, vec3(.36, .33, .28) * step(h1, .5) + wood * step(.5, h1), frame), wood * sl, sh); let gl = hole * (1. - sh) * (1. - frame); s.c = mix(s.c, w, hole); s.gloss = gl * .8; if (sh * hole > .5) { s.n = normalize(wn + vec3(0., cos(y * 95.) * .55 * clamp(1.3 - px / .02, 0., 1.), 0.)); }
  let tv = step(.90, fract(rn * 29.)); let tick = floor(g.m.x * 2.6 + rn * 40.); let show = vec3(.34, .52, 1.) * (.45 + .75 * h21(vec2(tick, rn * 91.))) + vec3(.25, .12, .05) * h21(vec2(tick * .5, rn * 17.)); // somebody watches television
  s.glow = gl * mix(vec3(1.), look * 2.6, near * (1. - drawn)) * mix(mix(vec3(1., .66, .32), vec3(1., .86, .66), fract(rn * 13.)), show, tv) * step(.56, h21(id * 1.7 + floor(g.m.x / 900.))) * night * .5 * (.5 + .5 * deep); s.ao *= 1. - .3 * hole * (1. - deep); return s;
}
/// Roads below the street. mat 9: walls, 10: the roof with its lamps, 11: parapets and mouths, 12: the road itself. fl & 16: lamps burn there, day and night.
fn below(uv: vec2<f32>, size: vec2<f32>, fl: u32, par: u32, r: vec3<f32>, n: vec3<f32>, px: f32) -> S {
  let mat = fl & 15u; let lit = f32((fl >> 4u) & 1u); let even = 1. / max(g.m.w, .1); let wear = sheet(uv, vec2(9., 6.), 2); let near = clamp(1.4 - px / .05, 0., 1.); let wave = .5 + .5 * cos(uv.x * .698); var s: S;
  if (mat == 12u) { let w = i_wide(r); let base = vec3(.075, .076, .08) * (.85 + .3 * wear.g); s = material(select(13u, 63u, lit > .5), base * 1.4, 1., r, n, w); let lanes = f32(par & 255u); let half = size.x * .5; let lane = (size.x - 1.6) / lanes; let q = (uv.y + half - .8) / lane; let soft = max(px * .7, .01); let edge = smoothstep(.08 + soft, .08 - soft, abs(abs(uv.y) - half + .75)); let k = round(q); let inner = step(.5, k) * step(k, lanes - .5); let two = f32((par >> 8u & 1u) == 0u) * step(abs(k - lanes * .5), .1); let dash = max(step(fract(uv.x / 9.), .4), two); let mark = max(edge, inner * dash * smoothstep(.07 + soft, .07 - soft, abs(q - k) * lane)) * (.75 + .25 * wear.a); s.c = mix(s.c, vec3(.62), mark); s.gloss = max(s.gloss, .25 * lit); s.dim = lit; s.glow = s.c * vec3(1., .92, .80) * lit * even * (.34 + .30 * wave); return s; }
  s.n = n; s.gloss = 0.; s.metal = 0.; s.glow = vec3(0.); s.ao = 1.; s.thin = 0.; s.dim = lit;
  if (mat == 10u) { var c = vec3(.20, .195, .185) * (.75 + .5 * wear.g); let beam = smoothstep(.22, .16, abs(fract(uv.x / 4.5) - .5) * 4.5); c *= 1. - .35 * beam; let row = abs(abs(uv.y) - size.x * .22); let lamp = smoothstep(.02, -.02, max(abs(fract(uv.x / 9. + .5) - .5) * 9. - .75, row - .13)) * lit; s.c = c; s.glow = c * vec3(1., .92, .80) * lit * even * (.10 + .10 * wave) + vec3(1., .93, .82) * 2.6 * even * lamp; s.ao = .8; return s; }
  var c = vec3(.40, .39, .365) * (.78 + .44 * wear.g); c *= 1. - .45 * wear.r * smoothstep(0., 2.5, uv.y); let joint = smoothstep(.03, .0, abs(fract(uv.x / 3. + .5) - .5) * 3.) * near; c *= 1. - .5 * joint; c *= .94 + .12 * wear.a;
  if (mat == 9u) { let t = uv / vec2(.6, .3); let tile = max(step(fract(t.x), .02), step(fract(t.y), .035)) * near; let on = lit * smoothstep(3.02, 2.98, uv.y); c = mix(c, vec3(.60, .60, .56) * (1. - .4 * tile) * (.82 + .25 * wear.g) * (1. - .5 * smoothstep(1., .1, uv.y)), on); c = mix(c, vec3(.55, .27, .05), lit * smoothstep(.10, .08, abs(uv.y - 3.12))); s.gloss = .35 * on; let block = smoothstep(.62, .58, uv.y); c = mix(c, vec3(.34, .335, .32), block); s.ao = .7 + .3 * smoothstep(0., .8, uv.y); }
  s.c = c; s.glow = c * vec3(1., .92, .80) * lit * even * (.26 + .24 * wave) * (.65 + .35 * smoothstep(4.7, 2., uv.y)); return s;
}
/// The same, as a ray sees it.
fn below_far(up: f32, fl: u32, n: vec3<f32>) -> S { let mat = fl & 15u; let lit = f32((fl >> 4u) & 1u); let even = 1. / max(g.m.w, .1); var s: S; s.n = n; s.gloss = 0.; s.metal = 0.; s.ao = 1.; s.thin = 0.; s.dim = lit; s.c = select(select(vec3(.36, .355, .335), vec3(.2, .195, .185), mat == 10u), vec3(.11), mat == 12u); if (mat == 9u && lit > .5 && up < 3.) { s.c = vec3(.54, .54, .5); } s.glow = s.c * vec3(1., .92, .80) * lit * even * select(.38, 1.2, mat == 10u); return s; }
fn i_wide(r: vec3<f32>) -> vec2<f32> { return wide(r); }
@fragment fn fs_wall(i: WO, @builtin(front_facing) ff: bool) -> @location(0) vec4<f32> {
  let px = length(vec2(length(dpdx(i.uv)), length(dpdy(i.uv)))) * .7; var n = normalize(i.n); var s: S;
  if ((i.fl & 64u) > 0u) { let tall = select(clamp(i.size.y, 1., 3.), 1., i.size.x == 1.); let up = i.uv.y / tall; let ux = max(length(vec2(dpdx(i.uv.x), dpdy(i.uv.x))), 1e-5); let uy = max(length(vec2(dpdx(i.uv.y), dpdy(i.uv.y))), 1e-5) / tall; let k = clamp(1.4 - px / .05, 0., 1.); // far off, fewer and thicker bars: as much iron as before, and none of it flickers
    let gap = .11 * exp2(ceil(log2(max(ux * 3.2 / .11, 1.)))); let bar = max(step(abs(fract(i.uv.x / gap) - .5) * gap, max(.009, ux * .55)) * step(gap, .5), max(step(up, max(.05, uy * .6)), step(1. - max(.05, uy * .9), up))); if (max(bar, step(abs(up - .5 - .12 / tall * cos(i.uv.x * 28.6)), .012 / tall) * step(.15, k)) < .5) { discard; } if (dot(n, i.r) > 0.) { n = -n; } s.c = mix(i.col, vec3(.16, .17, .15), .6 * clamp((px - .04) / .1, 0., 1.)); s.n = n; s.gloss = .15; s.ao = .9; return light(s, i.r, n, i.p); }
  if ((i.fl & 15u) >= 9u) { if (dot(n, i.r) > 0.) { n = -n; } du = dpdx(i.uv); dv = dpdy(i.uv); s = below(i.uv, i.size, i.fl, i.par, i.r, n, px); return light(s, i.r, n, i.p); }
  if (dot(n, i.r) > 0.) { n = -n; s.c = i.col * .8; s.n = n; s.ao = .8; return light(s, i.r, n, i.p); }
  var across = vec3(1., 0., 0.); if (abs(n.y) < .9) { across = normalize(cross(vec3(0., 1., 0.), n)); } along = across * select(-1., 1., dot(dpdx(i.r), across) * dpdx(i.uv.x) + dot(dpdy(i.r), across) * dpdy(i.uv.x) >= 0.); let v = normalize(i.r); let vn = max(-dot(v, n), .12); eye_ = vec2(dot(v, along), v.y) / vn; let sn = max(dot(g.sun.xyz, n), .08); sun_ = vec2(dot(g.sun.xyz, along), g.sun.y) / sn; du = dpdx(i.uv); dv = dpdy(i.uv); s = front_(i.uv, i.size, i.col, i.par, i.fl, i.r, n, px); if (g.year.x > .01 && n.y > .3) { let k = lies(n.y, r_noise(i.r + g.cam.xyz), g.year.x); s.c = mix(s.c, SNOW, k); s.gloss *= 1. - k; } return light(s, i.r, n, i.p);
}

// ---------- the town beyond the window: one box a house
struct BI { @location(0) at: vec3<f32>, @location(1) yaw: f32, @location(2) size: vec3<f32>, @location(3) kind: f32 };
struct BO { @builtin(position) p: vec4<f32>, @location(0) r: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) @interpolate(flat) kind: vec2<f32> };
@vertex fn vs_box(@builtin(vertex_index) k: u32, i: BI) -> BO {
  let f = k / 6u; let c = array<vec2<f32>, 6>(vec2(-1., 0.), vec2(1., 0.), vec2(1., 1.), vec2(-1., 0.), vec2(1., 1.), vec2(-1., 1.))[k % 6u]; var p: vec3<f32>; var n: vec3<f32>; let h = i.size * vec3(.5, 1., .5); var o: BO;
  if (f == 4u) { p = vec3(c.x * h.x, h.y, (c.y * 2. - 1.) * h.z); n = vec3(0., 1., 0.); o.uv = p.xz; }
  else { let a = f32(f) * 1.5707963; let along = f % 2u == 0u; n = vec3(sin(a), 0., cos(a)); let w = select(h.z, h.x, along); let d = select(h.x, h.z, along); p = n * d + vec3(n.z, 0., -n.x) * c.x * w + vec3(0., c.y * (h.y + 6.) - 6., 0.); o.uv = vec2(c.x * w, p.y); }
  o.r = turn(p, i.yaw) + (i.at - g.cam.xyz); o.p = g.vp * vec4(o.r, 1.); o.n = turn(n, i.yaw); o.kind = vec2(floor(i.kind), fract(i.kind)); return o;
}
/// Lit windows of a house far away: how much light, and how warm. Further off fewer and larger ones stand for all, so that single lights remain and never a glowing wall.
fn lights(uv: vec2<f32>, px: f32, h: f32) -> vec2<f32> {
  let far = log2(max(px / 1.1, 1.)); let l = floor(far); let home = mix(.10, .40, fract(h * 41.)); var o = vec2(0.);
  for (var i = 0; i < 2; i++) { let k = l + f32(i); let size = exp2(k); let q = uv / (vec2(2.9, 3.1) * size); let f = abs(fract(q) - .5); let id = floor(q) + h * 99. + k * 17.; let on = step(f.x, .21) * step(f.y, .33) * step(1., uv.y / 3.1) * step(h21(id), home * pow(.72, k)); let w = select(1. - fract(far), fract(far), i == 1) * pow(.86, k); o += vec2(on * w * mix(.45, 1.1, h21(id + 7.)), on * w * h21(id + 3.)); }
  return o;
}
@fragment fn fs_box(i: BO) -> @location(0) vec4<f32> {
  let n = normalize(i.n); let px = length(vec2(length(dpdx(i.uv)), length(dpdy(i.uv)))); var s: S; s.n = n; s.ao = 1.; let h = i.kind.y; let k = i.kind.x;
  if (n.y > .5) { s.c = snowy(select(mix(vec3(.31, .145, .085), vec3(.37, .35, .32), step(.6, fract(h * 7.3))), vec3(.32, .33, .34), k == 3. || k == 5.) * (.8 + .4 * fract(h * 31.)), n, .5 + .3 * fract(h * 17.)); return light(s, i.r, n, i.p); }
  let pal = array<vec3<f32>, 5>(vec3(.62, .52, .36), vec3(.52, .43, .30), vec3(.42, .22, .13), vec3(.60, .55, .46), vec3(.48, .37, .24)); var c = pal[u32(h * 97.) % 5u] * (.8 + .3 * fract(h * 53.)); if (k == 4.) { c = vec3(.10, .14, .17); s.gloss = .8; } if (k == 5.) { c = vec3(.42, .43, .43); }
  let q = i.uv / vec2(2.9, 3.1); let f = abs(fract(q) - .5); let win = step(f.x, .21) * step(f.y, .33) * step(1., q.y) * step(k, 4.5); let v = clamp(1.7 - px / 1.3, 0., 1.); s.c = mix(c, vec3(.05, .055, .06), mix(.24, win, v)); if (g.m.y > .01 && k < 4.5) { let w = lights(i.uv, px, h); s.glow = (mix(vec3(1., .62, .30), vec3(1., .86, .66), clamp(w.y / max(w.x, .001), 0., 1.)) * w.x + vec3(1., .66, .36) * .006) * g.m.y * .8; } s.glow += s.c * vec3(1., .60, .28) * .22 * exp(-max(i.uv.y, 0.) / 5.) * g.m.y; return light(s, i.r, n, i.p);
}

// ---------- shadows: what throws them, seen from the sun
struct SO { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) mat: u32, @location(2) @interpolate(flat) lf: vec4<f32>, @location(3) @interpolate(flat) kin: vec2<f32>, @location(4) l: vec3<f32> };
@vertex fn vs_shadow_model(v: IV, i: II) -> SO { var q = v.pos * vec3(i.s.x, i.s.y, i.s.x); if (v.mat.w == 10u) { q += blown(v.pos, i, v.uv); } if (i.phase > 8.) { q.y -= q.z * (i.phase - 10.); } let r = turn(q, i.yaw) + (i.at - g.cam.xyz); var o: SO; o.p = g.shadow[pass_.x] * vec4(r, 1.); if (v.mat.w == 30u && v.col.r > .049) { let own = u32(v.col.b * 255. + .5) + 256u * u32(v.col.a * 255. + .5); let row = select(u32(i.tint.r * 255. + .5) + 256u * u32(i.tint.g * 255. + .5), own, own > 0u); if (textureLoad(tLook, vec2<i32>(i32(v.col.r * 255. + .5), i32(max(row, 1u)) - 1), 0).a < .5) { o.p = vec4(0., 0., -1., 1.); } } o.uv = v.uv; o.mat = v.mat.w; let own = fract(i.phase * 7.31); let k = code_of(i.tint.a); o.kin = vec2(f32(k), own); o.lf = leaves(k, own); o.l = q; return o; }
@fragment fn fs_shadow(i: SO) { let a = textureSampleLevel(tLeaf, sLeaf, i.uv, 1.).a; if (i.mat == 10u) { let on = hangs(i.uv, i.l, i.lf, i.kin, .02); if (on < .5 || on < 1.5 && a < .36) { discard; } } if (i.mat == 12u && i.lf.x < .995 && smoothstep(.2, .8, clump(i.l, 3.1) * .55 + clump(i.l, 8.) * .45) > .42 + .62 * i.lf.x) { discard; } }
@vertex fn vs_shadow_wall(v: WV, i: II) -> @builtin(position) vec4<f32> { return g.shadow[pass_.x] * vec4(v.pos + (i.at - g.cam.xyz), 1.); }

// ---------- the sky, and what is written over the picture
struct KO { @builtin(position) p: vec4<f32>, @location(0) d: vec2<f32> };
@vertex fn vs_sky(@builtin(vertex_index) k: u32) -> KO { let c = vec2(f32(k & 1u) * 4. - 1., f32(k >> 1u) * 4. - 1.); var o: KO; o.p = vec4(c, 0., 1.); o.d = c; return o; }
@fragment fn fs_sky(i: KO) -> @location(0) vec4<f32> { // the fourth number tells post.rs that nothing stands in the way of the light
  let q = g.inv * vec4(i.d, .5, 1.); let d = normalize(q.xyz / q.w); airy = g.sky.z > .5; var c = sky(vec3(d.x, max(d.y, 0.), d.z), true); if (!airy) { c += strike(d); } return vec4(done(c * g.m.w), select(1., 0., g.size.z > .5)); }
struct TI { @location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) col: vec4<f32> };
// ---------- the lines of the metro, seen through the city from above. g.cam.w: how clearly
struct XO { @builtin(position) p: vec4<f32>, @location(0) q: vec2<f32>, @location(1) col: vec3<f32>, @location(2) @interpolate(flat) kind: f32, @location(3) along: f32, @location(4) d: f32 };
@vertex fn vs_vein(@location(0) at: vec3<f32>, @location(1) n: vec2<f32>, @location(2) s: vec3<f32>, @location(3) col: vec4<f32>) -> XO {
  var o: XO; var r = at - g.cam.xyz; let d = length(r); o.kind = abs(s.x); if (o.kind < 3.) { let w = max(s.y, d * select(.0050, .0085, o.kind > 1.5)); r += vec3(n.x, 0., n.y) * sign(s.x) * w * .5 * 1.7; o.q = vec2(sign(s.x) * 1.7, 0.); } else { let w = max(s.y, d * select(.0062, .0090, o.kind > 5.5)) * 2.; r += (normalize(g.rx.xyz) * n.x + normalize(g.ry.xyz) * n.y) * w; o.q = n * 2.; }
  o.p = g.vp * vec4(r, 1.); o.p.z = o.p.z / 6. * o.p.w; o.col = col.rgb * col.rgb; o.along = s.z; // as deep as six metres away: before the city, behind the pigeon
  o.d = d; return o;
}
@fragment fn fs_vein(i: XO) -> @location(0) vec4<f32> {
  let far = exp(-max(i.d - 2500., 0.) / 4500.); let k = g.cam.w * far * smoothstep(12., 70., i.d); let bright = i.col / max(max(i.col.r, max(i.col.g, i.col.b)), .25); var c = mix(i.col, bright, .55); var a = 0.; let x = abs(i.q.x);
  if (i.kind < 1.5) { let core = 1. - smoothstep(.72, 1., x); let halo = (1. - smoothstep(.6, 1.7, x)) * .30; let flow = .92 + .08 * sin(i.along * .02 - g.m.x * 1.2); a = max(core * .80 * flow, halo); c = mix(c, c * 1.25 + .08, 1. - smoothstep(0., .5, x)); }
  else if (i.kind < 3.) { let e = min(i.along, 1. - i.along); let core = (1. - smoothstep(.72, .95, x)) * smoothstep(0., .03, e); let white = 1. - smoothstep(.34, .5, x); a = max(core * .98, (1. - smoothstep(.7, 1.7, x)) * .45 * smoothstep(0., .08, e)); c = mix(c, vec3(1.), white * smoothstep(.04, .1, e)); }
  else { let r = length(i.q); if (i.kind < 5.5) { a = 1. - smoothstep(.92, 1.08, r); c = mix(vec3(.95), i.col, smoothstep(.58, .70, r)); } else { let b = .5 + .5 * sin(g.m.x * 3.1); a = max(1. - smoothstep(.72, .86, r), (1. - smoothstep(.7, 1.6 + .4 * b, r)) * .5); c = mix(vec3(1.), c, smoothstep(.36, .5, r)); } }
  return vec4(select(c, pack(c * 1.1), g.size.z > .5), a * k);
}
@vertex fn vs_veil(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), (g.vp * vec4(0., 0., 0., 1.)).z / 6., 1.); }
/// The city steps back a little, so that the lines stand out.
@fragment fn fs_veil() -> @location(0) vec4<f32> { return vec4(.012, .022, .045, .26 * g.cam.w); }
struct TO { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) col: vec4<f32>, @location(2) d: f32 };
@vertex fn vs_text(v: TI, i: II) -> TO { var o: TO; let r = v.pos + (i.at - g.cam.xyz); o.p = g.vp * vec4(r, 1.); o.uv = v.uv; o.col = v.col; o.d = length(r); return o; }
@group(1) @binding(0) var tWord: texture_2d<f32>;
@group(1) @binding(1) var sWord: sampler;
@fragment fn fs_text(i: TO) -> @location(0) vec4<f32> { let a = textureSampleBias(tWord, sWord, i.uv, log2(g.sun.w)).r; let c = i.col.rgb * i.col.rgb; let e = select(max(lum(open_light(vec3(0., 0., 1.))) * 1.1, .06 + .7 * g.m.y) * g.m.w, .95, g.air.x > .5); return vec4(done(c * e), smoothstep(.12, .62, a) * (1. - smoothstep(70., 105., i.d))); }
struct HO { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) col: vec4<f32>, @location(2) @interpolate(flat) q: vec4<f32> };
// ---------- light in the air
struct LO { @builtin(position) p: vec4<f32>, @location(0) q: vec2<f32>, @location(1) @interpolate(flat) col: vec3<f32> };
@vertex fn vs_halo(@builtin(vertex_index) k: u32, @location(0) at: vec3<f32>, @location(1) size: f32, @location(2) col: vec3<f32>, @location(3) soft: f32) -> LO { var o: LO; let c = array<vec2<f32>, 6>(vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., -1.), vec2(1., 1.), vec2(-1., 1.))[k]; let d = length(at); let near = at * (1. - min(.45, d * .3) / max(d, .01)); let x = normalize(g.rx.xyz); let y = normalize(g.ry.xyz); o.p = g.vp * vec4(near + (x * c.x + y * c.y) * size, 1.); o.q = c; o.col = col * soft * exp(-d * g.m.z); return o; }
@fragment fn fs_halo(i: LO) -> @location(0) vec4<f32> { let r = length(i.q); if (r > 1.) { discard; } let e = 1. - r; let a = e * e * (.30 + .70 * exp(-r * 9.)) + .55 * exp(-r * r * 160.); return vec4(i.col * a, 0.); }

@vertex fn vs_hud(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) col: vec4<f32>, @location(3) q: vec4<f32>) -> HO { var o: HO; o.p = vec4(p, 0., 1.); o.uv = uv; o.col = col; o.q = q; return o; }
@group(0) @binding(0) var tFont: texture_2d<f32>;
@group(0) @binding(1) var sFont: sampler;
@fragment fn fs_hud(i: HO) -> @location(0) vec4<f32> {
  let l = textureSample(tFont, sFont, i.uv).r; var a = l; if (i.q.w != 0.) { let d = abs(i.uv) - i.q.xy + i.q.z; let s = length(max(d, vec2(0.))) + min(max(d.x, d.y), 0.) - i.q.z; if (i.q.w < 0.) { a = 1. - smoothstep(i.q.w, 0., s); a *= a; } else if (i.q.w >= 2.) { let t = i.q.w - 2.; a = clamp(.5 + t * .5 - abs(s + t * .5), 0., 1.); } else { a = clamp(.5 - s, 0., 1.); } } return vec4(i.col.rgb * i.col.rgb, i.col.a * a); }
