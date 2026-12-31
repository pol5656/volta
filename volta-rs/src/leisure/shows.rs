// Two evenings out: the Magic Fountain, whose colours the player calls in time with a tune, and a silent film at the castle of Montjuïc. The tune and the film are the game's own.
use super::*;

// ---------- the fountain
/// The middle of its basins, and where one stands to see it.
const MID: [f32; 2] = [-1527.4, 1759.5]; pub const STEPS: [f32; 2] = [-1527.0, 1801.0];
/// own: the player has the colours; now, to: the colour it has and the one it goes over to; power: how high the jets stand.
#[derive(Default)] pub struct Glow { pub own: bool, now: [f32; 3], to: [f32; 3], power: f32 }
const COLOURS: [[f32; 3]; 4] = [[1.0, 0.05, 0.04], [1.0, 0.60, 0.05], [0.06, 0.85, 0.25], [0.08, 0.25, 1.0]]; const KEYS: [&str; 4] = ["A", "W", "S", "D"];
/// The tune: steps of a scale, 9 a rest. Four phrases, the third climbing; every colour has its own two notes, so that one can play it by ear.
const TUNE: [u8; 72] = [0, 2, 4, 2, 5, 4, 2, 9, 0, 2, 4, 5, 7, 9, 4, 9, 5, 4, 2, 4, 0, 2, 9, 9, 1, 3, 5, 3, 25, 5, 3, 9, 1, 3, 5, 25, 7, 9, 5, 9, 2, 4, 25, 4, 7, 25, 4, 9, 3, 5, 7, 5, 7, 9, 25, 9, 5, 4, 2, 4, 5, 7, 4, 9, 5, 4, 2, 1, 0, 9, 0, 9];
const SCALE: [i32; 8] = [0, 2, 4, 7, 9, 12, 14, 16]; const STEP: f32 = 0.56;
pub struct Font { t: f32, notes: Vec<(f32, u8, i8)>, good: u32, flash: (f32, i8), next: usize }
impl Font { pub fn new(g: &mut Game) -> Font { g.leisure.back = [STEPS[0], STEPS[1], 0.0]; g.leisure.glow = Glow { own: true, now: [0.6; 3], to: [0.6; 3], power: 0.35 }; g.say(t!("You have the fountain"), t!("A red, W gold, S green, D blue: each when it reaches the ring. In time, the water rises."), 7.0); Font { t: 0.0, notes: TUNE.iter().enumerate().filter(|n| *n.1 < 9).map(|(i, n)| (3.2 + i as f32 * STEP, *n, 0)).collect(), good: 0, flash: (0.0, 0), next: 0 } } }
impl Pastime for Font {
    fn step(&mut self, g: &mut Game, dt: f32, _i: &Input) -> bool {
        self.t += dt; self.flash.0 = (self.flash.0 - dt * 2.5).max(0.0); for n in &mut self.notes { if n.2 == 0 && self.t > n.0 + 0.24 { n.2 = -1; self.flash = (1.0, -1); g.leisure.glow.power = (g.leisure.glow.power - 0.10).max(0.15); } }
        // the bass goes on by itself, so that the time can be heard
        while self.next < TUNE.len() / 4 && self.t >= 3.2 + self.next as f32 * 4.0 * STEP { let r = [0, 0, 9, 9, 2, 2, 7, 7, 5, 0, 9, 7][self.next % 12]; g.tone(1, 110.0 * 2f32.powf(r as f32 / 12.0), 0.35); self.next += 1; }
        let w = &mut g.leisure.glow; for k in 0..3 { w.now[k] = damp(w.now[k], w.to[k], 5.0, dt); } (g.me.x, g.me.z) = (STEPS[0], STEPS[1]); g.me.yaw = (MID[0] - STEPS[0]).atan2(-(MID[1] - STEPS[1])); g.legs(0.0, dt); let e = Vec3::new(STEPS[0], g.floor(STEPS[0], STEPS[1]), STEPS[1]); g.film_from(e + Vec3::new(2.2, 3.0, 8.0), Vec3::new(MID[0], e.y + 8.0, MID[1]), 62.0, dt);
        if self.t > self.notes.last().unwrap().0 + 2.6 { let share = self.good as f32 / self.notes.len() as f32; let pts = self.good * 3; let won = share >= 0.6; g.finish(won, pts, if won { t!("The square claps") } else { t!("The water goes down") }, t!("{0} of {1} in time. {2} points.", self.good, self.notes.len(), pts)); return true; } false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) { use KeyCode::*; let k = match c { KeyA | ArrowLeft => 0, KeyW | ArrowUp => 1, KeyS | ArrowDown => 2, KeyD | ArrowRight => 3, _ => return }; let t = self.t; if let Some(n) = self.notes.iter_mut().find(|n| n.2 == 0 && (n.0 - t).abs() < 0.24) { let w = &mut g.leisure.glow; if n.1 % 4 == k { n.2 = if (n.0 - t).abs() < 0.11 { 2 } else { 1 }; self.good += 1; w.to = COLOURS[k as usize]; w.power = (w.power + 0.06).min(1.0); self.flash = (1.0, n.2); let f = 392.0 * 2f32.powf(SCALE[n.1 as usize] as f32 / 12.0); g.tone(0, f, 0.55); } else { n.2 = -1; w.power = (w.power - 0.10).max(0.15); self.flash = (1.0, -1); } } }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, h: f32, u: f32) {
        let (x0, y, wide) = (w / 2.0 - 380.0 * u, h * 0.84, 760.0 * u); p.plate(x0, y - 44.0 * u, wide, 88.0 * u, 18.0 * u); let hit = x0 + 90.0 * u; let c = match self.flash.1 { 2 => ink(0x3ad27a, 1.0), 1 => ink(0xffd000, 1.0), _ => ink(0xe0483e, 1.0) }; if self.flash.0 > 0.0 { p.disc(hit, y, (30.0 + 12.0 * self.flash.0) * u, [c[0], c[1], c[2], self.flash.0 * 0.5]); } p.disc(hit, y, 30.0 * u, [1.0, 1.0, 1.0, 0.2]); p.ring(hit - 30.0 * u, y - 30.0 * u, 60.0 * u, 60.0 * u, 30.0 * u, 3.0 * u, [1.0; 4]);
        for n in &self.notes { let x = hit + (n.0 - self.t) * 210.0 * u; if x < x0 + 26.0 * u || x > x0 + wide - 26.0 * u || n.2 > 0 { continue; } let k = (n.1 % 4) as usize; p.disc(x, y, 23.0 * u, ink([0xd8362c, 0xe8a200, 0x2fa850, 0x2f6dff][k], if n.2 < 0 { 0.25 } else { 1.0 })); p.centred(x, y + 8.0 * u, 24.0 * u, KEYS[k], [1.0; 4]); } p.right(x0 + wide - 4.0 * u, y - 54.0 * u, 20.0 * u, &t!("{0} of {1}", self.good, self.notes.len()), 1.0);
    }
    fn keys(&self) -> Vec<(&'static str, String)> { vec![("WASD", t!("the colours"))] }
    fn plan(&self) -> bool { false }
    fn bot(&self, _g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) { use KeyCode::*; (vec![], self.notes.iter().find(|n| n.2 == 0 && (n.0 - self.t).abs() < 0.03).map(|n| [KeyA, KeyW, KeyS, KeyD][(n.1 % 4) as usize]).into_iter().collect()) }
}
/// The jets, lit from below, over the still water of the model. Between shows there are none.
pub fn jets(g: &Game, d: &mut Draw) {
    let w = &g.leisure.glow; let t = g.time as f32; if !w.own && !g.leisure_open(FONT) { return; } let y = g.marks.iter().find(|m| m.id == "font_magica").map_or(g.land.height(MID[0], MID[1]), |m| m.at[1]); let (col, power) = if w.own { (w.now, w.power) } else { let q = t * 0.22; let (a, b) = (COLOURS[q as usize % 4], COLOURS[(q as usize + 1) % 4]); let k = ((q.fract() - 0.7) / 0.3).clamp(0.0, 1.0); ([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k), 0.55 + 0.35 * (t * 0.31).sin()) };
    let pale = |k: f32| col.map(|c| c * (1.0 - k) + 0.75 * k); let c = Vec3::new(MID[0], y, MID[1]); let turn = -2.6691f32; let oval = |a: f32, b: f32, g: f32| { let (u, v) = (g.cos() * a, g.sin() * b); let (s, o) = turn.sin_cos(); Vec3::new(o * u + s * v, 0.0, -s * u + o * v) };
    // the plume in the middle, a crown round it, and bows from the rim to the basin
    for (k, r) in [(0, 0.0f32), (1, 0.7), (2, 0.7), (3, 0.7), (4, 0.7), (5, 0.7)] { let a = k as f32 * 1.2566; let h = (6.0 + 16.0 * power) * if k == 0 { 1.0 } else { 0.78 + 0.06 * (t * 5.0 + a).sin() }; let b = c + Vec3::new(a.cos() * r, 3.6, a.sin() * r); d.tube(b, b + Vec3::Y * h * 0.6, 0.45, 0.32, 25, pale(0.05)); d.tube(b + Vec3::Y * h * 0.6, b + Vec3::new(a.cos() * r * 0.6, h, a.sin() * r * 0.6), 0.32, 0.05, 25, pale(0.20)); }
    for k in 0..28 { let a = k as f32 / 28.0 * std::f32::consts::TAU; let h = (2.5 + 7.0 * power) * (0.72 + 0.28 * (t * 2.2 + (k % 4) as f32 * 1.57).sin()); let b = c + oval(13.0, 9.0, a) + Vec3::Y * 2.6; d.tube(b, b + Vec3::Y * h, 0.17, 0.04, 25, pale(0.08)); }
    for k in 0..36 { let a = k as f32 / 36.0 * std::f32::consts::TAU; let h = 1.6 + 3.4 * power; let (e, f) = (c + oval(28.0, 21.5, a) + Vec3::Y * 0.9, c + oval(21.5, 15.6, a) + Vec3::Y * 1.4); let mut last = e; for q in 1..=8 { let s = q as f32 / 8.0; let p = e.lerp(f, s) + Vec3::Y * 4.0 * h * s * (1.0 - s); d.tube(last, p, 0.09, 0.09, 25, pale(0.12)); last = p; } }
}

// ---------- the film
/// The lawn below the castle. The screen stands on its eastern side.
pub const LAWN: [f32; 2] = [-294.0, 2487.5]; const WAY: f32 = 1.35; const FAR: f32 = 13.0; const W: f32 = 5.2; const H: f32 = 3.0;
const SCENE: f32 = 8.0; const SCENES: usize = 6; const HATS: [[f32; 3]; 3] = [[0.95, 0.08, 0.05], [0.95, 0.68, 0.05], [0.08, 0.30, 0.95]];
fn on_lawn(g: &Game, r: f32, up: f32, f: f32) -> Vec3 { let (s, c) = WAY.sin_cos(); let (x, z) = (LAWN[0] + c * r + s * f, LAWN[1] + s * r - c * f); Vec3::new(x, g.floor(x, z) + up, z) }
/// The middle of the picture.
fn canvas(g: &Game) -> Vec3 { let p = on_lawn(g, 0.0, 0.0, FAR); let me = on_lawn(g, 0.0, 0.0, 0.0); Vec3::new(p.x, p.y.max(me.y) + 1.5 + H, p.z) }
/// plot: the colour of the hat, where the pigeon takes it, and how many eggs are in it at the end. picks: the answers.
pub struct Cinema { t: f32, plot: [usize; 3], ask: usize, wait: f32, right: u32, pick: Option<usize> }
impl Cinema { pub fn new(g: &mut Game) -> Cinema { if g.clock.hour() < 22.0 { let t = clock::at(g.clock.today(), 22.0); g.set_time(t); } let r = |g: &mut Game| (g.fun.r() * 2.99) as usize; let plot = [r(g), r(g), r(g)]; g.say(t!("The hat and the pigeon"), t!("A silent film, hand-tinted, in six scenes. Look closely: there are three questions afterwards."), 6.0); Cinema { t: -3.0, plot, ask: 0, wait: 0.0, right: 0, pick: None } } }
/// The three questions, each with its answers.
fn question(k: usize) -> (&'static str, [&'static str; 3]) { [("What colour was the hat?", ["Red", "Yellow", "Blue"]), ("Where did the pigeon land with it?", ["On a street lamp", "On Columbus’s finger", "On a tram"]), ("How many eggs were in the hat?", ["One", "Two", "Three"])][k] }
impl Pastime for Cinema {
    fn step(&mut self, g: &mut Game, dt: f32, _i: &Input) -> bool {
        let was = self.t; self.t += dt; if was < 0.0 && self.t >= 0.0 { g.hear("click", 0.8); } if self.t > 0.0 && self.t < SCENE * SCENES as f32 && (was / 0.48) as i32 != (self.t / 0.48) as i32 { let k = (self.t / 0.48) as usize; let r = [0, 7, 4, 7, 5, 9, 7, 4, 2, 7, 5, 4, 0, 4, 7, 12]; if k % 8 != 7 { g.tone(1, 262.0 * 2f32.powf(r[(k * 5 + k / 16) % 16] as f32 / 12.0), 0.22); } }
        let s = on_lawn(g, 0.0, 0.0, 0.0); (g.me.x, g.me.z) = (s.x, s.z); g.me.yaw = WAY; g.me.v = 0.0; g.me.h = 0.0; g.act.own.sits = Some([s.x, s.y, s.z, WAY]); let at = canvas(g); let eye = on_lawn(g, 0.9, 2.0, -3.4); g.film_from(eye, at - Vec3::Y * 0.6, 50.0, dt);
        if self.wait > 0.0 { self.wait -= dt; if self.wait <= 0.0 { self.ask += 1; self.pick = None; } } if self.ask >= 3 { let pts = self.right * 40; g.finish(self.right >= 2, pts, t!("The end"), t!("{0} of 3 answers right. {1} points.", self.right, pts)); return true; } false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) { use KeyCode::*; if self.t < SCENE * SCENES as f32 || self.pick.is_some() { return; } let k = match c { Digit1 | KeyA => 0, Digit2 | KeyS => 1, Digit3 | KeyD => 2, _ => return }; self.pick = Some(k); self.wait = 1.4; if k == self.plot[self.ask] { self.right += 1; g.hear("ding", 0.6); } else { g.hear("click", 0.6); } }
    fn draw(&self, g: &Game, d: &mut Draw) { film(g, d, self.t, self.plot); }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, h: f32, u: f32) {
        if self.t < 0.0 { return; } if self.t < SCENE * SCENES as f32 { let l = [t!("The hat and the pigeon"), t!("A gentleman walks down La Rambla in his new hat."), t!("A pigeon needs a house."), t!("Half the town runs after it."), t!("The pigeon looks for a quiet place."), t!("The gentleman lets it be. Summer has begun.")]; let s = &l[(self.t / SCENE) as usize % SCENES]; let long = p.l.wide(s, 24.0 * u) + 50.0 * u; p.plate(w / 2.0 - long / 2.0, h * 0.80, long, 52.0 * u, 12.0 * u); p.centred(w / 2.0, h * 0.80 + 34.0 * u, 24.0 * u, s, [1.0; 4]); return; }
        let k = self.ask.min(2); let (q, l) = question(k); p.plate(w / 2.0 - 300.0 * u, h - 270.0 * u, 600.0 * u, 190.0 * u, 16.0 * u); p.centred(w / 2.0, h - 270.0 * u + 40.0 * u, 26.0 * u, tr(q), [1.0; 4]); for (i, a) in l.iter().enumerate() { let y = h - 270.0 * u + (80.0 + 36.0 * i as f32) * u; let c = match self.pick { Some(_) if i == self.plot[k] => ink(0x3ad27a, 1.0), Some(j) if i == j => ink(0xe0483e, 1.0), _ => [0.9, 0.92, 0.95, 1.0] }; p.centred(w / 2.0, y, 21.0 * u, &format!("{}   {}", i + 1, tr(a)), c); }
    }
    fn keys(&self) -> Vec<(&'static str, String)> { if self.t < SCENE * SCENES as f32 { vec![] } else { vec![("1 2 3", t!("answer"))] } }
    fn plan(&self) -> bool { false }
    fn bot(&self, _g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) { use KeyCode::*; (vec![], if self.t > SCENE * SCENES as f32 + 0.5 && self.pick.is_none() && self.ask < 3 { vec![[Digit1, Digit2, Digit3][self.plot[self.ask]]] } else { vec![] }) }
}
/// One picture of the film, laid on the screen in flat pieces, nearer the seats the later they are drawn.
fn film(g: &Game, d: &mut Draw, t: f32, plot: [usize; 3]) {
    if !(0.0..SCENE * SCENES as f32).contains(&t) { return; } let c = canvas(g); let q = Quat::from_rotation_y(-WAY); let mut z = 0.10; let flicker = 0.92 + 0.08 * hash((t * 18.0) as i32, 3); let mut r = |x: f32, y: f32, w: f32, h: f32, col: [f32; 3]| { let (x0, x1) = ((x - w).max(-W), (x + w).min(W)); let (y0, y1) = ((y - h).max(-H), (y + h).min(H)); if x1 > x0 && y1 > y0 { z += 0.002; d.block(c + q * Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, z), q, [(x1 - x0) / 2.0, (y1 - y0) / 2.0, 0.001], 25, col.map(|v| v * flicker)); } };
    let k = (t / SCENE) as usize; let s = t % SCENE; let hat = HATS[plot[0]]; let dark = [0.05, 0.045, 0.04]; let grey = |v: f32| [v, v * 0.95, v * 0.85];
    r(0.0, 0.0, W, H, grey(0.55)); if (1..5).contains(&k) { r(0.0, -2.55, W, 0.45, grey(0.22)); }
    // a street: houses and trees go by
    let street = |r: &mut dyn FnMut(f32, f32, f32, f32, [f32; 3]), go: f32| { for j in 0..9 { let x = (j as f32 * 2.1 - go * 0.5).rem_euclid(18.9) - 9.0; let h = 1.2 + 0.7 * hash(j, 8); r(x, -2.1 + h, 1.0, h, grey(0.36 + 0.10 * hash(j, 9))); for a in 0..2 { for b in 0..3 { r(x - 0.4 + a as f32 * 0.8, -1.5 + b as f32 * 0.8, 0.16, 0.24, grey(0.15)); } } } for j in 0..5 { let x = (j as f32 * 3.7 - go).rem_euclid(18.5) - 9.0; r(x, -1.5, 0.07, 0.7, grey(0.10)); r(x, -0.4, 0.75, 0.6, grey(0.17)); } };
    let man = |r: &mut dyn FnMut(f32, f32, f32, f32, [f32; 3]), x: f32, t: f32, hat: Option<[f32; 3]>, tall: f32| { let a = (t * 7.0).sin() * 0.22; r(x + a, -2.0, 0.09, 0.35 * tall, dark); r(x - a, -2.0, 0.09, 0.35 * tall, dark); r(x, -1.65 + 0.5 * tall, 0.24, 0.52 * tall, dark); r(x, -1.65 + 1.25 * tall, 0.19, 0.21, grey(0.80)); if let Some(c) = hat { let y = -1.65 + 1.25 * tall + 0.2; r(x, y, 0.36, 0.045, c); r(x, y + 0.2, 0.21, 0.17, c); } };
    let bird = |r: &mut dyn FnMut(f32, f32, f32, f32, [f32; 3]), x: f32, y: f32, t: f32, fly: bool| { r(x, y, 0.32, 0.15, grey(0.13)); r(x + 0.32, y + 0.14, 0.12, 0.11, grey(0.10)); r(x + 0.47, y + 0.12, 0.06, 0.03, [0.6, 0.35, 0.05]); if fly { let f = (t * 11.0).sin(); r(x - 0.05, y + 0.22 * f, 0.20, 0.08 + 0.16 * f.abs(), grey(0.24)); } };
    let top = |r: &mut dyn FnMut(f32, f32, f32, f32, [f32; 3]), x: f32, y: f32, s: f32| { r(x, y, 0.38 * s, 0.05 * s, hat); r(x, y + 0.22 * s, 0.22 * s, 0.19 * s, hat); };
    match k {
        0 => { r(0.0, 0.0, W - 0.25, H - 0.25, dark); r(0.0, 0.0, W - 0.35, H - 0.35, grey(0.62)); top(&mut r, -1.6, -0.7, 3.4); bird(&mut r, 1.6, -0.2, t, false); r(1.5, -0.62, 0.05, 0.28, [0.6, 0.35, 0.05]); r(1.7, -0.62, 0.05, 0.28, [0.6, 0.35, 0.05]); }
        1 => { street(&mut r, s * 1.6); man(&mut r, -2.6 + s * 0.5, s, Some(hat), 1.0); }
        2 => { street(&mut r, 12.8); let had = s > 4.0; man(&mut r, 1.0, if had { 0.0 } else { 0.4 }, if had { None } else { Some(hat) }, 1.0); let q = if had { (s - 4.0) / 4.0 } else { 1.0 - s / 4.0 }; let (x, y) = (if had { 1.0 + q * 5.0 } else { 1.0 - q * 6.0 }, 0.15 + q * q * 2.4); if had { top(&mut r, x, y - 0.42, 1.0); } bird(&mut r, x, y, t, true); }
        3 => { street(&mut r, s * 4.0); let x = 2.6; top(&mut r, x, 0.9 + (s * 2.0).sin() * 0.2, 1.0); bird(&mut r, x, 1.32 + (s * 2.0).sin() * 0.2, t, true); man(&mut r, 0.6, s * 1.6, None, 1.0); for j in 0..4 { man(&mut r, -0.6 - j as f32 * 1.05, s * 1.6 + j as f32, if j == 1 { Some(dark) } else { None }, [0.8, 1.05, 0.6, 0.95][j]); } }
        4 => { let (x, y) = match plot[1] { 0 => { r(0.5, -0.9, 0.08, 1.4, dark); r(0.5, 0.55, 0.9, 0.05, dark); for e in [-1.0f32, 1.0] { r(0.5 + 0.8 * e, 0.35, 0.16, 0.2, [0.95, 0.8, 0.45]); } (0.5, 0.65) } 1 => { r(0.0, -1.3, 0.22, 1.1, grey(0.25)); r(0.0, -0.15, 0.45, 0.08, grey(0.2)); r(0.0, 0.35, 0.17, 0.45, dark); r(0.0, 0.95, 0.13, 0.14, dark); r(0.45, 0.62, 0.45, 0.06, dark); (0.75, 0.74) } _ => { let x = -0.4 + s * 0.15; r(x, -1.35, 2.3, 0.75, grey(0.30)); for j in 0..5 { r(x - 1.8 + j as f32 * 0.9, -1.05, 0.33, 0.28, grey(0.70)); } r(x, -0.55, 2.4, 0.08, dark); for e in [-1.0f32, 1.0] { r(x + 1.4 * e, -2.2, 0.28, 0.18, dark); } r(x, 0.2, 0.03, 0.7, dark); (x + 0.8, -0.47) } }; let q = (s / 3.0).min(1.0); let (bx, by) = (-5.0 + (x + 5.0) * q, y + 0.42 + (1.0 - q) * 1.9); top(&mut r, bx, by - 0.40, 1.0); bird(&mut r, bx, by + 0.12, t, q < 1.0); }
        _ => { r(0.0, 0.0, W, H, grey(0.62)); r(0.0, -1.75, W, 0.16, grey(0.18)); r(0.0, -1.35, 2.2, 0.10, hat); r(0.0, -0.62, 1.35, 0.75, hat); let n = plot[2] + 1; r(0.0, 0.12, 1.35, 0.06, dark); for j in 0..n { let x = (j as f32 - (n - 1) as f32 / 2.0) * 0.72; r(x, 0.40, 0.25, 0.27, grey(0.93)); r(x, 0.72, 0.16, 0.10, grey(0.93)); } bird(&mut r, 2.4, 0.9 + (s * 2.0).sin() * 0.05, t, true); if s > 6.0 { let k = (s - 6.0) / 2.0; r(0.0, H * (2.0 - k), W, H, dark); r(0.0, -H * (2.0 - k), W, H, dark); } }
    }
}
/// The seats: across and back from the player's. Theirs stays free.
fn seats() -> impl Iterator<Item = (usize, f32, f32)> { (0..40usize).map(|k| (k, (k % 8) as f32 * 1.15 - 4.6 + if k % 8 >= 4 { 1.15 } else { 0.0 }, 5.4 - (k / 8) as f32 * 1.9)) }
/// Screen, deckchairs and the lamps of the projector.
pub fn screen(g: &Game, d: &mut Draw) {
    if !(open(CINEMA, &Clock { t: clock::at(g.clock.today(), 21.0) }, false) && g.clock.hour() > 18.0) { return; } let q = Quat::from_rotation_y(-WAY); let c = canvas(g); let r = q * Vec3::X; let f = q * Vec3::NEG_Z; d.block(c, q, [W + 0.15, H + 0.15, 0.05], 0, [0.75, 0.74, 0.70]); d.block(c + f * 0.08, q, [W + 0.3, H + 0.3, 0.03], 0, [0.03; 3]); for e in [-1.0f32, 1.0] { let b = c + r * (W + 0.2) * e; d.tube(b - Vec3::Y * (H + 2.2), b + Vec3::Y * H, 0.09, 0.09, 3, [0.25, 0.26, 0.27]); d.tube(b + f * 2.2 - Vec3::Y * (H + 2.2), b + Vec3::Y * H * 0.4, 0.05, 0.05, 3, [0.25, 0.26, 0.27]); d.block(b - Vec3::Y * (H - 0.4) + r * 0.7 * e - f * 0.3, q, [0.35, 0.9, 0.30], 0, [0.03; 3]); }
    for (k, x, z) in seats().chain([(40, 0.0, 0.0)]) { let p = on_lawn(g, x, 0.0, z); let col = [[0.60, 0.10, 0.06], [0.08, 0.25, 0.42], [0.75, 0.62, 0.32]][k % 3]; let at = |a: f32, y: f32, b: f32| p + r * a + f * b + Vec3::Y * y; for e in [-0.30f32, 0.30] { d.tube(at(e, 0.0, 0.42), at(e, 0.95, -0.50), 0.018, 0.018, 2, [0.45, 0.30, 0.15]); d.tube(at(e, 0.0, -0.45), at(e, 0.48, 0.45), 0.018, 0.018, 2, [0.45, 0.30, 0.15]); } sheet(d, [at(-0.28, 0.46, 0.42), at(0.28, 0.46, 0.42), at(0.28, 0.38, -0.08), at(-0.28, 0.38, -0.08)], 0, col); sheet(d, [at(-0.28, 0.38, -0.08), at(0.28, 0.38, -0.08), at(0.28, 0.93, -0.48), at(-0.28, 0.93, -0.48)], 0, col); }
    let p = on_lawn(g, 3.2, 0.0, -4.2); d.block(p + Vec3::Y * 0.5, q, [0.4, 0.5, 0.4], 0, [0.05, 0.05, 0.06]); d.block(p + Vec3::Y * 1.12, q, [0.22, 0.13, 0.28], 0, [0.12, 0.12, 0.13]); d.orb(p + Vec3::Y * 1.12 + f * 0.30, 0.05, [0.9, 0.9, 0.8]);
}
/// Who has come to the film, and who looks after the boats.
pub fn crowd(g: &Game, l: &mut Vec<Actor>) { row::rowers(g, l); if !g.leisure_open(CINEMA) && !matches!(&g.leisure.on, Some(_) if g.leisure.kind == CINEMA) || (LAWN[0] - g.cam.pos.x).hypot(LAWN[1] - g.cam.pos.z) > 90.0 { return; } let day = g.clock.today() as i32; if g.clock.hour() < 22.0 { // music first, until it is dark enough
        for (k, x, gest) in [(0u32, -1.6f32, "guitar"), (1, 0.0, "fiddle"), (2, 1.6, "drum")] { l.push(g.somebody(110 + k, day * 5 + k as i32 * 29, on_lawn(g, x, 0.0, FAR - 1.6), WAY + std::f32::consts::PI, 0.0, 0.0, Some(gest))); } } for (k, x, z) in seats() { if hash(k as i32, day) < 0.35 { continue; } l.push(g.somebody(60 + k as u32, day + k as i32 * 7, on_lawn(g, x, 0.0, z), WAY, 0.0, 0.0, Some("sit"))); } }
