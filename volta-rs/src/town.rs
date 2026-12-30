// What is seen beyond the window of cells: one box a house and the ground of the whole city, from the files of tools/horizon.py.
// The colours of the ground are averaged from the cells once and kept in assets/cover.bin.
use crate::cell::inside;
use crate::models::{nm, rgba, V};
use crate::pack::{b64, Pack};
use crate::render::BoxI;
use crate::world::{cell_of, hash, Key, Land, CELL, WATER};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct File { j: serde_json::Value, d: Vec<u8> }
impl File {
    fn read(p: &str) -> Result<File, String> { let j: serde_json::Value = serde_json::from_slice(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| e.to_string())?; let mut d = Vec::new(); flate2::read::DeflateDecoder::new(&b64(j["data"].as_str().unwrap_or(""))[..]).read_to_end(&mut d).map_err(|e| e.to_string())?; Ok(File { j, d }) }
    fn b(&self, k: &str) -> &[u8] { let s = &self.j["sections"][k]; let (o, n) = (s[1].as_u64().unwrap_or(0) as usize, s[2].as_u64().unwrap_or(0) as usize); &self.d[o..o + n * if s[0] == "uint16" { 2 } else { 1 }] }
    fn n(&self, k: &str) -> f32 { self.j[k].as_f64().unwrap_or(0.0) as f32 }
    fn list(&self, k: &str) -> Vec<f32> { self.j[k].as_array().into_iter().flatten().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect() }
}
struct Hills { g: Vec<f32>, w: usize, h: usize, x: f32, z: f32, c: f32 }
impl Hills {
    fn read(f: &File, k: &str, b: &[f32], c: f32) -> Hills { let (w, h) = (((b[2] - b[0]) / c).round() as usize + 1, ((b[3] - b[1]) / c).round() as usize + 1); let q = f.b(k); let n = w * h; let mut g = Vec::with_capacity(n); for _ in 0..h { let mut v = 0i32; for _ in 0..w { let i = g.len(); let d = q[i] as i32 | (q[n + i] as i32) << 8; v += d >> 1 ^ -(d & 1); g.push(v as f32 / 4.0 - 20.0); } } Hills { g, w, h, x: b[0], z: b[1], c } }
    fn at(&self, x: f32, z: f32) -> f32 { let u = ((x - self.x) / self.c).clamp(0.0, self.w as f32 - 1.001); let v = ((z - self.z) / self.c).clamp(0.0, self.h as f32 - 1.001); let (i, j) = (u as usize, v as usize); let (s, t, k) = (u - i as f32, v - j as f32, j * self.w + i); (self.g[k] * (1.0 - s) + self.g[k + 1] * s) * (1.0 - t) + (self.g[k + self.w] * (1.0 - s) + self.g[k + self.w + 1] * s) * t }
}
pub struct Far { pub boxes: Vec<BoxI>, pub runs: Vec<(Key, u32, u32)>, pub v: Vec<V>, pub i: Vec<u32>, pub land: Vec<(Option<Key>, u32, u32)> }

pub fn cells_of(dir: &str) -> HashSet<Key> { std::fs::read_dir(format!("{dir}/cells")).into_iter().flatten().flatten().filter_map(|e| { let n = e.file_name().into_string().ok()?; let (a, b) = n.strip_suffix(".json")?.split_once('_')?; Some((a.parse().ok()?, b.parse().ok()?)) }).collect() }

const N: usize = 32; // squares of 16 m along a cell
fn cover(dir: &str, assets: &str, cells: &[Key]) -> HashMap<Key, Vec<[u8; 3]>> {
    let path = format!("{assets}/cover.bin"); let size = 8 + N * N * 3;
    if let Ok(b) = std::fs::read(&path) { if b.len() == cells.len() * size { return b.chunks_exact(size).map(|q| ((i32::from_le_bytes(q[0..4].try_into().unwrap()), i32::from_le_bytes(q[4..8].try_into().unwrap())), q[8..].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())).collect(); } }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(12); let parts: Vec<_> = std::thread::scope(|s| { let h: Vec<_> = (0..threads).map(|t| s.spawn(move || cells.iter().skip(t).step_by(threads).filter_map(|&k| Some((k, one(dir, k)?))).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect() });
    let mut out = Vec::new(); for (k, c) in &parts { out.extend(k.0.to_le_bytes()); out.extend(k.1.to_le_bytes()); out.extend(c.iter().flatten()); } let _ = std::fs::write(path, out); parts.into_iter().collect()
}
/// What lies in each square of 4 m of a cell: 0 road, 1 pavement, 2 grass, 3 gravel, 4 sand, 5 something else.
pub fn kinds(dir: &str, k: Key) -> Option<Vec<u8>> {
    let p = Pack::read(&format!("{dir}/cells/{}_{}.json", k.0, k.1)).ok()?; let (v, ix): (Vec<u16>, Vec<u32>) = (p.get("v"), p.get("i")); let mut g = vec![5u8; M * M]; // 4 m to a dot
    for t in p.head["tiles"].as_array()? { let t: Vec<i64> = t.as_array()?.iter().map(|x| x.as_i64().unwrap_or(0)).collect(); let (ox, oz) = ((t[0] as i32 - k.0 * 2) as f32 * 256.0, (t[1] as i32 - k.1 * 2) as f32 * 256.0);
        for (o, kind) in [(6, 1u8), (10, 2), (14, 3), (22, 4), (2, 0)] { let (vo, io, n) = (t[o] as usize, t[o + 2] as usize, t[o + 3] as usize); for q in ix[io..io + n].chunks_exact(3) { let a = [0, 1, 2].map(|j| { let i = (vo + q[j] as usize) * 2; [((v[i] as f32 - 2000.0) / 100.0 + ox) / 4.0, ((v[i + 1] as f32 - 2000.0) / 100.0 + oz) / 4.0] }); let r = |k: usize| { let s = a.map(|p| p[k]); (s.iter().copied().fold(f32::MAX, f32::min).floor().clamp(0.0, 127.0) as usize, s.iter().copied().fold(f32::MIN, f32::max).ceil().clamp(0.0, 127.0) as usize) }; let ((x0, x1), (z0, z1)) = (r(0), r(1)); for z in z0..=z1 { for x in x0..=x1 { if inside(&a, x as f32 + 0.5, z as f32 + 0.5) { g[z * M + x] = kind; } } } } } }
    Some(g)
}
const M: usize = 128;
fn one(dir: &str, k: Key) -> Option<Vec<[u8; 3]>> {
    let g = kinds(dir, k)?;
    let col = [[0.075f32, 0.075, 0.078], [0.25, 0.235, 0.21], [0.075, 0.105, 0.035], [0.30, 0.25, 0.17], [0.46, 0.38, 0.26], [0.17, 0.14, 0.11]];
    Some((0..N * N).map(|i| { let (x, z) = (i % N * 4, i / N * 4); let mut s = [0.0f32; 3]; for b in 0..4 { for a in 0..4 { let c = col[g[(z + b) * M + x + a] as usize]; for q in 0..3 { s[q] += c[q] / 16.0; } } } s.map(|v| (v.sqrt() * 255.0) as u8) }).collect())
}

pub fn load(dir: &str, assets: &str, l: &Land, woods: &crate::wood::Woods, holes: &[(Vec<[f32; 2]>, [f32; 4])]) -> Result<Far, String> {
    let mut cells: Vec<Key> = cells_of(dir).into_iter().collect(); cells.sort(); let ours: HashSet<Key> = cells.iter().copied().collect();
    let (map, near, far) = std::thread::scope(|s| { let f = |n: &'static str| s.spawn(move || File::read(&format!("{dir}/{n}.json"))); let (a, b, c) = (f("hz-map"), f("hz-near"), f("hz-far")); Ok::<_, String>((a.join().map_err(|_| "hz-map")??, b.join().map_err(|_| "hz-near")??, c.join().map_err(|_| "hz-far")??)) })?;
    let (b, w, steps) = (map.list("box"), map.list("far"), map.list("cells")); let (mid, wide) = (Hills::read(&map, "hill.mid", &b, steps[1]), Hills::read(&map, "hill.far", &w, steps[2]));
    let ground = |x: f32, z: f32| if ours.contains(&(cell_of(x), cell_of(z))) { l.height(x, z) } else { mid.at(x, z) };
    let mut all: Vec<(Key, BoxI)> = Vec::new();
    for f in [&near, &far] { let (t, x, z, a, le, wi, h, ba, k) = (f.b("tile"), f.b("x"), f.b("z"), f.b("a"), f.b("l"), f.b("w"), f.b("h"), f.b("b"), f.b("k")); let n = f.n("n") as usize; let (unit, lu, tile) = (f.n("unit"), f.n("lu"), f.n("tile")); let two = |s: &[u8], i: usize| (s[i] as u32 | (s[n + i] as u32) << 8) as f32; let u = |i: usize| (t[i * 2] as u32 | (t[i * 2 + 1] as u32) << 8) as f32; let mut i = 0;
        for q in 0..t.len() / 6 { let (x0, z0) = (b[0] + u(q * 3) * tile, b[1] + u(q * 3 + 1) * tile); let mut at = 0.0; for _ in 0..u(q * 3 + 2) as usize { at += if unit < 1.0 { two(x, i) } else { x[i] as f32 }; let (px, pz) = (x0 + at * unit, z0 + two(z, i) * unit); let base = ba[i] as f32 * 2.0; let top = if h[i] < 80 { h[i] as f32 / 2.0 } else { 40.0 + (h[i] - 80) as f32 * 1.25 }; let size = [two(le, i) * lu, (top - base).max(2.0), two(wi, i) * lu]; let kind = (k[i] & 15) as f32; let yaw = (a[i] as f32).to_radians(); i += 1;
            if kind > 8.0 || holes.iter().any(|(r, q)| px > q[0] && px < q[2] && pz > q[1] && pz < q[3] && inside(r, px, pz)) { continue; } all.push(((cell_of(px), cell_of(pz)), BoxI { at: [px, ground(px, pz) + base, pz], yaw, size, kind: kind + hash((px * 2.0) as i32, (pz * 2.0) as i32) * 0.99 })); } } }
    // the houses and churches the city's own files leave out
    let more: HashMap<String, serde_json::Value> = std::fs::read(format!("{}/data/extra.json", env!("CARGO_MANIFEST_DIR"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let mut raise = |x: f32, z: f32, d: [f32; 2], long: f32, wide: f32, high: f32| all.push(((cell_of(x), cell_of(z)), BoxI { at: [x, ground(x, z), z], yaw: d[1].atan2(d[0]), size: [long, high, wide], kind: hash((x * 2.0) as i32, (z * 2.0) as i32) * 0.99 }));
    for v in more.values() { let f = |v: &serde_json::Value, k: usize| v[k].as_f64().unwrap_or(0.0) as f32; for q in crate::extra::list(v, "house") { let r = crate::extra::ring(q, 3); if r.len() < 3 { continue; } let edge = (0..r.len()).map(|i| { let (a, b) = (r[i], r[(i + 1) % r.len()]); [b[0] - a[0], b[1] - a[1]] }).max_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]))).unwrap(); let l = edge[0].hypot(edge[1]).max(0.1); let d = [edge[0] / l, edge[1] / l]; let mut b = [f32::MAX, f32::MIN, f32::MAX, f32::MIN]; for p in &r { let (u, w) = (p[0] * d[0] + p[1] * d[1], -p[0] * d[1] + p[1] * d[0]); b = [b[0].min(u), b[1].max(u), b[2].min(w), b[3].max(w)]; } let (u, w) = ((b[0] + b[1]) / 2.0, (b[2] + b[3]) / 2.0); raise(u * d[0] - w * d[1], u * d[1] + w * d[0], d, b[1] - b[0], b[3] - b[2], f(q, 0).max(3.0)); }
        for q in crate::extra::list(v, "church") { raise(f(q, 0), f(q, 1), [f(q, 2), f(q, 3)], f(q, 4) * 2.0, f(q, 5) * 2.0, (f(q, 5) * 1.75).clamp(5.0, 17.0)); } }
    all.sort_by_key(|q| q.0); let mut runs: Vec<(Key, u32, u32)> = Vec::new(); for (i, (k, _)) in all.iter().enumerate() { match runs.last_mut() { Some(r) if r.0 == *k => r.2 = i as u32 + 1, _ => runs.push((*k, i as u32, i as u32 + 1)) } }
    // the ground: a patch a cell, then the land round the city, then the hills to the horizon and the sea
    let paint = cover(dir, assets, &cells); let (mut v, mut ix, mut land) = (Vec::<V>::new(), Vec::<u32>::new(), Vec::new()); let up = |a: f32, b: f32, s: f32| { let l = (a * a + b * b + s * s).sqrt(); [-a / l, s / l, -b / l] };
    for &k in &cells { let (o, i0) = (v.len() as u32, ix.len() as u32); let c = paint.get(&k); for j in 0..=N { for i in 0..=N { let (x, z) = ((k.0 as f32 * CELL) + i as f32 * 16.0, k.1 as f32 * CELL + j as f32 * 16.0); let q = c.map_or([90, 80, 70], |c| c[j.min(N - 1) * N + i.min(N - 1)]); let (t, h) = woods.thick(x, z, 2); let k = (t * 1.5).min(1.0); let g = crate::wood::Woods::shade(1 + (hash(i as i32 + k as i32, j as i32) * 1.99) as usize, 0.25 + 0.6 * hash(i as i32 * 7, j as i32 * 3)); let q: [u8; 3] = std::array::from_fn(|c| { let a = (q[c] as f32 / 255.0).powi(2); ((a + (g[c] * 0.82 - a) * k).sqrt() * 255.0) as u8 }); v.push(V { pos: [x, l.height(x, z) + if t > 0.55 { h * 0.7 } else { 0.0 }, z], nm: nm(l.normal(x, z), 1), col: u32::from_le_bytes([q[0], q[1], q[2], 255]), uv: 0 }); } }
        for j in 0..N as u32 { for i in 0..N as u32 { let a = o + j * (N as u32 + 1) + i; let e = N as u32 + 1; if [a, a + 1, a + e, a + e + 1].iter().all(|q| v[*q as usize].pos[1].abs() < 0.02) { continue; } ix.extend([a, a + e, a + 1, a + 1, a + e, a + e + 1]); } } land.push((Some(k), i0, ix.len() as u32)); }
    let i0 = ix.len() as u32; for (h, inner) in [(&mid, None), (&wide, Some(&b))] { let o = v.len() as u32; for j in 0..h.h { for i in 0..h.w { let (x, z) = (h.x + i as f32 * h.c, h.z + j as f32 * h.c); let g = |a: i32, b: i32| h.g[(j as i32 + b).clamp(0, h.h as i32 - 1) as usize * h.w + (i as i32 + a).clamp(0, h.w as i32 - 1) as usize]; let y = g(0, 0); let n = up(g(1, 0) - g(-1, 0), g(0, 1) - g(0, -1), h.c * 2.0); let steep = (1.0 - n[1]) * 12.0; let wood = ((y - 40.0) / 120.0 + steep).clamp(0.0, 1.0) * (0.75 + 0.25 * hash(i as i32, j as i32)); let c = [0.17 + (0.05 - 0.17) * wood, 0.15 + (0.07 - 0.15) * wood, 0.105 + (0.03 - 0.105) * wood]; v.push(V { pos: [x, y - if inner.is_some() { 12.0 } else { 1.0 }, z], nm: nm(n, 1), col: rgba(c, 1.0), uv: 0 }); } }
        for j in 0..h.h - 1 { for i in 0..h.w - 1 { let k = j * h.w + i; let (x, z) = (h.x + i as f32 * h.c, h.z + j as f32 * h.c); if [k, k + 1, k + h.w, k + h.w + 1].iter().all(|q| h.g[*q] <= 0.02) { continue; } if let Some(b) = inner { if x >= b[0] && x + h.c <= b[2] && z >= b[1] && z + h.c <= b[3] { continue; } } else if [(0.0, 0.0), (h.c, 0.0), (0.0, h.c), (h.c, h.c)].iter().all(|(a, b)| ours.contains(&(cell_of(x + a), cell_of(z + b)))) { continue; } let a = o + k as u32; let e = h.w as u32; ix.extend([a, a + e, a + 1, a + 1, a + e, a + e + 1]); } } }
    let ground_end = ix.len() as u32 - i0; let o = v.len() as u32; for (x, z) in [(-64e3, -64e3), (64e3, -64e3), (64e3, 64e3), (-64e3, 64e3)] { v.push(V { pos: [x, WATER, z], nm: nm([0.0, 1.0, 0.0], 8), col: 0, uv: 0 }); } ix.extend([o, o + 1, o + 2, o, o + 2, o + 3]); land.push((None, i0, ix.len() as u32));
    // cut the open roads out of the far land and, where they lie lower than the sea, out of that
    let (open, wet) = (l.low.holes(f32::MIN, f32::MIN, f32::MAX, f32::MAX), l.low.sunk(WATER + 0.3)); let mut cut = |r: (u32, u32), holes: &[[[f32; 2]; 4]]| { let from = ix.len() as u32; for t in (r.0 as usize..r.1 as usize).step_by(3) { let q = [ix[t], ix[t + 1], ix[t + 2]]; let c = q.map(|k| { let p = v[k as usize].pos; [p[0], p[2]] }); let near: Vec<_> = holes.iter().filter(|h| !crate::cell::apart(&c, *h)).copied().collect(); if near.is_empty() { ix.extend(q); continue; }
        let y = q.map(|k| v[k as usize].pos[1]); let d = (c[1][0] - c[0][0]) * (c[2][1] - c[0][1]) - (c[2][0] - c[0][0]) * (c[1][1] - c[0][1]); for p in crate::cell::pierce(c.to_vec(), &near) { let o = v.len() as u32; for a in &p { let (e, f) = (a[0] - c[0][0], a[1] - c[0][1]); let (s, t) = ((e * (c[2][1] - c[0][1]) - (c[2][0] - c[0][0]) * f) / d, ((c[1][0] - c[0][0]) * f - e * (c[1][1] - c[0][1])) / d); v.push(V { pos: [a[0], y[0] + s * (y[1] - y[0]) + t * (y[2] - y[0]), a[1]], ..v[q[0] as usize] }); } for k in 1..p.len() as u32 - 1 { ix.extend([o, o + k, o + k + 1]); } } } (from, ix.len() as u32) };
    let r = cut((i0, i0 + ground_end), &open); let s = cut((i0 + ground_end, i0 + ground_end + 6), &wet); land.pop(); land.push((None, r.0, s.1));
    Ok(Far { boxes: all.into_iter().map(|q| q.1).collect(), runs, v, i: ix, land })
}
