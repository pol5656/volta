// Light that comes from everywhere: the sky, sunlit walls, shop windows, street lamps. Rays are cast from a smaller picture of what is seen
// (one dot for 2 x 2 or 3 x 3), gathered over many frames, smoothed along surfaces, and then read by `light` in shader.wgsl.
// Lines between RT{ and }RT are kept where rays are cast: by the card's own circuits (HW), or by walking the boxes of bvh.rs here (SW). Those
// between SS{ and }SS are for no rays at all. See `source` in rays.rs.
@group(1) @binding(0) var tGi: texture_2d<f32>;   // light gathered so far; its fourth number says over how many frames
@group(1) @binding(1) var tSeen: texture_2d<u32>; // what is seen: normal, distance, kind (1 the city, 2 a thing, 3 leaves, 4 the rider)
@group(1) @binding(5) var<storage, read_write> eye: vec4<f32>; // how far the eye has opened, and when that was worked out
@group(1) @binding(6) var<uniform> opened: vec4<f32>;           // the same, for drawing: a buffer that can be written to would slow that down
//HW{
const REST = 1; // a dot that has gathered enough casts a ray one frame in two; where rays cost more, one in four
@group(1) @binding(2) var tScene: acceleration_structure;
//}HW
//SW{
const REST = 3;
@group(1) @binding(2) var<storage, read> mesh: array<vec4<f32>>; // of every shape its boxes, then its triangles
@group(1) @binding(7) var<storage, read> tops: array<vec4<f32>>; // boxes round what stands about, then three fours for each of those: its place and mask, its turn and size, where its shape lies
//}SW
//RT{
@group(1) @binding(3) var<storage, read> facts: array<u32>;
@group(1) @binding(4) var<storage, read> bodies: array<vec4<u32>>;
//}RT
@group(2) @binding(0) var tSeenBefore: texture_2d<u32>;
@group(2) @binding(1) var oGi: texture_storage_2d<rgba16float, write>;
@group(2) @binding(2) var<uniform> stepping: vec4<i32>;

/// Whether a colour can be used. One dot that is not a number would spread over the picture, frame by frame, and stay black.
fn sound(c: vec3<f32>) -> bool { let b = bitcast<vec3<u32>>(c) & vec3(0x7f800000u); return all(b != vec3(0x7f800000u)); }
fn lum(c: vec3<f32>) -> f32 { return dot(c, vec3(.3, .55, .15)); }
fn look(uv: vec2<f32>) -> vec3<f32> { return normalize(g.rz.xyz + g.rx.xyz * (uv.x * 2. - 1.) + g.ry.xyz * (1. - uv.y * 2.)); }
fn enc(n: vec3<f32>) -> u32 { let p = n.xz / (abs(n.x) + abs(n.y) + abs(n.z)); let q = select(p, (1. - abs(p.yx)) * select(vec2(-1.), vec2(1.), p >= vec2(0.)), n.y < 0.); return pack2x16snorm(q); }
fn dec(u: u32) -> vec3<f32> { let q = unpack2x16snorm(u); var n = vec3(q.x, 1. - abs(q.x) - abs(q.y), q.y); if (n.y < 0.) { let f = (1. - abs(q.yx)) * select(vec2(-1.), vec2(1.), q >= vec2(0.)); n.x = f.x; n.z = f.y; } return normalize(n); }
/// The even light of an open place, where nothing was traced.
fn open_light(n: vec3<f32>) -> vec3<f32> {
  let old = mix(g.hor.rgb * .42 + g.sunc.rgb * .10, g.zen.rgb * .35 + g.hor.rgb * .55 + g.sunc.rgb * .03, n.y * .5 + .5); let late = mix(old, vec3(dot(old, vec3(.3, .5, .2))), .45) * vec3(1.03, 1., .96); if (g.m.y > .6) { return late; }
  // by day: blue from above, paler from the side, and from below what the pavement throws back, warm
  let earth = g.sunc.rgb * max(g.sun.y, 0.) * vec3(1., .90, .76); let up = g.zen.rgb * .56 + g.hor.rgb * .56; let side = g.zen.rgb * .22 + g.hor.rgb * .40 + earth * .075; let down = g.hor.rgb * .14 + earth * .13; let raw = select(mix(side, down, -n.y), mix(side, up, n.y), n.y > 0.);
  return mix(mix(raw, vec3(dot(raw, vec3(.3, .5, .2))), select(.06, .42, g.rt.x < .5)) * select(1.22, 1., g.rt.x < .5), late, smoothstep(.04, .5, g.m.y)); }
fn heaven(d: vec3<f32>) -> vec3<f32> { if (d.y < 0.) { return (g.hor.rgb * .30 + g.sunc.rgb * .06) * 1.7; } let c = sky(d, false); let k = smoothstep(.02, .5, g.m.y); return mix(c, vec3(lum(c)), mix(.58, .68, k)) * vec3(1.05, 1., .93) * mix(2.25, 1.95, k); }

// ---------- what a small picture remembers
struct PO { @builtin(position) p: vec4<f32>, @location(0) r: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) @interpolate(flat) mat: u32, @location(4) @interpolate(flat) kind: u32, @location(5) @interpolate(flat) lf: vec4<f32>, @location(6) @interpolate(flat) kin: vec2<f32>, @location(7) l: vec3<f32> };
@vertex fn vs_seen_model(v: IV, i: II) -> PO { let q = place(v, i); var o: PO; o.p = q.p; o.r = q.r; o.n = q.n; o.uv = q.uv; o.mat = q.mat; o.lf = q.lf; o.kin = q.kin; o.l = q.l; o.kind = select(select(2u, 1u, i.phase == 0.), 4u, i.phase < 0.); return o; }
@vertex fn vs_seen_wall(v: WV, i: II) -> PO { var o: PO; o.r = v.pos + (i.at - g.cam.xyz); o.p = g.vp * vec4(o.r, 1.); o.n = v.nm.xyz; o.uv = v.uv; o.mat = 0u; o.kind = select(1u, 9u, (u32(v.col.a * 255. + .5) & 64u) > 0u); return o; }
@fragment fn fs_seen(i: PO) -> @location(0) vec4<u32> {
  if (i.kind == 9u || (i.mat == 26u && dot(i.r, i.r) < 150. * 150. - 5500. * h21(i.p.xy))) { discard; } // railings let the light through
  var n = normalize(i.n); if (dot(n, i.r) > 0.) { n = -n; } var k = i.kind;
  if (i.mat == 10u) { let on = hangs(i.uv, i.l, i.lf, i.kin, .02); if (on < .5 || on < 1.5 && textureSampleLevel(tLeaf, sLeaf, i.uv, 1.).a < .36) { discard; } n = vec3(0., 1., 0.); k = 3u; }
  return vec4(enc(n), bitcast<u32>(length(i.r)), k, 0u);
}

// ---------- rays
struct Ray { t: f32, c: vec3<f32> }; // how far, or below 0 for the sky; the light that comes back
struct Hit { t: f32, body: u32, tri: u32 }; // t below 0: nothing
//HW{
fn closest(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32) -> Hit { var q: ray_query; rayQueryInitialize(&q, tScene, RayDesc(1u, mask, .01, far, o, d)); while (rayQueryProceed(&q)) {} let h = rayQueryGetCommittedIntersection(&q); if (h.kind == 0u) { return Hit(-1., 0u, 0u); } return Hit(h.t, h.instance_custom_index, h.primitive_index); }
fn blocked(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32) -> bool { var q: ray_query; rayQueryInitialize(&q, tScene, RayDesc(5u, mask, .01, far, o, d)); while (rayQueryProceed(&q)) {} return rayQueryGetCommittedIntersection(&q).kind != 0u; }
//}HW
//SW{
const PUTS = 32768u; // MOST * 4 in rays.rs
var<private> later: array<i32, 48>;
/// Down through the boxes, the nearer one first; at a thing, over into its own measure and down through its boxes; and back.
fn walk_boxes(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32, any_: bool) -> Hit {
  var h = Hit(-1., 0u, 0u); var best = far; let safe = select(d, vec3(1e-7), abs(d) < vec3(1e-7)); let inv0 = 1. / safe; var ro = o; var rd = safe; var inv = inv0; var base = 0u; var tris = 0u; var body = 0u; var inside = false; var sp = 0; var bottom = 0; var at = 0;
  for (var turn_ = 0; turn_ < 900; turn_++) {
    var up = false;
    if (at >= 0) {
      let k = base + u32(at) * 4u; var a0: vec4<f32>; var a1: vec4<f32>; var b0: vec4<f32>; var b1: vec4<f32>;
      if (inside) { a0 = mesh[k]; a1 = mesh[k + 1u]; b0 = mesh[k + 2u]; b1 = mesh[k + 3u]; } else { a0 = tops[k]; a1 = tops[k + 1u]; b0 = tops[k + 2u]; b1 = tops[k + 3u]; }
      let p = (a0.xyz - ro) * inv; let q = (a1.xyz - ro) * inv; let u = (b0.xyz - ro) * inv; let v = (b1.xyz - ro) * inv; let pl = min(p, q); let ph = max(p, q); let ul = min(u, v); let uh = max(u, v);
      let an = max(max(pl.x, pl.y), max(pl.z, 0.)); let af = min(min(ph.x, ph.y), min(ph.z, best)); let bn = max(max(ul.x, ul.y), max(ul.z, 0.)); let bf = min(min(uh.x, uh.y), min(uh.z, best));
      let ha = an <= af * 1.0000004; let hb = bn <= bf * 1.0000004; let ca = bitcast<i32>(a0.w); let cb = bitcast<i32>(a1.w);
      if (ha && hb) { let first = an <= bn; at = select(cb, ca, first); if (sp < 48) { later[sp] = select(ca, cb, first); sp += 1; } } else if (ha) { at = ca; } else if (hb) { at = cb; } else { up = true; }
    } else {
      let leaf = u32(~at); let n = leaf & 7u; let first = leaf >> 3u;
      if (!inside) {
        up = true; if (n > 0u) { let k = PUTS + first * 3u; let a = tops[k]; if ((bitcast<u32>(a.w) & mask) != 0u) { let b = tops[k + 1u]; let c = tops[k + 2u]; let q = o - a.xyz; // the ray in the measure of the thing; its length there is the same number
          ro = vec3(b.x * q.x + b.y * q.z, q.y * b.z, b.x * q.z - b.y * q.x); rd = vec3(b.x * d.x + b.y * d.z, d.y * b.z, b.x * d.z - b.y * d.x); rd = select(rd, vec3(1e-7), abs(rd) < vec3(1e-7)); inv = 1. / rd; base = bitcast<u32>(c.x); tris = bitcast<u32>(c.y); body = bitcast<u32>(c.z); inside = true; bottom = sp; at = 0; up = false; } }
      } else {
        for (var i = 0u; i < n; i++) { let k = tris + (first + i) * 2u; let v0 = mesh[k]; let z = mesh[k + 1u]; let zb = bitcast<vec4<u32>>(z); let za = unpack2x16snorm(zb.x); let zc = unpack2x16snorm(zb.y); let e1 = vec3(za, zc.x) * z.w; let e2 = vec3(zc.y, unpack2x16snorm(zb.z)) * z.w; let p = cross(rd, e2); let det = dot(e1, p); if (abs(det) < 1e-12) { continue; } let f = 1. / det; let q = ro - v0.xyz; let u = dot(q, p) * f; if (u < 0. || u > 1.) { continue; } let w = cross(q, e1); let v = dot(rd, w) * f; if (v < 0. || u + v > 1.) { continue; } let t = dot(e2, w) * f; if (t > .01 && t < best) { best = t; h = Hit(t, body, bitcast<u32>(v0.w)); if (any_) { return h; } } }
        up = true;
      }
    }
    if (up) { if (inside && sp == bottom) { inside = false; ro = o; rd = safe; inv = inv0; base = 0u; } if (sp == 0) { break; } sp -= 1; at = later[sp]; }
  }
  return h;
}
fn closest(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32) -> Hit { return walk_boxes(o, d, far, mask, false); }
fn blocked(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32) -> bool { return walk_boxes(o, d, far, mask, true).t > 0.; }
//}SW
//RT{
/// What the place that a ray meets is made of. fine: how sharp a picture is wanted, in metres a metre away.
fn made(r: vec3<f32>, d: vec3<f32>, h: Hit, fine: f32) -> S {
  let b = bodies[h.body]; let at = b.x & 0x7fffffffu; var s: S; let px = h.t * fine;
  if (b.x >> 31u == 1u) { // the front of a house: the same windows and shops as when it is seen
    let f = at + h.tri * 8u; let p = r + g.cam.xyz - vec3(bitcast<f32>(b.y), 0., bitcast<f32>(b.z)); let col = unpack4x8unorm(facts[f + 5u]); var n = unpack4x8snorm(facts[f + 7u]).xyz; if (dot(n, d) > 0.) { n = -n; }
    let fl = u32(col.a * 255. + .5); if ((fl & 15u) >= 9u) { s = below_far(p.y - bitcast<f32>(facts[f]), fl, normalize(n)); } else { s = front_(vec2(bitcast<f32>(facts[f + 1u]) + dot(p.xz, unpack2x16snorm(facts[f + 2u])), p.y - bitcast<f32>(facts[f])), vec2(bitcast<f32>(facts[f + 3u]), bitcast<f32>(facts[f + 4u])), col.rgb * col.rgb, facts[f + 6u], u32(col.a * 255. + .5), r, normalize(n), px); }
  } else {
    let f = at + h.tri * 2u; let col = unpack4x8unorm(facts[f]); let nm = facts[f + 1u]; let mat = nm >> 24u; var n = normalize(turn(unpack4x8snorm(nm).xyz, bitcast<f32>(b.y)) + vec3(0., 1e-4, 0.)); if (dot(n, d) > 0.) { n = -n; }
    var c = col.rgb * col.rgb; let t4 = unpack4x8unorm(b.z); let t = t4.rgb; let code = code_of(t4.a); if (mat == 9u) { c *= t * t; } else if (mat == 10u || mat == 12u) { c *= t * t * 2.; } if ((mat == 10u || mat == 12u) && code > 0u) { c = round_(c, code, leaves(code, .5), r + g.cam.xyz); } bare_ = mat == 0u; s = material(mat, c, col.a, r, n, vec2(px)); s.n = normalize(s.n);
  }
  s.c = clamp(s.c * (1. - s.metal * .5), vec3(0.), vec3(.9)); return s;
}
/// What reaches such a place straight from the sun and the lamps.
fn straight(r: vec3<f32>, n: vec3<f32>, seed: vec4<f32>) -> vec3<f32> { let nl = max(dot(n, g.sun.xyz), 0.); var e = vec3(0.); if (nl > 0.) { e = g.sunc.rgb * nl * shade(r, n, seed); } if (g.m.y > .02) { e += lamps(r, n, .5, vec2(0.)).c * .6; } return e; }
/// Casts one ray and works out what the place it meets looks like, with a guess at the light from all round.
fn meet(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32, fine: f32, seed: vec4<f32>) -> Ray {
  let h = closest(o, d, far, mask); if (h.t < 0.) { return Ray(-1., vec3(0.)); } let r = o + d * h.t; let s = made(r, d, h, fine);
  var c = s.c * (straight(r, s.n, seed) + open_light(s.n) * .55) + s.glow; if (s.gloss > .3) { let m = reflect(d, s.n); c += sky(vec3(m.x, abs(m.y), m.z), false) * .07 * s.gloss; } return Ray(h.t, c);
}
fn cosine(n: vec3<f32>, u: vec2<f32>) -> vec3<f32> { let a = normalize(cross(select(vec3(0., 1., 0.), vec3(1., 0., 0.), abs(n.y) > .9), n)); let b = cross(n, a); let f = u.y * 6.2831853; let w = sqrt(u.x); return a * (cos(f) * w) + b * (sin(f) * w) + n * sqrt(max(1. - u.x, 0.)); }
/// What the last frame gathered at a place, if it saw it: light that has already bounced any number of times. The fourth number is 0 if not.
fn recall(r: vec3<f32>, n: vec3<f32>) -> vec4<f32> {
  let was = r + g.dcam.xyz; let p = g.before * vec4(was, 1.); if (p.w < .05 || g.dhero.w < .5) { return vec4(0.); } let uv = p.xy / p.w * vec2(.5, -.5) + .5; if (any(uv < vec2(0.)) || any(uv >= vec2(1.))) { return vec4(0.); }
  let c = vec2<i32>(uv * vec2<f32>(textureDimensions(tSeenBefore))); let m = textureLoad(tSeenBefore, c, 0); let far = length(was); if (m.y == 0u || abs(bitcast<f32>(m.y) - far) > .06 + far * .02 || dot(dec(m.x), n) < .7) { return vec4(0.); } let e = textureLoad(tGi, c, 0); if (!sound(e.rgb) || e.w < 6.) { return vec4(0.); } return vec4(e.rgb, 1.);
}
/// Follows light backwards, from wall to wall, until it comes from the sky or enough has been gathered.
fn path(o0: vec3<f32>, d0: vec3<f32>, mask0: u32, u: vec2<f32>, seed: vec4<f32>) -> vec3<f32> {
  var o = o0; var d = d0; var mask = mask0; var sum = vec3(0.); var left = vec3(1.); let most = select(select(1, 2, g.rt.x > 1.5), 3, g.rt.x > 2.5);
  for (var k = 0; k < most; k++) {
    let h = closest(o, d, select(240., 120., k > 0), mask); if (h.t < 0.) { sum += left * heaven(d); break; }
    let r = o + d * h.t; let s = made(r, d, h, .01); sum += left * (s.c * straight(r, s.n, seed) + s.glow); left *= s.c;
    let e = recall(r, s.n); if (e.w > 0.) { sum += left * e.rgb; break; } if (k == most - 1) { sum += left * open_light(s.n) * .4; break; }
    d = cosine(s.n, fract(u * (3.1 + f32(k) * 2.3) + seed.z * vec2(.37, .71))); o = r + s.n * .03; mask = 253u;
  }
  return sum;
}
//}RT
//SS{
/// Without rays: walks over the small picture for a few metres. It finds corners and what is under a car, but nothing outside the picture.
fn walk(o: vec3<f32>, d: vec3<f32>, far: f32, j: f32) -> Ray {
  let size = vec2<f32>(textureDimensions(tSeen)); for (var i = 0; i < 9; i++) { let t = far * pow((f32(i) + .4 + j * .6) / 9., 1.8); let r = o + d * t; let p = g.vp * vec4(r, 1.); if (p.w < .05) { break; } let uv = p.xy / p.w * vec2(.5, -.5) + .5; if (any(uv < vec2(0.)) || any(uv >= vec2(1.))) { break; }
    let c = vec2<i32>(uv * size); let w = length(r) - bitcast<f32>(textureLoad(tSeen, c, 0).y); if (w > .02 + t * .04 && w < .5 + t * .4 && textureLoad(tSeen, c, 0).y > 0u) { let e = textureLoad(tGi, c, 0).rgb; let n = dec(textureLoad(tSeen, c, 0).x); return Ray(t, .3 * (min(e, vec3(3.)) * .8 + g.sunc.rgb * max(dot(n, g.sun.xyz), 0.) * shade(r, n, vec4(uv * size, 0., 0.)))); } }
  return Ray(-1., vec3(0.));
}
fn blocked(o: vec3<f32>, d: vec3<f32>, far: f32, mask: u32) -> bool { return walk(o, d, min(far, 3.), .5).t > 0.; }
fn path(o: vec3<f32>, d: vec3<f32>, mask: u32, u: vec2<f32>, seed: vec4<f32>) -> vec3<f32> { let q = walk(o, d, 4., seed.z); if (q.t < 0.) { return heaven(d); } return q.c; }
//}SS
struct Lit { c: vec3<f32>, to: vec3<f32> };
/// The street lamps together, and one of them picked by how much it gives: its shadow stands for all.
fn lamps(r: vec3<f32>, n: vec3<f32>, back: f32, u: vec2<f32>) -> Lit {
  var sum = 0.; var o: Lit; o.to = vec3(0.); var x = u.x; let k = i32(g.n.x);
  for (var i = 0; i < k; i++) { let q = g.lamps[i].xyz - r; let dd = dot(q, q); if (dd > 900.) { continue; } let l = q / sqrt(dd); let w = 1. - dd / 900.; let e = w * w * max(dot(n, l) * (1. - back) + back * .5, 0.) * smoothstep(-.1, .5, l.y) / (dd + 14.); if (e <= 0.) { continue; } sum += e; let p = e / sum; if (x < p) { o.to = q; x = x / p; } else { x = (x - p) / (1. - p); } }
  o.c = select(vec3(1., .62, .3), vec3(.8, .74, .64), abs(g.air.w - 1.) < .5) * g.m.y * 44. * sum; return o;
}

@compute @workgroup_size(8, 8) fn trace(@builtin(global_invocation_id) id: vec3<u32>) {
  let size = vec2<i32>(textureDimensions(tSeen)); let px = vec2<i32>(id.xy); if (any(px >= size)) { return; } let s = textureLoad(tSeen, px, 0); if (s.y == 0u) { textureStore(oGi, px, vec4(0.)); return; }
  let d = bitcast<f32>(s.y); let n = dec(s.x); let uv = (vec2<f32>(px) + .5) / vec2<f32>(size); let r = look(uv) * d; let frame = g.dcam.w; let off = select(.012 + d * .0008, .10, s.z == 2u || s.z == 4u); let o = r + n * off;
//RT{
  if (g.rt.w > .5) { let c = meet(vec3(0.), look(uv), 900., 247u, .002, vec4(0.)); textureStore(oGi, px, vec4(select(c.c, vec3(.1, .2, .4), c.t < 0.), 1.)); return; }
//}RT
  // what earlier frames gathered for the same place
  var was = r + g.dcam.xyz; if (s.z == 4u) { was -= g.dhero.xyz; } let p = g.before * vec4(was, 1.); var old = vec4(0.); var sw = 0.;
  if (p.w > .01 && g.dhero.w > .5) { let q = (p.xy / p.w * vec2(.5, -.5) + .5) * vec2<f32>(size) - .5; let f = fract(q); let i0 = vec2<i32>(floor(q)); let far = length(was);
    for (var i = 0; i < 4; i++) { let e = vec2(i & 1, i >> 1u); let c = i0 + e; if (any(c < vec2(0)) || any(c >= size)) { continue; } let m = textureLoad(tSeenBefore, c, 0); if (m.y == 0u) { continue; } let slant = max(abs(dot(normalize(r), n)), .06); if (abs(bitcast<f32>(m.y) - far) > .02 + far * .012 / slant || dot(dec(m.x), n) < .85 || (m.z == 4u) != (s.z == 4u)) { continue; }
      let w = select(1. - f.x, f.x, e.x == 1) * select(1. - f.y, f.y, e.y == 1); let e4 = textureLoad(tGi, c, 0); if (!sound(e4.rgb)) { continue; } old += e4 * w; sw += w; } }
  var count = 0.; if (sw > .05) { old /= sw; count = old.w; }
  let most = mix(9., g.rt.z, smoothstep(1.5, 4., length(r - vec3(g.rx.w, g.ry.w, g.rz.w)))); // the rider's own shadow must keep up with the rider
//RT{
  if (count > 28. && ((px.x + px.y * 2 + i32(frame)) & REST) != 0) { textureStore(oGi, px, old); return; }
//}RT
  let rays = select(1, i32(g.rt.y), count < 8. || most < 20.); // more where something has just come into view
  let base = vec2(h21(vec2<f32>(px) + .37), h21(vec2<f32>(px.yx) + 71.3)); let up = select(vec3(0., 1., 0.), vec3(1., 0., 0.), abs(n.y) > .9); let a = normalize(cross(up, n)); let b = cross(n, a); var sum = vec3(0.);
  for (var i = 0; i < rays; i++) {
    let k = frame * 3. + f32(i); let u = fract(base + k * vec2(.7548777, .5698403)); let f = u.y * 6.2831853; let w = sqrt(u.x); let dir = a * (cos(f) * w) + b * (sin(f) * w) + n * sqrt(max(1. - u.x, 0.));
    var mask = 255u; if (fract(base.x * 7. + k * .618034) < select(.35, .55, s.z == 3u)) { mask &= 253u; } if (s.z == 4u) { mask &= 247u; } // a third of the light finds its way through a crown
    var c = path(o, dir, mask, u, vec4(vec2<f32>(px) + k, fract(base.y * 13. + k * .618034), 0.)); if (!sound(c)) { c = vec3(0.); } let l = lum(c); sum += c * min(1., 5. / max(l, .001));
  }
  var c = sum / f32(rays);
  if (g.m.y > .02) { let u = fract(base.yx * 3.7 + frame * vec2(.618034, .7548777)); let l = lamps(r, n, select(0., .6, s.z == 3u), u); if (lum(l.c) > .002) { let far = length(l.to); if (!blocked(o, l.to / far, max(far - .9, .05), select(255u, 247u, s.z == 4u) & 253u)) { if (sound(l.c)) { c += min(l.c, vec3(60.)); } } } }
  count = min(count + 1., most); textureStore(oGi, px, vec4(mix(old.rgb, c, min(f32(rays) / (count + f32(rays) - 1.), 1.)), count));
}
/// Smooths along a surface, never across an edge; young places more than old ones.
@compute @workgroup_size(8, 8) fn smooth_(@builtin(global_invocation_id) id: vec3<u32>) {
  let size = vec2<i32>(textureDimensions(tSeen)); let px = vec2<i32>(id.xy); if (any(px >= size)) { return; } let s = textureLoad(tSeen, px, 0); let c0 = textureLoad(tGi, px, 0); if (s.y == 0u || g.rt.w > .5 || (stepping.x == 8 && c0.w > 24.)) { textureStore(oGi, px, c0); return; }
  let d = bitcast<f32>(s.y); let n = dec(s.x); let r = look((vec2<f32>(px) + .5) / vec2<f32>(size)) * d; let l0 = lum(c0.rgb); var sum = c0.rgb * .16; var sw = .16; let k = stepping.x; let soft = (.10 + 1.6 / c0.w) * (l0 + .06) + .015; let flat_ = .015 + d * .006;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { if (x == 0 && y == 0) { continue; } let c = px + vec2(x, y) * k; if (any(c < vec2(0)) || any(c >= size)) { continue; } let m = textureLoad(tSeen, c, 0); if (m.y == 0u || (m.z == 3u) != (s.z == 3u)) { continue; }
    let q = look((vec2<f32>(c) + .5) / vec2<f32>(size)) * bitcast<f32>(m.y); let away = select(abs(dot(q - r, n)) / flat_, abs(bitcast<f32>(m.y) - d) / (.3 + d * .03), s.z == 3u); let e = textureLoad(tGi, c, 0).rgb; if (!sound(e)) { continue; } let w = select(.10, .06, x != 0 && y != 0) * 1.4 * exp(-away - abs(lum(e) - l0) / soft) * pow(max(dot(dec(m.x), n), 0.), 24.); sum += e * w; sw += w; } }
  textureStore(oGi, px, vec4(sum / sw, c0.w));
}

/// The eye opens in a narrow street and closes again in the sun, within a second or so.
@compute @workgroup_size(1) fn adapt() {
  let size = vec2<i32>(textureDimensions(tSeen)); var sum = 0.; var k = 0.; let j = fract(g.dcam.w * vec2(.7548777, .5698403));
  for (var y = 0; y < 5; y++) { for (var x = 0; x < 8; x++) { let uv = (vec2(f32(x), f32(y)) + j) / vec2(8., 5.); let c = vec2<i32>(uv * vec2<f32>(size)); let m = textureLoad(tSeen, c, 0); let d = bitcast<f32>(m.y); if (m.y == 0u || d > 200.) { continue; } let n = dec(m.x); sum += log(lum(textureLoad(tGi, c, 0).rgb + g.sunc.rgb * max(dot(n, g.sun.xyz), 0.) * shade(look(uv) * d, n, vec4(uv * 999., 0., 0.))) + .003); k += 1.; } }
  let open = lum(open_light(vec3(0., 1., 0.))) * mix(1.42, 1.15, g.m.y); let to = select(1., clamp(pow(open / exp(sum / max(k, 1.)), mix(.86, .8, g.m.y)), mix(.92, 1.3, g.m.y), mix(2.9, 2., g.m.y)), k > 6.); let dt = clamp(g.m.x - eye.y, 0., .1);
  if (!(eye.x >= 0. && eye.x < 9.)) { eye.x = 0.; }
  eye = vec4(select(mix(eye.x, to, 1. - exp(-dt * 2.2)), to, eye.x == 0. || g.dhero.w < .5 || g.dcam.w < 90.), g.m.x, 0., 0.);
}

/// Reads the gathered light for one dot of the full picture. The fourth number is 0 where the small picture has nothing to say.
fn gathered(at: vec2<f32>, r: vec3<f32>, n: vec3<f32>, leaf: bool) -> vec4<f32> {
  let size = vec2<i32>(textureDimensions(tSeen)); let q = at / g.size.xy * vec2<f32>(size) - .5; let f = fract(q); let i0 = vec2<i32>(floor(q)); let d = length(r); let flat_ = .012 + d * .004; var sum = vec3(0.); var sw = 0.;
  for (var i = 0; i < 4; i++) { let e = vec2(i & 1, i >> 1u); let c = clamp(i0 + e, vec2(0), size - 1); let m = textureLoad(tSeen, c, 0); if (m.y == 0u) { continue; } let t = bitcast<f32>(m.y); var w = (select(1. - f.x, f.x, e.x == 1) + .02) * (select(1. - f.y, f.y, e.y == 1) + .02);
    if (leaf) { w *= exp(-abs(t - d) / (.4 + d * .03)) * select(.02, 1., m.z == 3u); } else { w *= exp(-abs(dot(look((vec2<f32>(c) + .5) / vec2<f32>(size)) * t - r, n)) / flat_) * pow(max(dot(dec(m.x), n), 0.), 8.); } sum += textureLoad(tGi, c, 0).rgb * w; sw += w; }
  return vec4(sum / max(sw, 1e-5), smoothstep(.0002, .004, sw));
}
/// What a shining surface mirrors.
fn mirror(r: vec3<f32>, n: vec3<f32>, d: vec3<f32>, at: vec4<f32>) -> vec3<f32> {
  let open = sky(vec3(d.x, abs(d.y) + .02, d.z), true) * mix(.45, 1., smoothstep(-.15, .3, d.y));
//RT{
  let q = meet(r + n * (.05 + length(r) * .001), d, 320., 255u, .003 + length(r) * .00004, at); if (q.t > 0.) { return mix(q.c, sky(vec3(d.x, max(d.y, .02), d.z), false), 1. - exp(-(q.t + length(r)) * g.m.z)); }
//}RT
  return open;
}
