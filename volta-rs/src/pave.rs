// Where people on foot walk along a street: on the pavement, clear of walls and posts, and round the corners instead of over them.
use crate::world::{Net, Streets};

/// A place on somebody's way: which edge of it, how far along that, and on which side of the street.
#[derive(Clone, Copy, Debug)] pub struct Pace { pub p: [f32; 2], pub k: usize, pub s: f32, pub side: f32 }
const GAP: f32 = 1.25; const FAR: f32 = 26.0;

/// Whether somebody can stand there without touching anything.
pub fn free(st: &Streets, x: f32, z: f32, r: f32) -> bool { let mut o = [x, z]; st.lies(x, z) >= 0 && !st.quick(x, z) && st.entrance(x, z, 0.30).is_none() && st.block(&mut o, r).is_none() }
/// Whether nothing stands between two places near each other.
pub fn clear(st: &Streets, a: [f32; 2], b: [f32; 2], r: f32) -> bool { let n = ((a[0] - b[0]).hypot(a[1] - b[1]) / 0.35).ceil() as i32; (1..n).all(|k| { let t = k as f32 / n as f32; free(st, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, r) }) }

/// The next metres of a way through the streets. s: how far along edge k they are; end: where they leave the last one, for `to`; off: how far from the kerb they like to walk.
#[allow(clippy::too_many_arguments)]
pub fn lane(n: &Net, st: &Streets, path: &[(u32, f32)], k0: usize, s0: f32, end: f32, to: [f32; 2], from: [f32; 2], side0: f32, off: f32) -> Vec<Pace> {
    // beside an edge: the place, and how far from its middle one likes to be there
    let spot = |k: usize, s: f32, c: f32| { let (e, way) = path[k]; let o = n.at(e, s.clamp(0.0, n.len[e as usize])); let (tx, tz) = (o.dx * way, o.dz * way); ([o.x - tz * c, o.z + tx * c], [tx, tz]) };
    let foot = |k: usize| n.rank[path[k].0 as usize] >= 8; let wide = |k: usize| { let half = n.w[path[k].0 as usize] / 2.0; if foot(k) { (off * 0.35).min(half * 0.8) } else { half + off } };
    let road = |p: [f32; 2]| st.surface(p[0], p[1]) == 0; let mut side = side0; let mut prev: Option<f32> = None; let mut out: Vec<Pace> = Vec::new(); let mut gone = 0.0; let mut k = k0; let mut s = s0;
    // from where they really are, not from where they should be
    if let Some((e, way)) = path.get(k0).copied() { let (o, t) = spot(k0, s0, 0.0); let d = ((from[0] - o[0]) * t[0] + (from[1] - o[1]) * t[1]).clamp(-10.0, 10.0); s = (s0 + d * way).clamp(0.0, n.len[e as usize]); if k0 + 1 == path.len() && (end - s) * way < 0.0 { s = end; } }
    while k < path.len() && gone < FAR {
        let (e, way) = path[k]; let len = n.len[e as usize]; let last = k + 1 == path.len(); let stop = if last { end } else if way > 0.0 { len } else { 0.0 };
        // the side with a pavement, and at the end the side of the door
        let was = side; if last { let q = n.at(e, end); let c = ((to[0] - q.x) * -q.dz + (to[1] - q.z) * q.dx) * way; if c.abs() > 1.0 { side = c.signum(); } } else if !foot(k) && (stop - s) * way > 6.0 {
            let bare = |side: f32| { let m = ((stop - s).abs().min(36.0) / 3.0) as i32; let c = wide(k); (1..m).filter(|j| { let s = s + way * 3.0 * *j as f32; ![c, c - 1.2, c + 1.6].iter().any(|c| { let p = spot(k, s, c * side).0; !road(p) && st.lies(p[0], p[1]) > 0 }) }).count() as f32 / (m - 1).max(1) as f32 }; let mine = bare(side); if mine > 0.5 && bare(-side) < mine - 0.4 { side = -side; } }
        if side != was { prev = None; }
        // round a corner: where the two pavements meet
        let base = wide(k) * side; if let Some(q) = out.last().copied().filter(|_| k > k0) { let (pk, pw) = path[q.k]; let a = n.at(pk, if pw > 0.0 { n.len[pk as usize] } else { 0.0 }); let (ta, tb) = ([a.dx * pw, a.dz * pw], spot(k, s, 0.0).1); let turn = ta[0] * tb[1] - ta[1] * tb[0]; if q.k + 1 == k && turn.abs() > 0.35 && side == was {
            let ca = (q.p[0] - a.x) * -ta[1] + (q.p[1] - a.z) * ta[0]; let (pa, pb) = ([a.x - ta[1] * ca, a.z + ta[0] * ca], [a.x - tb[1] * base, a.z + tb[0] * base]); let d = [pb[0] - pa[0], pb[1] - pa[1]]; let u = (d[0] * tb[1] - d[1] * tb[0]) / turn; let v = (d[0] * ta[1] - d[1] * ta[0]) / turn; let x = [pa[0] + ta[0] * u, pa[1] + ta[1] * u];
            if u < 0.0 { while out.last().is_some_and(|q| q.k + 1 == k && (q.p[0] - a.x) * ta[0] + (q.p[1] - a.z) * ta[1] > u - 0.4) { out.pop(); } if v > 0.0 && (stop - s) * way > v + 1.0 { s += way * (v + 0.4); } }
            if u < 14.0 && free(st, x[0], x[1], 0.3) { out.push(Pace { p: x, k, s, side }); } } }
        loop {
            if (stop - s) * way < 0.0 { s = stop; } let (o, t) = spot(k, s, 0.0); let at = |c: f32| [o[0] - t[1] * c, o[1] + t[0] * c]; let ok = |c: f32| { let p = at(c); free(st, p[0], p[1], 0.32) }; let before = prev.unwrap_or_else(|| if out.is_empty() && side == side0 { ((from[0] - o[0]) * -t[1] + (from[1] - o[1]) * t[0]).clamp(base - 12.0, base + 12.0) } else { base });
            let c = if (before - base).abs() < 0.3 && ok(base) && (foot(k) || !road(at(base))) { base } else {
                let half = n.w[e as usize] / 2.0; let mut best = (f32::MAX, base); for j in -((base.abs() + half + 2.5) / 0.4) as i32..=if (before - base) * side > 6.0 { 32 } else { 16 } { let c = base + j as f32 * 0.4 * side; if c.abs() > half + if foot(k) { 2.5 } else { 9.0f32.max(before.abs() - half + 0.5) } { continue; }
                    let p = at(c); let cost = (c - base).abs() * 0.25 + (c - before).abs() * 0.8 + if !foot(k) && road(p) { 3.0 } else { 0.0 }; if cost < best.0 && ok(c) { best = (cost, c); } } best.1 };
            prev = Some(c); out.push(Pace { p: at(c), k, s, side }); if s == stop { break; } s += way * GAP; gone += GAP; if gone >= FAR { break; }
        }
        k += 1; if k < path.len() { s = if path[k].1 > 0.0 { 0.0 } else { n.len[path[k].0 as usize] }; prev = prev.map(|c| if side == was { let w = wide(k) * side; c.clamp(w - 1.6, w + 1.6) } else { c }); }
    }
    // no loops: where the way comes back over itself it is cut short
    let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| { let f = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); f(a, b, c) * f(a, b, d) < 0.0 && f(c, d, a) * f(c, d, b) < 0.0 };
    let mut i = 0; while i + 3 < out.len() { if let Some(j) = (i + 2..out.len() - 1).rev().find(|j| cross(out[i].p, out[i + 1].p, out[*j].p, out[*j + 1].p)) { out.drain(i + 1..=j); } i += 1; }
    // no steps back either, and no sharp little bends
    let mut i = 1; while i + 1 < out.len() { let (a, b, c) = (out[i - 1].p, out[i].p, out[i + 1].p); let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]); if u[0] * v[0] + u[1] * v[1] < -0.17 * u[0].hypot(u[1]) * v[0].hypot(v[1]) && clear(st, a, c, 0.24) { out.remove(i); i = i.saturating_sub(1).max(1); } else { i += 1; } }
    for i in 1..out.len().saturating_sub(1) { let (a, b, c) = (out[i - 1].p, out[i].p, out[i + 1].p); let q = [(a[0] + b[0] * 2.0 + c[0]) / 4.0, (a[1] + b[1] * 2.0 + c[1]) / 4.0]; if free(st, q[0], q[1], 0.32) { out[i].p = q; } }
    // and where something stands between two places, round it
    let mut i = 0; let mut tries = 0; while i < out.len() { let a = if i == 0 { from } else { out[i - 1].p }; if tries < 3 && !clear(st, a, out[i].p, 0.25) { tries += 1; let mut found = false; for j in [i, i + 2, i + 5, i + 8] { let Some(b) = out.get(j).copied() else { continue }; let ok = |x: f32, z: f32| free(st, x, z, if (x - a[0]).hypot(z - a[1]) < 0.45 { 0.14 } else { 0.26 }); if let Some(l) = round(a, b.p, &ok, &|x, z| st.surface(x, z) == 0, false) { if l.first().is_some_and(|q| (q[0] - b.p[0]).hypot(q[1] - b.p[1]) < 0.6) { let m = l.len(); out.splice(i..=j, l.into_iter().rev().map(|p| Pace { p, ..b })); i += m; found = true; break; } } } if found { continue; }
            // a dead end: another way, from where they are now
            for j in [i + 3, i + 8] { let Some(b) = out.get(j).copied() else { continue }; let ok = |x: f32, z: f32| free(st, x, z, if (x - from[0]).hypot(z - from[1]) < 0.45 { 0.14 } else { 0.26 }); if let Some(l) = round(from, b.p, &ok, &|x, z| st.surface(x, z) == 0, true) { if l.first().is_some_and(|q| (q[0] - b.p[0]).hypot(q[1] - b.p[1]) < 0.6) { let m = l.len(); out.splice(0..=j, l.into_iter().rev().map(|p| Pace { p, ..b })); i = m; found = true; break; } } } tries = 3; if found { continue; } } i += 1; }
    out
}
/// The short way on foot between two places near each other, round everything in between, the next corner last. Where the goal itself cannot be reached it leads as near as one gets.
pub fn round(from: [f32; 2], to: [f32; 2], free: &dyn Fn(f32, f32) -> bool, road: &dyn Fn(f32, f32) -> bool, wide: bool) -> Option<Vec<[f32; 2]>> {
    #[allow(non_snake_case)] let N: i32 = if wide { 64 } else { 34 }; let most = if wide { 7000 } else { 2200 }; const C: f32 = 0.36; #[allow(non_snake_case)] let W = (2 * N + 1) as usize; let at = |i: i32, j: i32| [from[0] + i as f32 * C, from[1] + j as f32 * C]; let k = |i: i32, j: i32| ((j + N) as usize) * W + (i + N) as usize; let left = |i: i32, j: i32| { let q = at(i, j); (q[0] - to[0]).hypot(q[1] - to[1]) };
    let mut cost = vec![f32::MAX; W * W]; let mut came = vec![(0i32, 0i32); W * W]; let mut open: Vec<Option<bool>> = vec![None; W * W]; open[k(0, 0)] = Some(true); cost[k(0, 0)] = 0.0; let mut heap = std::collections::BinaryHeap::new(); let key = |f: f32| std::cmp::Reverse((f * 1000.0) as i64); heap.push((key(left(0, 0)), 0i32, 0i32)); let mut best = (left(0, 0) - 1.0, None); let mut n = 0;
    while let Some((_, i, j)) = heap.pop() { let l = left(i, j); if l < best.0 { best = (l, Some((i, j))); } if l < C { break; } n += 1; if n > most { break; } let c = cost[k(i, j)];
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (x, y) = (i + a, j + b); if x.abs() > N || y.abs() > N { continue; } let mut is = |x: i32, y: i32| { let e = k(x, y); if open[e].is_none() { let q = at(x, y); open[e] = Some(free(q[0], q[1])); } open[e] == Some(true) }; if !is(x, y) || a != 0 && b != 0 && !(is(i + a, j) && is(i, j + b)) { continue; } let q = at(x, y); let g = c + (a.abs() + b.abs()) as f32 * 0.7 * C + if a != 0 && b != 0 { 0.0 } else { 0.3 * C } + if road(q[0], q[1]) { 0.8 } else { 0.0 }; if g < cost[k(x, y)] { cost[k(x, y)] = g; came[k(x, y)] = (i, j); heap.push((key(g + left(x, y)), x, y)); } } }
    let (mut i, mut j) = best.1?; let mut out: Vec<[f32; 2]> = Vec::new(); while (i, j) != (0, 0) { out.push(at(i, j)); (i, j) = came[k(i, j)]; }
    // straight on wherever nothing stands between
    let clear = |a: [f32; 2], b: [f32; 2]| { let l = (a[0] - b[0]).hypot(a[1] - b[1]); let n = (l / 0.25).ceil() as i32; (1..n).all(|k| { let t = k as f32 / n as f32; free(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) }) }; let mut l = Vec::new(); let mut k = out.len(); let mut p = from; while k > 0 { let mut m = k - 1; for q in 0..k - 1 { if clear(p, out[q]) { m = q; break; } } l.push(out[m]); p = out[m]; k = m; } l.reverse(); Some(l)
}
