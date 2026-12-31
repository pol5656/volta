// Who belongs to which part of town and how they are dressed; and the shapes the many are drawn with, bent once when the game starts.
use crate::body::{Doing, Rigs};
use crate::models::Library;
use crate::world::hash;
use glam::Vec3;

/// Ways one body can be dressed, as bake/bake.mjs wrote them: 24 for every day, then 4 of each of the others.
pub const LOOKS: usize = 36;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Style { Plain, School, Posh, Work }
pub fn look(s: Style, r: f32) -> u16 { let n = (r * 3.999) as u16; match s { Style::Plain => (r * 23.99) as u16, Style::School => 24 + n, Style::Posh => 28 + n, Style::Work => 32 + n } }
/// The number of a look among all of them, as the shader reads it from a tint.
pub fn tint(who: usize, look: u16) -> u32 { (who * LOOKS + look as usize + 1) as u32 | 0xffff_0000 }

// ---------- shapes
/// Close: eight steps of the walk, standing, and what people do with their hands and seats. Far: four steps, standing, sitting.
const NEAR: [&str; 10] = ["idle", "sit", "sitphone", "sittalk", "sitcall", "phone", "call", "talk", "folded", "pocket"];
pub const FAR: usize = 8 + NEAR.len();
pub type Forms = [usize; FAR + 6];
/// Somebody in one shape: what is needed to draw it again when they change their clothes. helmet: its colour, and whether it is the closed one.
pub struct Fitting { mesh: usize, who: usize, grain: usize, at: crate::body::Joints, helmet: Option<([f32; 3], bool)> }
impl Fitting {
    fn cut(&self, rigs: &Rigs) -> (Vec<crate::models::V>, Vec<u32>) { let (mut v, mut i) = (Vec::new(), Vec::new()); rigs.skin(self.who, None, &self.at, Vec3::ZERO, self.grain, &mut v, &mut i); if let Some((c, full)) = self.helmet { crate::wardrobe::bare(&mut v, self.at.p[5]); crate::riders::helmet(&self.at, c, full, &mut v, &mut i); } (v, i) }
    pub fn add(name: &str, rigs: &Rigs, lib: &mut Library, who: usize, grain: usize, at: crate::body::Joints, helmet: Option<([f32; 3], bool)>) -> usize { let mut f = Fitting { mesh: 0, who, grain, at, helmet }; let (v, i) = f.cut(rigs); lib.add(name, &v, &i); f.mesh = lib.find(name).unwrap(); let m = f.mesh; lib.people.push(f); m }
}
/// Everybody changes: their shapes are cut anew, a few at a time on each processor, and handed over with the number of the mesh they replace.
pub fn change(rigs: &Rigs, all: &[Fitting], mut put: impl FnMut(usize, &[crate::models::V])) { let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8); for part in all.chunks(n * 24) { let done: Vec<_> = std::thread::scope(|s| part.chunks(24).map(|l| s.spawn(move || l.iter().map(|f| (f.mesh, f.cut(rigs).0)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect()); for (m, v) in done.iter().flatten() { put(*m, v); } } }
pub fn forms(rigs: &Rigs, who: usize, lib: &mut Library) -> Forms {
    let n = rigs.rigs[who].name.clone(); std::array::from_fn(|k| {
        let (d, grain) = if k < 8 { (Doing { v: 1.4, go: 1.0, phase: k as f32 / 8.0, ..Default::default() }, 1) } else if k < FAR { (Doing { t: 3.0, gest: (k > 8).then(|| (NEAR[k - 8], 1.0)), ..Default::default() }, 1) } else if k < FAR + 4 { (Doing { v: 1.4, go: 1.0, phase: (k - FAR) as f32 / 4.0, ..Default::default() }, 2) } else { (Doing { gest: (k == FAR + 5).then_some(("sit", 1.0)), ..Default::default() }, 2) };
        let j = rigs.joints(who, &rigs.pose(who, &d), Vec3::ZERO, 0.0); Fitting::add(&format!("{n}/{k}"), rigs, lib, who, grain, j, None)
    })
}
/// The shape for somebody who walks (how far through a step) or does something.
pub fn form(f: &Forms, walk: Option<f32>, gest: Option<&str>, far: bool) -> usize {
    match (walk, far) { (Some(p), false) => f[(p.rem_euclid(1.0) * 8.0) as usize % 8], (Some(p), true) => f[FAR + (p.rem_euclid(1.0) * 4.0) as usize % 4], (None, false) => f[8 + gest.and_then(|g| NEAR.iter().position(|n| *n == g)).unwrap_or(0)], (None, true) => f[FAR + 4 + gest.is_some_and(|g| g.starts_with("sit")) as usize] }
}

// ---------- the parts of town
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Quarter { Posh, Work, Tour, Raval, Desk, Hip, Sea, Home }
pub fn quarter(hood: &str) -> Quarter {
    use Quarter::*; let h = hood.to_lowercase(); let any = |l: &[&str]| l.iter().any(|k| h.contains(k));
    if any(&["sarrià", "tres torres", "sant gervasi", "bonanova", "pedralbes", "putxet", "vallvidrera", "galvany"]) { Posh }
    else if any(&["raval"]) { Raval } else if any(&["gòtic", "sagrada", "sant pere", "santa caterina", "ribera", "born"]) { Tour } else if any(&["barceloneta", "vila olímpica", "diagonal mar"]) { Sea }
    else if any(&["dreta de l", "les corts", "maternitat", "parc i la llacuna"]) { Desk } else if any(&["gràcia", "poble-sec", "poble sec", "sant antoni", "poblenou"]) { Hip }
    else if any(&["sants", "bordeta", "hostafrancs", "marina", "prosperitat", "verdun", "roquetes", "trinitat", "meridiana", "torre baró", "peguera", "porta", "vilapicina", "turó", "guineueta", "canyelles", "carmel", "teixonera", "besòs", "verneda", "sant andreu", "bon pastor", "baró de viver", "sagrera", "congrés", "navas", "arpa", "guatlla", "horta", "can baró", "guinardó", "clota"]) { Work } else { Home }
}
/// How much likelier than elsewhere somebody is there.
pub fn share(q: Quarter, n: &str) -> f32 {
    use Quarter::*; let l: &[(&str, f32)] = match q {
        Posh => &[("gilet", 5.0), ("trench", 4.5), ("polo", 3.0), ("boss", 3.0), ("suit", 2.2), ("student", 3.4), ("teen", 2.6), ("linen", 1.6), ("dress", 1.8), ("old_woman", 1.8), ("office", 1.2), ("hijab", 0.1), ("builder", 0.3), ("skater", 0.15), ("hoodie", 0.15), ("bomber", 0.4), ("biker", 0.2), ("tourist", 0.15), ("chore", 0.5)],
        Work => &[("builder", 2.6), ("hoodie", 2.6), ("bomber", 2.6), ("chore", 1.8), ("sweeper", 2.0), ("old", 1.8), ("mum", 1.7), ("dad", 1.7), ("shopper", 1.5), ("hijab", 1.4), ("waiter", 1.5), ("suit", 0.15), ("boss", 0.12), ("gilet", 0.08), ("trench", 0.4), ("linen", 0.5), ("tourist", 0.2)],
        Tour => &[("tourist", 4.0), ("waiter", 2.5), ("dress", 1.4), ("teen", 1.2), ("suit", 0.3), ("office", 0.5), ("runner", 0.3)], Raval => &[("skater", 4.0), ("hijab", 3.0), ("hoodie", 2.6), ("student", 1.7), ("biker", 1.6), ("bomber", 1.6), ("suit", 0.25), ("boss", 0.25), ("gilet", 0.1)],
        Desk => &[("suit", 2.6), ("office", 2.3), ("boss", 2.6), ("trench", 2.0), ("gilet", 1.6), ("polo", 1.4), ("tourist", 0.7), ("hoodie", 0.6)], Hip => &[("chore", 2.4), ("biker", 2.2), ("linen", 1.9), ("hoodie", 1.7), ("puffer", 1.6), ("student", 1.5), ("dad", 1.5), ("mum", 1.4), ("waiter", 1.8), ("suit", 0.3), ("tourist", 0.6)],
        Sea => &[("runner", 2.6), ("tourist", 1.8), ("dress", 1.4), ("skater", 1.5), ("suit", 0.3), ("office", 0.4)], Home => &[("old", 1.5), ("mum", 1.5), ("dad", 1.5), ("shopper", 1.3), ("tourist", 0.25)] };
    l.iter().find(|k| n.starts_with(k.0)).map_or(1.0, |k| k.1)
}
const WARM: [&str; 5] = ["bomber", "gilet", "hoodie", "puffer", "trench"];
/// Coats and hoods belong to the cold months, and light things to the others.
pub fn season(n: &str, month: u32) -> f32 { let cold = matches!(month, 11 | 12 | 1 | 2 | 3); if WARM.iter().any(|w| n.starts_with(w)) { if cold { 1.0 } else if matches!(month, 4 | 10) { 0.4 } else { 0.02 } } else if cold && (n.starts_with("dress") || n.starts_with("linen") || n.starts_with("student_f") || n.starts_with("tourist")) { 0.6 } else { 1.0 } }
pub fn style(q: Quarter, n: &str, free: bool, h: f32, r: f32) -> Style {
    let pupil = n.starts_with("student") || n.starts_with("teen"); let own = ["builder", "sweeper", "waiter", "runner", "tourist", "hijab", "skater"].iter().any(|k| n.starts_with(k)); if own { return Style::Plain; }
    match q { Quarter::Posh if pupil => if r < if (7.5..20.5).contains(&h) { if free { 0.6 } else { 0.9 } } else { 0.2 } { Style::School } else { Style::Posh }, Quarter::Posh if r < 0.75 => Style::Posh, Quarter::Work if !pupil && r < 0.5 => Style::Work, Quarter::Desk if r < 0.25 => Style::Posh, _ => Style::Plain }
}
/// Somebody for a room: whoever the place suits. `church`: a Catholic one.
pub fn guest(cast: &[String], seed: i32, church: bool) -> (usize, u16) {
    let w = |n: &str| if ["builder", "sweeper", "runner", "waiter"].iter().any(|k| n.starts_with(k)) || church && ["hijab", "skater", "hoodie"].iter().any(|k| n.starts_with(k)) { 0.0 } else if church && n.starts_with("old") { 3.5 } else { 1.0 }; let mut p = hash(seed, 3) * cast.iter().map(|n| w(n)).sum::<f32>(); let who = cast.iter().position(|n| { p -= w(n); p <= 0.0 && w(n) > 0.0 }).unwrap_or(0); (who, look(Style::Plain, hash(seed, 8)))
}
/// What somebody does who only sits or stands there, for some twenty seconds at a time. company: there is someone to talk to. still: a place where one keeps quiet.
pub fn pastime(seed: i32, sits: bool, company: bool, still: bool, t: f32) -> &'static str {
    let h = hash(seed % 100_003, 21); let q = hash(seed % 100_003, 40 + (t / 21.0 + h * 9.0) as i32); if still { return if sits { "sit" } else if q < 0.6 { "idle" } else { "folded" }; }
    if sits { if company && h < 0.6 { if q < 0.7 { "sittalk" } else { "sit" } } else if h < 0.62 { if q < 0.88 { "sitphone" } else { "sit" } } else if h < 0.70 { "sitcall" } else { "sit" } } else if company && h < 0.6 { if q < 0.6 { "talk" } else { "folded" } } else if h < 0.5 { if q < 0.8 { "phone" } else { "idle" } } else if h < 0.6 { "call" } else if h < 0.72 { "folded" } else if h < 0.85 { "pocket" } else { "idle" }
}
