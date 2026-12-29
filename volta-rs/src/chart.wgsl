// The map: ground from a sheet of 4 m squares, houses and streets as shapes laid flat, turned to where the player looks and tilted away like the ground ahead.
struct C { mid: vec4<f32>, turn: vec4<f32>, rect: vec4<f32>, more: vec4<f32>, sheet: vec4<f32> };
// mid: x, z, dots a metre, corner radius. turn: cos, sin, tilt, how low the player stands in the frame. rect: the frame in dots. more: size of the picture, how solid, night. sheet: x, z, metres a dot
@group(0) @binding(0) var<uniform> c: C;
@group(0) @binding(1) var tGround: texture_2d<f32>;
struct O { @builtin(position) p: vec4<f32>, @location(0) w: vec2<f32>, @location(1) col: vec4<f32>, @location(2) @interpolate(flat) s: vec4<f32>, @location(3) l: vec2<f32> };
fn lay(w: vec2<f32>) -> vec4<f32> { let d = w - c.mid.xy; let q = vec2(d.x * c.turn.x + d.y * c.turn.y, -d.x * c.turn.y + d.y * c.turn.x) * c.mid.z; let k = 1. - q.y * c.turn.z / c.rect.w; let at = c.rect.xy + c.rect.zw * vec2(.5, c.turn.w); let ndc = vec2(at.x / c.more.x * 2. - 1., 1. - at.y / c.more.y * 2.); return vec4(ndc * k + vec2(q.x, -q.y * (1. - c.turn.z * .45)) * 2. / c.more.xy, .5 * k, k); }
fn rgb(h: u32) -> vec3<f32> { let v = vec3(f32(h >> 16u & 255u), f32(h >> 8u & 255u), f32(h & 255u)) / 255.; return pow(v, vec3(2.2)); }
fn frame(p: vec2<f32>) -> f32 { let h = c.rect.zw * .5; let d = abs(p - c.rect.xy - h) - h + c.mid.w; let s = length(max(d, vec2(0.))) + min(max(d.x, d.y), 0.) - c.mid.w; return clamp(.5 - s, 0., 1.) * c.more.z; }

@vertex fn vs_ground(@builtin(vertex_index) k: u32) -> O { let e = array<vec2<f32>, 6>(vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., -1.), vec2(1., 1.), vec2(-1., 1.))[k]; let r = length(c.rect.zw) / c.mid.z; var o: O; o.w = c.mid.xy + e * r * (1. + c.turn.z * 1.6); o.p = lay(o.w); if (c.turn.z == 0.) { o.p = vec4(o.p.xy, .5, 1.); } return o; }
fn ground(k: u32) -> vec3<f32> { switch (k) { case 0u: { return rgb(0x6e7378u); } case 1u: { return rgb(0x7b7e80u); } case 2u: { return rgb(0x5c7a4cu); } case 3u: { return rgb(0x8d8468u); } case 4u: { return rgb(0xc9b583u); } case 6u: { return rgb(0x4a7f9cu); } case 7u: { return rgb(0x5f6f55u); } default: { return rgb(0x6a6e70u); } } }
@fragment fn fs_ground(i: O) -> @location(0) vec4<f32> {
  let n = vec2<i32>(textureDimensions(tGround)); let q = (i.w - c.sheet.xy) / c.sheet.z - .5; let b = floor(q); let f = q - b; var k: array<u32, 4>; var w = array<f32, 4>((1. - f.x) * (1. - f.y), f.x * (1. - f.y), (1. - f.x) * f.y, f.x * f.y); var hill = 0.;
  for (var j = 0; j < 4; j++) { let t = textureLoad(tGround, clamp(vec2<i32>(b) + vec2(j & 1, j >> 1), vec2(0), n - 1), 0); k[j] = u32(t.r * 255. + .5); hill += t.g * w[j]; }
  var a = 0u; var wa = -1.; for (var j = 0; j < 4; j++) { var s = 0.; for (var m = 0; m < 4; m++) { if (k[m] == k[j]) { s += w[m]; } } if (s > wa) { wa = s; a = k[j]; } } var e = a; var wb = 0.; for (var j = 0; j < 4; j++) { if (k[j] == a) { continue; } var s = 0.; for (var m = 0; m < 4; m++) { if (k[m] == k[j]) { s += w[m]; } } if (s > wb) { wb = s; e = k[j]; } }
  let soft = clamp((wa - wb) * c.mid.z * 1.6 * .5 + .5, .5, 1.); var g = mix(ground(e), ground(a), soft); if (a != 6u) { g *= .62 + .76 * hill; } return vec4(g * mix(1., .55, c.more.w), frame(i.p.xy));
}

struct B { @location(0) at: vec3<f32>, @location(1) yaw: f32, @location(2) size: vec3<f32>, @location(3) kind: f32 };
@vertex fn vs_house(@builtin(vertex_index) k: u32, b: B) -> O { let e = array<vec2<f32>, 6>(vec2(-.5, -.5), vec2(.5, -.5), vec2(.5, .5), vec2(-.5, -.5), vec2(.5, .5), vec2(-.5, .5))[k] * b.size.xz; let s = sin(b.yaw); let q = cos(b.yaw); var o: O; o.w = b.at.xz + vec2(e.x * q - e.y * s, e.x * s + e.y * q); o.p = lay(o.w); o.l = e; o.s = vec4(b.size.x * .5, b.size.z * .5, b.size.y, 0.); return o; }
@fragment fn fs_house(i: O) -> @location(0) vec4<f32> { let e = min(i.s.x - abs(i.l.x), i.s.y - abs(i.l.y)) * c.mid.z; let show = smoothstep(.10, .24, c.mid.z); let base = mix(rgb(0x92979bu), rgb(0xb4b8bau), clamp(i.s.z / 45., 0., 1.)); let g = mix(base * .72, base, smoothstep(.0, 1.4, e)); return vec4(g * mix(1., .55, c.more.w), frame(i.p.xy) * show); }

struct R { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) wide: f32, @location(3) kind: f32 };
fn least(k: f32) -> f32 { if (k > 90.) { return 5.; } if (k > 50.) { return 1.9; } if (k < 1.) { return 2.6; } if (k < 4.) { return 1.9; } if (k < 6.) { return 1.1; } return .6; }
fn road(k: u32, r: R, rim: f32) -> O {
  let e = array<vec2<f32>, 6>(vec2(0., -1.), vec2(1., -1.), vec2(1., 1.), vec2(0., -1.), vec2(1., 1.), vec2(0., 1.))[k]; let d = r.b - r.a; let l = max(length(d), .001); let u = d / l; let z = c.mid.z; let h = max(r.wide * .5, least(r.kind) * .5 * c.sheet.w / z) + rim * c.sheet.w / z; let g = h + 1.2 / z; let along = mix(-g, l + g, e.x); let w = r.a + u * along + vec2(-u.y, u.x) * e.y * g; var o: O; o.w = w; o.p = lay(w); o.l = vec2(along, e.y * g); o.s = vec4(l, h, r.kind, rim);
  let see = select(select(select(1., smoothstep(.22, .4, z), r.kind > 6. && r.kind < 50.), smoothstep(.075, .15, z), r.kind > 3. && r.kind <= 6.), smoothstep(.02, .04, z), r.kind > 1. && r.kind <= 3.); o.col = vec4(0., 0., 0., select(see, 1., r.kind > 90.)); if (o.col.a < .02) { o.p = vec4(9., 9., 9., 1.); } return o;
}
@vertex fn vs_case(@builtin(vertex_index) k: u32, r: R) -> O { return road(k, r, 1.); }
@vertex fn vs_road(@builtin(vertex_index) k: u32, r: R) -> O { return road(k, r, 0.); }
@fragment fn fs_road(i: O) -> @location(0) vec4<f32> {
  let q = vec2(i.l.x - clamp(i.l.x, 0., i.s.x), i.l.y); let a = clamp((i.s.y - length(q)) * c.mid.z + .5, 0., 1.); let k = i.s.z; if (k > 50. && k < 51.) { if (i.s.w > 0. || i.l.x < 0. || i.l.x > i.s.x) { discard; } let rim = smoothstep(1.6, .6, (i.s.y - abs(i.l.y)) * c.mid.z); return vec4(rgb(0xe8b45au) * mix(1., .62, c.more.w), a * mix(.34, .95, rim) * i.col.a * frame(i.p.xy)); } var g = rgb(0xdfe0dcu); if (k < 1.) { g = rgb(0xe8b45au); } else if (k < 3.5) { g = rgb(0xf3e6b8u); } else if (k > 90.) { g = select(rgb(0x9a4dffu), rgb(0xffd23cu), k > 101.); if (k < 100.5) { g = rgb(0x2f8dffu); } } else if (k > 7.5) { g = rgb(0xb3ab98u); } else if (k > 6.5) { g = rgb(0xc9c6bcu); }
  if (i.s.w > 0.) { g = select(rgb(0x50555au), g * .35, k > 90.); } return vec4(g * select(mix(1., .62, c.more.w), 1., k > 90.), a * i.col.a * frame(i.p.xy));
}
