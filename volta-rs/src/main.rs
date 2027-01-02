// Volta on wgpu: the same city and the same ride as the browser game, without the browser.
// Cells are built on other threads and sent to the graphics card once; a frame only decides what is near enough to draw.
mod bike;
mod below;
mod body;
mod cell;
mod chart;
mod clock;
mod cloud;
mod flora;
mod feathers;
mod folk;
mod gait;
mod game;
mod hud;
mod lang;
mod fest;
mod metro;
mod life;
mod lobby;
mod models;
mod pack;
mod dress;
mod rays;
mod riders;
mod render;
mod scale;
mod sound;
mod steam;
mod station;
mod band;
mod score;
mod pave;
mod porch;
mod vicenc;
mod steps;
mod town;
mod trail;
mod tram;
mod transit;
mod under;
mod vendor;
mod voices;
mod extra;
mod rooms;
mod bvh;
mod post;
mod wood;
mod wardrobe;
mod year;
mod world;

use game::Game;
use std::sync::Arc;
use std::time::Instant;
use winit::{application::ApplicationHandler, event::*, event_loop::ActiveEventLoop, keyboard::{KeyCode, PhysicalKey}, window::{CursorGrabMode, Fullscreen, Window, WindowAttributes}};

const HELP: &str = "volta-enhanced [options]
  --data DIR        the game's data (default: assets/data if baked, or public/data of this repository)
  --size 1600x900   size of the window or picture
  --at X,Z,YAW      where to start (yaw in degrees)   --start N  one of the starts of the game
  --time T          HH:MM, or morning, noon, golden or night (default: the hour it is in Barcelona)
  --day D           monday to sunday, or YYYY-MM-DD    --rain  --storm  --dry  --snow  the weather
  --season S        spring, summer, autumn or winter: the day on which it is most itself
  --view 0|1        own eyes or from behind            --mute  no sound   --speakers  sound for speakers, not for headphones   --fresh  without the saved progress
  --lang ca|es|en   the language (default: Catalan, or what was chosen last; I changes it in the game)
  --light L         off, low, high or cinema: how much is done for the light (default: what suits the graphics card)
  --scale M         off, whole, quality, balanced, fast or fastest: with how few dots the city is drawn before the
                    picture is enlarged (default: quality; off takes four samples a dot instead)
  --upscaler U      volta (every card), dlss, fsr or xess: who enlarges; the last three on Windows, with the files of a game
                    of yours in volta-rs/upscalers   --between N  pictures made up for each one drawn
  --norays          look for light in the picture alone, without casting rays
  --ownrays         find what rays meet without the circuits that newer cards have for it
  --novsync         as many frames as the graphics card can make
  --shot FILE.png   draw one picture without a window; --map with the map open, --after SECONDS of riding,
                    --fly X,Y,Z,YAW,PITCH from there (Y over the ground, degrees)
                    --do 'foot; key E; hold W 3; wait 2; metro Diagonal' first: a list of steps (see quest.rs, Game::perform)
  --bench SECONDS   ride without a window and report the time a frame takes
  --demo SECONDS    ride by itself in the window, then close and report the frames
  --sim SECONDS     ride without drawing and report where the bike went
  --tape FILE.wav   with --sim, --shot or --bench: keep what would have been heard";

struct Screen { window: Arc<Window>, /* None while an enlarger of somebody else's shows the pictures */ surface: Option<wgpu::Surface<'static>>, config: wgpu::SurfaceConfiguration }
struct App { game: Game, screen: Option<Screen>, instance: wgpu::Instance, /* pictures so far */ drawn: u32, /* the screen can be handed a newer picture before it showed the last */ newest: bool, /* how the window is: whole screen, in step with it */ now: Option<(bool, bool)>, pace: Option<std::time::Duration>, size: [u32; 2], prev: Instant, drag: bool, /* the mouse belongs to the camera */ grab: bool, again: bool, mouse: [f64; 2], error: Option<String>, demo: Option<f32>, times: Vec<f32> }

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let window = Arc::new(el.create_window(WindowAttributes::default().with_title("Volta Enhanced").with_inner_size(winit::dpi::LogicalSize::new(self.size[0], self.size[1]))).map_err(|e| e.to_string())?);
        let surface = self.instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let s = window.inner_size(); let size = [s.width.max(1), s.height.max(1)];
        let adapter = self.game.open(&self.instance, Some(&surface), size)?; let gpu = self.game.gpu.as_ref().unwrap();
        let caps = surface.get_capabilities(&adapter); self.newest = caps.present_modes.contains(&wgpu::PresentMode::Mailbox);
        let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format: gpu.format(), width: size[0], height: size[1], present_mode: wgpu::PresentMode::AutoVsync, desired_maximum_frame_latency: 2, alpha_mode: caps.alpha_modes[0], view_formats: vec![] };
        println!("{} ({:?})", adapter.get_info().name, adapter.get_info().backend);
        self.screen = Some(Screen { window, surface: Some(surface), config }); self.now = None; self.suit(); self.prev = Instant::now(); Ok(())
    }
    /// The window as the options want it: whole screen or not, with the screen's own beat or without.
    fn suit(&mut self) {
        let o = &self.game.front.opts; let want = (o.full, o.vsync); if self.now == Some(want) { return; } let (Some(s), Some(gpu)) = (&mut self.screen, &self.game.gpu) else { return };
        if self.now.map_or(want.0, |n| n.0 != want.0) { s.window.set_fullscreen(want.0.then_some(Fullscreen::Borderless(None))); } self.now = Some(want);
        // Showing the newest whole picture, no faster than the screen, keeps a frame that is a little late from costing two turns of the screen.
        self.pace = s.window.current_monitor().or_else(|| s.window.available_monitors().next()).and_then(|m| m.refresh_rate_millihertz()).filter(|_| want.1 && self.newest).map(|r| std::time::Duration::from_secs_f64(1000.0 / r.max(24000) as f64));
        s.config.present_mode = if want.1 && self.pace.is_some() { wgpu::PresentMode::Mailbox } else if want.1 { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync }; if let Some(f) = &s.surface { f.configure(&gpu.device, &s.config); }
    }
    /// Hands the window to an enlarger that shows its own pictures, or takes it back.
    fn lend(&mut self, own: bool) {
        let (Some(s), Some(gpu)) = (&mut self.screen, &mut self.game.gpu) else { return }; let size = [s.config.width, s.config.height]; let between = self.game.front.opts.between;
        if own { let v = gpu.vendor.as_mut().unwrap(); let most = vendor::between(v.maker()); if v.shows() == Some((size, between.min(most))) && gpu.paper.is_some() { return; } if s.surface.is_some() { gpu.device.poll(wgpu::Maintain::Wait); s.surface = None; } if let Err(e) = v.show(handle(&s.window), size, s.config.format, between) { vendor::says(v.maker(), Err(e)); gpu.enlarge_with(0); } else { gpu.papers(); return; } }
        if s.surface.is_none() { if let Some(v) = &mut gpu.vendor { v.hide(); } gpu.paper = None; match self.instance.create_surface(s.window.clone()) { Ok(f) => { f.configure(&gpu.device, &s.config); s.surface = Some(f); } Err(e) => eprintln!("the window did not come back: {e}") } self.game.shows = 1.0; }
    }
    /// Takes the mouse for looking round, or gives it back.
    fn hold(&mut self, on: bool) { let Some(s) = &self.screen else { return }; if on == self.grab { return; } if on { let ok = s.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| s.window.set_cursor_grab(CursorGrabMode::Confined)).is_ok(); if !ok { return; } } else { let _ = s.window.set_cursor_grab(CursorGrabMode::None); } s.window.set_cursor_visible(!on); self.grab = on; self.game.grabbed = on; }
    fn frame(&mut self) {
        self.suit();
        let free = self.game.wants_mouse(); if self.grab && !free { self.hold(false); self.again = true; } else if self.again && free { self.again = false; self.hold(true); }
        let own = self.game.suit(); self.lend(own); let Some(s) = &mut self.screen else { return }; if let Some(p) = self.pace { let left = (p * self.game.shows as u32).saturating_sub(self.prev.elapsed()); if !left.is_zero() { std::thread::sleep(left); } } if let Some(v) = self.game.gpu.as_mut().and_then(|g| g.vendor.as_mut()) { v.begin(); }
        let now = Instant::now(); let dt = (now - self.prev).as_secs_f32(); self.prev = now; if self.demo.is_some() { self.game.steer_itself(); self.times.push(dt * 1000.0); } self.game.tick(dt);
        let t1 = now.elapsed(); let mut t2 = t1; let gpu = self.game.gpu.as_mut().unwrap(); if let Some(v) = &mut gpu.vendor { v.mark(1); v.mark(2); }
        if let Some(surface) = &s.surface { let got = surface.get_current_texture(); t2 = now.elapsed(); match got {
            Ok(t) => { let v = t.texture.create_view(&Default::default()); self.game.draw(&v); if self.pace.is_none() && self.now.is_some_and(|n| n.1) { s.window.pre_present_notify(); } t.present(); }
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => surface.configure(&gpu.device, &s.config),
            Err(wgpu::SurfaceError::Timeout) => {}
            Err(e) => eprintln!("frame: {e}"),
        } } else if let Some(v) = gpu.paper.as_ref().map(|p| p.0.create_view(&Default::default())) {
            self.game.draw(&v); let gpu = self.game.gpu.as_mut().unwrap(); if let (Some(v), Some((a, b))) = (&mut gpu.vendor, &gpu.paper) { match v.present(a, b, self.now.is_some_and(|n| n.1)) { Ok(n) => self.game.shows = n, Err(e) => { vendor::says(v.maker(), Err(e)); gpu.gone = true; } } }
        }
        self.drawn += 1; if self.drawn == 400 { let _ = std::fs::remove_file(trial()); }
        if self.demo.is_some() && self.times.len() > 20 && now.elapsed().as_millis() > 25 { println!("slow frame {}: city {:.0} ms, waiting for the screen {:.0} ms, drawing {:.0} ms", self.times.len(), t1.as_secs_f32() * 1e3, (t2 - t1).as_secs_f32() * 1e3, (now.elapsed() - t2).as_secs_f32() * 1e3); }
        s.window.request_redraw();
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) { if self.screen.is_none() { if let Err(e) = self.open(el) { self.error = Some(e); el.exit(); } } }
    fn window_event(&mut self, el: &ActiveEventLoop, _: winit::window::WindowId, e: WindowEvent) {
        let g = &mut self.game;
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(n) => if let (Some(s), Some(gpu)) = (&mut self.screen, &mut g.gpu) { if n.width > 0 && n.height > 0 { (s.config.width, s.config.height) = (n.width, n.height); if let Some(f) = &s.surface { f.configure(&gpu.device, &s.config); } gpu.resize([n.width, n.height]); } },
            WindowEvent::Focused(false) => { g.save(); g.keys.clear(); g.look_back(false); self.drag = false; self.again = false; self.hold(false); }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => if let PhysicalKey::Code(c) = event.physical_key {
                if event.state == ElementState::Released { g.keys.remove(&c); return; }
                g.keys.insert(c); if event.repeat { return; }
                match c { KeyCode::Escape => if !g.close() { g.front_open(); }, KeyCode::F11 => { g.front.opts.full = !g.front.opts.full; g.save(); } _ => g.press(c) }
            },
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => { let down = state == ElementState::Pressed; if self.grab { if down { g.strike(); } } else { self.drag = down; if g.front.page.is_some() || !down && g.front.live && g.wants_mouse() && !self.drag { self.drag = false; g.front_mouse(Some(down)); } else if down && g.menu.is_some() { g.point(true); self.drag = false; } else if down { g.click(); if g.wants_mouse() { self.drag = false; self.hold(true); } } else { g.travel(self.mouse[0] as f32, self.mouse[1] as f32, false); } } }
            WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => { let down = state == ElementState::Pressed; if self.grab || !down { g.look_back(down); } else if g.front.page.is_some() {} else { g.click(); g.travel(self.mouse[0] as f32, self.mouse[1] as f32, true); } }
            WindowEvent::MouseWheel { delta, .. } => g.wheel(match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0 }),
            WindowEvent::CursorMoved { position: p, .. } => { if self.drag { g.drag((p.x - self.mouse[0]) as f32, (p.y - self.mouse[1]) as f32); } self.mouse = [p.x, p.y]; g.mouse = [p.x as f32, p.y as f32]; if g.front.page.is_some() { g.front_mouse(None); } else if g.menu.is_some() { g.point(false); } }
            WindowEvent::RedrawRequested => { self.frame(); if self.game.front.quit || self.demo.is_some_and(|s| self.times.iter().sum::<f32>() > s * 1000.0) { el.exit(); } }
            _ => {}
        }
        self.game.act.press = self.drag;
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) { if let DeviceEvent::MouseMotion { delta: (x, y) } = e { if self.grab { let o = &self.game.front.opts; let (k, f) = (0.62 * o.sense, if o.flip { -1.0 } else { 1.0 }); self.game.drag(x as f32 * k, y as f32 * k * f); } } }
}

#[cfg(windows)] fn handle(w: &Window) -> isize { use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle}; match w.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(), _ => 0 } }
#[cfg(not(windows))] fn handle(_: &Window) -> isize { 0 }
/// Lies there from the start with an enlarger of somebody else's until it has shown that it works: if the game breaks off before, the next start does without.
fn trial() -> std::path::PathBuf { Game::path().unwrap_or_default().with_file_name("upscaler.try") }

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect(); let has = |k: &str| args.iter().any(|a| a == k); let val = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    if has("--help") || has("-h") { println!("{HELP}"); return Ok(()); }
    let root = env!("CARGO_MANIFEST_DIR"); let dir = val("--data").unwrap_or_else(|| { let own = format!("{root}/assets/data"); if std::path::Path::new(&own).join("streets.json").exists() { own } else { format!("{root}/../public/data") } });
    let size = val("--size").and_then(|s| { let (a, b) = s.split_once('x')?; Some([a.parse().ok()?, b.parse().ok()?]) }).unwrap_or([1600, 900]);
    let mut game = Game::load(&dir, &format!("{root}/assets"))?;
    if let Some(n) = val("--start").and_then(|n| n.parse::<usize>().ok()) { game.start(n); }
    if let Some(a) = val("--at") { let n: Vec<f32> = a.split(',').filter_map(|v| v.parse().ok()).collect(); if n.len() < 2 { return Err("--at wants X,Z,YAW".into()); } game.go_to(n[0], n[1], n.get(2).copied().unwrap_or(0.0).to_radians()); }
    if let Some(l) = val("--lang") { if !lang::choose(&l) { return Err(format!("no such language: {l}. There are ca, es and en")); } game.tongue = true; }
    let mut day = game.clock.today(); if let Some(d) = val("--day") { let n: Vec<i64> = d.split('-').filter_map(|v| v.parse().ok()).collect(); if n.len() == 3 { day = clock::days(n[0], n[1], n[2]); } else { let k = clock::DAYS.iter().position(|q| q.eq_ignore_ascii_case(&d)).ok_or(format!("no such day: {d}"))? as i64; while clock::weekday(day) != k { day += 1; } } let h = game.clock.hour(); game.set_time(clock::at(day, h)); }
    if let Some(s) = val("--season") { let k = year::NAMES.iter().position(|n| n.eq_ignore_ascii_case(&s)).ok_or(format!("no such season: {s}"))?; let t = year::best(&game.clock, k); game.set_time(t); day = game.clock.today(); }
    if let Some(t) = val("--time") { let h = match t.as_str() { "morning" => 9.5, "noon" => 13.0, "golden" => { game.clock.sunset() - 0.75 } "night" => 22.0, t => t.split_once(':').and_then(|(h, m)| Some(h.parse::<f32>().ok()? + m.parse::<f32>().ok()? / 60.0)).ok_or(format!("no such time: {t}"))? }; game.set_time(clock::at(day, h)); }
    if has("--rain") || has("--storm") || has("--dry") || has("--snow") { game.sky = Some(!has("--dry")); game.thunder = has("--storm"); game.flake = Some(has("--snow")); let t = game.clock.t; game.set_time(t); }
    if let Some(v) = val("--view") { game.bike.view = (v != "0") as u8; }
    let checking = ["--sim", "--bench", "--shot", "--demo"].iter().any(|k| has(k)); let placed = has("--at") || has("--start"); if !checking { if !has("--fresh") { let at = (game.bike.x, game.bike.z, game.bike.yaw); game.restore(); if placed { game.go_to(at.0, at.1, at.2); } } if has("--speakers") { game.phones = false; } if has("--mute") { game.volume = 0.0; } match sound::Sound::open(&dir, &format!("{root}/assets"), game.volume) { Ok(mut s) => { s.music(game.front.opts.music); s.phones(game.phones); game.sound = Some(s); } Err(e) => eprintln!("no sound: {e}") } }
    if let Some(l) = val("--light") { game.level = Some(["off", "low", "high", "cinema"].iter().position(|n| *n == l).ok_or(format!("no such light: {l}"))? as u8); } game.rays = if has("--norays") { rays::How::Not } else if has("--ownrays") { rays::How::Own } else { rays::How::Card }; game.inspect = has("--inspect"); if let Some(l) = val("--scale") { game.scaling = scale::MODES.iter().position(|n| n.0 == l).ok_or(format!("no such scale: {l}"))?; }
    if has("--novsync") { game.front.opts.vsync = false; }
    let secs = |k: &str| val(k).map(|s| s.parse::<f32>().map_err(|_| format!("{k} wants a number of seconds"))).transpose();
    if has("--speakers") { game.phones = false; } let tape = val("--tape"); if tape.is_some() && checking { game.sound = Some(sound::Sound::record(&dir, &format!("{root}/assets"))?); } let keep = |g: &Game| match (&tape, &g.sound) { (Some(f), Some(s)) => s.write(f), _ => Ok(()) };
    if let Some(s) = secs("--sim")? { game.simulate(s)?; return keep(&game); }
    if let Some(m) = val("--upscaler") { game.front.opts.maker = ["volta", "dlss", "fsr", "xess"].iter().position(|n| *n == m).ok_or(format!("no such upscaler: {m}"))?; } if let Some(n) = val("--between") { game.front.opts.between = n.parse().map_err(|_| "--between wants a number")?; }
    let mut backends = vendor::backends(game.front.opts.maker); if !checking && backends == wgpu::Backends::DX12 { let t = trial(); if t.exists() { let _ = std::fs::remove_file(&t); vendor::says(game.front.opts.maker, Err(lang::tr("the game broke off with it the last time").into())); backends = wgpu::Backends::PRIMARY; } else { let _ = t.parent().map(std::fs::create_dir_all); let _ = std::fs::write(&t, ""); } }
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends, backend_options: vendor::options(), ..Default::default() });
    let bench = secs("--bench")?;
    if val("--shot").is_some() || bench.is_some() {
        let a = game.open(&instance, None, size)?; println!("{} ({:?}), {}x{}", a.get_info().name, a.get_info().backend, size[0], size[1]); game.wait_for_city(); if has("--map") { game.press(KeyCode::KeyM); }
        if let Some(d) = val("--do") { game.perform(&d)?; } if let Some(s) = bench { game.bench(s)?; }
        if let Some(f) = val("--shot") { game.shot(&f, secs("--after")?.unwrap_or(0.0), val("--fly").and_then(|s| { if let Some(k) = s.strip_prefix("church,") { return game.porch(k.parse().unwrap_or(12.0)); } if let Some(k) = s.strip_prefix("face,") { return game.facing(k.parse().unwrap_or(0)); } let n: Vec<f32> = s.split(',').filter_map(|v| v.parse().ok()).collect(); (n.len() == 5).then(|| [n[0], n[1], n[2], n[3], n[4]]) }))?; }
        keep(&game)?; let m = lang::missed(); if !m.is_empty() { println!("not translated: {}", m.join(" | ")); }
        return Ok(());
    }
    let demo = secs("--demo")?; if demo.is_none() { game.front_first(); }
    let mut app = App { game, screen: None, instance, drawn: 0, newest: false, now: None, pace: None, size, prev: Instant::now(), drag: false, grab: false, again: demo.is_none(), mouse: [0.0; 2], error: None, demo, times: Vec::new() };
    let el = winit::event_loop::EventLoop::new().map_err(|e| e.to_string())?; el.set_control_flow(winit::event_loop::ControlFlow::Poll); el.run_app(&mut app).map_err(|e| e.to_string())?;
    if app.times.len() > 30 { let mut t = app.times.split_off(20); let n = t.len(); let s: f32 = t.iter().sum(); t.sort_by(f32::total_cmp); println!("{n} frames, {:.0} a second. Middle {:.2} ms, 99 of 100 under {:.2} ms, worst {:.1} ms.", n as f32 / s * 1000.0, t[n / 2], t[n * 99 / 100], t[n - 1]); }
    let e = app.error.take(); app.game.save(); let _ = std::fs::remove_file(trial()); if let Some(g) = &mut app.game.gpu { g.enlarge_with(0); } std::mem::forget(app); e.map_or(Ok(()), Err) // Mesa's Wayland swapchain crashes when it is taken down after its window
}
fn main() { let r = run(); if let Err(e) = &r { eprintln!("volta: {e}"); } std::process::exit(r.is_err() as i32) }
