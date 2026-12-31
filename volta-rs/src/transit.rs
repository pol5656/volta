// Every metro, train and bus of the city at any second of its clock, from public/data/transit. After src/transit/timetable.js.
use crate::clock::{midnight, weekday};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

const ACC: [f32; 5] = [1.0, 0.9, 0.5, 1.1, 1.0]; const LEAD: [f32; 5] = [40.0, 60.0, 60.0, 30.0, 30.0]; const TAIL: [f32; 5] = [25.0, 40.0, 40.0, 20.0, 25.0];
pub const BUS: usize = 3; pub const TRAM: usize = 4;
pub struct Line { pub id: String, pub name: String, pub op: usize, pub kind: usize, pub color: u32, pub text: u32, limit: f32, pub length: f32 }
pub struct Stop { pub name: String, pub x: f32, pub z: f32, pub station: Option<usize>, pub at: Vec<(u32, u16)>, /** of a tram: which side of the track one waits on */ pub side: f32 }
pub struct Station { pub name: String, pub x: f32, pub z: f32, pub lines: Vec<String>, pub mouths: Vec<usize>, pub stops: Vec<usize> }
/// A way down: where one stands before it, which way one looks coming out, and what is built there.
pub struct Mouth { pub station: usize, pub x: f32, pub z: f32, pub yaw: f32, pub street: String, pub well: crate::metro::Well }
pub struct Pattern { pub line: usize, way: usize, pub to: String, pub stops: Vec<u32>, pub at: Vec<f32>, pub profiles: Vec<u32> }
pub struct Profile { pub p: u32, pub arr: Vec<f32>, pub dep: Vec<f32>, v: Vec<f32>, a: Vec<f32>, end: f32, groups: Vec<(u32, Vec<i32>)> }
struct Days { first: i64, sets: Vec<Vec<u32>>, day: Vec<usize>, sunday: usize }
pub struct Track { pub lines: Vec<String>, pub stops: Vec<(u32, f32)>, pieces: Vec<usize>, tail: usize, head: usize }
#[derive(Default)] pub struct Way { pub x: Vec<f32>, pub z: Vec<f32>, pub y: Vec<f32>, pub m: Vec<f32>, t: Vec<[f32; 3]>, pub about: Vec<(f32, u8)> }
#[derive(Clone, Copy, Default, Debug)] pub struct Point { pub x: f32, pub y: f32, pub z: f32, pub yaw: f32, pub slope: f32 }
/// One vehicle on one trip: what it runs, and the moment it set off.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Run { pub r: u32, pub t: f64 }
/// Where it is: metres from its first stop, speed, the last stop it came to, whether it stands there, and how far its doors are open.
#[derive(Clone, Copy, Debug)] pub struct Now { pub m: f32, pub v: f32, pub i: usize, pub stands: bool, pub open: f32 }
pub struct Transit { pub lines: Vec<Line>, pub stops: Vec<Stop>, pub stations: Vec<Station>, pub mouths: Vec<Mouth>, pub patterns: Vec<Pattern>, pub profiles: Vec<Profile>, pub tracks: Vec<Track>, days: Vec<Days>, pieces: Vec<Value>, roads: Vec<Value>, trams: (usize, Vec<Value>), rail: Vec<OnceLock<Way>>, road: Vec<OnceLock<Way>>, grid: HashMap<(i32, i32), Vec<u32>>, pub live: Vec<Run>, from: f64, to: f64, /** how many seconds the buses about are behind their timetable */ pub late: HashMap<(u32, i64), f32>, bare: OnceLock<HashMap<(i32, i32), Vec<(f32, f32, usize, f32)>>> }

fn f(v: &Value) -> f32 { v.as_f64().unwrap_or(0.0) as f32 }
fn n(v: &Value) -> usize { v.as_u64().unwrap_or(0) as usize }
fn s(v: &Value) -> String { v.as_str().unwrap_or("").into() }
fn l(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
fn sums(v: &Value) -> Vec<i64> { let mut a = 0; l(v).map(|q| { a += q.as_i64().unwrap_or(0); a }).collect() }
fn second(v: &Value, by: f32) -> Vec<f32> { let (mut a, mut d) = (0.0f64, 0.0f64); l(v).map(|q| { a += q.as_f64().unwrap_or(0.0); d += a; (d / by as f64) as f32 }).collect() }
fn colour(v: &Value) -> u32 { v.as_str().and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok()).unwrap_or(0x888888) }

/// The trains of Rodalies: lines, rails, stations and hours of their own (bake/rodalies.py).
pub fn rodalies() -> Value { std::fs::read(format!("{}/data/rodalies.json", env!("CARGO_MANIFEST_DIR"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null) }
/// Puts them behind what the metro and FGC have. The answer: from which line, stop and track on theirs count.
fn join(net: &mut Value, track: &mut Value, rod: &Value) -> [usize; 3] {
    let long = |v: &Value| v.as_array().map_or(0, |a| a.len()); let at = [long(&net["lines"]), long(&net["stops"]), long(&track["tracks"])]; let p0 = long(&track["pieces"]); let push = |to: &mut Value, l: Vec<Value>| if let Value::Array(a) = to { a.extend(l); };
    for k in ["lines", "stops", "stations"] { push(&mut net[k], l(&rod[k]).cloned().collect()); } push(&mut track["pieces"], l(&rod["pieces"]).cloned().collect());
    push(&mut track["tracks"], l(&rod["tracks"]).map(|t| { let mut t = t.clone(); for k in ["tail", "head"] { t[k] = (n(&t[k]) + p0).into(); } t["pieces"] = l(&t["pieces"]).map(|v| Value::from(n(v) + p0)).collect(); t["stops"] = l(&t["stops"]).map(|q| Value::from(vec![Value::from(n(&q[0]) + at[1]), q[1].clone()])).collect(); t }).collect());
    if let Value::Array(a) = &mut net["stations"] { for q in a { if let Some(more) = rod["join"].get(q["id"].as_str().unwrap_or("")) { let have: Vec<String> = l(&q["lines"]).map(s).collect(); if let Value::Array(to) = &mut q["lines"] { to.extend(l(more).filter(|v| !have.contains(&s(v))).cloned()); } } } } at
}

impl Transit {
    pub fn load(dir: &str) -> Result<Transit, String> {
        let read = |k: &str| -> Result<Value, String> { let p = format!("{dir}/transit/{k}.json"); serde_json::from_slice(&std::fs::read(&p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| format!("{p}: {e}")) };
        let (net, track, rail, bus, roads) = std::thread::scope(|t| { let a = ["track", "rail", "bus", "buspath"].map(|k| t.spawn(move || read(k))); let net = read("net"); let mut a = a.into_iter().map(|h| h.join().unwrap_or(Err("the timetable could not be read".into()))); (net, a.next().unwrap(), a.next().unwrap(), a.next().unwrap(), a.next().unwrap()) }); let (mut net, mut track, rail, bus, roads) = (net?, track?, rail?, bus?, roads?); let rod = rodalies(); let rod0 = join(&mut net, &mut track, &rod);
        let mut ops: Vec<String> = Vec::new(); let mut op = |k: &str| ops.iter().position(|q| q == k).unwrap_or_else(|| { ops.push(k.into()); ops.len() - 1 });
        let mut tram: Value = std::fs::read(format!("{}/data/tram.json", env!("CARGO_MANIFEST_DIR"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null); let mut lines = l(&net["lines"]).map(|q| Line { id: s(&q["id"]), name: s(&q["name"]), op: op(q["op"].as_str().unwrap_or("")), kind: ["metro", "rail", "funicular", "bus"].iter().position(|k| q["kind"] == *k).unwrap_or(BUS), color: colour(&q["color"]), text: colour(&q["text"]), limit: f(&q["limit"]) / 3.6, length: f(&q["length"]) }).collect::<Vec<_>>(); let line0 = lines.len(); for q in l(&tram["lines"]) { lines.push(Line { id: s(&q["id"]), name: s(&q["name"]), op: op(q["op"].as_str().unwrap_or("")), kind: TRAM, color: colour(&q["color"]), text: colour(&q["text"]), limit: f(&q["limit"]) / 3.6, length: f(&q["length"]) }); }
        let mut by = HashMap::new(); let mut stations: Vec<Station> = l(&net["stations"]).enumerate().map(|(i, q)| { by.insert(s(&q["id"]), i); Station { name: s(&q["name"]), x: f(&q["x"]), z: f(&q["z"]), lines: l(&q["lines"]).map(s).collect(), mouths: Vec::new(), stops: Vec::new() } }).collect();
        let mut stops: Vec<Stop> = l(&net["stops"]).map(|q| Stop { name: s(&q[1]), x: f(&q[2]), z: f(&q[3]), station: q[6].as_str().and_then(|k| by.get(k)).copied(), at: Vec::new(), side: 0.0 }).collect(); let stop0 = stops.len(); stops.extend(l(&tram["stops"]).map(|q| Stop { name: s(&q[0]), x: f(&q[1]), z: f(&q[2]), station: None, at: Vec::new(), side: f(&q[3]) })); for (i, q) in stops.iter().enumerate() { if let Some(k) = q.station { stations[k].stops.push(i); } }
        let mut doors = std::fs::read(format!("{}/data/doors.json", env!("CARGO_MANIFEST_DIR"))).map_err(|e| format!("volta-rs/data/doors.json: {e}")).and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|e| e.to_string()))?;
        if let Value::Array(a) = &mut doors { a.extend(l(&rod["doors"]).cloned()); }
        let mouths: Vec<Mouth> = l(&doors).filter_map(|q| { let kind = n(&q[4]) as u8; let down = f(&q[3]).to_radians(); let back = if kind < 2 { 0.74 } else { 0.0 }; let w = crate::metro::Well { x: f(&q[1]) - down.sin() * back, z: f(&q[2]) + down.cos() * back, yaw: down + std::f32::consts::PI, kind, rise: 0.0 }; let p = w.at(0.0, [-2.4, -2.4, -1.7, 0.0][kind as usize & 3]); Some(Mouth { station: *by.get(q[0].as_str()?)?, x: p[0], z: p[1], yaw: w.yaw, street: s(&q[5]), well: w }) }).collect(); for (i, q) in mouths.iter().enumerate() { stations[q.station].mouths.push(i); }
        let mut tracks: Vec<Track> = l(&track["tracks"]).map(|q| Track { lines: l(&q["lines"]).map(s).collect(), stops: l(&q["stops"]).map(|a| (n(&a[0]) as u32, f(&a[1]))).collect(), pieces: l(&q["pieces"]).map(n).collect(), tail: n(&q["tail"]), head: n(&q["head"]) }).collect(); let track0 = tracks.len(); let laid = match tram["paths"].take() { Value::Array(a) => a, _ => Vec::new() }; tracks.extend(laid.iter().map(|_| Track { lines: Vec::new(), stops: Vec::new(), pieces: Vec::new(), tail: 0, head: 0 })); let Value::Array(pieces) = track["pieces"].clone() else { return Err("the tracks are not the file this game knows".into()) }; let Value::Array(roads) = roads else { return Err("the bus ways are not the file this game knows".into()) };
        let mut t = Transit { trams: (track0, laid), lines, stops, stations, mouths, patterns: Vec::new(), profiles: Vec::new(), rail: tracks.iter().map(|_| OnceLock::new()).collect(), road: roads.iter().map(|_| OnceLock::new()).collect(), tracks, days: Vec::new(), pieces, roads, bare: OnceLock::new(), grid: HashMap::new(), live: Vec::new(), from: 0.0, to: 0.0, late: HashMap::new() };
        let mut days: HashMap<usize, Days> = HashMap::new(); for q in [&rail, &bus, &tram, &rod] { for (k, d) in q["days"].as_object().into_iter().flatten() { let first = n(&d["first"]) as i64; let first = crate::clock::days(first / 10000, first / 100 % 100, first % 100); let day: Vec<usize> = l(&d["day"]).map(n).collect(); let sunday = (0..day.len()).rev().find(|j| weekday(first + *j as i64) == 0).unwrap_or(0); days.entry(op(k)).or_insert(Days { first, sets: l(&d["sets"]).map(|q| l(q).map(|v| n(v) as u32).collect()).collect(), day, sunday }); } }
        for i in 0..ops.len() { t.days.push(days.remove(&i).unwrap_or(Days { first: 0, sets: vec![vec![]], day: vec![0], sunday: 0 })); }
        t.take(&rail, false, [0; 3]); t.take(&bus, true, [0; 3]); t.take(&rod, true, rod0); t.take(&tram, true, [line0, stop0, track0]);
        for (i, p) in t.patterns.iter().enumerate() { for (k, q) in p.stops.iter().enumerate() { if k + 1 < p.stops.len() { t.stops[*q as usize].at.push((i as u32, k as u16)); } } }
        for (i, q) in t.stops.iter().enumerate() { if q.station.is_none() { t.grid.entry(((q.x / 200.0).floor() as i32, (q.z / 200.0).floor() as i32)).or_default().push(i as u32); } } Ok(t)
    }
    fn take(&mut self, d: &Value, bus: bool, by: [usize; 3]) {
        let (p0, r0) = (self.patterns.len(), self.profiles.len()); for q in l(&d["patterns"]) { let stops: Vec<u32> = sums(&q[4]).into_iter().map(|v| (v as usize + by[1]) as u32).collect(); let last = &self.stops[*stops.last().unwrap_or(&0) as usize]; let head = s(&d["heads"][n(&q[3])]); let to = last.station.map_or(last.name.clone(), |k| self.stations[k].name.clone()); self.patterns.push(Pattern { line: n(&q[0]) + by[0], way: n(&q[2]) + by[2], to: if bus && !head.is_empty() { head.replace("<M>", "Metro") } else { to }, stops, at: sums(&q[5]).into_iter().map(|v| if bus { v as f32 } else { v as f32 / 10.0 }).collect(), profiles: Vec::new() }); }
        for q in l(&d["profiles"]) { let p = p0 + n(&q[0]); let r = self.time(p, &q[1]); self.patterns[p].profiles.push(self.profiles.len() as u32); self.profiles.push(r); }
        for q in l(&d["trips"]) { self.profiles[r0 + n(&q[0])].groups.push((n(&q[1]) as u32, sums(&q[2]).into_iter().map(|v| v as i32).collect())); }
    }
    /// When a run stands and how it moves in between.
    fn time(&self, p: usize, q: &Value) -> Profile {
        let pt = &self.patterns[p]; let line = &self.lines[pt.line]; let bus = line.kind == BUS; let k = pt.stops.len(); let q: Vec<f32> = l(q).map(f).collect(); let g = |i: usize| q.get(i).copied().unwrap_or(0.0); let (mut arr, mut dep, mut v, mut a) = (vec![0.0f32; k], vec![0.0f32; k], vec![0.0f32; k], vec![0.0f32; k]); let mut t = 0.0;
        for i in 0..k { if g(2 * i) < 0.0 { arr[i] = -1.0; } else { t += g(2 * i); arr[i] = t; t += g(2 * i + 1); dep[i] = t; } }
        let mut i = 1; while i < k { if arr[i] < 0.0 { let mut j = i; while j < k - 1 && arr[j] < 0.0 { j += 1; } if arr[j] < 0.0 { arr[j] = dep[i - 1] + 60.0; } let (t0, m0) = (dep[i - 1], pt.at[i - 1]); let w = (arr[j] - t0) / (pt.at[j] - m0).max(1.0); while i < j { arr[i] = t0 + (pt.at[i] - m0) * w; dep[i] = arr[i]; i += 1; } } i += 1; }
        let (top, hard) = if bus { (28.0, 1.9) } else { (line.limit.max(5.0), ACC[line.kind]) };
        for i in 0..k.saturating_sub(1) { let d = (pt.at[i + 1] - pt.at[i]).max(0.0); let least = if d < top * top / hard { 2.0 * (d / hard).sqrt() } else { d / top + top / hard }; if line.kind == TRAM && i + 2 < k { arr[i + 1] = arr[i + 1].min((dep[i] + least * 1.05).max(arr[i + 1] - 12.0)); } if bus && i + 2 < k { arr[i + 1] = arr[i + 1].min((dep[i] + least).max(arr[i + 1] - ((arr[i + 1] - dep[i]) * 0.3).min(14.0))); } if arr[i + 1] >= dep[i] + least - 0.01 { continue; } arr[i + 1] = dep[i] + least; if i + 2 < k { dep[i + 1] = dep[i + 1].max(arr[i + 1] + if bus { 0.0 } else { 8.0 }); } }
        for i in 0..k.saturating_sub(1) { let (d, s) = (pt.at[i + 1] - pt.at[i], arr[i + 1] - dep[i]); if s <= 0.0 || d <= 0.0 { continue; } let mut c = ACC[line.kind]; if s * s * c < 4.0 * d * 1.0001 { c = 4.0 * d / (s * s) * 1.0001; } a[i] = c; v[i] = (s - (s * s - 4.0 * d / c).max(0.0).sqrt()) * c / 2.0; }
        Profile { p: p as u32, end: arr.last().copied().unwrap_or(0.0), arr, dep, v, a, groups: Vec::new() }
    }
    /// The services of a day. Outside the feed, those of the same weekday of its last whole week.
    fn services(&self, op: usize, day: i64) -> &[u32] { let d = &self.days[op]; let mut i = day - d.first; if i < 0 || i >= d.day.len() as i64 { i = d.sunday as i64 - (7 - weekday(day)) % 7; } d.day.get(i.max(0) as usize).and_then(|k| d.sets.get(*k)).map_or(&[], |v| v) }
    pub fn line(&self, r: Run) -> &Line { &self.lines[self.pattern(r).line] }
    pub fn pattern(&self, r: Run) -> &Pattern { &self.patterns[self.profiles[r.r as usize].p as usize] }
    pub fn arrival(&self, r: Run, i: usize) -> f64 { r.t + self.profiles[r.r as usize].arr[i] as f64 }
    pub fn departure(&self, r: Run, i: usize) -> f64 { r.t + self.profiles[r.r as usize].dep[i] as f64 }
    pub fn behind(&self, r: Run) -> f64 { self.late.get(&(r.r, r.t as i64)).copied().unwrap_or(0.0) as f64 }
    /// Keeps the list of what is under way up to date.
    pub fn update(&mut self, now: f64) { if now >= self.from && now < self.to { return; } (self.from, self.to) = (now - 5.0, now + 45.0); let mut out = Vec::new(); let day = ((now + 3600.0) / 86400.0).floor() as i64;
        for d in day - 1..=day { let m = midnight(d); for q in 0..self.profiles.len() { let r = &self.profiles[q]; let line = &self.lines[self.patterns[r.p as usize].line]; let (a, b) = (self.from - m - (r.end + TAIL[line.kind]) as f64, self.to - m + LEAD[line.kind] as f64); for (sv, st) in &r.groups { if st.is_empty() || (st[st.len() - 1] as f64) < a || st[0] as f64 > b || !self.services(line.op, d).contains(sv) { continue; } let k = st.partition_point(|v| (*v as f64) < a); for v in st[k..].iter().take_while(|v| **v as f64 <= b) { let r = Run { r: q as u32, t: m + *v as f64 }; if out.last() != Some(&r) { out.push(r); } } } } } self.live = out; }
    /// Where a run is at a moment; nothing before it is there and after it has gone.
    pub fn state(&self, r: Run, now: f64) -> Option<Now> {
        let q = &self.profiles[r.r as usize]; let p = &self.patterns[q.p as usize]; let kind = self.lines[p.line].kind; let u = (now - r.t) as f32; let k = q.arr.len(); if u < -LEAD[kind] || u > q.end + TAIL[kind] || k < 2 { return None; }
        let i = q.arr[1..].partition_point(|a| *a <= u); if u < q.dep[i] || i == k - 1 { let stay = if i == k - 1 { TAIL[kind] } else { q.dep[i] - q.arr[i] }; let since = if i > 0 { u - q.arr[i] } else { 9.0 }; let left = if i == k - 1 { stay - since } else { q.dep[i] - u }; let w = (if i > 0 { stay } else { 9.0 } * 0.2).clamp(0.05, 1.6); return Some(Now { m: p.at[i], v: 0.0, i, stands: true, open: ((since - w * 0.4) / w).min((left - w * 0.6) / w).clamp(0.0, 1.0) }); }
        let (d, s, v, a, u) = (p.at[i + 1] - p.at[i], q.arr[i + 1] - q.dep[i], q.v[i], q.a[i], u - q.dep[i]); if a <= 0.0 { return Some(Now { m: p.at[i] + if u >= s { d } else { 0.0 }, v: 0.0, i, stands: false, open: 0.0 }); } let w = v / a; let (m, v) = if u < w { (a * u * u / 2.0, a * u) } else if u > s - w { let r = (s - u).max(0.0); (d - a * r * r / 2.0, a * r) } else { (v * (u - w / 2.0), v) }; Some(Now { m: p.at[i] + m, v, i, stands: false, open: 0.0 })
    }
    /// The next run of a pattern that leaves its stop `i` after a moment.
    pub fn next(&self, p: usize, i: usize, after: f64) -> Option<Run> {
        let op = self.lines[self.patterns[p].line].op; let day = ((after + 3600.0) / 86400.0).floor() as i64; let mut best: Option<(f64, Run)> = None;
        for d in day - 1..=day + 1 { let m = midnight(d); if best.is_some_and(|b| b.0 < m) { break; } let sv = self.services(op, d); for q in &self.patterns[p].profiles { let r = &self.profiles[*q as usize]; let from = after - m - r.dep[i] as f64; for (k, st) in &r.groups { if !sv.contains(k) { continue; } if let Some(v) = st.get(st.partition_point(|v| (*v as f64) < from)) { let t = m + *v as f64; let at = t + r.dep[i] as f64; if best.is_none_or(|b| at < b.0) { best = Some((at, Run { r: *q, t })); } } } } } best.map(|b| b.1)
    }
    /// What leaves a set of stops next, soonest first: the moment, the run and the stop on its way.
    pub fn departures(&self, stops: &[usize], after: f64, most: usize) -> Vec<(f64, Run, usize)> { let mut v: Vec<(f64, Run, usize)> = Vec::new(); for s in stops { for (p, i) in &self.stops[*s].at { let mut t = after; for _ in 0..2 { let Some(r) = self.next(*p as usize, *i as usize, t) else { break }; let at = self.departure(r, *i as usize); if at > after + 5400.0 { break; } v.push((at, r, *i as usize)); t = at + 1.0; } } } v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.dedup_by(|a, b| a.1 == b.1); v.truncate(most); v }
    pub fn bus_stops(&self, x: f32, z: f32, r: f32) -> Vec<usize> { let q = |v: f32| (v / 200.0).floor() as i32; let mut o: Vec<(f32, usize)> = Vec::new(); for i in q(x - r)..=q(x + r) { for j in q(z - r)..=q(z + r) { for k in self.grid.get(&(i, j)).into_iter().flatten() { let s = &self.stops[*k as usize]; let d = (s.x - x).hypot(s.z - z); if d < r { o.push((d, *k as usize)); } } } } o.sort_by(|a, b| a.0.total_cmp(&b.0)); o.into_iter().map(|q| q.1).collect() }
    /// The entrance with stairs that people on foot take: this one, or the nearest of the same station where this is a lift or only a sign.
    pub fn stairs_by(&self, m: usize) -> usize { let q = &self.mouths[m]; if q.well.open() { return m; } self.stations[q.station].mouths.iter().copied().filter(|k| self.mouths[*k].well.open()).min_by(|a, b| { let d = |k: usize| (self.mouths[k].x - q.x).hypot(self.mouths[k].z - q.z); d(*a).total_cmp(&d(*b)) }).unwrap_or(m) }
    pub fn mouths_near(&self, x: f32, z: f32, r: f32) -> Vec<(f32, usize)> { let mut o: Vec<(f32, usize)> = self.mouths.iter().enumerate().map(|(i, m)| ((m.x - x).hypot(m.z - z), i)).filter(|q| q.0 < r).collect(); o.sort_by(|a, b| a.0.total_cmp(&b.0)); o }

    // ---------- where that is
    fn piece(&self, i: usize) -> [Vec<f32>; 3] {
        let p = &self.pieces[i]; let (mut x, mut z, mut y) = (second(&p[0], 100.0), second(&p[1], 100.0), second(&p[2], 100.0)); let _ = (&mut x, &mut z);
        if self.tracks.iter().any(|t| t.lines.iter().any(|l| l == "L12") && (t.pieces.contains(&i) || t.tail == i || t.head == i)) { for k in 0..x.len() { y[k] += 1.4 * (1.0 - ((x[k] + 3752.0).hypot(z[k] + 1312.0) - 90.0) / 420.0).clamp(0.0, 1.0); } }
        [x, z, y]
    }
    /// The rails of a train under the open sky that lie nearest to a place: which track, and where on it.
    pub fn rails_near(&self, x: f32, z: f32, most: f32) -> Option<(usize, f32)> {
        let grid = self.bare.get_or_init(|| { let mut g: HashMap<(i32, i32), Vec<(f32, f32, usize, f32)>> = HashMap::new(); for k in 0..self.tracks.len() { if self.lines.iter().find(|l| self.tracks[k].lines.contains(&l.id)).is_none_or(|l| l.kind > 2) { continue; } let w = self.track(k); if w.y.is_empty() { continue; } let mut m = 0.0; while m < w.length() { if w.kind(m) >= 2 { let p = w.point(m); g.entry(((p.x / 200.0).floor() as i32, (p.z / 200.0).floor() as i32)).or_default().push((p.x, p.z, k, m)); } m += 12.0; } } g });
        let (i, j) = ((x / 200.0).floor() as i32, (z / 200.0).floor() as i32); (-1..=1).flat_map(|a| (-1..=1).map(move |b| (i + a, j + b))).filter_map(|c| grid.get(&c)).flatten().map(|q| ((q.0 - x).hypot(q.1 - z), (q.2, q.3))).filter(|q| q.0 < most).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
    }
    pub fn track(&self, i: usize) -> &Way {
        if i >= self.trams.0 { return self.rail[i].get_or_init(|| self.tram_way(i, |_, _| 0.0)); } self.rail[i].get_or_init(|| { let t = &self.tracks[i]; let mut w = Way::default(); let mut m = 0.0f32;
            for (k, back) in std::iter::once((t.tail, true)).chain(t.pieces.iter().map(|p| (*p, false))).chain([(t.head, false)]) {
                let [mut x, mut z, mut y] = self.piece(k); if x.is_empty() { continue; } if back { x.reverse(); z.reverse(); y.reverse(); } let m0 = m; for j in 0..x.len() { if j > 0 { m += (x[j] - x[j - 1]).hypot(z[j] - z[j - 1]); } else if !w.x.is_empty() { continue; } w.x.push(x[j]); w.z.push(z[j]); w.y.push(y[j]); w.m.push(m); }
                let a: Vec<(f32, u8)> = self.pieces[k][3].as_array().map(|a| a.chunks_exact(2).map(|q| (f(&q[0]), n(&q[1]) as u8)).collect()).unwrap_or_default(); if back { for j in (0..a.len()).rev() { let end = a.get(j + 1).map_or(m - m0, |q| q.0); w.about.push((m0 + (m - m0 - end).max(0.0), a[j].1)); } } else { w.about.extend(a.iter().map(|q| (m0 + q.0, q.1))); }
            } w.lay(); w })
    }
    /// A tram runs in the street, as high as the street is.
    fn tram_way(&self, i: usize, high: impl Fn(f32, f32) -> f32) -> Way { let q = &self.trams.1[i - self.trams.0]; let mut w = Way { x: second(&q[0], 100.0), z: second(&q[1], 100.0), about: vec![(0.0, 2)], ..Default::default() }; let k = w.x.len(); let y: Vec<f32> = (0..k).map(|j| high(w.x[j], w.z[j])).collect(); let mut m = 0.0; for j in 0..k { if j > 0 { m += (w.x[j] - w.x[j - 1]).hypot(w.z[j] - w.z[j - 1]); } w.m.push(m); let (a, b) = (j.saturating_sub(2), (j + 3).min(k)); w.y.push(y[a..b].iter().sum::<f32>() / (b - a) as f32); } w.lay(); w }
    pub fn lay_trams(&self, high: impl Fn(f32, f32) -> f32) { for i in self.trams.0..self.rail.len() { let _ = self.rail[i].set(self.tram_way(i, &high)); } }
    pub fn way(&self, p: &Pattern) -> &Way { if self.lines[p.line].kind != BUS { return self.track(p.way); } self.road[p.way].get_or_init(|| { let q = &self.roads[p.way]; let mut w = Way { x: second(&q[0], 2.0), z: second(&q[1], 2.0), ..Default::default() }; let mut m = 0.0; for j in 0..w.x.len() { if j > 0 { m += (w.x[j] - w.x[j - 1]).hypot(w.z[j] - w.z[j - 1]); } w.m.push(m); } w.lay(); w }) }
    pub fn track_of(&self, p: &Pattern) -> usize { p.way }
    /// The point `back` metres behind the front of a run.
    pub fn place(&self, r: Run, m: f32, back: f32) -> Point { let p = self.pattern(r); let w = self.way(p); if !w.y.is_empty() { return w.point(m - back); } let (a, b) = (w.point(m - back + 2.5), w.point(m - back - 3.5)); let mut o = w.point(m - back); if (a.x - b.x).hypot(a.z - b.z) > 0.5 { o.yaw = (a.x - b.x).atan2(b.z - a.z); } o }
}
impl Way {
    fn lay(&mut self) { let k = self.x.len(); self.t = (0..k).map(|i| { let (a, b) = (i.saturating_sub(1), (i + 1).min(k - 1)); let (dx, dz) = (self.x[b] - self.x[a], self.z[b] - self.z[a]); let l = dx.hypot(dz).max(1e-4); [dx / l, dz / l, if self.y.is_empty() { 0.0 } else { (self.y[b] - self.y[a]) / (self.m[b] - self.m[a]).max(1e-3) }] }).collect(); }
    pub fn length(&self) -> f32 { self.m.last().copied().unwrap_or(0.0) }
    pub fn kind(&self, m: f32) -> u8 { self.about.iter().rev().find(|q| q.0 <= m + 0.01).map_or(0, |q| q.1) }
    /// On rails a smooth curve; a bus follows its corners.
    pub fn point(&self, m: f32) -> Point {
        let k = self.m.len(); if k < 2 { return Point::default(); } let m = m.clamp(0.0, self.length()); let hi = self.m.partition_point(|v| *v <= m).clamp(1, k - 1); let lo = hi - 1; let l = (self.m[hi] - self.m[lo]).max(1e-4); let t = (m - self.m[lo]) / l; let mix = |a: f32, b: f32| a + (b - a) * t; let (p, q) = (self.t[lo], self.t[hi]);
        if self.y.is_empty() { return Point { x: mix(self.x[lo], self.x[hi]), z: mix(self.z[lo], self.z[hi]), y: 0.0, yaw: (self.x[hi] - self.x[lo]).atan2(self.z[lo] - self.z[hi]), slope: 0.0 }; }
        let (a, b) = (t * t, t * t * t); let h = [2.0 * b - 3.0 * a + 1.0, (b - 2.0 * a + t) * l, 3.0 * a - 2.0 * b, (b - a) * l]; Point { x: h[0] * self.x[lo] + h[1] * p[0] + h[2] * self.x[hi] + h[3] * q[0], z: h[0] * self.z[lo] + h[1] * p[1] + h[2] * self.z[hi] + h[3] * q[1], y: mix(self.y[lo], self.y[hi]), yaw: mix(p[0], q[0]).atan2(-mix(p[1], q[1])), slope: mix(p[2], q[2]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Whoever takes a train counts on it: it is where the timetable says, and its metres lie by its stops.
    #[test] fn trains_keep_their_timetable() {
        let mut t = Transit::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../public/data")).unwrap(); let now = crate::clock::at(crate::clock::days(2026, 12, 29), 8.5); t.update(now); let rail = t.live.iter().filter(|r| t.line(**r).kind < BUS).count(); assert!(rail > 100 && t.live.len() > 500, "{rail} trains, {} in all", t.live.len());
        let mut far = 0; for r in &t.live { let p = t.pattern(*r); for i in 0..p.stops.len() { let a = t.arrival(*r, i); if let Some(q) = t.state(*r, a + 0.01) { assert!((q.m - p.at[i]).abs() < 1.0); } let (s, w) = (&t.stops[p.stops[i] as usize], t.place(*r, p.at[i], 0.0)); if (s.x - w.x).hypot(s.z - w.z) > 130.0 { far += 1; } } } assert!(far < 20, "{far} stops lie far from their way");
        let q = t.live.iter().find(|r| t.line(**r).id == "L4").copied().unwrap(); let p = t.profiles[q.r as usize].p as usize; let r = t.next(p, 0, now).unwrap(); assert!(t.departure(r, 0) >= now && t.departure(r, 0) < now + 1200.0);
    }
}
