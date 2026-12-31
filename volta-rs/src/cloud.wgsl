// ---------- the clouds, as things in the air that a pigeon can fly through, and lightning. storm.rs says how many there are; cloud.rs draws them.
// g.sky: how much of the sky is clouds, how dark the weather is, 1 if clouds are drawn as things in the air, 1 if the lightning comes down to the ground.
// g.bolt: where it strikes, from the camera (to the east, to the south), which one it is, how bright
@group(0) @binding(9) var tCloud: texture_3d<f32>; // billows, and the small billows on them; it goes on on every side
const CLOUD0 = 640.; const CLOUD1 = 1010.;
fn adrift() -> vec2<f32> { return g.m.x * vec2(5.2, 3.0); }
/// How much cloud there is over a spot, 0 to 1.
fn cumuli(p: vec2<f32>) -> f32 {
  let q = p + adrift(); let v = textureSampleLevel(tCloud, sWall, vec3(q.x / 5300., .37, q.y / 5300.), 0.).r * .62 + textureSampleLevel(tCloud, sWall, vec3(q.y / 2100., .71, q.x / 2100.), 0.).r * .38; let c = g.sky.x;
  return max(smoothstep(.80 - c * .62, 1.02 - c * .62, v), smoothstep(.82, 1., c));
}
fn dense(p: vec3<f32>, fine: bool) -> f32 {
  let h = (p.y - CLOUD0) / (CLOUD1 - CLOUD0); if (h <= 0. || h >= 1.) { return 0.; } let c = cumuli(p.xz); if (c <= .01) { return 0.; }
  let w = adrift(); let q = vec3(p.x + w.x, p.y * 1.25, p.z + w.y); let b = textureSampleLevel(tCloud, sWall, q / 1150., 0.).r; let top = mix(.30, 1., c * c * (.55 + .45 * b)); let form = smoothstep(0., .10, h) * (1. - smoothstep(top * .5, top, h));
  let full = smoothstep(.86, 1., g.sky.x); var d = clamp((b * form * mix(1., 1.25, full) - mix(.62, .30, c) * (1. - full * .75)) / .42, 0., 1.); if (d <= 0.) { return 0.; }
  if (fine) { let e = textureSampleLevel(tCloud, sWall, q / 260. + vec3(0., g.m.x * .006, 0.), 0.).g; d = clamp(d - (1. - d) * mix(e, 1. - e, clamp(h * 3., 0., 1.)) * .55, 0., 1.); }
  return d * mix(.55, 1., h);
}
/// How much sun comes through to a spot below them.
fn sun_under(at: vec3<f32>) -> f32 {
  let y = CLOUD0 + 90.; if (at.y > y) { return 1.; } let p = at + g.sun.xyz * ((y - at.y) / max(g.sun.y, .16)); let d = dense(p, false) + dense(p + vec3(g.sun.x * 90., 70., g.sun.z * 90.), false); return mix(1., mix(1., .30, smoothstep(.02, .9, d)), smoothstep(.45, .1, g.m.y));
}
fn lobe(m: f32, k: f32) -> f32 { return (1. - k * k) / pow(1. + k * k - 2. * k * m, 1.5); }
fn ign(p: vec2<f32>) -> f32 { return fract(52.9829189 * fract(dot(p, vec2(.06711056, .00583715)))); }
/// The clouds along a line of sight: their light, and how much they hide.
fn cloudy(d: vec3<f32>, px: vec2<f32>) -> vec4<f32> {
  let y = g.cam.y; var a = 0.; var b = 0.; if (abs(d.y) < .0005) { if (y < CLOUD0 || y > CLOUD1) { return vec4(0.); } b = 9000.; } else { let u = (CLOUD0 - y) / d.y; let v = (CLOUD1 - y) / d.y; a = max(min(u, v), 0.); b = max(u, v); } if (b <= a || a > 17000.) { return vec4(0.); }
  let inside = y > CLOUD0 && y < CLOUD1; let near = a < 1.; let long = min(b - a, select(3600., 6500., near)); let n = select(26, select(40, 60, y > CLOUD0 - 260.), g.size.z > .5); let j = ign(px);
  let mu = dot(d, g.sun.xyz); let phase = mix(lobe(mu, .62), lobe(mu, -.22), .55); let soft = mix(1., phase, .35); let day = 1. - smoothstep(.2, .8, g.m.y);
  let low = g.hor.rgb * .42 + g.zen.rgb * .18 + vec3(.30, .17, .08) * .10 * g.m.y; let high = g.zen.rgb * .55 + g.hor.rgb * .62; let dark = mix(1., .50, smoothstep(.55, 1., g.sky.x)); var t = 1.; var c = vec3(0.); var far = 0.; var hid = 0.; var was = 0.;
  for (var i = 0; i < n; i++) {
    let u = (f32(i) + j) / f32(n); let e = (f32(i) + 1.) / f32(n); let s = a + long * select(u, u * u, near); let now = long * select(e, e * e, near); let ds = now - was; was = now; let p = vec3(g.cam.x, y, g.cam.z) + d * s; let k = dense(p, s < 5200.); if (k <= .003) { continue; }
    var od = 0.; var at = 0.; for (var q = 0; q < 5; q++) { let dl = 16. * pow(2., f32(q)); od += dense(p + g.sun.xyz * (at + dl * .5), q < 2 && s < 2500.) * dl; at += dl; }
    let h = (p.y - CLOUD0) / (CLOUD1 - CLOUD0); let through = exp(-od * .042) * phase + .52 * exp(-od * .011) * soft + .20 * exp(-od * .003); let powder = 1. - .55 * exp(-k * 14.) * (1. - max(mu, 0.));
    var l = g.sunc.rgb * through * powder * .78 + 1.12 * mix(low, high, h) * mix(1., dark, 1. - h) * (.55 + .45 * exp(-od * .004)); let z = p.xz - g.cam.xz - g.bolt.xy; l += vec3(.75, .84, 1.) * g.bolt.w * (5.5 * exp(-dot(z, z) / 1.1e6) + .5 * exp(-dot(z, z) / 1.8e7));
    let o = 1. - exp(-k * .040 * ds); c += t * o * l; far += t * o * s; hid += t * o; t *= 1. - o; if (t < .012) { t = 0.; break; }
  }
  let o = 1. - t; if (o < .004) { return vec4(0.); } c /= max(hid, .001); far /= max(hid, .001); let haze = 1. - exp(-far * (.000075 + .00016 * g.sky.y)); c = mix(c, sky(vec3(d.x, max(d.y, .02), d.z), false), haze); return vec4(c, o * (1. - smoothstep(10000., 17000., a)));
}
fn crook(y: f32, s: f32) -> f32 { return (vnoise(vec2(y / 240., s)) - .5) * 210. + (vnoise(vec2(y / 71., s + 9.)) - .5) * 80. + (vnoise(vec2(y / 19., s + 17.)) - .5) * 24. + (vnoise(vec2(y / 5.5, s + 31.)) - .5) * 7.; }
/// Lightning as a line in the sky.
fn strike(d: vec3<f32>) -> vec3<f32> {
  if (g.bolt.w < .02 || g.sky.w < .5) { return vec3(0.); } let far = length(g.bolt.xy); let to = g.bolt.xy / max(far, 1.); let flat_ = length(d.xz); let m = dot(d.xz, to); if (m <= 0. || flat_ < .02) { return vec3(0.); }
  let y = d.y / flat_ * far + g.cam.y; if (y < 0. || y > CLOUD0 + 40.) { return vec3(0.); } let x = atan2(d.x * to.y - d.z * to.x, m) * far; let s = g.bolt.z; let wide = max(1.1, far * .0011); var k = 0.;
  let q = abs(x - crook(y, s)); k += exp(-q * q / (wide * wide)) + .16 * exp(-q / (wide * 9.)) + .05 * exp(-q / 160.);
  for (var i = 0; i < 4; i++) { let r = h21(vec2(s, f32(i))); let y0 = CLOUD0 * (.35 + .6 * r); let long = 110. + 260. * h21(vec2(f32(i), s + 3.)); let u = (y0 - y) / long; if (u < 0. || u > 1.) { continue; } let side = select(-1., 1., h21(vec2(s + 5., f32(i))) > .5); let bx = crook(y0, s) + side * (y0 - y) * (.5 + r) + crook(y, s + 40. + f32(i)) - crook(y0, s + 40. + f32(i)); let e = abs(x - bx); k += (.42 * exp(-e * e / (wide * wide * .45)) + .05 * exp(-e / (wide * 6.))) * (1. - u); }
  return vec3(.72, .82, 1.) * k * g.bolt.w * exp(-far / 5500.) * mix(9., 5., g.m.y);
}
@fragment fn fs_cloud(i: KO) -> @location(0) vec4<f32> { let q = g.inv * vec4(i.d, .5, 1.); let c = cloudy(normalize(q.xyz / q.w), i.p.xy); return vec4(done(c.rgb * g.m.w) * c.a, c.a); }
struct CO { @builtin(position) p: vec4<f32>, @location(0) d: vec2<f32> };
/// From below, the clouds are behind everything that stands in the city; from among them, before all of it, and only the pigeon is before them.
@vertex fn vs_haze(@builtin(vertex_index) k: u32) -> CO { let c = vec2(f32(k & 1u) * 4. - 1., f32(k >> 1u) * 4. - 1.); return CO(vec4(c, select(0., (g.vp * vec4(0., 0., 0., 1.)).z / 6., g.cam.y > CLOUD0), 1.), c); }
@fragment fn fs_haze(i: CO) -> @location(0) vec4<f32> {
  let uv = vec2(i.d.x * .5 + .5, .5 - i.d.y * .5); let t = 1. / vec2<f32>(textureDimensions(tWord)); var c = vec4(0.); for (var k = 0; k < 9; k++) { let o = vec2(f32(k % 3), f32(k / 3)) - 1.; c += textureSampleLevel(tWord, sWord, uv + t * o * 1.25, 0.) * (.25 - .125 * abs(o.x)) * (.25 - .125 * abs(o.y)) * 4.; } // evens out the grain of fs_cloud
  let q = g.inv * vec4(i.d, .5, 1.); let s = strike(normalize(q.xyz / q.w)); return vec4(c.rgb + done(s * g.m.w), min(c.a + max(s.g, 0.) * .2, 1.));
}

// ---------- water. Waves of many lengths, each with its own way and pace; those too small for a dot of the picture make it rougher instead of making it flicker.
struct Swell { n: vec3<f32>, rough: f32, crest: f32 };
fn swell(p: vec2<f32>, fp: f32, wild: f32, small: f32) -> Swell {
  var o: Swell; var dx = 0.; var dz = 0.; var lost = 0.; let t = g.m.x; let wind = clamp(g.size.w, .3, 1.5); let q = p + vec2(vnoise(p / 13.) - .5, vnoise(p.yx / 11. + 7.) - .5) * 3.2; let calm = smoothstep(.25, .75, vnoise(p / 37. + t * .012) * .6 + vnoise(p / 11. - t * .02) * .4); // slicks, where the wind does not reach
  var len = 31.; var a = 2.1;
  for (var i = 0; i < 15; i++) {
    let f = f32(i); a += 2.399 + f * .37; let w = select(a, 2.6 + 1.25 * sin(f * 2.4), len > 2.5); let d = vec2(sin(w), -cos(w)); let k = 6.2832 / len; var s = .040 + .016 * wind; // out at sea the long ones come from the open water
    if (len > 6.) { s = .055 * wild; } else if (len > 2.2) { s *= mix(.35, 1., wild); } else { s *= mix(.55, 1.15, calm) * (.6 + .5 * wind); } if (len > 1.7) { s *= 1. - small; }
    let keep = exp(-pow(fp / len * 2.6, 2.)); let ph = dot(q, d) * k - sqrt(9.81 * k) * t * .92 + f * 5.1; let u = cos(ph) + .22 * cos(2. * ph + .6); dx += d.x * u * s * keep; dz += d.y * u * s * keep; lost += s * s * .5 * (1. - keep * keep); if (len > 2.) { o.crest += sin(ph) * s * keep; } len *= .705;
  }
  if (g.air.y > .02 && fp < .22) { // rings where drops fall
    for (var j = 0; j < 3; j++) { let g0 = p * (2.3 + f32(j) * .7) + f32(j) * 7.7; let c = floor(g0); let u = t * (1.5 + .3 * f32(j)) + h21(c + 3.) * 9.; let age = fract(u); if (h21(c + floor(u) * 1.7) > g.air.y * .8) { continue; } let v = fract(g0) - .5 - (vec2(h21(c + floor(u)), h21(c.yx + floor(u) + 5.)) - .5) * .5; let r = length(v); let e = (r - age * .38) * 22.; let s = sin(e * 2.) * exp(-e * e) * (1. - age) * .5 * smoothstep(.22, .05, fp); dx += v.x / max(r, .01) * s; dz += v.y / max(r, .01) * s; } }
  o.n = normalize(vec3(-dx, 1., -dz)); o.rough = lost + .0007 + .006 * g.air.y; return o;
}
fn water(r: vec3<f32>, face: vec3<f32>, at: vec4<f32>, w: vec2<f32>) -> vec4<f32> {
  let p = r.xz + g.cam.xz; let d = length(r); let v = -r / max(d, .001); let sea = abs(r.y + g.cam.y + 1.7) < .6; let out = p.x * .78 + p.y * .62; let wild = select(0., .12 + .88 * smoothstep(1750., 2900., out), sea); let fp = max(length(du), length(dv)) * .6 + min(length(du), length(dv)) * .4;
  let s = swell(p, fp, wild, select(1., 0., sea)); let traced = g.rt.x > .5; let sun = g.sunc.rgb * shade(r, face, at) * drift(r); let sd = sqrt(s.rough);
  // seen at a slant only the sides of the waves that face the eye are seen: they show a piece of sky higher than the mirror would
  var n = s.n; let tilt = dot(n, v); if (tilt < .02) { n = normalize(n + v * (.02 - tilt)); } let nv = max(dot(n, v), .001); let lift = sd * 1.1; let q = reflect(-v, n); let up = sqrt(q.y * q.y + lift * lift + .0004); let dir = normalize(vec3(q.x, up, q.z));
  let fr = .02 + .98 * pow(1. - nv, 5. * exp(-2.69 * sd)) / (1. + 22.7 * pow(sd, 1.5)); let sky_ = sky(dir, false); var e = sky_;
  let much = smoothstep(290., 120., d) * f32(g.rt.x > 1.5); if (much > .01) { let m = normalize(mix(vec3(0., 1., 0.), n, .8)); let k = reflect(-v, m); e = mix(e, mirror(r, face, normalize(vec3(k.x, sqrt(k.y * k.y + .0009), k.z)), at), much); }
  let far_city = smoothstep(.16, .02, dir.y) * (1. - much) * f32(sea) * smoothstep(2600., 1500., out) * .30; e = mix(e, g.hor.rgb * .45, far_city);
  // what comes back out of the water: green over the sand of the port, blue further out
  let amb = open_light(vec3(0., 1., 0.)); let deep = mix(vec3(.020, .062, .058), vec3(.006, .040, .062), smoothstep(1700., 3200., out)); let tint = select(vec3(.030, .085, .090), deep, sea); let body = tint * (amb * 1.15 + sun * max(g.sun.y, 0.) * .85) * (1. + 1.6 * clamp(s.crest, -.2, .4) * (.4 + .6 * pow(1. - max(v.y, 0.), 2.)));
  var c = body * (1. - fr) + e * fr;
  let h = normalize(v + g.sun.xyz); let a2 = max(s.rough * 2., .0016); let sl = n.xz / n.y - h.xz / max(h.y, .05); let pd = exp(-dot(sl, sl) / a2) / (3.1416 * a2 * pow(max(h.y, .05), 4.)); c += sun * min((.02 + .98 * pow(1. - max(dot(v, h), 0.), 5.)) * pd / (4. * max(nv, .12)), 14.) * smoothstep(0., .04, g.sun.y);
  if (g.m.y > .02) { let k = i32(g.n.x); for (var i = 0; i < k; i++) { let z = g.lamps[i].xyz - r; let dd = dot(z, z); if (dd > 4900.) { continue; } let l = z / sqrt(dd); let hh = normalize(v + l); let sm = n.xz / n.y - hh.xz / max(hh.y, .05); let b2 = max(a2 * 2., .006); c += vec3(1., .66, .34) * g.m.y * 9. * exp(-dot(sm, sm) / b2) / (3.1416 * b2) * (.03 + .9 * pow(1. - max(dot(v, hh), 0.), 5.)) * (1. - dd / 4900.) / (dd * .3 + 20.); } }
  if (sea) { let f = vnoise(p * 1.9 + g.m.x * .22) * .5 + vnoise(p * 5.3 - g.m.x * .3) * .3 + vnoise(p * 13.) * .2; let cap = smoothstep(.10, .24, s.crest * wild + (g.size.w - .9) * .06) * smoothstep(.42, .72, f) * smoothstep(1.2, .2, fp); c = mix(c, (amb + sun * .9) * .62, cap * .75); }
  if (traced) { c *= select(opened.x, min(opened.x, 1.), abs(g.air.w - 1.) < .5); }
  let fog = 1. - exp(-d * g.m.z * exp(-max(g.cam.y + r.y, 0.) * .0022)); let to = r / max(d, .001); c = mix(c, sky(vec3(to.x, max(to.y, .02), to.z), false), fog); return vec4(done(c * g.m.w), 1.);
}
