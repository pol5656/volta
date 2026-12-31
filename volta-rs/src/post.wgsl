// What a camera adds to the light: a glow round what is too bright, rays of sun between the leaves, and the development of the film. Only at the level "cinema".
struct P { /** where the sun is in the picture, how strong its rays are, how strong the glow */ sun: vec4<f32>, /** its colour; 1 at night and below */ col: vec4<f32>, /** dots of the picture, time, rain */ size: vec4<f32> };
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var a: texture_2d<f32>;
@group(0) @binding(2) var b: texture_2d<f32>;
@group(0) @binding(3) var c: texture_2d<f32>;
@group(0) @binding(4) var s: sampler;
struct O { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs(@builtin(vertex_index) k: u32) -> O { let q = vec2(f32((k << 1u) & 2u), f32(k & 2u)); return O(vec4(q * 2. - 1., 0., 1.), vec2(q.x, 1. - q.y)); }
fn at(uv: vec2<f32>) -> vec3<f32> { return textureSampleLevel(a, s, uv, 0.).rgb; }
/// Only what is brighter than the film can hold; what is just below gives a little.
fn bright(q: vec3<f32>) -> vec3<f32> { let v = min(unpack(q), vec3(24.)); let l = max(v.r, max(v.g, v.b)); let k = clamp(l - .75, 0., 1.); return v * max(k * k * .25, l - 1.25) / max(l, .001); }
@fragment fn first(i: O) -> @location(0) vec4<f32> { let t = 1. / vec2<f32>(textureDimensions(a)); var o = vec3(0.); var w = 0.; for (var k = 0; k < 4; k++) { let v = bright(at(i.uv + t * (vec2(f32(k & 1), f32(k >> 1u)) * 2. - 1.))); let g = 1. / (1. + max(v.r, max(v.g, v.b)) * .25); o += v * g; w += g; } return vec4(o / w, 1.); }
@fragment fn down(i: O) -> @location(0) vec4<f32> { let t = 1. / vec2<f32>(textureDimensions(a)); return vec4(at(i.uv) * .5 + .125 * (at(i.uv + t) + at(i.uv - t) + at(i.uv + vec2(t.x, -t.y)) + at(i.uv + vec2(-t.x, t.y))), 1.); }
@fragment fn up(i: O) -> @location(0) vec4<f32> { let t = 1. / vec2<f32>(textureDimensions(a)); var o = at(i.uv) * 4.; for (var k = -1; k < 2; k += 2) { let q = f32(k); o += 2. * (at(i.uv + t * vec2(q, 0.)) + at(i.uv + t * vec2(0., q))) + at(i.uv + t * vec2(q, q)) + at(i.uv + t * vec2(q, -q)); } return vec4(o / 16. * .85, 1.); }
fn grain(q: vec2<f32>) -> f32 { return fract(52.9829189 * fract(dot(q, vec2(.06711056, .00583715)))); }
/// Whether light comes straight from the sky at a dot (the city writes 1 into the fourth number, the sky 0), counted along the way to the sun.
@fragment fn rays(i: O) -> @location(0) vec4<f32> {
  if (p.sun.z < .002) { return vec4(0.); } let way = (p.sun.xy - i.uv); let wide = vec2(p.size.x / p.size.y, 1.); let far = length(way * wide); let to = way * min(1., .75 / max(far, .001)); var o = 0.; var w = 0.; let j = grain(i.p.xy);
  for (var k = 0; k < 28; k++) { let u = (f32(k) + j) / 28.; let q = i.uv + to * u; if (any(q < vec2(0.)) || any(q > vec2(1.))) { continue; } let left = length((p.sun.xy - q) * wide); let g = 1. - u * .55; o += (1. - textureSampleLevel(a, s, q, 0.).a) * exp(-left * 3.2) * g; w += g; } return vec4(vec3(o / max(w, 1.) * exp(-far * 1.1)), 1.);
}
@fragment fn last(i: O) -> @location(0) vec4<f32> {
  let night = p.col.w; var v = unpack(textureLoad(a, vec2<i32>(i.p.xy), 0).rgb); v += textureSampleLevel(b, s, i.uv, 0.).rgb * p.sun.w;
  if (p.sun.z > .002) { let t = 1. / vec2<f32>(textureDimensions(c)); var r = 0.; for (var k = 0; k < 4; k++) { r += textureSampleLevel(c, s, i.uv + t * (vec2(f32(k & 1), f32(k >> 1u)) - .5) * 1.6, 0.).r; } v += p.col.rgb * r * .25 * p.sun.z; }
  let q = i.uv - .5; v *= 1. - .34 * dot(q, q) * (1. - night * .4); var o = tone(v, night);
  let l = dot(o, vec3(.25, .6, .15)); let day = 1. - night; o *= mix(vec3(1.), mix(vec3(.95, .993, 1.06), vec3(1.025, 1.004, .955), smoothstep(.12, .7, l)), day); o = mix(vec3(l), o, 1. + .13 * day); // cool in the shade and warm in the sun, as the eye has it
  return vec4(clamp(o, vec3(0.), vec3(1.)) + (grain(i.p.xy + p.size.z * 60.) - .5) / 255., 1.);
}
