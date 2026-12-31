// From light to what a screen can show. Shared by shader.wgsl, for a picture drawn straight to the screen, and by post.wgsl.
/// Straight up to the middle, then a soft shoulder that also lets very bright colours fade to white. For the night and for what lies below.
fn aces(x0: vec3<f32>) -> vec3<f32> { let l = max(x0.r, max(x0.g, x0.b)); let x = mix(x0, vec3(l), smoothstep(.9, 5., l) * .5); let q = pow(max(x, vec3(0.)), vec3(1.14)) * 1.12; let c = 1. - exp(-q * 1.12); let y = dot(c, vec3(.25, .6, .15)); return clamp(mix(vec3(y), c, 1.1), vec3(0.), vec3(1.)); }
/// As film takes a sunny day: deep shadows, and highlights that lose their colour before they burn. The curve is the ACES one, as fitted by Stephen Hill.
fn film(x: vec3<f32>) -> vec3<f32> {
  let v = max(x, vec3(0.)) * 1.38; let a = vec3(dot(v, vec3(.59719, .35458, .04823)), dot(v, vec3(.07600, .90834, .01566)), dot(v, vec3(.02840, .13383, .83777)));
  let b = (a * (a + .0245786) - .000090537) / (a * (.983729 * a + .4329510) + .238081); return clamp(vec3(dot(b, vec3(1.60475, -.53108, -.07367)), dot(b, vec3(-.10208, 1.10813, -.00605)), dot(b, vec3(-.00327, -.07276, 1.07602))), vec3(0.), vec3(1.));
}
/// night: 0 by day, 1 at night and below the street.
fn tone(x: vec3<f32>, night: f32) -> vec3<f32> { if (night > .99) { return aces(x); } return mix(film(x), aces(x), .30 + .70 * max(night, 0.)); }
/// Any amount of light between 0 and 1, so that the four samples of a dot can be averaged at the edge of something bright; and back.
fn pack(c: vec3<f32>) -> vec3<f32> { let v = clamp(c, vec3(0.), vec3(400.)); return v / (1. + max(v.r, max(v.g, v.b))); }
fn unpack(c: vec3<f32>) -> vec3<f32> { return c / max(1. - max(c.r, max(c.g, c.b)), .0024); }
