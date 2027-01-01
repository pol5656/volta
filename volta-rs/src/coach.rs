// The buses in the street near the player. The timetable says when they leave each stop; between stops they are driven: they stop at red, queue behind the traffic, wait for whoever stands in the way and make up lost time. None leaves a stop before its time. A part of the game (game.rs) of its own.
use super::*;
use crate::life::apart;
/// Half of a bus: its length and its width.
pub const LONG: f32 = 6.05; pub const WIDE: f32 = 1.27;
/// How long it takes to let people on and off when it is late.
const DWELL: f32 = 3.6;
pub struct Coach { pub run: Run, pub now: Now, since: f32, /** how long something has been in its way */ held: f32, /** the stopping lines ahead: metres of its way, which phase */ lines: Vec<(f32, u8)>, seen: f32, at: Point, honk: f32, red: bool }
impl Coach { pub fn why(&self) -> String { if self.red { " red".into() } else if self.held > 0.5 { format!(" held {:.0}", self.held) } else { String::new() } } }

impl Game {
    /// Where a bus is: as it is driven if it is near by, as the timetable has it if not.
    pub fn bus_now(&self, r: Run) -> Option<Now> { self.coaches.get(&(r.r, r.t as i64)).map(|c| c.now).or_else(|| self.tr.state(r, self.clock.t)) }
    /// Drives the buses about on by a moment.
    pub fn drive_buses(&mut self, runs: &[Run], dt: f32) {
        let now = self.clock.t; let at = self.at; let net = self.streets.net.clone(); let mine = |k: &(u32, i64)| matches!(self.me.on, Where::Bus(r) if self.mode == Mode::Foot && (r.r, r.t as i64) == *k);
        for r in runs { let key = (r.r, r.t as i64); if self.coaches.contains_key(&key) { continue; } let Some(q) = self.tr.state(*r, now) else { continue }; let o = self.tr.place(*r, q.m, 6.0); if (o.x - at[0]).hypot(o.z - at[1]) > 420.0 && !mine(&key) { continue; } self.coaches.insert(key, Coach { run: *r, now: q, since: DWELL, held: 0.0, lines: Vec::new(), seen: q.m - 6.0, at: o, honk: 0.0, red: false }); }
        // what may be in the way
        let mut things: Vec<([f32; 5], f32, u8)> = self.life.cars.iter().filter(|c| !c.deep()).map(|c| { let k = &KINDS[c.kind]; ([c.x, c.z, c.yaw, k.len / 2.0, k.half], c.v, 0) }).collect(); for t in &self.trains { things.extend(t.3.iter().map(|o| ([o.x, o.z, o.yaw, 3.6, 1.3], t.1.v, 1))); }
        let [x, z] = at; if self.follow().is_none() && self.film.is_none() && !self.streets.low.under() { match self.mode { Mode::Ride => things.push(([x, z, self.bike.yaw, 0.9, 0.35], self.bike.v.max(0.0), 2)), Mode::Foot if self.me.on == Where::Street => things.push(([x, z, self.me.yaw, 0.4, 0.4], 0.0, 2)), Mode::Drive => things.push(([x, z, self.car.yaw, self.car.long / 2.0, self.car.wide], self.car.v.max(0.0), 2)), _ => {} } }
        things.extend(self.folk.all.iter().filter(|p| p.on == On::Street && (p.x - x).abs() < 90.0 && (p.z - z).abs() < 90.0 && (p.held || self.streets.surface(p.x, p.z) == 0)).map(|p| ([p.x, p.z, p.yaw, 0.35, 0.35], 0.0, 3)));
        let mut keys: Vec<(u32, i64)> = self.coaches.keys().copied().collect(); keys.sort(); let mut horns = false; let mut gone = Vec::new();
        for key in keys { let mut c = self.coaches.remove(&key).unwrap(); let r = c.run; let plan = self.tr.state(r, now); let far = (c.at.x - x).hypot(c.at.z - z); let p = self.tr.pattern(r); let last = p.stops.len() - 1; let ends = p.at[last];
            // it goes with its timetable; one that is late still comes to its last stop
            if !mine(&key) && (far > 460.0 || plan.is_none() && (c.now.stands && c.now.i == last && c.since > 9.0 || far > 200.0 || c.now.m < ends - 900.0)) { gone.push(key); continue; }
            let late = plan.map_or(ends, |q| q.m) - c.now.m; if let Some(q) = plan.filter(|_| !mine(&key) && far > 230.0 && (late > 260.0 || late < -200.0)) { c.now = q; c.seen = q.m - 6.0; c.lines.clear(); c.held = 0.0; }
            c.since += dt; let mut q = c.now;
            if q.stands { c.red = false;
                let go = q.i < last && now >= self.tr.departure(r, q.i) && c.since >= DWELL; let left = if q.i == last { 9.0 } else { ((self.tr.departure(r, q.i) - now) as f32).max(DWELL - c.since) }; q.v = 0.0; q.open = (c.since / 0.9).min((left - 0.3) / 0.9).clamp(0.0, 1.0); if go { q.stands = false; q.open = 0.0; c.held = 0.0; }
            } else {
                let stop = p.at[(q.i + 1).min(last)]; let due = self.tr.arrival(r, (q.i + 1).min(last)); let to = stop - q.m; let spare = (due - now) as f32;
                // unhurried when there is time, brisk when there is none
                let mut want: f32 = if spare > to / 6.0 { 7.2 } else if spare > to / 11.0 { 11.0 } else { 13.6 }; let hard = 1.35; want = want.min((2.0 * hard * to.max(0.0)).sqrt().max(0.5)); let (a, b) = (self.tr.place(r, q.m, 0.0), self.tr.place(r, q.m + 9.0, 0.0)); let bend = bike::angle_to(a.yaw, b.yaw).abs(); want = want.min((11.0 - bend * 9.0).max(3.6).max(if bend < 0.12 { 14.0 } else { 0.0 }));
                // the lights: found once, a little ahead of it
                while c.seen < q.m + 56.0 && c.seen < ends { c.seen += 2.0; let o = self.tr.place(r, c.seen, 0.0); let Some(e) = net.nearest(o.x, o.z, 14.0, 6) else { continue }; let along = e.at.dx * o.yaw.sin() - e.at.dz * o.yaw.cos(); if along.abs() < 0.8 { continue; } for (s, g) in net.sig.get(&e.e).into_iter().flatten() { let d = (s - e.s) * along.signum(); if (-1.0..=1.0).contains(&d) && c.lines.iter().all(|l| l.0 < c.seen + d - 24.0) { c.lines.push((c.seen + d - 3.2, *g)); } } }
                c.lines.retain(|l| l.0 > q.m - 28.0); let mut gap = f32::MAX; for (m, g) in &c.lines { let d = m - q.m; if d > -1.2 && light_state(*g, self.time) != 2 && d > q.v * q.v / 5.0 - 1.0 { gap = gap.min(d); } } let light = gap < 3.0; c.red = gap < 30.0;
                // whoever is in the space it will need next
                let shift = self.lanes.get(&key).copied().unwrap_or_default(); let near: Vec<&([f32; 5], f32, u8)> = things.iter().filter(|t| (t.0[0] - c.at.x).hypot(t.0[1] - c.at.z) < 34.0 + t.0[3]).collect(); let body = |ahead: f32, more: f32| { let o = self.tr.place(r, q.m + ahead, 6.0); [o.x + shift[0], o.z + shift[1], o.yaw, LONG, WIDE + more] }; let mut by = 9; let mut same = false; let look = 3.0 + q.v * 0.9 + q.v * q.v / 3.6;
                for t in near { if apart(body(0.0, 0.0), t.0).is_some() { let f = fwd(c.at.yaw); if (t.0[0] - c.at.x) * f.x + (t.0[1] - c.at.z) * f.z > 3.0 && (t.2 != 0 || c.held < 6.0) { gap = gap.min(0.0); by = by.min(t.2); } continue; } let mut d = 0.0; while d < look { let was = d; d += if d < 4.0 { 1.0 } else { 2.5 }; if apart(body(d, if t.2 >= 2 { 0.25 } else { 0.08 }), t.0).is_some() { let turn = (t.0[2] - c.at.yaw).cos(); let free = was - 1.0 + if turn > 0.5 { t.1 * 0.7 } else { 0.0 }; if free < gap { gap = free; by = t.2; same = turn > 0.6; } break; } } }
                for (k, o) in &self.coaches { let turn = (o.at.yaw - c.at.yaw).cos(); if (o.at.x - c.at.x).hypot(o.at.z - c.at.z) > 40.0 || turn < -0.6 || turn < 0.6 && *k > key { continue; } let f = fwd(c.at.yaw); let a = (o.at.x - c.at.x) * f.x + (o.at.z - c.at.z) * f.z; if a < 1.0 { continue; } let mut d = 0.0; while d < look { let was = d; d += 2.0; if apart(body(d, 0.0), [o.at.x, o.at.z, o.at.yaw, LONG, WIDE]).is_some() { gap = gap.min(was - 1.2 + o.now.v * 0.7 * turn.max(0.0)); by = 1; break; } } }
                // somebody who does not move out of the way: it sounds its horn, then squeezes past a badly placed car, never past people
                if gap < 1.5 && !light { c.held += dt; if c.held > 3.0 && by == 2 && c.honk <= 0.0 { horns = true; c.honk = 6.0; } } else if q.v > 1.0 { c.held = 0.0; } c.honk -= dt; if by == 0 && !light && c.held > if same { 22.0 } else { 7.0 } { gap = gap.max(3.0); want = want.min(1.6); }
                let goal = want.min((2.0 * 1.8 * gap.max(0.0)).sqrt()).min(gap.max(0.0) * 1.2); let was = q.v; q.v += (goal - q.v).clamp(-(if gap < q.v * q.v / 5.0 { 7.5 } else { 2.2 }) * dt, 1.15 * dt); q.v = q.v.max(0.0); q.m += (was + q.v) / 2.0 * dt;
                if stop - q.m < 0.35 || q.m >= stop { q.m = stop.max(q.m.min(stop + 0.5)); q.i = (q.i + 1).min(last); q.v = 0.0; q.stands = true; q.open = 0.0; c.since = 0.0; }
            }
            c.now = q; let o = self.tr.place(r, q.m, 6.0); let s = self.lanes.get(&key).copied().unwrap_or_default(); c.at = Point { x: o.x + s[0], z: o.z + s[1], ..o }; let late = plan.map_or(0.0, |p| if q.i > p.i || q.stands && q.i >= p.i { 0.0 } else { ((p.m - q.m) / 7.0).max(0.0) }); self.tr.late.insert(key, late); self.coaches.insert(key, c);
        }
        for k in gone { self.tr.late.remove(&k); } if horns { self.hear("horn", 0.6); }
    }
    /// Pushes a body with radius r out of the buses about. True if it touched one.
    pub fn off_buses(&self, p: &mut [f32; 2], r: f32) -> bool {
        if self.streets.low.under() { return false; } let mut hit = false; for (_, _, o) in &self.buses { let (dx, dz) = (p[0] - o.x, p[1] - o.z); if dx.abs() > 8.0 || dz.abs() > 8.0 { continue; } let (hx, hz) = (o.yaw.sin(), -o.yaw.cos()); let (a, b) = (dx * hx + dz * hz, -dx * hz + dz * hx); let (ea, eb) = (LONG + r - a.abs(), WIDE + r - b.abs()); if ea <= 0.0 || eb <= 0.0 { continue; } hit = true; if ea < eb { let q = ea * a.signum(); p[0] += hx * q; p[1] += hz * q; } else { let q = eb * b.signum(); p[0] -= hz * q; p[1] += hx * q; } } hit
    }
    /// A borrowed car against a bus: how hard, and the way out. A bus hardly notices.
    pub fn ram_bus(&mut self, body: [f32; 5], v: [f32; 2]) -> Option<(f32, [f32; 2])> {
        if self.streets.low.under() { return None; } let mut out: Option<(f32, [f32; 2])> = None; for (r, q, o) in &mut self.buses { let Some((n, deep)) = apart(body, [o.x, o.z, o.yaw, LONG, WIDE]) else { continue }; let rel = (v[0] - o.yaw.sin() * q.v) * n[0] + (v[1] + o.yaw.cos() * q.v) * n[1]; if let Some(c) = self.coaches.get_mut(&(r.r, r.t as i64)) { if rel > 1.0 { c.now.v *= 0.4; } } if out.is_none_or(|o| rel > o.0) { out = Some((rel.max(0.0), [-n[0] * deep, -n[1] * deep])); } } out
    }
    /// What a moving bus does to those who are in its way all the same.
    pub fn bus_hits(&mut self, dt: f32) {
        if self.streets.low.under() { return; } let l: Vec<(Point, f32)> = self.buses.iter().map(|b| (b.2, b.1.v)).collect(); let [x, z] = self.at; let me = self.follow().is_none() && self.act.fallen.is_none() && (self.on_street() && self.me.h < 1.6 || self.mode == Mode::Ride); let mut hurt = None;
        for (o, v) in l { if (o.x - x).hypot(o.z - z) > 110.0 { continue; } let f = fwd(o.yaw); let by = |x: f32, z: f32| { let (dx, dz) = (x - o.x, z - o.z); (dx * f.x + dz * f.z, -dx * f.z + dz * f.x) };
            for p in self.folk.all.iter_mut().filter(|p| p.on == On::Street && !p.held && (p.x - o.x).abs() < 8.0 && (p.z - o.z).abs() < 8.0) { let (a, b) = by(p.x, p.z); if a.abs() < LONG + 0.25 && b.abs() < WIDE + 0.3 { let s = if b < 0.0 { -1.0 } else { 1.0 }; let k = dt * (3.0 + v); p.x -= f.z * s * k; p.z += f.x * s * k; } }
            if v > 0.3 { self.life.ram(false, o.x, o.z, o.yaw, LONG * 2.0, WIDE, [f.x * v * 0.5, f.z * v * 0.5]); }
            if me && v > 2.4 { let (a, b) = by(x, z); if a > 0.0 && a < LONG + 0.6 && b.abs() < WIDE + 0.4 { hurt = Some((f * v, b)); } } }
        if let Some((v, b)) = hurt { let f = v.normalize_or_zero(); self.hear("crash", 0.5); self.tumble(v * 1.1 + Vec3::new(-f.z, 0.0, f.x) * b.signum() * 1.5 + Vec3::Y * 1.6, 1.4, (v.length() * 0.03).min(0.5)); }
    }
}
pub fn fwd(yaw: f32) -> Vec3 { Vec3::new(yaw.sin(), 0.0, -yaw.cos()) }
