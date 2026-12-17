#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui::*;
use std::{f32::consts::FRAC_PI_2, time::{Duration, Instant}};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 { Color32::from_rgb(r, g, b) }
const BG: Color32 = rgb(16, 16, 18);
const TOP: Color32 = rgb(31, 31, 36);
const BOT: Color32 = rgb(26, 26, 30);
const EDGE: Color32 = rgb(48, 48, 55);
const WHITE: Color32 = rgb(242, 242, 246);
const MAX: f64 = 359_999.; // 99:59:59, the most two-digit hours can show
const KEYS: [Key; 7] = [Key::Space, Key::T, Key::R, Key::M, Key::F, Key::F11, Key::Escape];
// Robotic digits: 2-char points (x,y) per stroke, space = new stroke, '*' = closed shape.
const GLYPHS: [&str; 10] = [
    "*LtRtrTrBRbLblBlT skSK", "fgOtotob", "lTLtRtrTrMRmLmlnlbrb", "lTLtRtrTrBRbLblB hmrm", "ltlMLmrm rtrb",
    "rtltlmRmrnrBRblb", "rTRtLtlTlBLbRbrBrnRmlm", "lgltRtrTrb", "*LtRtrTrBRbLblBlT lmrm", "lBLbRbrBrTRtLtlTlMLmrm",
];

struct Card { cur: u8, prev: u8, t: f32 }
struct App {
    countdown: bool, run: bool, fs: bool, edit: Option<[u8; 3]>,
    init: f64, left: f64, elapsed: f64, last: Instant, active: Instant,
    cards: [Card; 3], flash: f32, fade: f32, saved: [u32; 11],
}

fn main() -> eframe::Result<()> {
    let icon = IconData { rgba: include_bytes!("../assets/icon64.rgba").to_vec(), width: 64, height: 64 };
    let viewport = ViewportBuilder::default().with_title("Timer").with_icon(icon)
        .with_inner_size([1120., 560.]).with_min_inner_size([540., 280.]);
    let now = Instant::now();
    let app = App {
        countdown: true, run: true, fs: false, edit: None, init: 3600., left: 3600., elapsed: 0., last: now, active: now,
        cards: [1, 0, 0].map(|v| Card { cur: v, prev: v, t: 1. }), flash: 0., fade: 1., saved: [0; 11],
    };
    eframe::run_native("Timer", eframe::NativeOptions { viewport, ..Default::default() }, Box::new(|_| Ok(Box::new(app))))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) { win::quit(); }
        let now = Instant::now();
        let real = (now - self.last).as_secs_f64(); // real elapsed time keeps the clock exact
        let dt = (real as f32).min(0.1); // animations only
        self.last = now;
        self.flash = (self.flash - real as f32 * 0.4).max(0.);

        if self.run {
            if self.countdown {
                self.left -= real;
                if self.left <= 0. { (self.flash, self.left, self.run) = ((1. + self.left * 0.4).max(0.) as f32, 0., false); }
            } else {
                self.elapsed = (self.elapsed + real).min(MAX);
                self.run = self.elapsed < MAX;
            }
        }
        if ctx.input(|i| i.viewport().minimized == Some(true)) { return; } // nothing to draw

        let s = if self.countdown { self.left.ceil() } else { self.elapsed.floor() } as u32;
        for (c, v) in self.cards.iter_mut().zip([s / 3600, s / 60 % 60, s % 60]) {
            c.t = (c.t + dt / 0.38).min(1.);
            if c.t == 1. && v as u8 != c.cur { (c.prev, c.cur, c.t) = (c.cur, v as u8, 0.); }
        }

        // Fullscreen: fade everything but the cards after 1.5 s without the mouse moving.
        if ctx.input(|i| i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, Event::PointerMoved(_)))) { self.active = now; }
        let idle = (now - self.active).as_secs_f32();
        let editing = self.edit.is_some();
        let show = !self.fs || editing || idle < 1.5;
        let target = if show { 1. } else { 0. };
        self.fade = (self.fade + (target * 2. - 1.) * dt / 0.6).clamp(0., 1.);
        if self.fade == 0. { ctx.set_cursor_icon(CursorIcon::None); }

        // Shortcuts fire once per press (no key-repeat) and are swallowed so Space can't also click a focused button.
        let mut hit = [false; 7];
        ctx.input_mut(|i| i.events.retain(|e| {
            let Event::Key { key, pressed: true, repeat, modifiers, .. } = e else { return true };
            let Some(n) = KEYS.iter().position(|k| k == key) else { return true };
            if !modifiers.is_none() || (editing && n < 6) { return true; }
            hit[n] |= !repeat;
            false
        }));
        let esc = hit[6];
        // Actions: 0 start/pause, 1 set time, 2 reset, 3 mode, 4 fullscreen
        let mut act = [hit[0], hit[1], hit[2], hit[3], hit[4] || hit[5] || (esc && self.fs && !editing)];

        CentralPanel::default().frame(Frame::none().fill(BG)).show(ctx, |ui| {
            let r = ui.max_rect();
            let (wf, hf, aspect, lift) = if self.fs { (0.96, 0.88, 1.55, 0.5) } else { (0.92, 0.66, 1.15, 0.56) };
            let max_h = ((r.height() / 2. - 88.) / (1. - lift)).min(r.height() * hf); // keep room for labels + buttons
            let w = (r.width() * wf / 3.36).min(max_h / aspect);
            if w < 24. { return; }
            let (h, gap) = (w * aspect, w * 0.18);
            let (x0, y0) = (r.center().x - (3. * w + 2. * gap) / 2., r.center().y - h * lift);
            let p = ui.painter();
            let dot = Color32::from_rgba_unmultiplied(235, 235, 240, if self.run { 215 } else { 110 });
            for (i, label) in ["HRS", "MIN", "SEC"].into_iter().enumerate() {
                let cr = Rect::from_min_size(pos2(x0 + i as f32 * (w + gap), y0), vec2(w, h));
                card(p, cr, &self.cards[i], self.flash);
                if self.fade > 0. {
                    p.text(cr.center_bottom() + vec2(0., 18.), Align2::CENTER_TOP, label, FontId::proportional(11.), rgb(78, 78, 88).gamma_multiply(self.fade));
                }
                if i < 2 {
                    for s in [-1., 1.] { p.circle_filled(pos2(cr.right() + gap / 2., cr.center().y + s * h * 0.16), (h * 0.03).clamp(3., 18.), dot); }
                }
            }
        });

        if self.fade > 0. {
            let bars: [(Align2, Vec2, &[(usize, &str)]); 2] = [
                (Align2::CENTER_BOTTOM, vec2(0., -34.), &[(0, if self.run { "Pause" } else { "Start" }), (1, "Set time"), (2, "Reset"), (3, if self.countdown { "Timer" } else { "Stopwatch" })]),
                (Align2::RIGHT_BOTTOM, vec2(-18., -14.), &[(4, if self.fs { "Exit Fullscreen" } else { "Fullscreen" })]),
            ];
            let on = !editing && self.fade > 0.02;
            for (k, (align, off, items)) in bars.into_iter().enumerate() {
                Area::new(Id::new(k)).anchor(align, off).fade_in(false).interactable(on).show(ctx, |ui| {
                    ui.set_opacity(self.fade);
                    if !on { ui.disable(); }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.;
                        for &(n, text) in items { act[n] |= ghost(ui, text); }
                    });
                });
            }
        }

        if let Some(e) = &mut self.edit {
            let (mut apply, mut cancel) = (false, esc);
            let frame = Frame::window(&ctx.style()).fill(rgb(24, 24, 28)).stroke(Stroke::new(1f32, EDGE)).rounding(10.).inner_margin(16.);
            Window::new("Set Timer").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).frame(frame).show(ctx, |ui| {
                ui.horizontal(|ui| for (i, l) in ["H", "M", "S"].into_iter().enumerate() {
                    ui.label(RichText::new(l).color(rgb(120, 120, 130)));
                    ui.add(DragValue::new(&mut e[i]).range(0..=if i == 0 { 99 } else { 59 }));
                });
                ui.add_space(10.);
                ui.horizontal(|ui| for (l, v) in [("25m", [0, 25, 0]), ("1h", [1, 0, 0]), ("2h", [2, 0, 0])] {
                    if ui.button(l).clicked() { *e = v; }
                });
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    apply = ui.add_enabled(*e != [0; 3], Button::new("Apply")).clicked();
                    cancel |= ui.button("Cancel").clicked();
                });
            });
            if apply && !cancel {
                self.init = e[0] as f64 * 3600. + e[1] as f64 * 60. + e[2] as f64;
                self.run &= self.countdown; // switching from the stopwatch starts paused
                (self.left, self.countdown, self.flash) = (self.init, true, 0.);
            }
            if apply || cancel { (self.edit, self.active) = (None, now); }
        }

        if act[0] {
            if !self.run && self.countdown && self.left <= 0. { self.left = self.init; } // restart a finished countdown
            if !self.run && !self.countdown && self.elapsed >= MAX { self.elapsed = 0.; }
            (self.run, self.flash) = (!self.run, 0.);
        }
        if act[1] {
            let t = self.init as u32;
            self.edit = Some([(t / 3600) as u8, (t / 60 % 60) as u8, (t % 60) as u8]);
        }
        if act[2] {
            (self.run, self.flash) = (false, 0.);
            if self.countdown { self.left = self.init } else { self.elapsed = 0. }
        }
        if act[3] { (self.countdown, self.run, self.flash) = (!self.countdown, false, 0.); }
        if act[4] {
            (self.fs, self.active) = (!self.fs, now);
            win::fullscreen(ctx, frame, self.fs, &mut self.saved);
        }

        // Repaint every frame only while something moves; otherwise sleep until the next tick or fade.
        if act.contains(&true) || self.flash > 0. || self.fade != target || self.cards.iter().any(|c| c.t < 1.) {
            ctx.request_repaint();
        } else {
            let mut wait = f64::MAX;
            if self.run { wait = if self.countdown { self.left - (self.left.ceil() - 1.) } else { 1. - self.elapsed.fract() }; }
            if self.fs && !editing && show { wait = wait.min((1.5 - idle) as f64); }
            if wait < f64::MAX { ctx.request_repaint_after(Duration::from_secs_f64(wait.max(0.001))); }
        }
    }
}

fn ghost(ui: &mut Ui, text: &str) -> bool {
    let r = ui.add(Label::new(RichText::new(text).size(13.).color(rgb(135, 135, 145))).selectable(false).sense(Sense::click()));
    if r.hovered() && r.enabled() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 2., Stroke::new(1f32, rgb(190, 190, 200)));
    }
    r.clicked()
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0., 1.)) as u8;
    rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn card(p: &Painter, r: Rect, c: &Card, flash: f32) {
    let (w, h, my) = (r.width(), r.height(), r.center().y);
    let rd = (w * 0.075).clamp(8., 22.);
    let (top, bot) = (Rect::from_min_max(r.min, pos2(r.max.x, my)), Rect::from_min_max(pos2(r.min.x, my), r.max));
    p.rect_filled(r.translate(vec2(0., h * 0.035)), rd, Color32::from_black_alpha(110));
    p.with_clip_rect(top).rect_filled(r, rd, TOP);
    p.with_clip_rect(bot).rect_filled(r, rd, BOT);

    if c.t < 1. {
        // Static halves: top shows the new value, bottom the old one until the flap lands.
        digits(&p.with_clip_rect(top), r, c.cur, WHITE, 0., true);
        digits(&p.with_clip_rect(bot), r, c.prev, WHITE, 0., false);
        // First half: old top flap falls (ease-in). Second half: new bottom flap lands (ease-out).
        let first = c.t < 0.5;
        let u = if first { c.t * 2. } else { c.t * 2. - 1. };
        let e = if first { u * u } else { 1. - (1. - u).powi(3) };
        let fall = if first { e } else { 1. - e };
        p.with_clip_rect(bot).rect_filled(bot, 0., Color32::from_black_alpha((fall * 130.) as u8)); // flap shadow
        let (sin, cos) = (fall * FRAC_PI_2).sin_cos();
        if cos > 0.001 {
            let d = if first { -1. } else { 1. };
            let (edge, fl, cut) = (my + d * h / 2. * cos, sin * w * 0.04, rd * cos);
            let (l, rr) = (r.left() - fl, r.right() + fl);
            let free = [pos2(l + rd, edge), pos2(rr - rd, edge), pos2(rr, edge - d * cut)]; // cut corners like the card's
            let pts = if first {
                vec![free[0], free[1], free[2], pos2(r.right(), my), pos2(r.left(), my), pos2(l, edge + cut)]
            } else {
                vec![pos2(r.left(), my), pos2(r.right(), my), free[2], free[1], free[0], pos2(l, edge - cut)]
            };
            let shade = if first { mix(TOP, rgb(10, 10, 12), e * 0.85) } else { mix(rgb(12, 12, 15), BOT, e) };
            p.add(Shape::convex_polygon(pts, shade, Stroke::new(1f32, EDGE)));
            let clip = Rect::from_two_pos(pos2(l - 2., edge), pos2(rr + 2., my));
            digits(&p.with_clip_rect(clip), r, if first { c.prev } else { c.cur }, mix(Color32::BLACK, WHITE, 0.45 + 0.55 * cos), fall * FRAC_PI_2, first);
        }
    } else {
        digits(p, r, c.cur, WHITE, 0., true);
    }

    p.rect_stroke(r, rd, Stroke::new(1.2f32, mix(EDGE, WHITE, flash)));
    p.rect_filled(Rect::from_center_size(pos2(r.center().x, my), vec2(w, (h * 0.014).clamp(2., 4.))), 0., rgb(8, 8, 10));
    let pin = vec2((w * 0.025).clamp(4., 9.), (h * 0.075).clamp(10., 22.));
    for x in [r.left() + pin.x / 2., r.right() - pin.x / 2.] { p.rect_filled(Rect::from_center_size(pos2(x, my), pin), 2., rgb(56, 56, 64)); }
}

/// Two digits, optionally folded by `ang` around the card's middle (3D flap).
fn digits(p: &Painter, r: Rect, v: u8, col: Color32, ang: f32, top: bool) {
    let (w, c) = (r.width(), r.center());
    let sw = (w * 0.062).clamp(5., 40.);
    let (hw, hh) = (w * 0.165 - sw / 2., r.height() * 0.39 - sw / 2.);
    let (a, b) = (0.42, 0.42 * hw / hh); // equal-size corner cuts in x and y
    let stroke = Stroke::new(sw * (0.35 + 0.65 * ang.cos()), col);
    for (d, dx) in [(v / 10 % 10, -0.21), (v % 10, 0.21)] {
        for path in GLYPHS[d as usize].split(' ') {
            let pts: Vec<Pos2> = path.trim_start_matches('*').as_bytes().chunks(2).map(|q| {
                let x = match q[0] { b'l' => -1., b'L' => a - 1., b'r' => 1., b'R' => 1. - a, b's' => -0.55, b'S' => 0.55, b'o' => 0.35, b'O' => 0.35 - a, b'f' => -0.85, _ => -0.65 };
                let y = match q[1] { b't' => -1., b'T' => b - 1., b'b' => 1., b'B' => 1. - b, b'm' => 0., b'M' => -b, b'n' => b, b'k' => 0.7, b'K' => -0.7, _ => -0.74 };
                let flare = 1. + ang.sin() * 0.08 * (if top { -y } else { y }).max(0.);
                pos2(c.x + dx * w + x * hw * flare, c.y + y * hh * ang.cos())
            }).collect();
            p.add(if path.starts_with('*') { Shape::closed_line(pts, stroke) } else { Shape::line(pts, stroke) });
        }
    }
}

#[cfg(windows)]
mod win {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongPtrW(h: isize, i: i32) -> isize;
        fn SetWindowLongPtrW(h: isize, i: i32, v: isize) -> isize;
        fn GetWindowPlacement(h: isize, p: *mut [u32; 11]) -> i32;
        fn SetWindowPlacement(h: isize, p: *const [u32; 11]) -> i32;
        fn MonitorFromWindow(h: isize, flags: u32) -> isize;
        fn GetMonitorInfoW(m: isize, info: *mut [i32; 10]) -> i32;
        fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" { fn GetCurrentProcess() -> isize; fn TerminateProcess(h: isize, code: u32) -> i32; }

    /// Instant quit: skips the graphics driver's slow shutdown.
    pub fn quit() -> ! {
        unsafe { TerminateProcess(GetCurrentProcess(), 0) };
        std::process::exit(0)
    }

    /// Borderless window 1 px taller than the monitor: covers the screen but stays
    /// composited, so Windows doesn't switch display modes (that switch freezes OpenGL).
    pub fn fullscreen(_: &eframe::egui::Context, frame: &eframe::Frame, on: bool, saved: &mut [u32; 11]) {
        let Ok(RawWindowHandle::Win32(w)) = frame.window_handle().map(|h| h.as_raw()) else { return };
        let (h, frame_style, flags) = (w.hwnd.get(), 0x00CF_0000, 0x0224); // WS_OVERLAPPEDWINDOW; NOZORDER|FRAMECHANGED|NOOWNERZORDER
        unsafe {
            let style = GetWindowLongPtrW(h, -16);
            if on {
                saved[0] = 44;
                GetWindowPlacement(h, saved);
                let mut m = [40, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                GetMonitorInfoW(MonitorFromWindow(h, 2), &mut m);
                SetWindowLongPtrW(h, -16, style & !frame_style);
                SetWindowPos(h, 0, m[1], m[2], m[3] - m[1], m[4] - m[2] + 1, flags);
            } else {
                SetWindowLongPtrW(h, -16, style | frame_style);
                SetWindowPlacement(h, saved);
                SetWindowPos(h, 0, 0, 0, 0, 0, flags | 3); // refresh the frame, keep size and position
            }
        }
    }
}

#[cfg(not(windows))]
mod win {
    pub fn quit() -> ! { std::process::exit(0) }
    pub fn fullscreen(ctx: &eframe::egui::Context, _: &eframe::Frame, on: bool, _: &mut [u32; 11]) {
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Fullscreen(on));
    }
}
