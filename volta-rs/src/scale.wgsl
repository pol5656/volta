// A large picture out of many small ones. The city is drawn with fewer dots than the screen has, each time shifted by a part of a dot; what earlier pictures saw is moved to
// where it stands now and kept. The way is the one that AMD's FidelityFX Super Resolution 2 and 3 describe (GPUOpen, MIT licence), written anew and much shorter, and it runs on any graphics card.
struct U { /** dots drawn, dots of the screen */ size: vec4<f32>, /** the shift of this picture and of the last, in dots drawn */ jit: vec4<f32>, /** 1 if there is a last picture, how much is sharpened, how near the nearest may be */ how: vec4<f32>, /** from a dot of this picture to where it was in the last */ back: mat4x4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tColour: texture_2d<f32>;
@group(0) @binding(2) var tDepth: texture_depth_2d;
@group(0) @binding(3) var tMoved: texture_2d<f32>;
@group(0) @binding(4) var tKept: texture_2d<f32>;
@group(0) @binding(5) var tDepthWas: texture_depth_2d;
@group(0) @binding(6) var s: sampler;
struct O { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs(@builtin(vertex_index) k: u32) -> O { let q = vec2(f32((k << 1u) & 2u), f32(k & 2u)); return O(vec4(q * 2. - 1., 0., 1.), vec2(q.x, 1. - q.y)); }

/// Where a place of the picture was in the last one; the fourth number says how far away it was.
fn was(uv: vec2<f32>, d: f32) -> vec4<f32> { let q = u.back * vec4(uv * vec2(2., -2.) + vec2(-1., 1.), d, 1.); let w = select(-1., q.w, q.w > 1e-6); return vec4(select(vec2(-9.), q.xy / w * vec2(.5, -.5) + .5, w > 0.), 0., q.w * u.how.z / max(d, 1e-7)); }
/// How what stands still moves over the picture because the camera does. What moves by itself is drawn over this: see `vs_moved` in shader.wgsl.
@fragment fn fs_sweep(i: O) -> @location(0) vec4<f32> { let uv = (i.p.xy - u.jit.xy) / u.size.xy; let q = was(uv, textureLoad(tDepth, vec2<i32>(i.p.xy), 0)); return vec4(q.xy - uv, 0., 1.); }

fn ycc(c: vec3<f32>) -> vec3<f32> { return vec3(dot(c, vec3(.25, .5, .25)), c.r - c.b, c.g - .5 * (c.r + c.b)); }
fn rgb(y: vec3<f32>) -> vec3<f32> { let t = y.x - y.z * .5; let g = y.z + t; let b = t - y.y * .5; return vec3(b + y.y, g, b); }
/// Reads what was kept without blurring it: Catmull and Rom's curve, the corners left out.
fn kept(uv: vec2<f32>) -> vec4<f32> {
  let size = u.size.zw; let p = uv * size; let c = floor(p - .5) + .5; let f = p - c; let w0 = f * (-.5 + f * (1. - .5 * f)); let w1 = 1. + f * f * (-2.5 + 1.5 * f); let w2 = f * (.5 + f * (2. - 1.5 * f)); let w3 = f * f * (-.5 + .5 * f);
  let w12 = w1 + w2; let a = (c - 1.) / size; let m = (c + w2 / w12) / size; let b = (c + 2.) / size;
  var o = textureSampleLevel(tKept, s, m, 0.) * w12.x * w12.y; var w = w12.x * w12.y; o += textureSampleLevel(tKept, s, vec2(m.x, a.y), 0.) * w12.x * w0.y; w += w12.x * w0.y; o += textureSampleLevel(tKept, s, vec2(a.x, m.y), 0.) * w0.x * w12.y; w += w0.x * w12.y;
  o += textureSampleLevel(tKept, s, vec2(b.x, m.y), 0.) * w3.x * w12.y; w += w3.x * w12.y; o += textureSampleLevel(tKept, s, vec2(m.x, b.y), 0.) * w12.x * w3.y; w += w12.x * w3.y; return vec4(max(o.rgb / w, vec3(0.)), textureSampleLevel(tKept, s, uv, 0.).a);
}
@fragment fn fs_grow(i: O) -> @location(0) vec4<f32> {
  let most = vec2<i32>(u.size.xy) - 1; let q = i.uv * u.size.xy + u.jit.xy; let c0 = vec2<i32>(floor(q)); let ratio = u.size.z / u.size.x;
  var sum = vec3(0.); var all = 0.; var m1 = vec3(0.); var m2 = vec3(0.); var near = -1.; var at = c0; var best = 9.; var lo = vec3(9.); var hi = vec3(-9.);
  for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) {
    let t = clamp(c0 + vec2(x, y), vec2(0), most); let c = ycc(sqrt(max(textureLoad(tColour, t, 0).rgb, vec3(0.)))); let off = vec2<f32>(c0 + vec2(x, y)) + .5 - q; let d2 = dot(off, off); let w = exp(-2.3 * d2); sum += c * w; all += w; best = min(best, d2);
    m1 += c; m2 += c * c; lo = min(lo, c); hi = max(hi, c); let d = textureLoad(tDepth, t, 0); if (d > near) { near = d; at = t; } } }
  let now = clamp(sum / all, lo, hi); let gone = textureLoad(tMoved, at, 0).xy; let old_at = i.uv + gone; m1 /= 9.; let wide = sqrt(max(m2 / 9. - m1 * m1, vec3(0.)));
  let trust = .04 + .96 * exp(-1.4 * best * ratio * ratio); var n = 0.; var old = now;
  if (u.how.x > .5 && all(old_at > vec2(0.)) && all(old_at < vec2(1.))) {
    let h = kept(old_at); let y = ycc(h.rgb); n = h.a * 32.; let speed = length(gone * u.size.zw); let box = wide * mix(1.7, 1.1, clamp(speed * .25, 0., 1.)) + .002;
    let d = y - m1; let k = abs(d / box); let over = max(k.x, max(k.y, k.z)); old = select(y, m1 + d / over, over > 1.); n *= 1. - .6 * smoothstep(.04, .30, length(old - y)); n = min(n, mix(14., 7., clamp(speed * .12, 0., 1.)));
    // something stood before it until now: then there is nothing to keep
    if (near > 0.) { let uv = (vec2<f32>(at) + .5 - u.jit.xy) / u.size.xy; let far = was(uv, near).w; let p = (uv + gone) * u.size.xy + u.jit.zw - .5; let b = vec2<i32>(floor(p)); var seen = 1.; for (var e = 0; e < 4; e++) { seen = min(seen, textureLoad(tDepthWas, clamp(b + vec2(e & 1, e >> 1u), vec2(0), most), 0)); } if (u.how.z / max(seen, 1e-7) < far * .92 - .06) { n = 0.; } }
  }
  if (n < .01) { return vec4(rgb(now), trust / 32.); } let o = max(rgb(mix(old, now, trust / (n + trust))), vec3(0.)); return vec4(select(rgb(now), o, all(o < vec3(9.))), (n + trust) / 32.);
}
/// Sharpens as much as the five dots allow without going beyond them (after AMD's RCAS), and gives back light. The fourth number: 1 the city, 0 the sky.
@fragment fn fs_crisp(i: O) -> @location(0) vec4<f32> {
  let p = vec2<i32>(i.p.xy); let most = vec2<i32>(u.size.zw) - 1; let e = textureLoad(tKept, p, 0).rgb; let b = textureLoad(tKept, max(p - vec2(0, 1), vec2(0)), 0).rgb; let d = textureLoad(tKept, max(p - vec2(1, 0), vec2(0)), 0).rgb; let f = textureLoad(tKept, min(p + vec2(1, 0), most), 0).rgb; let h = textureLoad(tKept, min(p + vec2(0, 1), most), 0).rgb;
  let lo = min(min(b, d), min(f, h)); let hi = max(max(b, d), max(f, h)); let down = lo / max(4. * hi, vec3(1e-4)); let up = (1. - hi) / min(4. * lo - 4., vec3(-1e-4)); let l = max(-down, up); let k = clamp(max(l.r, max(l.g, l.b)), -.1875, 0.) * u.how.y; let o = clamp((e + k * (b + d + f + h)) / (1. + 4. * k), vec3(0.), vec3(1.));
  let t = clamp(vec2<i32>(floor(i.uv * u.size.xy + u.jit.xy)), vec2(0), vec2<i32>(u.size.xy) - 1); return vec4(o * o, select(0., 1., textureLoad(tDepth, t, 0) > 0.));
}
/// What an enlarger of somebody else's is given (vendor.rs): the colours as the eye weighs them, the depth, the motion.
struct Given { @location(0) colour: vec4<f32>, @location(1) depth: vec4<f32>, @location(2) moved: vec4<f32> };
@fragment fn fs_give(i: O) -> Given { let p = vec2<i32>(i.p.xy); return Given(vec4(sqrt(clamp(textureLoad(tColour, p, 0).rgb, vec3(0.), vec3(1.))), 1.), vec4(textureLoad(tDepth, p, 0)), textureLoad(tMoved, p, 0)); }
