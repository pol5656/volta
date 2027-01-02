// The first thing one sees: the name of the game over the city, which goes on meanwhile, and a list to click on.
// Esc brings it back from the street. What is chosen here is kept with the progress. A part of the game (game.rs) of its own.
use super::*;
use crate::game::quest::wrap;
use crate::game::ui::{ink, unit, KEYS};
use crate::lang::tr;
use crate::scale::MODES;
use crate::t;
use crate::vendor;
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Page { Main, Options(u8), Keys }
/// What can be chosen, besides what the game itself keeps (light, language, sound).
#[derive(Clone, PartialEq, Debug)] pub struct Opts { /** whose way of enlarging the picture: 0 the game's own, then vendor::NAMES */ pub maker: usize, /** pictures made up between two drawn ones */ pub between: usize, pub sharp: f32, /** the player chose how many dots are drawn: nothing changes it behind their back */ pub fixed: bool, pub vsync: bool, pub full: bool, pub rate: bool, pub music: f32, pub sense: f32, pub flip: bool }
impl Default for Opts { fn default() -> Opts { Opts { maker: 0, between: 0, sharp: 0.5, fixed: false, vsync: true, full: false, rate: false, music: 1.0, sense: 1.0, flip: false } } }
impl Opts {
    pub fn to_json(&self) -> Value { json!({ "maker": vendor::NAMES[self.maker], "between": self.between, "sharp": self.sharp, "fixed": self.fixed, "vsync": self.vsync, "full": self.full, "rate": self.rate, "music": self.music, "sense": self.sense, "flip": self.flip }) }
    pub fn from_json(j: &Value) -> Opts { let d = Opts::default(); let f = |k: &str, d: f32, a: f32, b: f32| j[k].as_f64().map_or(d, |v| (v as f32).clamp(a, b)); let b = |k: &str, d: bool| j[k].as_bool().unwrap_or(d); Opts { maker: j["maker"].as_str().and_then(|n| vendor::NAMES.iter().position(|q| *q == n)).unwrap_or(0), between: j["between"].as_u64().unwrap_or(0).min(5) as usize, sharp: f("sharp", d.sharp, 0.0, 1.0), fixed: b("fixed", d.fixed), vsync: b("vsync", d.vsync), full: b("full", d.full), rate: b("rate", d.rate), music: f("music", d.music, 0.0, 1.0), sense: f("sense", d.sense, 0.2, 3.0), flip: b("flip", d.flip) } }
}
pub struct Front {
    pub page: Option<Page>, at: usize, /** nobody has played yet */ first: bool, /** there is a window: without one nothing is hidden or held up */ pub live: bool, pub quit: bool,
    /** how much hides the city while it is not all there */ pub veil: f32, arriving: bool, waited: f32, /** how far it has come, for the bar */ part: f32, t: f32, hold: bool, pub opts: Opts, /** whose enlarging was asked for last */ served: usize, /** the clock was right when the list came up */ right: bool,
}
impl Default for Front { fn default() -> Front { Front { page: None, at: 0, first: false, live: false, quit: false, veil: 0.0, arriving: false, waited: 0.0, part: 0.0, t: 0.0, hold: false, opts: Opts::default(), served: 0, right: false } } }

#[derive(Clone, Copy, PartialEq, Debug)] enum Id { Play, Options, Keys, Quit, Back, Maker, Scale, Between, Sharp, Light, Vsync, Full, Rate, Volume, Music, Phones, Sense, Flip, View, Tongue, Hour }
enum Kind { Go, Pick(String), Slide(f32, String) }
struct Row { id: Id, name: String, about: String, kind: Kind }
const TABS: [&str; 4] = ["Graphics", "Sound", "Controls", "Game"];
const SCALES: [&str; 6] = ["Off, four samples a dot", "Whole size, only smoother", "Quality", "Balanced", "Fast", "Fastest"];

impl Game {
    /// The list before the first ride, over the city.
    pub fn front_first(&mut self) { self.front.live = true; self.front.first = true; self.help = false; self.front.page = Some(Page::Main); self.arrive(); }
    pub fn front_open(&mut self) { self.front.right = (crate::clock::Clock::real().t - self.clock.t).abs() < 90.0; self.keys.clear(); self.look_back(false); self.front.page = Some(Page::Main); self.front.at = 0; self.hear("click", 0.4); }
    /// Hides the city until the streets round the player are there.
    pub fn arrive(&mut self) { if !self.front.live { return; } self.front.arriving = true; self.front.veil = 1.0; self.front.waited = 0.0; self.front.part = 0.0; }
    fn arrived(&mut self) -> bool { let (x, z) = (cell_of(self.at[0]), cell_of(self.at[1])); let (mut all, mut here) = (0, 0); for a in -WINDOW..=WINDOW { for b in -WINDOW..=WINDOW { let k = (x + a, z + b); if self.exist.contains(&k) { all += 1; here += self.cells.contains_key(&k) as i32; } } } self.front.part = self.front.part.max(here as f32 / all.max(1) as f32); here == all && self.sites.idle() }
    /// True while the game stands still: the list is open, or the city is not there yet.
    pub fn front_tick(&mut self, dt: f32) -> bool {
        self.front.t += dt; if self.front.arriving { self.front.waited += dt; if self.arrived() && self.front.waited > 0.25 || self.front.waited > 25.0 { self.front.arriving = false; } } else if self.front.veil > 0.0 { self.front.veil = (self.front.veil - dt * 1.3).max(0.0); }
        let wait = self.front.arriving; if self.front.page.is_none() && !wait { return false; }
        self.stream(false); self.prepare_sites(dt); if self.front.first && self.front.page.is_some() {
            // the town lives its day; the player's turn has not come
            self.time += dt as f64; self.clock.t += dt as f64; self.weather(dt); self.week = crate::clock::week(&self.clock, self.rain > 0.3); self.keep_lanes(dt); self.birds_tick(dt); self.season_tick(dt); self.lights_tick(dt); self.near_lamps(); self.town_on(dt); self.light_on(dt); let [x, z] = self.at; let a = self.front.t * 0.035 + 2.2; let (r, y) = (74.0, self.land.height(x, z) + 47.0); let eye = Vec3::new(x + a.cos() * r, y, z + a.sin() * r); let to = Vec3::new(x, y - 34.0, z) - eye;
            // the street stands a little to the right, beside the list
            self.cam = Camera { pos: eye, yaw: to.x.atan2(-to.z) - 0.22, pitch: (to.y / to.x.hypot(to.z)).atan(), roll: 0.0, fov: 52.0 };
        }
        self.listen(dt); true
    }
    /// Somebody else's way of enlarging, as the options want it. True if it must show the pictures itself.
    pub fn suit(&mut self) -> bool {
        let Some(g) = &mut self.gpu else { return false }; let want = if self.scaling > 0 { self.front.opts.maker } else { 0 }; if g.gone { g.enlarge_with(0); } else if want != self.front.served { self.front.served = want; g.enlarge_with(if vendor::has(want) { want } else { 0 }); } g.vendor.as_ref().is_some_and(|v| v.wants(self.front.opts.between))
    }
    fn front_play(&mut self) { self.front.page = None; if std::mem::take(&mut self.front.first) { self.time = self.time.max(0.0); self.arrive(); } let now = crate::clock::Clock::real().t; /* whoever plays in real time goes on in real time, but not off a train or a bus that runs */ if std::mem::take(&mut self.front.right) && self.deep.is_none() && matches!(self.me.on, Where::Street | Where::Room | Where::Perch) && now - self.clock.t > 60.0 { self.set_time(now); } self.save(); }
    fn rows(&self) -> Vec<Row> {
        let o = &self.front.opts; let go = |id, name: &str, about: &str| Row { id, name: tr(name).into(), about: tr(about).into(), kind: Kind::Go }; let pick = |id, name: &str, value: String, about: String| Row { id, name: tr(name).into(), about, kind: Kind::Pick(value) }; let slide = |id, name: &str, v: f32, t: String, about: &str| Row { id, name: tr(name).into(), about: tr(about).into(), kind: Kind::Slide(v, t) }; let yes = |b: bool| tr(if b { "yes" } else { "no" }).to_string(); let back = || go(Id::Back, "Back", "");
        match self.front.page { None => Vec::new(),
            Some(Page::Main) => vec![if self.front.first { go(Id::Play, "Play", "Out into the street, where you left off.") } else { go(Id::Play, "Go on", "Back to the street.") }, go(Id::Options, "Options", "Graphics, sound, controls and language."), go(Id::Keys, "Keys", "What every key does."), go(Id::Quit, "Quit", "What you have done is kept.")],
            Some(Page::Keys) => vec![back()],
            Some(Page::Options(0)) => { let v = if o.maker == 0 { tr("Volta, for every card").to_string() } else { vendor::NAMES[o.maker].to_string() }; let most = vendor::between(o.maker);
                vec![pick(Id::Maker, "Upscaling", v, vendor::about(o.maker)), pick(Id::Scale, "Dots drawn", tr(SCALES[self.scaling]).into(), match self.scaling { 0 => t!("No enlarging: every dot is drawn, and its edges four times. The heaviest."), k => t!("The city is drawn at {} % of the width and height, and enlarged from several pictures.", (100.0 / MODES[k].1).round() as i32) }),
                    pick(Id::Between, "Frame generation", match o.between.min(most) { 0 => tr("off").into(), n => format!("×{}", n + 1) }, if most == 0 { t!("Pictures made up between the drawn ones. Only with DLSS, FSR or XeSS, and a card that can.") } else { t!("Pictures made up between the drawn ones: smoother, but it answers no sooner.") }), slide(Id::Sharp, "Sharpness", o.sharp, format!("{:.0} %", o.sharp * 100.0), "How crisp the enlarged picture is made."),
                    pick(Id::Light, "Light", match self.level { None => t!("automatic ({})", tr(LEVELS[self.now as usize])), Some(k) => tr(LEVELS[k as usize]).into() }, t!("How much is done for the light: shadows, light from the walls, mist. Automatic looks at what the card can do.")), pick(Id::Vsync, "Keep to the screen", yes(o.vsync), t!("As many pictures as the screen shows, and no torn ones.")), pick(Id::Full, "Full screen", yes(o.full), t!("F11 does it too.")), pick(Id::Rate, "Pictures a second", yes(o.rate), t!("Shows them in the corner.")), back()] }
            Some(Page::Options(1)) => vec![slide(Id::Volume, "Sound", self.volume, format!("{:.0} %", self.volume * 100.0), "Everything that is heard."), slide(Id::Music, "Music", o.music, format!("{:.0} %", o.music * 100.0), "The music of the game, of the radio and of the squares."), pick(Id::Phones, "Heard with", if self.phones { t!("headphones") } else { t!("speakers") }, t!("With headphones everything sounds from where it is, behind and above too.")), back()],
            Some(Page::Options(2)) => vec![slide(Id::Sense, "Speed of the mouse", (o.sense - 0.2) / 2.8, format!("{:.0} %", o.sense * 100.0), "How far the view turns."), pick(Id::Flip, "Up and down", if o.flip { t!("the other way round") } else { t!("as the mouse goes") }, t!("Whether the view rises when the mouse does.")), pick(Id::View, "Seen", if self.bike.view == 0 { t!("through your own eyes") } else { t!("from behind") }, t!("V changes it on the way, and the wheel goes nearer or further.")), go(Id::Keys, "Keys", "What every key does."), back()],
            Some(Page::Options(_)) => vec![pick(Id::Tongue, "Language", crate::lang::NAMES[crate::lang::now()].into(), t!("I changes it on the way.")), pick(Id::Hour, "Hour", self.clock.text(), t!("An hour earlier or later. U goes back to the real time in Barcelona.")), back()],
        }
    }
    /// Where the panel, the tabs and the lines stand.
    fn front_places(&self, w: f32, h: f32, u: f32) -> ([f32; 4], Vec<[f32; 4]>, Vec<[f32; 4]>) {
        let n = self.rows().len() as f32; let x = (70.0 * u).min(w * 0.06); match self.front.page {
            Some(Page::Options(_)) => { let wide = (760.0 * u).min(w * 0.88); let tall = (n * 52.0 + 190.0) * u; let y = ((h - tall) / 2.0).max(8.0); let t = (wide - 40.0 * u) / 4.0; ([x, y, wide, tall], (0..4).map(|i| [x + 20.0 * u + t * i as f32, y + 18.0 * u, t, 44.0 * u]).collect(), (0..n as usize).map(|i| [x + 20.0 * u, y + (80.0 + 52.0 * i as f32) * u, wide - 40.0 * u, 46.0 * u]).collect()) }
            Some(Page::Keys) => { let wide = (700.0 * u).min(w * 0.88); let tall = (KEYS.len() as f32 * 27.0 + 110.0) * u; let y = ((h - tall) / 2.0).max(8.0); ([x, y, wide, tall], Vec::new(), vec![[x + 20.0 * u, y + tall - 62.0 * u, wide - 40.0 * u, 46.0 * u]]) }
            _ => { let y = h * 0.44; ([x, y, 400.0 * u, n * 62.0 * u], Vec::new(), (0..n as usize).map(|i| [x, y + 62.0 * i as f32 * u, 400.0 * u, 54.0 * u]).collect()) }
        }
    }
    fn bar(r: &[f32; 4], u: f32) -> [f32; 2] { [r[0] + r[2] * 0.5, r[2] * 0.5 - 84.0 * u] }
    /// The mouse moves over the list, or is pressed (Some(true)) or let go on it.
    pub fn front_mouse(&mut self, press: Option<bool>) {
        let Some(g) = &self.gpu else { return }; let s = g.size; let u = unit(s); let (_, tabs, rows) = self.front_places(s[0] as f32, s[1] as f32, u); let q = self.mouse; let on = |r: &[f32; 4]| q[0] >= r[0] && q[0] <= r[0] + r[2] && q[1] >= r[1] && q[1] <= r[1] + r[3]; if press == Some(false) { if std::mem::take(&mut self.front.hold) { self.save(); } return; }
        if !self.front.hold { if let Some(i) = rows.iter().position(on) { self.front.at = i; } else if let Some(i) = tabs.iter().position(on).filter(|_| press == Some(true)) { self.hear("click", 0.4); self.front.page = Some(Page::Options(i as u8)); self.front.at = 0; return; } else if press == Some(true) { return; } else { return; } }
        let Some(r) = rows.get(self.front.at) else { return }; let l = self.rows(); let Some(row) = l.get(self.front.at) else { return }; let id = row.id;
        match row.kind { Kind::Slide(..) => if press == Some(true) || self.front.hold { let b = Self::bar(r, u); if !self.front.hold && q[0] < b[0] - 20.0 * u { return; } self.front.hold = true; self.slide(id, ((q[0] - b[0]) / b[1]).clamp(0.0, 1.0)); } Kind::Go => if press == Some(true) { self.turn(id, 1); } Kind::Pick(_) => if press == Some(true) { self.turn(id, if q[0] > r[0] + r[2] * 0.5 && q[0] < r[0] + r[2] * 0.58 { -1 } else { 1 }); } }
    }
    pub fn front_key(&mut self, c: KeyCode) {
        use KeyCode::*; let l = self.rows(); let n = l.len().max(1); let Some(r) = l.get(self.front.at.min(n - 1)) else { return }; let id = r.id; let v = if let Kind::Slide(v, _) = r.kind { Some(v) } else { None }; let go = matches!(r.kind, Kind::Go);
        match c { ArrowUp | KeyW => { self.front.at = (self.front.at + n - 1) % n; self.hear("click", 0.2); } ArrowDown | KeyS => { self.front.at = (self.front.at + 1) % n; self.hear("click", 0.2); } ArrowLeft | KeyA if !go => match v { Some(v) => self.slide(id, (v - 0.05).max(0.0)), None => self.turn(id, -1) }, ArrowRight | KeyD if !go => match v { Some(v) => self.slide(id, (v + 0.05).min(1.0)), None => self.turn(id, 1) }, Enter | NumpadEnter | Space | KeyE if v.is_none() => self.turn(id, 1), Tab => if let Some(Page::Options(k)) = self.front.page { self.front.page = Some(Page::Options((k + 1) % 4)); self.front.at = 0; }, Escape | Backspace => self.front_back(), _ => {} }
    }
    fn front_back(&mut self) { self.hear("click", 0.4); match self.front.page { Some(Page::Main) if self.front.first => {} Some(Page::Main) => self.front_play(), _ => { self.front.at = 0; self.front.page = Some(Page::Main); } } }
    fn slide(&mut self, id: Id, v: f32) { let o = &mut self.front.opts; match id { Id::Sharp => o.sharp = v, Id::Music => { o.music = v; if let Some(s) = &mut self.sound { s.music(v); } } Id::Sense => o.sense = 0.2 + v * 2.8, Id::Volume => { self.volume = v; if let Some(s) = &mut self.sound { s.level = v; } } _ => {} } }
    fn turn(&mut self, id: Id, d: i32) {
        let round = |v: usize, n: usize| (v as i32 + d).rem_euclid(n as i32) as usize; self.hear("click", 0.4); let o = &mut self.front.opts;
        match id {
            Id::Play => return self.front_play(), Id::Options => { self.front.page = Some(Page::Options(0)); self.front.at = 0; } Id::Keys => { self.front.page = Some(Page::Keys); self.front.at = 0; } Id::Back => return self.front_back(), Id::Quit => { self.save(); self.front.quit = true; }
            Id::Maker => { o.maker = round(o.maker, vendor::NAMES.len()); o.between = o.between.min(vendor::between(o.maker)); if o.maker > 0 && self.scaling == 0 { self.scaling = 2; } } Id::Scale => { self.scaling = round(self.scaling, MODES.len()); o.fixed = true; if self.scaling == 0 { o.maker = 0; o.between = 0; } } Id::Between => o.between = round(o.between, vendor::between(o.maker) + 1),
            Id::Light => { let k = round(self.level.map_or(0, |l| l as usize + 1), 5); self.level = k.checked_sub(1).map(|l| l as u8); if let Some(l) = self.level { self.now = l; } } Id::Vsync => o.vsync = !o.vsync, Id::Full => o.full = !o.full, Id::Rate => o.rate = !o.rate, Id::Flip => o.flip = !o.flip,
            Id::Phones => { self.phones = !self.phones; if let Some(s) = &mut self.sound { s.phones(self.phones); } } Id::View => self.bike.view = 1 - self.bike.view, Id::Tongue => { crate::lang::set(round(crate::lang::now(), 3)); self.folk.arrive(); self.about_t = 0; } Id::Hour => { self.set_time(self.clock.t + 3600.0 * d as f64); self.fade = 0.0; } _ => {}
        }
        self.save();
    }

    // ---------- the picture
    /// What hides the city: the blocks of the Eixample from above, and how much of it has come.
    pub fn write_veil(&self, p: &mut Pen, w: f32, h: f32, u: f32) {
        let a = self.front.veil; if a <= 0.0 { return; } let a = a * a * (3.0 - 2.0 * a); p.fall(-2.0, -2.0, w + 4.0, h + 4.0, 0.0, [0.10, 0.27, 0.30, a], [0.03, 0.07, 0.10, a]); let s = 118.0 * u; let (nx, ny) = ((w / s) as i32 + 1, (h / s) as i32 + 1); for i in 0..=nx { for j in 0..=ny { let lit = (i * 7 + j * 13) % 11 == (self.front.t * 1.5) as i32 % 11; p.round(i as f32 * s - s * 0.3, j as f32 * s - s * 0.4, s * 0.8, s * 0.8, s * 0.17, [1.0, 1.0, 1.0, if lit { 0.05 } else { 0.028 } * a]); } }
        if !self.front.arriving { return; } let t = t!("The city is coming…"); let (x, y, l) = if self.front.page.is_some() { (w - 400.0 * u, h - 74.0 * u, 320.0 * u) } else { ((w - 420.0 * u) / 2.0, h * 0.54, 420.0 * u) }; p.text(x, y - 12.0 * u, 18.0 * u, &t, [1.0, 1.0, 1.0, 0.85]); p.round(x, y, l, 6.0 * u, 3.0 * u, [1.0, 1.0, 1.0, 0.16]); p.round(x, y, (l * self.front.part).max(6.0 * u), 6.0 * u, 3.0 * u, ink(0x37c6bd, 1.0));
    }
    pub fn write_front(&self, p: &mut Pen, w: f32, h: f32, u: f32) {
        let Some(page) = self.front.page else { return }; let white = [1.0; 4]; let grey = [0.82, 0.86, 0.89, 1.0]; let (b, tabs, places) = self.front_places(w, h, u); let rows = self.rows();
        for i in 0..160 { let k = i as f32 / 160.0; let x = |i: i32| (w * 0.62 / 160.0 * i as f32).round(); p.rect(x(i), 0.0, x(i + 1) - x(i), h, [0.02, 0.05, 0.07, 0.72 * (1.0 - k) * (1.0 - k)]); }
        if page == Page::Main { p.title(b[0] + 2.0 * u, h * 0.27, 92.0 * u, "Volta", 1.0); p.title(b[0] + 6.0 * u + p.l.wide("Volta", 92.0 * u) + 16.0 * u, h * 0.27, 34.0 * u, "Enhanced", 0.92); p.round(b[0] + 4.0 * u, h * 0.27 + 20.0 * u, 74.0 * u, 5.0 * u, 2.5 * u, ink(0xffd000, 1.0)); p.title(b[0] + 4.0 * u, h * 0.27 + 58.0 * u, 20.0 * u, &format!("Barcelona  ·  {}  ·  {}", self.clock.date(), self.clock.text()), 0.95); } else { p.plate(b[0], b[1], b[2], b[3], 18.0 * u); }
        if let Page::Options(k) = page { for (i, r) in tabs.iter().enumerate() { let on = i == k as usize; if on { p.round(r[0], r[1], r[2], r[3], 11.0 * u, ink(0x007b75, 1.0)); } p.centred(r[0] + r[2] / 2.0, r[1] + 29.0 * u, 20.0 * u, tr(TABS[i]), if on { white } else { grey }); } }
        if page == Page::Keys { let s = 27.0 * u; for (i, (a, t)) in KEYS.iter().enumerate() { let y = b[1] + 38.0 * u + i as f32 * s; p.text(b[0] + 26.0 * u, y, 17.0 * u, crate::lang::known(a), ink(0xffd46b, 1.0)); p.text(b[0] + 222.0 * u, y, 17.0 * u, tr(t), [1.0, 1.0, 1.0, 0.95]); } }
        for (i, (r, q)) in places.iter().zip(&rows).enumerate() {
            let on = i == self.front.at; if on { p.round(r[0], r[1], r[2], r[3], 11.0 * u, if matches!(q.kind, Kind::Go) { ink(0x007b75, 0.96) } else { [1.0, 1.0, 1.0, 0.10] }); }
            if page == Page::Main { p.title(r[0] + 22.0 * u, r[1] + 37.0 * u, 30.0 * u, &q.name, 1.0); continue; } p.text(r[0] + 18.0 * u, r[1] + 30.0 * u, 20.0 * u, &q.name, white); let m = Self::bar(r, u); let y = r[1] + r[3] / 2.0;
            match &q.kind { Kind::Go => {} Kind::Slide(v, t) => { p.round(m[0], y - 3.0 * u, m[1], 6.0 * u, 3.0 * u, [1.0, 1.0, 1.0, 0.2]); p.round(m[0], y - 3.0 * u, (m[1] * v).max(6.0 * u), 6.0 * u, 3.0 * u, ink(0x37c6bd, 1.0)); p.disc(m[0] + m[1] * v, y, 9.0 * u, white); let l = p.l.wide(t, 17.0 * u); p.text(r[0] + r[2] - 14.0 * u - l, y + 6.0 * u, 17.0 * u, t, grey); }
                Kind::Pick(t) => { let (x0, x1) = (r[0] + r[2] * 0.52, r[0] + r[2] - 20.0 * u); let c = if on { ink(0xffd000, 1.0) } else { [1.0, 1.0, 1.0, 0.45] }; for (x, d) in [(x0, -1.0f32), (x1, 1.0)] { p.quad([[x + d * 5.0 * u, y], [x - d * 4.0 * u, y - 8.0 * u], [x - d * 4.0 * u, y + 8.0 * u], [x - d * 4.0 * u, y + 8.0 * u]], c); } let wide = x1 - x0 - 30.0 * u; let z = (wide / p.l.wide(t, 19.0 * u)).min(1.0) * 19.0 * u; p.centred((x0 + x1) / 2.0, y + 6.5 * u, z, t, white); } }
        }
        let Some(q) = rows.get(self.front.at) else { return }; if page == Page::Main { p.title(b[0] + 22.0 * u, b[1] + b[3] + 34.0 * u, 18.0 * u, &q.about, 0.9); } else if let Page::Options(_) = page { for (i, l) in wrap(p.l, &q.about, 17.0 * u, b[2] - 60.0 * u).iter().take(4).enumerate() { p.text(b[0] + 30.0 * u, b[1] + b[3] - (92.0 - 23.0 * i as f32) * u, 17.0 * u, l, grey); } }
    }
}
