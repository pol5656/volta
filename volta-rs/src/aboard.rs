// The people below: they come down the stairs of a station, wait beside the doors, let others off, get on, sit down, and later get off and go up to the street. A part of the game (game.rs) of its own.
use super::act::Actor;
use super::me::{mate, Mode};
use super::*;
use crate::folk::{Leg, On};
use crate::transit::{Now, Run, BUS, TRAM};
use crate::under::{spot, Hall, Series, RAISE};
use crate::world::hash;
use std::collections::VecDeque;

/// A place that somebody below is at: on a platform (metres along the hall and to the right of its first rails), in a train (metres behind its front and to the right of its middle), or on the stairs.
#[derive(Clone, Copy, PartialEq, Debug)] enum At { Hall(usize, usize, f32, f32), Train(Run, f32, f32), World(Vec3) }
/// Which of the three.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct At0(u8);
/// What they are about.
#[derive(Clone, Copy, PartialEq, Debug)] enum Aim { Wait(Run, usize), Ride(Run), Out }
/// One corner of a way; `door`: of which train a door must stand open to go on to it.
#[derive(Clone, Copy, Debug)] struct Step { at: At, door: Option<Run> }
/// Where somebody rides: metres behind the front, to the right, which way they look, and whether they sit.
#[derive(Clone, Copy, Debug)] struct Berth { b: f32, x: f32, yaw: f32, sits: bool }
/// Somebody below as they are drawn. They walk from corner to corner and never jump.
pub struct Shown { pub p: Vec3, yaw: f32, phase: f32, age: u32, at: At, aim: Aim, way: VecDeque<Step>, v: f32, berth: Option<Berth>, /** where they wait for their train */ post: Option<At>, /** the door they use */ gate: f32, /** they stand beside a door, before it or behind it */ ready: bool, /** how long somebody has stood in their way */ stuck: f32, /** their train left without them */ lost: bool, /** they are on their last way here */ bye: bool, who: usize, look: u16, she: bool, own: f32, hide: bool }
/// What is remembered about them between one picture and the next.
#[derive(Default)] pub struct Below2 { halls: HashSet<(usize, usize)>, last: f64 }

const NEAR: f32 = 170.0;
fn step(at: At) -> Step { Step { at, door: None } }
/// Metres along a hall and to the right of its first rails.
fn in_hall(tr: &Transit, h: &Hall, p: Vec3, guess: f32) -> (f32, f32) { let (mut s, mut u) = (guess, 0.0); for _ in 0..4 { let o = spot(tr, h, s, 0.0); let (dx, dz) = (p.x - o.x, p.z - o.z); s += dx * o.yaw.sin() - dz * o.yaw.cos(); u = dx * o.yaw.cos() + dz * o.yaw.sin(); } (s, u) }
fn gate_near(s: &Series, b: f32) -> f32 { s.gates().into_iter().min_by(|p, q| (p - b).abs().total_cmp(&(q - b).abs())).unwrap_or(b) }
/// The rim of the platform beside the rails somebody waits for, and which way leads away from it.
fn rim(h: &Hall, j: usize, k: u8) -> (f32, f32) { let g = &h.strips[j]; if g.edge[0] == Some(k) { (g.u[0], 1.0) } else { (g.u[1], -1.0) } }
/// A line along the platform that keeps clear of the rim, the benches and the columns.
fn lane(h: &Hall, j: usize, k: u8, id: u32) -> f32 { let g = &h.strips[j]; let (e, d) = rim(h, j, k); let island = g.edge[0].is_some() && g.edge[1].is_some(); let w = (g.u[1] - g.u[0]) * if island { 0.5 } else { 1.0 }; e + d * (0.75 + hash(id as i32, 21) * (w - 1.55).max(0.1)) }

impl Shown { pub fn rides(&self) -> bool { matches!(self.at, At::Train(..)) } }

impl Game {
    /// Whoever rides in a train that comes near: its passengers get on and off at real stops.
    pub fn crew(&mut self, r: Run) { if !self.crewed.insert((r.r, r.t as i64)) { return; } if self.crewed.len() > 400 { self.crewed.clear(); } let Some(q) = self.tr.state(r, self.clock.t) else { return }; let w = self.week; let n = (26.0 * w.people) as usize + 3; let last = self.tr.pattern(r).stops.len() - 1; if q.i >= last { return; } for _ in 0..n { self.folk.traveller(&self.streets.net, &self.tr, &w, self.clock.t, self.clock.service(), r, q.i, true); } }
    /// Where in a train somebody is.
    pub fn seat(&self, r: Run, id: u32) -> (f32, f32) { match self.shown.get(&id).map(|s| s.at) { Some(At::Train(_, b, x)) => (b, x), _ => { let b = self.berth(r, id, None, &self.shown); (b.b, b.x) } } }
    /// A free place in a train: near a door if one is given, or anywhere. Most want to sit.
    fn berth(&self, r: Run, id: u32, gate: Option<f32>, shown: &HashMap<u32, Shown>) -> Berth {
        let h = |k| hash(id as i32, k); let Some(s) = self.below.stock.of(&self.tr.line(r).id, r) else { return Berth { b: 6.0 + h(1) * 60.0, x: 0.3, yaw: 0.0, sits: false } }; let near = |p: &Shown| p.aim == Aim::Ride(r) || matches!(p.at, At::Train(q, ..) if q == r); let taken: Vec<Berth> = shown.values().filter(|p| near(p)).filter_map(|p| p.berth).collect(); let want = gate.unwrap_or(3.0 + h(1) * (s.length - 6.0));
        if h(3) < 0.72 { let l = s.seats.iter().filter(|q| (q[0] - want).abs() < if gate.is_some() { 6.0 } else { 14.0 } && !taken.iter().any(|t| t.sits && (t.b - q[0]).abs() + (t.x - q[1]).abs() < 0.2)); if let Some(q) = l.min_by(|a, b| { let k = |q: &[f32; 3]| (q[0] - want).abs() + 2.5 * hash(id as i32, (q[0] * 8.0) as i32 + (q[1] * 9.0) as i32); k(a).total_cmp(&k(b)) }) { return Berth { b: q[0], x: q[1], yaw: q[2], sits: true }; } }
        let mut best = (-9.0f32, Berth { b: want, x: 0.0, yaw: 0.0, sits: false }); for k in 0..9 { let b = (want + (h(40 + k) - 0.5) * 5.0).clamp(1.6, s.length - 1.6); let g = gate_near(s, b); let by_door = (g - b).abs() < 0.9; let x = (s.w - if by_door { 0.42 } else { 1.05 }).max(0.2) * if h(50 + k) < 0.5 { -1.0 } else { 1.0 }; if s.seats.iter().any(|q| (q[0] - b).abs() < 0.42 && (q[1] - x).abs() < 0.42) { continue; } let free = taken.iter().map(|t| (t.b - b).hypot(t.x - x)).fold(1.3, f32::min) - k as f32 * 0.02; if free > best.0 { best = (free, Berth { b, x, yaw: if x > 0.0 { -1.571 } else { 1.571 } + (h(60) - 0.5) * 1.4, sits: false }); } } best.1
    }
    /// Where somebody waits for a train: near one of its doors, or a little apart, and not where others stand.
    fn post(&self, st: usize, i: usize, h: &Hall, j: usize, rail: &crate::under::Rail, r: Run, stop: usize, id: u32, shown: &HashMap<u32, Shown>) -> At {
        let g = &h.strips[j]; let (e, d) = rim(h, j, rail.side); let island = g.edge[0].is_some() && g.edge[1].is_some(); let w = (g.u[1] - g.u[0]) * if island { 0.5 } else { 1.0 }; let back = if island { (g.u[0] + g.u[1]) / 2.0 } else { e + d * (g.u[1] - g.u[0] - 0.3) }; let gates: Vec<f32> = self.below.stock.of(&self.tr.line(r).id, r).map_or(Vec::new(), |s| s.gates()); let m = self.tr.pattern(r).at[stop];
        let others: Vec<(f32, f32)> = shown.values().filter_map(|p| match p.post { Some(At::Hall(a, b, s, u)) if a == st && b == i => Some((s, u)), _ => None }).collect(); let mut best = (-9.0f32, (0.0, e + d));
        for k in 0..10 { let h1 = |n: i32| hash(id as i32, 100 + k * 7 + n); let s = if h1(0) < 0.55 && !gates.is_empty() { let o = self.tr.place(r, m, gates[(h1(1) * gates.len() as f32) as usize % gates.len()]); in_hall(&self.tr, h, Vec3::new(o.x, 0.0, o.z), 0.0).0 + (1.0 + h1(2) * 1.2) * if h1(3) < 0.5 { -1.0 } else { 1.0 } } else { (h1(1) * 2.0 - 1.0) * (h.half - 6.0) }.clamp(3.0 - h.half, h.half - 3.0); let u = e + d * (0.85 + h1(4) * (w - 1.6).clamp(0.05, 3.2)); let bench = ((s + h.half - 9.0).rem_euclid(15.0) - 7.5).abs() > 5.9 && (u - back).abs() < 0.75; let free = others.iter().map(|q| (q.0 - s).hypot(q.1 - u)).fold(1.1, f32::min) - k as f32 * 0.02 - if bench { 2.0 } else { 0.0 }; if free > best.0 { best = (free, (s, u)); } }
        At::Hall(st, i, best.1.0, best.1.1)
    }
    /// From the platform to the street: the corner on the platform, and then up the stairs and through the gates. The other way round for whoever arrives.
    fn way_up(&self, st: usize, i: usize, j: usize, h: &Hall, from: f32, id: u32) -> (At, Vec<Vec3>, usize) {
        let blind = || { let g = &h.strips[j]; (At::Hall(st, i, (h.half - 0.35) * if from + (hash(id as i32, 9) - 0.5) * h.half < 0.0 { -1.0 } else { 1.0 }, (g.u[0] + g.u[1]) / 2.0), Vec::new(), 0) };
        let Some(l) = self.sites.at(st) else { return blind() }; let Some((end, u, way, n)) = crate::lobby::out(&l.plan, i, j, id) else { return blind() }; (At::Hall(st, i, end * (h.half - 0.1), u[0] + (u[1] - u[0]) * (0.3 + 0.4 * hash(id as i32, 22))), way, n)
    }
    fn world(&self, at: At, halls: &HashMap<(usize, usize), Hall>) -> Option<(Vec3, f32)> { match at { At::World(p) => Some((p, 0.0)), At::Hall(st, i, s, u) => { let o = spot(&self.tr, halls.get(&(st, i))?, s, u); Some((Vec3::new(o.x, o.y + RAISE, o.z), o.yaw)) } At::Train(r, b, x) => { let q = self.tr.state(r, self.clock.t)?; let o = self.tr.place(r, q.m, b); let f = self.below.stock.of(&self.tr.line(r).id, r).map_or(1.1, |s| s.floor); Some((Vec3::new(o.x + o.yaw.cos() * x, o.y + f, o.z + o.yaw.sin() * x), o.yaw)) } } }
    /// The same place, told in the way of another one.
    fn told(&self, p: Vec3, like: At, halls: &HashMap<(usize, usize), Hall>) -> Option<At> { match like { At::World(_) => Some(At::World(p)), At::Hall(st, i, s, _) => { let (s, u) = in_hall(&self.tr, halls.get(&(st, i))?, p, s); Some(At::Hall(st, i, s, u)) } At::Train(r, mut b, _) => { let q = self.tr.state(r, self.clock.t)?; let mut x = 0.0; for _ in 0..3 { let o = self.tr.place(r, q.m, b); let (dx, dz) = (p.x - o.x, p.z - o.z); b -= dx * o.yaw.sin() - dz * o.yaw.cos(); x = dx * o.yaw.cos() + dz * o.yaw.sin(); } Some(At::Train(r, b, x)) } } }
    /// On which side of a train the platform of one of its stops lies.
    fn open_side(&mut self, r: Run, i: usize) -> f32 { if self.tr.line(r).kind == TRAM { return self.tram_side(r, i); } let p = self.tr.pattern(r); let (t, s) = (self.tr.track_of(p), p.stops[i]); self.below.beside(&self.tr, t, s).map_or(1.0, |b| b.3) }

    /// Moves the people of the platforms and the trains near by, and draws them.
    pub fn draw_below(&mut self, view: &View, crowd: &mut Crowd, eye: Vec3) {
        self.beat += 1; let beat = self.beat; let now = self.clock.t; let past = now - self.below2.last; self.below2.last = now; let jump = !(0.0..4.0).contains(&past); let deep = self.deep.is_some() || self.open_track.is_some(); let track = self.deep.as_ref().and_then(|d| d.first()).copied().or(self.open_track);
        let mut near: Vec<(Run, Now)> = Vec::new(); for r in self.tr.live.clone() { let l = self.tr.line(r); if l.kind == BUS || !deep && l.kind != TRAM { continue; } let Some(q) = self.tr.state(r, now) else { continue }; let o = self.tr.place(r, q.m, 30.0); if (o.x - eye.x).hypot(o.z - eye.z) < NEAR && (o.y - eye.y).abs() < 9.0 { near.push((r, q)); } } for (r, _) in &near { self.crew(*r); }
        let mut halls: HashMap<(usize, usize), Hall> = HashMap::new(); let mut here: HashMap<(usize, u32), (usize, usize, usize)> = HashMap::new();
        if let Some((t, m)) = track { let stops: Vec<(u32, f32)> = self.tr.tracks[t].stops.iter().filter(|s| (s.1 - 45.0 - m).abs() < NEAR).copied().collect(); for (s, _) in stops { if let Some((st, i, _, _)) = self.below.beside(&self.tr, t, s) { let h = self.below.halls(&self.tr, st)[i].clone(); for r in &h.rails { if let Some(j) = h.strips.iter().position(|q| q.edge.contains(&Some(r.side))) { here.insert((r.track, r.stop), (st, i, j)); } } halls.insert((st, i), h); } } }
        // a platform that comes into reach is full already; from then on people come down the stairs
        let new: HashSet<(usize, usize)> = halls.keys().filter(|k| !self.below2.halls.contains(k)).copied().collect(); for (st, i) in &new { self.hall_people(*st, *i); self.sites.doors(*st); } self.below2.halls = halls.keys().copied().collect(); let fresh = std::mem::take(&mut self.fresh_hall) || jump;
        self.newcomer -= past.clamp(0.0, 1.0) as f32; if self.newcomer < 0.0 && !here.is_empty() { self.newcomer = 5.0 / self.week.people.max(0.1); let mut keys: Vec<(usize, u32)> = here.keys().copied().collect(); keys.sort(); let k = keys[beat as usize % keys.len()]; if self.folk.all.iter().filter(|p| matches!(p.on, On::Platform(..))).count() < 70 { self.commuter(k.0, k.1); } }

        // what everybody is about
        let mut shown = std::mem::take(&mut self.shown); if jump { shown.clear(); }
        struct Who { id: u32, on: On, who: usize, look: u16, she: bool, phase: f32, off: Option<(Run, usize)> } let l: Vec<Who> = self.folk.all.iter().filter(|p| shown.contains_key(&p.id) || matches!(p.on, On::Platform(..) | On::Aboard(_))).map(|p| Who { id: p.id, on: p.on, who: p.who, look: p.look, she: p.she, phase: p.phase, off: match p.legs.front() { Some(Leg::Ride(r, _, j)) => Some((*r, *j)), _ => None } }).collect(); let mut known = HashSet::new();
        for p in l { known.insert(p.id); let aim = match p.on { On::Platform(r, i) => Aim::Wait(r, i), On::Aboard(r) => Aim::Ride(r), _ => Aim::Out };
            if !shown.contains_key(&p.id) { let make = |at: At, yaw: f32| Shown { p: Vec3::ZERO, yaw, phase: p.phase, age: beat, at, aim, way: VecDeque::new(), v: 0.0, berth: None, post: None, gate: 0.0, ready: false, stuck: 0.0, lost: false, bye: false, who: p.who, look: p.look, she: p.she, own: 1.18 + 0.34 * hash(p.id as i32, 23), hide: false };
                match aim { Aim::Wait(r, i) => { let q = self.tr.pattern(r); let (t, s) = (self.tr.track_of(q), q.stops[i]); let Some(&(st, a, j)) = here.get(&(t, s)) else { continue }; let h = &halls[&(st, a)]; let Some(rail) = h.rails.iter().find(|r| r.track == t && r.stop == s) else { continue }; let post = self.post(st, a, h, j, rail, r, i, p.id, &shown); let At::Hall(_, _, s0, _) = post else { continue }; let d = rim(h, j, rail.side).1; let face = spot(&self.tr, h, s0, 0.0).yaw - 1.571 * d + (hash(p.id as i32, 24) - 0.5) * 1.2;
                        let mut n = make(post, face); n.post = Some(post); if !fresh && !new.contains(&(st, a)) { let (door, way, up) = self.way_up(st, a, j, h, s0, p.id); let At::Hall(_, _, s1, _) = door else { continue }; let u = lane(h, j, rail.side, p.id); n.way.push_back(step(post)); n.way.push_front(step(At::Hall(st, a, s1 - 1.8 * s1.signum(), u))); n.way.push_front(step(door)); n.at = door;
                            // they come from where nobody sees them begin
                            for (k, c) in way.iter().enumerate() { n.at = At::World(*c); if k >= up && c.distance(eye) > 14.0 { break; } n.way.push_front(step(At::World(*c))); } if let Some((q, _)) = self.world(n.at, &halls) { n.p = q; } } shown.insert(p.id, n); }
                    Aim::Ride(r) => { let Some((_, q)) = near.iter().find(|n| n.0 == r).copied() else { continue }; let b = self.berth(r, p.id, None, &shown); let mut n = make(At::Train(r, b.b, b.x), 0.0); n.berth = Some(b); if q.stands && !fresh && self.tr.line(r).kind == TRAM { if let Some(g) = self.below.stock.of(&self.tr.line(r).id, r).map(|s| (gate_near(s, b.b), s.w)) { let side = self.tram_side(r, q.i); n.at = At::Train(r, g.0, side * (g.1 - 0.35)); n.way.extend([step(At::Train(r, g.0, 0.0)), step(At::Train(r, b.b, 0.0)), step(At::Train(r, b.b, b.x))]); } } if let Some((_, y)) = self.world(n.at, &halls) { n.yaw = y + b.yaw; } shown.insert(p.id, n); } Aim::Out => continue } }
            let s = shown.get_mut(&p.id).unwrap(); if s.aim != aim && !s.lost { // another train than they thought, or a new part of their way
                if !matches!((s.aim, aim), (Aim::Wait(..), Aim::Wait(..))) { s.ready = false; if s.rides() || aim == Aim::Out { s.way.clear(); } } s.aim = aim; }
            // before their stop they get up and go to the door
            if let (Aim::Ride(r), Some((q, j)), false) = (s.aim, p.off, s.ready) { if q == r && s.way.is_empty() && s.rides() && self.tr.arrival(r, j) - now < 13.0 && self.tr.state(r, now).is_some_and(|n| n.i + 1 == j) { let side = self.open_side(r, j); let id = p.id; if let (Some(t), At::Train(_, b, _)) = (self.below.stock.of(&self.tr.line(r).id, r), s.at) { let g = gate_near(t, b); s.gate = g; s.ready = true; let k = hash(id as i32, 25) - 0.5; s.way.extend([step(At::Train(r, b, 0.0)), step(At::Train(r, g + k * 0.9, side * (t.w - 0.55 - 0.7 * hash(id as i32, 26))))]); s.berth = None; } } }
        }
        shown.retain(|id, s| { if !known.contains(id) { s.aim = Aim::Out; } match s.at { At::Train(r, ..) => near.iter().any(|n| n.0 == r), At::Hall(st, i, ..) => halls.contains_key(&(st, i)), At::World(p) => p.distance(eye) < 110.0 } });

        // move, a tenth of a second at a time
        let mut left = if jump { 0.0 } else { past as f32 }; let me = (self.mode == Mode::Foot).then_some(Vec3::new(self.me.x, 0.0, self.me.z)); let mut gone = Vec::new();
        loop { let dt = left.min(0.1); left -= dt;
            let mut ids: Vec<u32> = shown.keys().copied().collect(); ids.sort(); let mut out: HashMap<(u32, i64, i32), usize> = HashMap::new(); for s in shown.values() { if let At::Train(r, ..) = s.at { if s.aim == Aim::Out || s.ready { *out.entry((r.r, r.t as i64, (s.gate * 4.0) as i32)).or_default() += 1; } } }
            let bodies: Vec<(u32, Vec3, bool)> = ids.iter().map(|id| { let s = &shown[id]; (*id, s.p, s.way.is_empty()) }).collect();
            for id in &ids { if gone.contains(id) { continue; } let mut s = shown.remove(id).unwrap(); if !self.think(*id, &mut s, &shown, &halls, &out, now) { gone.push(*id); continue; } self.walk_on(*id, &mut s, &bodies, &halls, me, dt); s.age = beat; shown.insert(*id, s); }
            if left <= 1e-4 { break; } }

        let mut cast = Vec::new(); for (id, s) in &shown { if s.hide { continue; } let still = s.v < 0.12; let sits = still && s.way.is_empty() && s.aim != Aim::Out && s.rides() && s.berth.is_some_and(|b| b.sits); cast.push(Actor { key: *id, who: s.who, look: s.look, at: s.p, yaw: s.yaw, v: if still { 0.0 } else { s.v }, phase: s.phase, gest: if sits { Some("sit") } else { still.then_some("idle") }, she: s.she }); } cast.sort_by_key(|a| a.key); self.shown = shown;
        // two who stand or sit side by side may know each other
        let t = self.time as f32; let with: Vec<bool> = cast.iter().map(|a| a.gest.is_some() && mate(&cast, a).is_some()).collect(); for (a, w) in cast.iter_mut().zip(with) { if let Some(g) = a.gest { a.gest = Some(crate::dress::pastime(a.key as i32, g == "sit", w, false, t)); } }
        self.people_in(view, crowd, eye, cast, 130.0);
    }

    /// For a look at how people below behave: who turned up or went away near by, who jumped, and who stands where nobody can. Counted since the last call.
    pub fn watch_below(&mut self, old: &mut HashMap<u32, (Vec3, Vec3, At0, bool)>, tally: &mut std::collections::BTreeMap<&'static str, usize>) {
        let eye = self.cam.pos; let mut new = HashMap::new(); let mut l: Vec<(u32, Vec3, At, bool, usize)> = self.shown.iter().map(|(k, s)| (*k, s.p, s.at, s.hide, s.way.len())).collect(); l.sort_by_key(|q| q.0); let mut add = |k: &'static str, say: String| { let n = tally.entry(k).or_default(); *n += 1; if *n <= 4 { println!("  {k}: {say}"); } };
        for (id, p, at, hide, n) in &l { let own = match *at { At::Hall(_, _, s, u) => Vec3::new(s, 0.0, u), At::Train(_, b, x) => Vec3::new(b, 1.0, x), At::World(p) => p }; let kind = At0(match at { At::Hall(..) => 0, At::Train(..) => 1, At::World(_) => 2 }); let d = p.distance(eye);
            if let Some(o) = old.get(id) { match (o.2.0, kind.0) { (0, 1) => add("got on", format!("{id}")), (1, 0) => add("got off", format!("{id}")), (2, 0) => add("came down", format!("{id}")), (0, 2) => add("went up", format!("{id}")), _ => {} } }
            match old.get(id) { None if !hide && !old.is_empty() && d < 25.0 && (p.y - eye.y).abs() < 2.6 => add("turned up", format!("{id} {at:?} at {d:.0} m")), Some(o) if o.2 == kind && !hide && !o.3 && (own - o.1).length() > 1.4 => add("jumped", format!("{id} {at:?} by {:.1}", (own - o.1).length())), _ => {} }
            match *at { At::Hall(st, i, s, u) => { let h = self.below.halls(&self.tr, st)[i].clone(); if !h.strips.iter().any(|g| (g.u[0] - 0.3..g.u[1] + 0.3).contains(&u)) || s.abs() > h.half + 0.5 { add("off the platform", format!("{id} {at:?} {n}")); } } At::Train(r, b, x) => { if let Some(s) = self.below.stock.of(&self.tr.line(r).id, r) { if x.abs() > s.w - 0.15 && !s.gates().iter().any(|g| (g - b).abs() < 0.7) { add("through the side", format!("{id} {at:?} {n}")); } } } _ => {} }
            if let Some(q) = l.iter().find(|q| q.0 > *id && q.1.distance(*p) < 0.28) { add("inside each other", format!("{id} {} {at:?} {:?}", q.0, q.2)); } new.insert(*id, (*p, own, kind, *hide)); }
        for (id, o) in old.iter() { if !new.contains_key(id) && !o.3 && o.0.distance(eye) < 25.0 && (o.0.y - eye.y).abs() < 2.6 { add("went away", format!("{id} {:?} at {:.0} m", o.2, o.0.distance(eye))); } } *tally.entry("seen").or_default() += l.len(); *old = new;
    }

    /// Decides where somebody goes next. False: they have left.
    fn think(&mut self, id: u32, s: &mut Shown, shown: &HashMap<u32, Shown>, halls: &HashMap<(usize, usize), Hall>, out: &HashMap<(u32, i64, i32), usize>, now: f64) -> bool {
        if !s.way.is_empty() { // whoever comes to a door that has closed stays on their side of it
            if let Some(r) = s.way.front().filter(|q| std::mem::discriminant(&q.at) != std::mem::discriminant(&s.at)).and_then(|q| q.door) { if self.tr.state(r, now).is_none_or(|q| q.open < 0.5) { s.way.clear(); s.ready = false; s.bye = false; } } if !s.way.is_empty() { return true; } }
        if s.bye && s.aim == Aim::Out { return false; } let h = |k: i32| hash(id as i32, k); match (s.aim, s.at) {
            (Aim::Wait(..), At::Hall(..)) => { if let Some(p) = s.post { if s.at != p { s.way.push_back(step(p)); } } true }
            (Aim::Ride(r), At::Train(q, b, x)) if q == r => { let e = match s.berth { Some(e) => e, None if s.ready => return true, None => { let e = self.berth(r, id, Some(b), shown); s.berth = Some(e); e } }; if (e.b - b).abs() + (e.x - x).abs() > 0.02 { if (e.b - b).abs() > 0.3 { if x.abs() > 0.3 { s.way.push_back(step(At::Train(r, b, 0.0))); } s.way.push_back(step(At::Train(r, e.b, 0.0))); } s.way.push_back(step(At::Train(r, e.b, e.x))); } true }
            (Aim::Ride(r), At::Hall(st, i, a, u)) => { // beside the door until the others are out, and then in
                let Some(q) = self.tr.state(r, now).filter(|q| q.stands && q.open > 0.5) else { if self.tr.state(r, now).is_none_or(|q| !q.stands || self.tr.departure(r, q.i) - now < 2.0) { s.aim = Aim::Out; s.lost = true; } return true };
                let p = self.tr.pattern(r); let (t, stop) = (self.tr.track_of(p), p.stops[q.i]); let hall = &halls[&(st, i)]; let Some(rail) = hall.rails.iter().find(|k| k.track == t && k.stop == stop).copied() else { s.aim = Aim::Out; s.lost = true; return true }; let j = hall.strips.iter().position(|g| g.edge.contains(&Some(rail.side))).unwrap_or(0); let (e, d) = rim(hall, j, rail.side); let Some(w) = self.below.stock.of(&self.tr.line(r).id, r) else { return true }; let wide = w.w; let side = self.below.beside(&self.tr, t, stop).map_or(1.0, |b| b.3); let w = self.below.stock.of(&self.tr.line(r).id, r).unwrap();
                let place = |g: f32| { let o = self.tr.place(r, q.m, g); in_hall(&self.tr, hall, Vec3::new(o.x, 0.0, o.z), a).0 }; let rest = self.tr.departure(r, q.i) - now;
                if !s.ready { let g = w.gates().into_iter().min_by(|x, y| ((place(*x) - a).abs()).total_cmp(&(place(*y) - a).abs())).unwrap_or(6.0); s.gate = g; s.ready = true; let c = place(g); let wait = out.get(&(r.r, r.t as i64, (g * 4.0) as i32)).is_some_and(|n| *n > 0); if wait || (c - a).abs() > 1.6 || (u - e).abs() > 1.6 { let turn = shown.values().filter(|o| o.ready && matches!(o.at, At::Hall(x, y, ..) if x == st && y == i) && o.gate == g).count(); let by = if turn % 2 == 0 { 1.0 } else { -1.0 } * if a < c { -1.0 } else { 1.0 }; s.way.push_back(step(At::Hall(st, i, c + by * (1.0 + 0.25 * h(27)), e + d * (0.6 + 0.55 * (turn / 2) as f32)))); } return true; }
                if rest < 2.5 { return true; } if rest > 5.0 && out.get(&(r.r, r.t as i64, (s.gate * 4.0) as i32)).is_some_and(|n| *n > 0) { return true; }
                let c = place(s.gate) + (h(28) - 0.5) * 0.5; let b = s.gate; s.way.extend([step(At::Hall(st, i, c, e + d * 0.35)), Step { at: At::Train(r, b, side * (wide - 0.5)), door: Some(r) }]); let n = self.berth(r, id, Some(b), shown); s.berth = Some(n); if (n.b - b).abs() > 0.5 { s.way.extend([step(At::Train(r, b, side * 0.2)), step(At::Train(r, n.b, 0.0))]); } s.way.push_back(step(At::Train(r, n.b, n.x))); s.ready = false; true }
            (Aim::Out, At::Train(r, b, _)) => { let Some(q) = self.tr.state(r, now) else { return false }; if !q.stands || q.open < 0.5 { return true; } let Some((g, wide)) = self.below.stock.of(&self.tr.line(r).id, r).map(|t| (if s.ready { s.gate } else { gate_near(t, b) }, t.w)) else { return false }; s.gate = g; s.berth = None; s.post = None; let side = self.open_side(r, q.i);
                let p = self.tr.pattern(r); let (t, stop) = (self.tr.track_of(p), p.stops[q.i]); if (b - g).abs() > 0.8 { s.way.extend([step(At::Train(r, b, 0.0)), step(At::Train(r, g, 0.0))]); } s.way.push_back(step(At::Train(r, g, side * (wide - 0.45))));
                let Some((st, i, j, _)) = self.below.beside(&self.tr, t, stop).filter(|b| halls.contains_key(&(b.0, b.1))) else { s.way.push_back(Step { at: At::Train(r, g, side * (wide + 1.4)), door: Some(r) }); s.bye = true; return true }; let hall = &halls[&(st, i)]; let Some(rail) = hall.rails.iter().find(|k| k.track == t && k.stop == stop) else { return false }; let (e, d) = rim(hall, j, rail.side); let o = self.tr.place(r, q.m, g); let c = in_hall(&self.tr, hall, Vec3::new(o.x, 0.0, o.z), 0.0).0; s.way.push_back(Step { at: At::Hall(st, i, c + (h(29) - 0.5) * 0.5, e + d * 1.15), door: Some(r) }); s.ready = true; self.leave(id, s, st, i, j, rail.side, c, hall); true }
            (Aim::Out, At::Hall(st, i, a, u)) => { let hall = &halls[&(st, i)]; let j = hall.strips.iter().position(|g| (g.u[0] - 0.5..g.u[1] + 0.5).contains(&u)).unwrap_or(0); let g = &hall.strips[j]; let k = g.edge[0].filter(|_| g.edge[1].is_none() || u < (g.u[0] + g.u[1]) / 2.0).or(g.edge[1]).unwrap_or(0); self.leave(id, s, st, i, j, k, a, hall); true }
            (Aim::Out, At::World(_)) => false, _ => { if let Some(p) = s.post { s.way.push_back(step(p)); } else { return false; } true } }
    }
    /// The rest of the way to the street.
    fn leave(&self, id: u32, s: &mut Shown, st: usize, i: usize, j: usize, k: u8, from: f32, h: &Hall) { let (door, way, _) = self.way_up(st, i, j, h, from, id); let At::Hall(_, _, s1, _) = door else { return }; let u = lane(h, j, k, id); let n = (s1 - from).signum(); if (s1 - from).abs() > 5.0 { s.way.push_back(step(At::Hall(st, i, from + n * 2.2, u))); } s.way.push_back(step(At::Hall(st, i, s1 - 1.8 * s1.signum(), u))); s.way.push_back(step(door)); s.way.extend(way.into_iter().map(|p| step(At::World(p)))); s.post = None; s.bye = true; }

    /// One step towards the next corner, round whoever stands in the way.
    fn walk_on(&mut self, id: u32, s: &mut Shown, bodies: &[(u32, Vec3, bool)], halls: &HashMap<(usize, usize), Hall>, me: Option<Vec3>, dt: f32) {
        s.hide = false; let mut go = s.v; let Some((from, _)) = self.world(s.at, halls) else { return }; 
        if let Some(n) = s.way.front().copied() { if std::mem::discriminant(&n.at) != std::mem::discriminant(&s.at) { if let Some(t) = self.told(from, n.at, halls) { s.at = t; } }
            // ahead and to the right, both in metres
            let d = match (s.at, n.at) { (At::Hall(_, _, a, u), At::Hall(_, _, b, v)) => [b - a, v - u], (At::Train(_, a, x), At::Train(_, b, y)) => [a - b, y - x], (At::World(a), At::World(b)) => [-(b.z - a.z), b.x - a.x], _ => [0.0, 0.0] }; let l = d[0].hypot(d[1]); let lift = if let (At::World(a), At::World(b)) = (s.at, n.at) { (b.y - a.y).abs() } else { 0.0 };
            if lift > 1.0 && l < 0.3 { s.hide = true; if let (At::World(a), At::World(b)) = (&mut s.at, n.at) { a.y += (b.y - a.y).clamp(-1.6 * dt, 1.6 * dt); } }
            else { let inside = matches!(s.at, At::Train(..)); let mut want = if inside { 0.95 } else if lift / l.max(0.1) > 0.2 { 0.75 } else { s.own }; if s.way.len() == 1 && s.aim != Aim::Out { want = want.min(0.25 + l * 1.6); }
                let yaw = match s.at { At::World(_) => 0.0, _ => self.world(s.at, halls).map_or(0.0, |q| q.1) }; let (f, r) = ([yaw.sin(), -yaw.cos()], [yaw.cos(), yaw.sin()]); let u = [d[0] / l.max(1e-3), d[1] / l.max(1e-3)]; let w = [f[0] * u[0] + r[0] * u[1], f[1] * u[0] + r[1] * u[1]]; let (mut slow, mut side) = (1.0f32, 0.0f32);
                let mut see = |p: Vec3, still: bool| { let (dx, dz) = (p.x - from.x, p.z - from.z); let on = dx * w[0] + dz * w[1]; let by = -dx * w[1] + dz * w[0]; if on > 0.02 && on < 1.15 && by.abs() < 0.46 && on < l + 0.2 { slow = slow.min(((on - 0.38) / 0.45).clamp(0.12, 1.0)); let k = 0.85 * (1.0 - on / 1.2); side += if by > 0.04 || !still && by.abs() <= 0.04 { -k } else { k }; } };
                for (o, p, still) in bodies { if *o != id && (p.y - from.y).abs() < 1.0 && (p.x - from.x).abs() < 1.6 && (p.z - from.z).abs() < 1.6 { see(*p, *still); } } if let Some(m) = me { see(m, true); }
                s.stuck = if slow < 0.5 { s.stuck + dt } else { (s.stuck - dt * 2.0).max(0.0) }; if s.stuck > 1.2 { slow = slow.max(0.55); } want *= slow; go += (want - go) * (1.0 - (-dt * 7.0).exp()); let v = go * dt;
                let reach = if s.way.len() > 1 && n.door.is_none() { 0.22 } else { 0.0 }; if l <= v.max(0.012) + reach { if reach == 0.0 { s.at = n.at; } s.way.pop_front(); } else { let side = side.clamp(-0.9, 0.9); let k = (1.0 + side * side).sqrt(); let m = [(u[0] - u[1] * side) / k * v, (u[1] + u[0] * side) / k * v];
                    match &mut s.at { At::Hall(st, i, a, b) => { *a += m[0]; *b += m[1]; if let Some(g) = halls.get(&(*st, *i)).and_then(|h| h.strips.iter().find(|g| (g.u[0] - 0.1..g.u[1] + 0.1).contains(b))) { let (lo, hi) = (g.u[0] + 0.3, g.u[1] - 0.3); let to = if let At::Hall(_, _, _, v) = n.at { v } else { *b }; if n.door.is_none() && lo < hi && (lo..hi).contains(&to) && side != 0.0 { *b = b.clamp(lo, hi); } } } At::Train(_, a, x) => { *a -= m[0]; let to = if let At::Train(_, _, y) = n.at { y } else { *x }; let most = x.abs().max(to.abs()).max(0.28); *x = (*x + m[1]).clamp(-most, most); } At::World(p) => { p.z -= m[0]; p.x += m[1]; if let At::World(b) = n.at { p.y += (b.y - p.y) * (v / l).min(1.0); } } } } }
        }
        if s.way.is_empty() || s.hide { go += (0.0 - go) * (1.0 - (-dt * 9.0).exp()); }
        let Some((p, yaw)) = self.world(s.at, halls) else { return }; s.p = p; s.v = go;
        // whoever stands makes a little room
        if s.way.is_empty() { if let (At::Hall(_, _, a, _), Aim::Wait(..)) = (&mut s.at, s.aim) { for (o, q, _) in bodies { let (dx, dz) = (p.x - q.x, p.z - q.z); let l = dx.hypot(dz); if *o == id || l > 0.55 || l < 0.01 || (q.y - p.y).abs() > 1.0 { continue; } let k = (0.55 - l) * dt * 1.5 / l; *a += (dx * yaw.sin() - dz * yaw.cos()) * k; s.post = None; } if s.post.is_none() { s.post = Some(s.at); } } }
        let turn = if s.way.is_empty() { match (s.at, s.aim) { (At::Train(..), _) => s.berth.map(|b| yaw + b.yaw), (At::Hall(st, i, a, u), Aim::Wait(..) | Aim::Ride(_)) => halls.get(&(st, i)).and_then(|h| h.sides().into_iter().min_by(|x, y| (x.1 - u).abs().total_cmp(&(y.1 - u).abs()))).map(|q| spot(&self.tr, &halls[&(st, i)], a, 0.0).yaw + if q.1 > u { 1.571 } else { -1.571 } + (hash(id as i32, 24) - 0.5) * 1.2), _ => None } } else if let Some(n) = s.way.front() { self.world(n.at, halls).filter(|q| (q.0.x - p.x).hypot(q.0.z - p.z) > 0.25).map(|q| (q.0.x - p.x).atan2(-(q.0.z - p.z))) } else { None };
        if let Some(t) = turn { s.yaw += bike::angle_to(s.yaw, t) * (1.0 - (-dt * if s.way.is_empty() { 4.0 } else { 7.0 }).exp()); } if go > 0.05 { s.phase = (s.phase + go * dt / self.act.rigs.stride(s.who, go.max(0.4))).fract(); }
    }
}
