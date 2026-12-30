// The rooms that bake/rooms.mjs takes over from the browser game: two villas and a penthouse one can buy, the agency that sells them, a bank, a club, a cocktail bar, the rooms of Itnig, and three shops that stand for all their kind. A part of the game (game.rs) of its own.
use super::*;
use crate::game::me::{Act, Menu, Mode, Where};
use crate::lang::{known, tr};
use crate::rooms::{Door, Guest, Plate, Room};
use crate::t;
use crate::world::hash;
use serde_json::Value;

/// What Act::Enter counts from here on: these houses, and shops of the town whose inside is one of them.
pub const FIRST: usize = 200_000; const SHOPS: usize = 300_000; const UNDER: f32 = -400.0;
#[derive(Default)] pub struct House { pub id: String, pub name: String, text: String, at: [f32; 2], yaw: f32, corner: [f32; 2], rise: f32, high: f32, start: [f32; 2], face: f32, /** the pavement before the door */ pub door: Option<[f32; 2]>, /** the city is seen from in there */ open: bool, /** opens in many places */ any: bool, club: bool, bar: bool, host: Option<[f32; 2]>, exits: Vec<([f32; 2], String, String)>, seats: Vec<[f32; 5]>, lamps: Vec<[f32; 3]>, plates: Vec<Plate>, walls: Vec<[f32; 6]> }
/// For sale: house, points, and where its bed stands (in the plan of the house, upstairs).
pub const SALE: [(&str, u32, [f32; 2]); 3] = [("casa_tarongers", 1500, [-5.95, 23.1]), ("penthouse", 2600, [0.62, -4.7]), ("vila_lorda", 4800, [37.4, 29.4])];

fn f(v: &Value) -> f32 { v.as_f64().unwrap_or(0.0) as f32 } fn nums(v: &Value) -> Vec<f32> { v.as_array().into_iter().flatten().map(f).collect() }
fn two(v: &Value) -> Option<[f32; 2]> { let l = nums(v); (l.len() > 1).then(|| [l[0], l[1]]) }
/// Reads what there is to know of every room; its shapes only when somebody goes in.
pub fn load(assets: &str) -> Vec<House> {
    let mut l: Vec<_> = std::fs::read_dir(format!("{assets}/rooms")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "bin")).collect(); l.sort();
    l.iter().filter_map(|p| { use std::io::Read; let mut o = std::fs::File::open(p).ok()?; let mut n = [0u8; 4]; o.read_exact(&mut n).ok()?; let mut b = vec![0u8; u32::from_le_bytes(n) as usize]; o.read_exact(&mut b).ok()?; let j: Value = serde_json::from_slice(&b).ok()?; let r = &j["room"]; let s = |k: &str| r[k].as_str().unwrap_or("").to_string(); let y = |k: &str| r[k] == true; let rows = |k: &str| r[k].as_array().cloned().unwrap_or_default();
        let id = s("id"); Some(House { name: if id == "studio" { "Itnig Podcast · Studio".into() } else { s("name") }, id, text: s("text"), at: two(&r["at"])?, yaw: f(&r["yaw"]), corner: two(&r["corner"])?, rise: f(&r["rise"]), high: f(&r["high"]), start: two(&r["start"])?, face: f(&r["face"]), door: two(&r["door"]), open: y("open"), any: y("any"), club: y("club"), bar: y("bar"), host: two(&r["host"]),
            exits: rows("exits").iter().filter_map(|e| Some((two(e)?, e[2].as_str()?.into(), e[3].as_str().unwrap_or("").into()))).collect(), seats: rows("seats").iter().map(|q| { let q = nums(q); std::array::from_fn(|k| q.get(k).copied().unwrap_or(0.0)) }).collect(), lamps: rows("lamps").iter().map(|q| { let q = nums(q); [q[0], q[1], q[2]] }).collect(),
            plates: rows("plates").iter().map(nums).filter(|q| q.len() > 6).map(|q| Plate { lo: [q[0], q[1]], hi: [q[2], q[3]], y: [q[4], q[5]], axis: q[6] as usize }).collect(), walls: rows("walls").iter().map(nums).filter(|q| q.len() > 5).map(|q| std::array::from_fn(|k| q[k])).collect() }) }).collect()
}
impl House {
    fn floor(&self, p: [f32; 2]) -> f32 { let l = self.plates.iter().filter_map(|q| q.at(p[0], p[1])); let h = l.fold(f32::MAX, f32::min); if h == f32::MAX { 0.0 } else { h } }
    fn world(&self, p: [f32; 2]) -> [f32; 2] { let (s, c) = self.yaw.sin_cos(); [self.at[0] + c * p[0] + s * p[1], self.at[1] + s * p[0] - c * p[1]] }
    /// Where one stands in the street to go in.
    pub fn step(&self) -> [f32; 2] { self.door.unwrap_or_else(|| self.world(self.start)) }
}
/// Which of the three shops a shop of the town is like inside, and its hours.
fn like(kind: u8, name: &str) -> Option<(&'static str, f32, f32)> { let n = name.to_lowercase(); match kind { 3 => Some(("pharmacy", 9.0, 21.5)), 5 => Some(if ["super", "mercadona", "consum", "bonpreu", "bonàrea", "caprabo", "carrefour", "condis", "lidl", "aldi", "sorli", "ametller", "coaliment", "dia ", "spar", "keisy"].iter().any(|k| n.contains(k)) || n == "dia" { ("super", 9.0, 21.5) } else { ("corner", 8.0, 24.0) }), _ => None } }

impl Game {
    pub fn house(&self, id: &str) -> Option<usize> { self.houses.iter().position(|h| h.id == id) }
    pub fn houses_near(&self, x: f32, z: f32, l: &mut Vec<(f32, String, Act)>) {
        for (i, h) in self.houses.iter().enumerate() { if h.any || h.exits.is_empty() && h.id == "studio" || h.id == "studio" { continue; } let p = h.step(); let d = (p[0] - x).hypot(p[1] - z); if d < if h.open { 5.0 } else { 3.4 } { l.push((d * 0.5 + 0.4, t!("go into {}", known(&h.name)), Act::Enter(FIRST + i))); } }
        for (d, i) in self.folk.town.around(x, z, 7.0) { let s = &self.folk.town.shops[i]; if like(s.kind, &s.name).is_none() { continue; } let q = self.folk.town.doors.get(&((s.at[0] * 10.0) as i32, (s.at[1] * 10.0) as i32)).map_or(d, |p| (p[0] - x).hypot(p[1] - z)); let d = d.min(q); if d < 4.2 { l.push((d + 1.2, t!("go into {}", s.name), Act::Enter(SHOPS + i))); } }
    }
    /// Reads the room and goes in. i: as in Act::Enter.
    pub fn enter_house(&mut self, i: usize) {
        let (h, name, hours) = if i >= SHOPS { let s = &self.folk.town.shops[i - SHOPS]; let Some((id, a, b)) = like(s.kind, &s.name) else { return }; let Some(h) = self.house(id) else { return }; (h, s.name.clone(), Some((a, b))) } else { let h = i - FIRST; if h >= self.houses.len() { return; } (h, known(&self.houses[h].name).to_string(), match self.houses[h].id.as_str() { "bank" => Some((8.5, 20.0)), "agency" => Some((9.0, 21.0)), "nightclub" => Some((20.0, 30.0)), "old-fashioned" => Some((17.0, 27.0)), "cafe" | "garage" | "p0" | "garden" | "coworking" | "c0" => Some((8.0, 22.0)), _ => None }) };
        let within = self.me.on == Where::Room && self.visit.room.is_some(); let hour = self.week.h; if let (Some((a, b)), false) = (hours, within) { if !(hour >= a && hour < b || hour + 24.0 < b) { let g = |h: f32| format!("{}:{:02}", h as i32 % 24, (h.fract() * 60.0) as i32); self.say(name, t!("Closed now. Open from {} to {}", g(a), g(b)), 4.0); self.hear("click", 0.5); return; } }
        if self.mode == Mode::Ride { self.step_off(); } if self.mode != Mode::Foot { return; }
        let id = self.houses[h].id.clone(); let mut lib = Library::default(); if let Err(e) = lib.read(&format!("{}/rooms/{id}.bin", self.assets), "") { eprintln!("{e}"); return; } for m in &lib.mesh { for k in &mut lib.i[m.io as usize..(m.io + m.n) as usize] { *k += m.vo as u32; } }
        if !within { let [x, z] = self.body(); self.keep_back(x, z); } self.visit.mark = usize::MAX; self.visit.station = None; let q = &self.houses[h]; let night = self.light.night; let back = [self.me.x, self.me.z, self.me.yaw];
        let (at, yaw) = if q.any { ([back[0], UNDER, back[1]], back[2]) } else if q.open { let c = if q.high > 0.0 { q.at } else { q.corner }; ([q.at[0], self.land.height(c[0], c[1]) + q.rise + q.high, q.at[1]], q.yaw) } else { ([q.at[0], UNDER, q.at[1]], q.yaw) };
        let y0 = q.floor(q.start); let gate = [q.start[0], y0, q.start[1]]; // a few steps in, so that there is room to look from behind
        let start = if q.open { gate } else { let (s, c) = q.face.sin_cos(); let bare = Room { walls: q.walls.clone(), ..Default::default() }; let clear = |d: f32| { let n = [q.start[0] + s * d, q.start[1] + c * d]; let mut k = n; bare.keep(&mut k, y0, 0.45); ((k[0] - n[0]).hypot(k[1] - n[1]) < 0.01 && q.plates.iter().any(|q| q.at(n[0], n[1]).is_some())).then_some(n) }; [2.4, 2.0, 2.8, 1.6, 3.2, 1.2, 3.6, 0.8].into_iter().find_map(clear).map_or(gate, |p| [p[0], y0, p[1]]) };
        let mut r = Room { name: name.clone(), at, yaw, start, v: std::mem::take(&mut lib.v), i: std::mem::take(&mut lib.i), walls: q.walls.clone(), plates: q.plates.clone(), lamps: if q.open && night < 0.05 { Vec::new() } else { q.lamps.clone() }, echo: if q.club { 0.5 } else if q.open { 0.12 } else { 0.25 }, open: q.open, club: q.club, house: Some(h), ..Default::default() };
        let out = Door { at: gate, r: 1.5, text: if q.high > 0.0 { t!("the lift down to the street") } else { t!("back to the street") }, act: Act::Outside }; if q.exits.is_empty() { r.doors.push(out); } else { for (p, to, name) in &q.exits { let at = [p[0], q.floor(*p), p[1]]; if to == "street" { r.doors.push(Door { at, r: 1.5, text: t!("back to the street"), act: Act::Outside }); } else if let Some(k) = self.houses.iter().position(|o| o.id == if to == "flex" { "garage" } else { to }) { r.doors.push(Door { at, r: 1.5, text: t!("go into {}", known(name)), act: Act::Enter(FIRST + k) }); } } }
        // who is in there
        let seed = (at[0] * 3.0) as i32 ^ (at[2] * 7.0) as i32 ^ self.clock.today() as i32; let put = |r: &mut Room, n: usize, gest: Option<&'static str>, lo: [f32; 2], hi: [f32; 2]| { let mut k = 0; let mut got: Vec<[f32; 2]> = Vec::new(); while got.len() < n && k < n as i32 * 40 { k += 1; let p = [lo[0] + (hi[0] - lo[0]) * hash(seed + k, 1), lo[1] + (hi[1] - lo[1]) * hash(seed + k, 2)]; let y = q.floor(p); let mut c = p; r.keep(&mut c, y, 0.4); if (c[0] - p[0]).hypot(c[1] - p[1]) > 0.02 || !q.plates.iter().any(|q| q.at(p[0], p[1]).is_some()) || (p[0] - start[0]).hypot(p[1] - start[2]) < 2.2 || got.iter().any(|g| (g[0] - p[0]).hypot(g[1] - p[1]) < 0.8) { continue; } got.push(p); r.guests.push(Guest { at: [p[0], y, p[1]], yaw: hash(seed + k, 3) * 6.283, to: None, seed: seed + k, sits: false, gest, who: None }); } };
        let (lo, hi) = q.plates.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), p| ([a[0].min(p.lo[0]), a[1].min(p.lo[1])], [b[0].max(p.hi[0]), b[1].max(p.hi[1])])); let staff = ["waiter", "suit", "linen"].iter().find_map(|k| self.cast.iter().position(|c| c.contains(k))).unwrap_or(0);
        if let Some(p) = q.host { r.guests.push(Guest { at: [p[0], q.floor(p), p[1]], yaw: std::f32::consts::PI, to: None, seed, sits: false, gest: Some("idle"), who: Some((staff, 0)) }); let (text, act) = match id.as_str() { "agency" => (t!("talk to Mercè"), Act::Say(13000)), _ => (t!("ask for something for the pain"), Act::Say(13010)) }; r.doors.push(Door { at: [p[0], q.floor(p), p[1]], r: 3.0, text, act }); }
        match id.as_str() { "nightclub" => { put(&mut r, 34, Some("dance"), [-9.0, -8.0], [9.0, 6.0]); put(&mut r, 10, None, lo, hi); } "old-fashioned" => { put(&mut r, 6, None, lo, hi); r.doors.push(Door { at: start, r: 7.0, text: t!("order an Old Fashioned"), act: Act::Say(13012) }); } "bank" => put(&mut r, 5, None, [-7.0, 4.0], [7.0, 9.0]), "super" => put(&mut r, 8, None, lo, hi), "corner" | "pharmacy" => put(&mut r, 2, None, lo, hi), "cafe" | "garage" | "p0" | "coworking" | "c0" => put(&mut r, 14, None, lo, hi), "garden" => put(&mut r, 5, None, lo, hi), _ => {} }
        if matches!(id.as_str(), "super" | "corner") { let p = [start[0], y0, start[2] + 2.6]; r.doors.push(Door { at: p, r: 1.6, text: t!("buy something to eat"), act: Act::Say(13011) }); }
        let text = q.text.clone(); let face = yaw + q.face; if let Some((k, s)) = SALE.iter().enumerate().find(|s| s.1.0 == id) { if self.saved.contains(&format!("own:{id}")) { let y = q.plates.iter().filter_map(|q| q.at(s.2[0], s.2[1])).fold(-99.0, f32::max); r.doors.push(Door { at: [s.2[0], y, s.2[1]], r: 2.2, text: t!("sleep until morning"), act: Act::Say(13020 + k) }); } }
        let own = self.saved.contains(&format!("own:{id}")); self.settle(r, start, face); self.visit.guards.clear(); self.say(name, if own { t!("This one is yours. E beside the bed: sleep until morning.") } else { tr(&text).to_string() }, 6.0);
        if SALE.iter().any(|s| s.0 == id) { self.saved.insert(format!("went:{id}")); if SALE.iter().all(|s| self.saved.contains(&format!("went:{}", s.0))) { self.done("viewing"); } }
    }
    /// Somewhere to sit in a house, near the player.
    pub fn chair_here(&self) -> Option<(f32, [f32; 4])> { let r = self.visit.room.as_ref()?; let q = &self.houses[r.house?]; let [u, w] = r.own(self.me.x, self.me.z); let y = self.visit.y; q.seats.iter().filter(|s| (s[4] - y).abs() < 1.0).map(|s| ((s[0] - u).hypot(s[1] - w), s)).filter(|s| s.0 < 1.3).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(d, s)| { let p = r.world([s[0], s[4], s[1]]); (d, [p[0], p[1], p[2], r.yaw + s[2]]) }) }
    /// The menus and wares of these rooms: Act::Say from 13000 on.
    pub fn deal(&mut self, i: usize) {
        match i {
            13000 => { let mut items: Vec<(String, Act)> = Vec::new(); for (k, s) in SALE.iter().enumerate() { let Some(h) = self.house(s.0) else { continue }; let n = known(&self.houses[h].name).to_string(); let mine = self.saved.contains(&format!("own:{}", s.0)); items.push((if mine { t!("√ {}: it is yours", n) } else { t!("Buy {0}: {1} points", n, s.1) }, if mine { Act::Close } else { Act::Say(13001 + k) })); items.push((t!("Show me the way to {}", n), Act::Say(13004 + k))); } self.menu = Some(Menu { title: t!("Mercè, Àngels & Vilars"), about: t!("Three houses for sale. You have {} points, and looking is free.", self.points), items, at: 0 }); }
            13001..=13003 => { let s = SALE[i - 13001]; let Some(h) = self.house(s.0) else { return }; let n = known(&self.houses[h].name).to_string(); if self.points < s.1 { self.say(t!("Not yet"), t!("You are {} points short. Missions, errands and dares bring them in.", s.1 - self.points), 5.0); self.hear("click", 0.5); } else { self.points -= s.1; self.saved.insert(format!("own:{}", s.0)); self.done("home"); self.hear("ding", 0.8); self.say(t!("The keys are yours"), t!("{}. There is a bed upstairs: E beside it to sleep until morning.", n), 7.0); self.save(); } }
            13004..=13006 => { if let Some(h) = self.house(SALE[i - 13004].0) { let q = &self.houses[h]; self.goal = Some((known(&q.name).into(), q.step())); self.say(t!("It is on your map"), "", 3.0); } }
            13010 => { let ill = self.act.health < 0.98; self.act.health = 1.0; self.hear("ding", 0.6); self.say(t!("The pharmacist"), if ill { t!("A plaster, a pill and a lecture. As good as new.") } else { t!("There is nothing wrong with you. Take a honey drop.") }, 5.0); }
            13011 => { self.act.health = (self.act.health + 0.35).min(1.0); self.act.breath = 1.0; self.hear("ding", 0.6); let l = ["an apple", "a bag of crisps", "a sandwich from yesterday", "a bottle of horchata", "a pack of galetes"]; let k = (self.time * 3.0) as usize % l.len(); self.say(t!("You bought {}", tr(l[k])), t!("Your breath is back."), 4.0); }
            13012 => { let n = self.counts.entry("drinks").or_insert(0.0); *n += 1.0; let n = *n; self.hear("ding", 0.5); self.done("cocktail"); self.say("Old Fashioned", if n < 3.0 { t!("Bourbon, bitters, a lump of sugar and an orange peel. Drink it slowly.") } else { t!("That is number {}. The barman suggests a glass of water.", n as i32) }, 5.0); }
            13020..=13022 => { let t = self.clock.next(8.0); self.set_time(t); self.act.health = 1.0; self.fade = 1.0; self.say(t!("Good morning"), t!("You slept well, in your own bed."), 5.0); }
            _ => {}
        }
    }
}
