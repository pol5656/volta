// Boxes in boxes: how a ray finds what it meets without asking every triangle. For cards that have no circuits of their own for it, and
// for systems whose driver does not offer them. Built here, on the processor, and walked in rays.wgsl.
use glam::Vec3;

/// Four numbers of the buffer that the shader reads.
pub type Four = [f32; 4];
/// Two boxes a node: low corner and high corner of each. The fourth numbers of the first two say where each leads: to a node, or below 0 to
/// `!(first << 3 | how many)`.
#[derive(Default, Clone)] pub struct Tree { pub nodes: Vec<Four>, /** the things in the order the leaves name them */ pub order: Vec<u32>, pub lo: Vec3, pub hi: Vec3 }
const BINS: usize = 12;
fn half(lo: Vec3, hi: Vec3) -> f32 { let d = (hi - lo).max(Vec3::ZERO); d.x * d.y + d.y * d.z + d.z * d.x }

/// most: how many things a leaf may hold, up to 7.
pub fn tree(boxes: &[(Vec3, Vec3)], most: usize) -> Tree {
    let mut order: Vec<u32> = (0..boxes.len() as u32).collect(); let mut nodes: Vec<Four> = Vec::with_capacity(boxes.len() * 3); let none = (Vec3::splat(1e30), Vec3::splat(-1e30));
    let whole = |l: &[u32]| l.iter().fold(none, |a, k| (a.0.min(boxes[*k as usize].0), a.1.max(boxes[*k as usize].1))); let (lo, hi) = whole(&order);
    if boxes.is_empty() { return Tree::default(); }
    // what is still to be split: from, to, which node and which of its two sides points at it
    let mut left = vec![(0usize, order.len(), usize::MAX, 0usize, 0usize)];
    let link = |nodes: &mut Vec<Four>, at: usize, side: usize, b: (Vec3, Vec3), to: i32| if at != usize::MAX { let k = at * 4 + side * 2; let (w0, w1) = (nodes[k][3], nodes[k + 1][3]); nodes[k] = [b.0.x, b.0.y, b.0.z, w0]; nodes[k + 1] = [b.1.x, b.1.y, b.1.z, w1]; nodes[at * 4 + side][3] = f32::from_bits(to as u32); };
    while let Some((a, b, at, side, deep)) = left.pop() {
        let me = whole(&order[a..b]); let n = b - a;
        if n <= most && at != usize::MAX { link(&mut nodes, at, side, me, !((a as i32) << 3 | n as i32)); continue; }
        let k = nodes.len() / 4; nodes.extend([[1e30, 1e30, 1e30, f32::from_bits(!0i32 as u32)], [-1e30, -1e30, -1e30, f32::from_bits(!0i32 as u32)], [1e30, 1e30, 1e30, 0.0], [-1e30, -1e30, -1e30, 0.0]]); link(&mut nodes, at, side, me, k as i32);
        if n <= most { link(&mut nodes, k, 0, me, !((a as i32) << 3 | n as i32)); continue; } // so few that one side stays empty
        let mid = |q: u32| (boxes[q as usize].0 + boxes[q as usize].1) * 0.5; let (l, h) = order[a..b].iter().fold(none, |s, q| (s.0.min(mid(*q)), s.1.max(mid(*q)))); let wide = h - l; let mut best = (f32::MAX, 0usize, 0usize);
        if deep < 22 && n > 2 { for x in 0..3 { if wide[x] < 1e-5 { continue; } let mut bin = [(none.0, none.1, 0usize); BINS]; for q in &order[a..b] { let i = (((mid(*q)[x] - l[x]) / wide[x] * BINS as f32) as usize).min(BINS - 1); let (p, r) = boxes[*q as usize]; let e = &mut bin[i]; *e = (e.0.min(p), e.1.max(r), e.2 + 1); }
            let mut right = [0.0f32; BINS]; let mut s = (none.0, none.1, 0usize); for i in (1..BINS).rev() { s = (s.0.min(bin[i].0), s.1.max(bin[i].1), s.2 + bin[i].2); right[i] = half(s.0, s.1) * s.2 as f32; } s = (none.0, none.1, 0);
            for i in 1..BINS { let e = bin[i - 1]; s = (s.0.min(e.0), s.1.max(e.1), s.2 + e.2); if s.2 == 0 || s.2 == n { continue; } let cost = half(s.0, s.1) * s.2 as f32 + right[i]; if cost < best.0 { best = (cost, x, i); } } } }
        let m = if best.0 < f32::MAX { let (_, x, i) = best; let mut m = a; for q in a..b { if (((mid(order[q])[x] - l[x]) / wide[x] * BINS as f32) as usize).min(BINS - 1) < i { order.swap(m, q); m += 1; } } m }
            else { let x = if wide.x >= wide.y && wide.x >= wide.z { 0 } else if wide.y >= wide.z { 1 } else { 2 }; order[a..b].select_nth_unstable_by(n / 2, |p, q| mid(*p)[x].total_cmp(&mid(*q)[x])); a + n / 2 };
        left.push((a, m, k, 0, deep + 1)); left.push((m, b, k, 1, deep + 1));
    }
    Tree { nodes, order, lo, hi }
}
/// A shape: its boxes, then its triangles in two fours each: a corner with the number of the triangle, and two edges as six fractions of the
/// longest stretch in them, which is the last number. That is a millimetre off in a hundred metres.
#[derive(Default, Clone)] pub struct Solid { pub four: Vec<Four>, /** where the triangles begin */ pub tris: u32, pub lo: Vec3, pub hi: Vec3 }
pub fn solid(at: impl Fn(u32) -> [f32; 3], i: &[u32]) -> Solid {
    if i.len() < 3 { return Solid::default(); } let p: Vec<[Vec3; 3]> = i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(at(t[k])))).collect();
    let boxes: Vec<(Vec3, Vec3)> = p.iter().map(|q| (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]))).collect(); let t = tree(&boxes, 4); let mut four = t.nodes; let tris = four.len() as u32;
    for k in &t.order { let q = &p[*k as usize]; let (a, b) = (q[1] - q[0], q[2] - q[0]); let most = a.abs().max_element().max(b.abs().max_element()).max(1e-6); let f = |x: f32, y: f32| { let s = |v: f32| (v / most * 32767.0).round() as i16 as u16 as u32; f32::from_bits(s(x) | s(y) << 16) }; four.extend([[q[0].x, q[0].y, q[0].z, f32::from_bits(*k)], [f(a.x, a.y), f(a.z, b.x), f(b.y, b.z), most]]); } Solid { four, tris, lo: t.lo, hi: t.hi }
}
