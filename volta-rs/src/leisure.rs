// Leisure: what people in Barcelona do with a free hour, where and when they do it: volleyball on the sand, the climbers' tunnel, the rowing boats, the Friday skaters, the Magic Fountain, films at the castle, cards at Sant Antoni, the auction at the Encants, ping-pong and the maze. A part of the game (game.rs) of its own.
//
// To add one: a line in PLACES, its hours in open(), and a struct that is a Pastime, made in start_leisure(). The offer at E, the journal, the map, the missions and the checks (`--do "pastime 90"`) follow from these.
use glam::Quat;
use super::act::Actor;
use super::*;
use crate::bike::{damp, Input};
use crate::clock::{self, Clock};
use crate::fest::Draw;
use crate::game::me::{Act, Menu, Mode, Where};
use crate::game::ui::{ink, keys};
use crate::hud::Pen;
use crate::lang::tr;
use crate::models::V;
use crate::t;
use crate::world::hash;

#[path = "leisure/balls.rs"] pub mod balls;
#[path = "leisure/feasts.rs"] mod feasts;
#[path = "leisure/maze.rs"] pub mod maze;
#[path = "leisure/row.rs"] pub mod row;
#[path = "leisure/shows.rs"] pub mod shows;
#[path = "leisure/skates.rs"] pub mod skates;
#[path = "leisure/trade.rs"] pub mod trade;
#[path = "leisure/wall.rs"] pub mod wall;

pub const VOLLEY: usize = 0; pub const CLIMB: usize = 1; pub const ROW: usize = 2; pub const SKATE: usize = 3; pub const FONT: usize = 4; pub const CINEMA: usize = 5; pub const CARDS: usize = 6; pub const AUCTION: usize = 7; pub const TABLE: usize = 8; pub const MAZE: usize = 9;
/// The numbers these have among the things to do at E (Act::Play) and in the journal (Act::Say): to mark it, and to go on to its next hour.
pub const FIRST: u8 = 20; pub const MARK: usize = 12200; pub const LATER: usize = 12250;

/// at: metres east and south of the middle of the game. r: how near one must be. id: the mission. deep: under the ground.
pub struct Place { pub id: &'static str, pub name: &'static str, pub at: [f32; 2], pub r: f32, pub offer: &'static str, pub when: &'static str, pub deep: bool }
const fn p(id: &'static str, name: &'static str, at: [f32; 2], r: f32, offer: &'static str, when: &'static str) -> Place { Place { id, name, at, r, offer, when, deep: false } }
pub const PLACES: [Place; 10] = [
    p("volley", "Beach volleyball at Sant Sebastià", [1665.5, 1434.8], 13.0, "play beach volleyball", "every day from 10 to sunset, if it does not rain"),
    Place { deep: true, ..p("boulder", "The climbers’ tunnel of la Foixarda", [-1866.0, 2162.2], 8.0, "climb along the wall", "every day 8–22, rain or shine") },
    p("row", "Rowing boats in the Ciutadella", row::DOCK, 8.0, "hire a rowing boat for half an hour", "every day 10–18, until 20 from April to September, if it does not rain"),
    p("skates", "Friday night on skates", [2325.2, -299.9], 13.0, "skate with the Friday crowd", "Fridays 22–23:30, if it does not rain, Carrer de Salvador Espriu"),
    p("font", "The Magic Fountain", shows::STEPS, 16.0, "play the colours of the fountain", "Thursday to Saturday 21–22, December to February 20–21, closed in November"),
    p("cinema", "Films under the stars at Montjuïc", shows::LAWN, 14.0, "take a deckchair for the film", "10 July to 5 August: Mondays, Wednesdays, Fridays and Saturdays, 20:45–23, if it does not rain"),
    p("cards", "Swapping cards at Sant Antoni", [-636.0, 874.0], 9.0, "swap picture cards", "Sundays 8:30–14, by the market"),
    p("auction", "The auction at the Encants", [1378.0, -1532.0], 11.0, "bid at the auction", "Mondays, Wednesdays, Fridays and Saturdays 7:45–9"),
    p("pingpong", "Ping-pong in the Ciutadella", [1468.0, -184.0], 6.0, "play ping-pong", "every day from 7 to sunset, if it does not rain"),
    p("maze", "The maze of Horta", maze::GATE, 9.0, "find the middle of the maze", "every day 10–18, until 20 from April to September"),
];

/// Whether one of them can be joined at an hour of a day. The hours are those of the real places, or near them where nobody has written them down (volta-rs/README.md says which).
pub fn open(k: usize, c: &Clock, wet: bool) -> bool {
    let (_, m, d) = clock::date(c.today()); let (h, day) = (c.hour(), clock::weekday(c.today())); let summer = (4..=9).contains(&m); let on = |a: f32, b: f32| h >= a && h < b;
    match k {
        VOLLEY => !wet && on(10.0, c.sunset() - 0.2), CLIMB => on(8.0, 22.0), ROW => !wet && on(10.0, if summer { 19.6 } else { 17.6 }), SKATE => !wet && day == 5 && on(22.0, 23.5),
        FONT => (4..=6).contains(&day) && if matches!(m, 12 | 1 | 2) { on(20.0, 20.95) } else { m != 11 && on(21.0, 21.95) },
        CINEMA => !wet && (m == 7 && d >= 10 || m == 8 && d <= 5) && matches!(day, 1 | 3 | 5 | 6) && on(20.75, 23.0),
        CARDS => day == 0 && on(8.5, 14.0), AUCTION => matches!(day, 1 | 3 | 5 | 6) && on(7.75, 9.0), TABLE => !wet && on(7.0, c.sunset() - 0.2), MAZE => on(10.0, if summer { 19.8 } else { 17.8 }), _ => false,
    }
}
/// The next moment it opens, if it does within a year.
pub fn next(k: usize, t: f64) -> Option<f64> { let today = Clock { t }.today(); for d in today..today + 370 { for q in 28..96 { let c = Clock { t: clock::at(d, q as f32 / 4.0 + 0.02) }; if c.t > t && open(k, &c, false) { return Some(c.t); } } } None }

/// Something being played. The game hands itself over for every step, and has it back afterwards.
pub trait Pastime {
    /// One step. True when it is over; whoever ends it says so with finish() first.
    fn step(&mut self, g: &mut Game, dt: f32, i: &Input) -> bool;
    fn key(&mut self, _g: &mut Game, _c: KeyCode) {}
    fn draw(&self, _g: &Game, _d: &mut Draw) {}
    fn people(&self, _g: &Game, _l: &mut Vec<Actor>) {}
    fn write(&self, g: &Game, p: &mut Pen, w: f32, h: f32, u: f32);
    /// The keys, for the line at the foot of the picture.
    fn keys(&self) -> Vec<(&'static str, String)>;
    /// The eye is the player's own, so their body is not drawn.
    fn inside(&self) -> bool { false }
    /// Whether the plan in the corner stays.
    fn plan(&self) -> bool { true }
    /// What a fair player would hold down and press now, for the checks.
    fn bot(&self, g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>);
}
/// hands: where the player's hands are held, right and left. back: where they stood before.
#[derive(Default)] pub struct Leisure { pub on: Option<Box<dyn Pastime>>, pub hands: Option<[Vec3; 2]>, back: [f32; 3], kind: usize, pub glow: shows::Glow }
impl Leisure { /** Where they go back to afterwards, while something is being played. */ pub fn stood(&self) -> Option<[f32; 2]> { self.on.as_ref().map(|_| [self.back[0], self.back[1]]) } pub fn inside(&self) -> bool { self.on.as_ref().is_some_and(|p| p.inside()) } pub fn plan(&self) -> bool { self.on.as_ref().is_none_or(|p| p.plan()) } }

impl Game {
    fn leisure_open(&self, k: usize) -> bool { open(k, &self.clock, self.rain > 0.3) }
    /// What there is to join in with at this spot.
    pub fn leisure_here(&self, x: f32, z: f32) -> Vec<(f32, String, Act)> {
        let under = self.streets.low.under(); PLACES.iter().enumerate().filter(|(_, q)| q.deep == under && (q.at[0] - x).hypot(q.at[1] - z) < q.r).filter(|(k, _)| self.leisure_open(*k)).map(|(k, q)| (0.8, tr(q.offer).to_string(), Act::Play(FIRST + k as u8))).collect()
    }
    pub fn start_leisure(&mut self, k: usize) {
        if self.mode == Mode::Ride { self.step_off(); } if self.mode != Mode::Foot || self.me.on != Where::Street || self.leisure.on.is_some() || k >= PLACES.len() || !self.leisure_open(k) { return; }
        self.leisure.back = [self.me.x, self.me.z, self.me.yaw]; self.leisure.kind = k; self.act.own.sits = None; self.act.own.gest = None; self.look = 0.0; self.me.v = 0.0; self.fade = 1.0;
        let p: Option<Box<dyn Pastime>> = match k { VOLLEY => Some(Box::new(balls::Volley::new(self))), CLIMB => Some(Box::new(wall::Wall::new(self))), ROW => Some(Box::new(row::Row::new(self))), SKATE => skates::Skates::new(self).map(|s| Box::new(s) as Box<dyn Pastime>), FONT => Some(Box::new(shows::Font::new(self))), CINEMA => Some(Box::new(shows::Cinema::new(self))), CARDS => trade::Cards::new(self).map(|s| Box::new(s) as Box<dyn Pastime>), AUCTION => trade::Auction::new(self).map(|s| Box::new(s) as Box<dyn Pastime>), TABLE => Some(Box::new(balls::Table::new(self))), _ => Some(Box::new(maze::Maze::new(self))) }; self.leisure.on = p;
    }
    /// One step of what is being played.
    pub fn leisure_on(&mut self, dt: f32, i: &Input) {
        let Some(mut p) = self.leisure.on.take() else { return }; let over = p.step(self, dt, i); self.deep = None;
        let o = &mut self.act.own; o.air = 0.0; o.lean = damp(o.lean, 0.0, 6.0, dt); if let Some(g) = &mut o.gest { g.1 = damp(g.1, (g.2 > 0.0) as i32 as f32, 9.0, dt); g.2 -= dt; if g.2 < 0.0 && g.1 < 0.02 { o.gest = None; } }
        if over { self.leave_leisure(); } else { self.leisure.on = Some(p); }
    }
    pub fn leisure_key(&mut self, c: KeyCode) {
        if matches!(c, KeyCode::Escape | KeyCode::Backspace | KeyCode::KeyE) { self.leisure.on = None; self.leave_leisure(); self.say(t!("Another time"), "", 1.5); return; } let Some(mut p) = self.leisure.on.take() else { return }; p.key(self, c); self.leisure.on = Some(p);
    }
    /// Back on their feet, where they were.
    fn leave_leisure(&mut self) { let b = self.leisure.back; (self.me.x, self.me.z, self.me.yaw) = (b[0], b[1], b[2]); self.me.h = 0.0; self.me.vy = 0.0; self.me.v = 0.0; self.look = 0.0; self.leisure.hands = None; self.leisure.glow.own = false; let o = &mut self.act.own; o.sits = None; o.gest = None; o.go = 0.0; o.run = 0.0; o.lean = 0.0; self.fade = 1.0; self.save(); }
    /// Some of them pay once a day. Whether this one has today, and that it has: kept with the progress, so that starting again does not help.
    fn paid(&self, k: usize) -> bool { self.saved.contains(&format!("paid:{}:{}", PLACES[k].id, self.clock.today())) }
    fn pay(&mut self, k: usize) { let q = format!("paid:{}:", PLACES[k].id); self.saved.retain(|s| !s.starts_with(&q)); self.saved.insert(format!("{q}{}", self.clock.today())); }
    /// How it ended. won: it counts as the mission.
    fn finish(&mut self, won: bool, points: u32, a: String, b: String) { self.points += points; let id = PLACES[self.leisure.kind].id; if won { self.done(id); self.fun.roar = 1.0; let c = Vec3::new(self.leisure.back[0], self.floor(self.leisure.back[0], self.leisure.back[1]) + 2.2, self.leisure.back[1]); self.confetti(c, 50); } self.say(a, b, 7.0); }

    /// Walks the player's legs at a speed, without moving them.
    fn legs(&mut self, v: f32, dt: f32) { self.me.v = v; self.me.phase = (self.me.phase + v * dt / 1.45).fract(); let o = &mut self.act.own; o.go = damp(o.go, (v > 0.25) as i32 as f32, 9.0, dt); o.run = damp(o.run, (v > 2.4) as i32 as f32, 9.0, dt); }
    /// The camera goes over to a place and looks at another.
    fn film_from(&mut self, eye: Vec3, at: Vec3, fov: f32, dt: f32) { let first = self.fade > 0.9 || self.cam.pos.distance(eye) > 25.0; let k = if first { 1.0 } else { 1.0 - (-dt * 5.0).exp() }; let pos = self.cam.pos.lerp(eye, k); let d = (at - pos).normalize_or(Vec3::NEG_Z); let yaw = d.x.atan2(-d.z); let yaw = if first { yaw } else { self.cam.yaw + bike::angle_to(self.cam.yaw, yaw) * (1.0 - (-dt * 8.0).exp()) }; self.cam = Camera { pos, yaw, pitch: d.y.asin(), roll: 0.0, fov }; }
    pub fn somebody(&self, key: u32, seed: i32, at: Vec3, yaw: f32, v: f32, phase: f32, gest: Option<&'static str>) -> Actor { let (who, look) = crate::dress::guest(&self.cast, seed, false); let n = &self.cast[who]; Actor { key: 1 << 29 | key, who, look, at, yaw, v, phase, gest, she: n.contains("woman") || n.contains("_f") || n.starts_with("mum") } }

    // ---------- the picture
    /// Nets, boats, screens and jets stand there whether anybody plays or not.
    pub fn draw_leisure(&self, from: Vec3, v: &mut Vec<V>, i: &mut Vec<u32>) {
        if self.deep.is_some() || self.talk.is_some() { return; } let eye = self.cam.pos; let near = |k: usize, d: f32| { let p = PLACES[k].at; (p[0] - eye.x).hypot(p[1] - eye.z) < d }; let mut d = Draw { v, i, from };
        if near(VOLLEY, 160.0) { balls::net(self, &mut d); } if near(TABLE, 120.0) { balls::table(self, &mut d); } if near(ROW, 160.0) { row::dock(self, &mut d); } if near(CLIMB, 90.0) { wall::holds(self, &mut d); } if near(FONT, 420.0) { shows::jets(self, &mut d); } if near(CINEMA, 160.0) { shows::screen(self, &mut d); } feasts::draw(self, &mut d); self.draw_petards(&mut d); if near(CARDS, 90.0) || near(AUCTION, 90.0) { trade::tables(self, &mut d); }
        if let Some(p) = &self.leisure.on { p.draw(self, &mut d); }
    }
    pub fn leisure_people(&self, l: &mut Vec<Actor>) { if self.me.on != Where::Street { return; } shows::crowd(self, l); trade::crowd(self, l); feasts::crowd(self, l); self.petard_sellers(l); if let Some(p) = &self.leisure.on { p.people(self, l); } }
    pub fn write_leisure(&self, p: &mut Pen, w: f32, h: f32, u: f32) { let Some(q) = &self.leisure.on else { return }; q.write(self, p, w, h, u); let mut l = q.keys(); l.push(("E", t!("stop"))); let l: Vec<(&str, &str)> = l.iter().map(|k| (if matches!(k.0, "Space" | "Mouse") { tr(k.0) } else { k.0 }, k.1.as_str())).collect(); keys(p, foot(w, u, q.plan()), h - 34.0 * u, u, &l); }


    // ---------- the journal and the map
    /// Name, place, whether one can join now, and the number.
    pub fn leisure_places(&self) -> Vec<(String, [f32; 2], bool, usize)> { PLACES.iter().enumerate().map(|(k, q)| (tr(q.name).to_string(), q.at, self.leisure_open(k), k)).collect() }
    pub fn leisure_page(&self) -> Menu {
        let [x, z] = self.body(); let mut l = self.leisure_places(); l.sort_by(|a, b| b.2.cmp(&a.2).then((a.1[0] - x).hypot(a.1[1] - z).total_cmp(&(b.1[0] - x).hypot(b.1[1] - z)))); let items = l.into_iter().map(|(n, at, open, k)| { let mark = if self.saved.contains(PLACES[k].id) { "√" } else { "•" }; let far = t!("{} km", format!("{:.1}", (at[0] - x).hypot(at[1] - z) / 1000.0)); (if open { t!("{0} {1}: now, {2}", mark, n, far) } else { t!("{0} {1}: {2}", mark, n, tr(PLACES[k].when)) }, Act::Say(MARK + k)) }).collect(); Menu { title: t!("A free hour"), about: t!("What people here do with it. Enter marks the place on the map."), items, at: 0 }
    }
    /// Marks a place on the map; if it is shut, one may go on to its next hour.
    pub fn leisure_mark(&mut self, i: usize) {
        let later = i >= LATER; let k = if later { i - LATER } else { i - MARK }; let Some(q) = PLACES.get(k) else { return }; if later { if let Some(t) = next(k, self.clock.t) { self.set_time(t); if self.rain > 0.3 && self.sky.is_none() { self.sky = Some(false); self.rain = 0.0; } } }
        self.goal = Some((tr(q.name).into(), q.at)); let open = self.leisure_open(k); self.say(tr(q.name), if open { t!("It is on now: follow the line on the map.") } else { tr(q.when).to_string() }, 6.0);
        if !open && !later { if let Some(t) = next(k, self.clock.t) { let c = Clock { t }; self.menu = Some(Menu { title: tr(q.name).into(), about: tr(q.when).into(), items: vec![(t!("Go on to {0}, {1}", c.date(), c.text()), Act::Say(LATER + k)), (t!("Only mark it on the map"), Act::Close)], at: 0 }); } }
    }
    /// Plays what has been begun as a fair player would, for the checks.
    pub fn leisure_bot(&mut self) -> bool { let Some(p) = &self.leisure.on else { return false }; let (held, now) = p.bot(self); self.keys.clear(); self.keys.extend(held); for c in now { self.press(c); } true }
}

// ---------- pieces several of them draw with
/// A bar that fills, with its name.
fn bar(p: &mut Pen, x: f32, y: f32, long: f32, u: f32, q: f32, c: [f32; 4], name: &str) { p.plate(x - 10.0 * u, y - 14.0 * u, long + 20.0 * u, 28.0 * u, 12.0 * u); p.round(x, y - 5.0 * u, (long * q.clamp(0.0, 1.0)).max(6.0 * u), 10.0 * u, 5.0 * u, c); p.centred(x + long / 2.0, y - 20.0 * u, 16.0 * u, name, [1.0; 4]); }
/// Two lines in a plate at the top of the picture.
fn head(p: &mut Pen, w: f32, u: f32, a: &str, b: &str) { let l = p.l.wide(a, 24.0 * u).max(p.l.wide(b, 16.0 * u)) + 48.0 * u; p.plate(w / 2.0 - l / 2.0, 24.0 * u, l, 66.0 * u, 14.0 * u); p.centred(w / 2.0, 52.0 * u, 24.0 * u, a, [1.0; 4]); p.centred(w / 2.0, 76.0 * u, 16.0 * u, b, [0.8, 0.83, 0.87, 1.0]); }
/// The middle of what is free at the foot of the picture, beside the plan.
fn foot(w: f32, u: f32, plan: bool) -> f32 { if plan { (w + 300.0 * u) / 2.0 } else { w / 2.0 } }
/// A ring that closes until it is time to press. left: seconds to go.
fn closing(p: &mut Pen, x: f32, y: f32, u: f32, left: f32, fine: f32) { p.disc(x, y, 34.0 * u, [0.05, 0.06, 0.08, 0.6]); let r = 26.0 + left.max(0.0) * 90.0; if r < 150.0 { p.ring(x - r * u, y - r * u, 2.0 * r * u, 2.0 * r * u, r * u, 4.0 * u, if left.abs() < fine { ink(0x3ad27a, 1.0) } else { ink(0xffd000, 1.0) }); } p.centred(x, y + 6.0 * u, 16.0 * u, &t!("Space"), [1.0; 4]); }
fn mmss(t: f32) -> String { format!("{}:{:02}", t.max(0.0) as i32 / 60, t.max(0.0) as i32 % 60) }
/// A flat piece with two faces.
fn sheet(d: &mut Draw, q: [Vec3; 4], mat: u32, col: [f32; 3]) { let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); for s in [1.0f32, -1.0] { let o = d.v.len() as u32; for p in q { d.v.push(V { pos: (p - d.from).to_array(), nm: crate::models::nm((n * s).to_array(), mat), col: crate::models::rgba(col, 1.0), uv: 0 }); } d.i.extend(if s > 0.0 { [o, o + 1, o + 2, o, o + 2, o + 3] } else { [o, o + 2, o + 1, o, o + 3, o + 2] }); } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Everything hangs on these hours: what is offered, what the journal says and where it takes the player.
    #[test] fn the_hours_hold() {
        let at = |m, d, h| Clock { t: clock::at(clock::days(2026, m, d), h) };
        assert!(open(SKATE, &at(10, 2, 22.5), false) && !open(SKATE, &at(10, 2, 22.5), true) && !open(SKATE, &at(10, 3, 22.5), false)); // the 2nd is a Friday
        assert!(open(FONT, &at(1, 9, 20.5), true) && !open(FONT, &at(1, 9, 21.5), false) && open(FONT, &at(6, 6, 21.5), false) && !open(FONT, &at(11, 7, 21.5), false));
        assert!(open(ROW, &at(7, 1, 19.0), false) && !open(ROW, &at(12, 1, 19.0), false)); assert!(open(CINEMA, &at(7, 10, 21.0), false) && !open(CINEMA, &at(7, 9, 21.0), false) && !open(CINEMA, &at(8, 7, 21.0), false));
        for k in 0..PLACES.len() { for m in [1, 5, 8, 11] { let from = at(m, 14, 23.8).t; let t = next(k, from).unwrap(); assert!(t > from && open(k, &Clock { t }, false), "{}", PLACES[k].id); } }
    }
}
