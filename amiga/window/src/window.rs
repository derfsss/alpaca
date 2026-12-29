//! The window. Everything about AmigaOS is here and in the crate amigaos4.
use crate::{CreationContext, Frame, Make, NativeOptions, Result, paint::{Painter, Place}};
use amigaos4::{library::Library, signal::{Signal, SignalTarget}, sys::{self, APTR, GraphicsIFace, IntuitionIFace, KeymapIFace, TagItem}, timer::{TimerVal, Waited, Waiter}};
use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportEvent, ViewportId, pos2, vec2};
use std::{ptr::{null, null_mut}, sync::{Arc, Mutex}, time::{Duration, Instant}};

/// Tags of intuition/intuition.h.
mod wa {
    const D: u32 = 0x8000_0000 + 99;
    pub const LEFT: u32 = D + 0x01; pub const TOP: u32 = D + 0x02; pub const IDCMP: u32 = D + 0x07; pub const TITLE: u32 = D + 0x0B;
    pub const MIN_WIDTH: u32 = D + 0x0F; pub const MIN_HEIGHT: u32 = D + 0x10; pub const MAX_WIDTH: u32 = D + 0x11; pub const MAX_HEIGHT: u32 = D + 0x12;
    pub const INNER_WIDTH: u32 = D + 0x13; pub const INNER_HEIGHT: u32 = D + 0x14; pub const PUB_SCREEN: u32 = D + 0x16;
    pub const SIZE_GADGET: u32 = D + 0x1E; pub const DRAG_BAR: u32 = D + 0x1F; pub const DEPTH_GADGET: u32 = D + 0x20; pub const CLOSE_GADGET: u32 = D + 0x21;
    pub const REPORT_MOUSE: u32 = D + 0x23; pub const NO_CARE_REFRESH: u32 = D + 0x24; pub const ACTIVATE: u32 = D + 0x26; pub const SMART_REFRESH: u32 = D + 0x2A;
    pub const SIZE_B_BOTTOM: u32 = D + 0x2C; pub const NEW_LOOK_MENUS: u32 = D + 0x30;
}
mod idcmp {
    pub const NEWSIZE: u32 = 0x2; pub const MOUSEBUTTONS: u32 = 0x8; pub const MOUSEMOVE: u32 = 0x10; pub const CLOSEWINDOW: u32 = 0x200; pub const RAWKEY: u32 = 0x400;
    pub const ACTIVEWINDOW: u32 = 0x4_0000; pub const INACTIVEWINDOW: u32 = 0x8_0000; pub const EXTENDEDMOUSE: u32 = 0x0800_0000;
    pub const ALL: u32 = NEWSIZE | MOUSEBUTTONS | MOUSEMOVE | CLOSEWINDOW | RAWKEY | ACTIVEWINDOW | INACTIVEWINDOW | EXTENDEDMOUSE;
}
const WHEEL: u16 = 1 << 15;
/// PIXF_A8R8G8B8
const ARGB: usize = 6;

/// A field of one of AmigaOS's structures.
///
/// # Safety
/// `p` is a live structure that has a T at this offset.
unsafe fn at<T: Copy>(p: *const u8, offset: usize) -> T { unsafe { p.add(offset).cast::<T>().read_unaligned() } }

struct Window { i: *mut IntuitionIFace, g: *mut GraphicsIFace, w: *mut sys::Window, title: Vec<u8>, title_now: String }
impl Window {
    fn open(i: *mut IntuitionIFace, g: *mut GraphicsIFace, title: &str, size: egui::Vec2, least: egui::Vec2) -> Result<Window> {
        let mut own = latin(title);
        own.push(0);
        // SAFETY: the interfaces are open, the screen is locked until the window is there, and the title stays with the window.
        unsafe {
            let s = ((*i).LockPubScreen)(i, null());
            if s.is_null() { return Err("There is no public screen".into()) }
            let (sw, sh): (i16, i16) = (at(s.cast(), 12), at(s.cast(), 14));
            // Room for the borders, and for Workbench's title.
            let (w, h) = ((size.x as i32).min(sw as i32 - 20), (size.y as i32).min(sh as i32 - 70));
            let t = |tag: u32, data: i32| TagItem { ti_Tag: tag, ti_Data: data as u32 };
            let tags = [
                t(wa::PUB_SCREEN, s as i32), t(wa::LEFT, (sw as i32 - w) / 2), t(wa::TOP, ((sh as i32 - h) / 2 - 12).max(24)), t(wa::INNER_WIDTH, w), t(wa::INNER_HEIGHT, h),
                t(wa::MIN_WIDTH, (least.x as i32).min(w)), t(wa::MIN_HEIGHT, (least.y as i32).min(h)), t(wa::MAX_WIDTH, -1), t(wa::MAX_HEIGHT, -1),
                t(wa::TITLE, own.as_ptr() as i32), t(wa::IDCMP, idcmp::ALL as i32), t(wa::CLOSE_GADGET, 1), t(wa::DRAG_BAR, 1), t(wa::DEPTH_GADGET, 1), t(wa::SIZE_GADGET, 1), t(wa::SIZE_B_BOTTOM, 1),
                t(wa::ACTIVATE, 1), t(wa::REPORT_MOUSE, 1), t(wa::SMART_REFRESH, 1), t(wa::NO_CARE_REFRESH, 1), t(wa::NEW_LOOK_MENUS, 1), t(0, 0),
            ];
            let w = ((*i).OpenWindowTagList)(i, null(), tags.as_ptr());
            ((*i).UnlockPubScreen)(i, null(), s);
            if w.is_null() { return Err("The window can't be opened".into()) }
            Ok(Window { i, g, w, title: own, title_now: title.into() })
        }
    }
    /// The borders left and above, and the size inside.
    fn inside(&self) -> (i32, i32, usize, usize) {
        // SAFETY: our open window.
        let (w, h, l, t, r, b): (i16, i16, u8, u8, u8, u8) = unsafe { let p = self.w.cast(); (at(p, 8), at(p, 10), at(p, 54), at(p, 55), at(p, 56), at(p, 57)) };
        (l as i32, t as i32, (w as i32 - l as i32 - r as i32).max(1) as usize, (h as i32 - t as i32 - b as i32).max(1) as usize)
    }
    fn port(&self) -> *mut sys::MsgPort { unsafe { at(self.w.cast(), 86) } }
    fn signal(&self) -> u32 { 1 << unsafe { at::<u8>(self.port().cast(), 15) } }
    fn set_title(&mut self, t: &str) {
        if t == self.title_now { return }
        let mut own = latin(t);
        own.push(0);
        // SAFETY: Intuition doesn't copy the title, so the old one is only given up afterwards. -1 leaves the screen's title.
        unsafe { ((*self.i).SetWindowTitles)(self.i, self.w, own.as_ptr(), usize::MAX as _) }
        self.title = own;
        self.title_now = t.into();
    }
    fn show(&self, p: &Painter, l: &[Place]) {
        let (left, top, w, h) = self.inside();
        for a in l {
            let (x1, y1) = (a.x1.min(w), a.y1.min(h));
            if a.x0 >= x1 || a.y0 >= y1 { continue }
            // SAFETY: the place is inside both the picture and the window, whose RastPort is at 50.
            unsafe { ((*self.g).WritePixelArray)(self.g, p.pixels.as_ptr() as *mut u8, a.x0 as u32, a.y0 as u32, (p.w * 4) as u32, ARGB as APTR, at(self.w.cast(), 50), left as u32 + a.x0 as u32, top as u32 + a.y0 as u32, (x1 - a.x0) as u32, (y1 - a.y0) as u32) }
        }
    }
}
impl Drop for Window { fn drop(&mut self) { unsafe { ((*self.i).CloseWindow)(self.i, self.w) } } }

/// AmigaOS has ISO 8859-1.
fn latin(t: &str) -> Vec<u8> { t.chars().filter(|c| *c != '\0').map(|c| u8::try_from(c).unwrap_or(b'?')).collect() }

/// Intuition's messages as events of egui.
struct Input { events: Vec<Event>, modifiers: Modifiers, focused: bool, close: bool, sized: bool, mouse: Option<Pos2>, down: bool }
impl Input {
    fn qualifiers(&mut self, q: u16) {
        // The right Amiga key is for commands, and Ctrl also, as on other systems.
        let command = q & (0x80 | 0x40 | 0x8) != 0;
        let m = Modifiers { alt: q & 0x30 != 0, ctrl: command, shift: q & 0x3 != 0, mac_cmd: false, command };
        if m != self.modifiers { self.modifiers = m; self.events.push(Event::ModifiersChanged(m)) }
    }
    /// The mouse's way between two messages doesn't matter, except that it was there when a button was pressed.
    fn moved(&mut self) { if let Some(p) = self.mouse.take() { self.events.push(Event::PointerMoved(p)) } }
    /// Takes what has come. Stops after a mouse button, so that each press and each release has a picture of its own.
    fn take(&mut self, w: &Window, k: *mut KeymapIFace) {
        let (left, top, ..) = w.inside();
        loop {
            // SAFETY: a message of our window's port, read before it is answered.
            let (class, code, q, address, x, y, extra) = unsafe {
                let m: *const u8 = sys::exec_get_msg(w.port()).cast();
                if m.is_null() { break }
                let (class, address): (u32, *const u8) = (at(m, 20), at(m, 28));
                let code: u16 = at(m, 24);
                let extra: u32 = if !address.is_null() && (class == idcmp::RAWKEY || class == idcmp::EXTENDEDMOUSE && code & WHEEL != 0) { at(address, if class == idcmp::RAWKEY { 0 } else { 4 }) } else { 0 };
                let r = (class, code, at::<u16>(m, 26), address, at::<i16>(m, 32), at::<i16>(m, 34), extra);
                sys::exec_reply_msg(m as *mut sys::Message);
                r
            };
            let _ = address;
            let p = pos2((x as i32 - left) as f32, (y as i32 - top) as f32);
            if matches!(class, idcmp::MOUSEMOVE | idcmp::MOUSEBUTTONS | idcmp::RAWKEY | idcmp::EXTENDEDMOUSE) { self.qualifiers(q) }
            match class {
                idcmp::MOUSEMOVE => self.mouse = Some(p),
                idcmp::MOUSEBUTTONS => {
                    let button = match code & 0x7f { 0x68 => PointerButton::Primary, 0x6a => PointerButton::Middle, _ => continue };
                    let (pressed, modifiers) = (code & 0x80 == 0, self.modifiers);
                    self.mouse = Some(p);
                    self.moved();
                    self.events.push(Event::PointerButton { pos: p, button, pressed, modifiers });
                    self.down = pressed;
                    break;
                }
                idcmp::EXTENDEDMOUSE if code & WHEEL != 0 => {
                    let (dx, dy) = ((extra >> 16) as i16, extra as i16);
                    self.events.push(Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(-dx as f32, -dy as f32), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: self.modifiers });
                }
                idcmp::RAWKEY => self.key(code, q, extra, k),
                idcmp::CLOSEWINDOW => self.close = true,
                idcmp::NEWSIZE => self.sized = true,
                idcmp::ACTIVEWINDOW | idcmp::INACTIVEWINDOW => { self.focused = class == idcmp::ACTIVEWINDOW; self.events.push(Event::WindowFocused(self.focused)) }
                _ => {}
            }
        }
        self.moved();
    }
    fn key(&mut self, code: u16, q: u16, dead: u32, k: *mut KeymapIFace) {
        let (raw, pressed) = (code & 0x7f, code & 0x80 == 0);
        let typed = |code: u16, q: u16| {
            // struct InputEvent: next, class (1: a key), subclass, code, qualifier, address, time
            let mut e = [0u8; 22];
            e[4] = 1; e[6..8].copy_from_slice(&code.to_be_bytes()); e[8..10].copy_from_slice(&q.to_be_bytes()); e[10..14].copy_from_slice(&dead.to_be_bytes());
            let mut out = [0u8; 16];
            // SAFETY: a complete event, a buffer with its size, and the user's own keymap.
            let n = unsafe { ((*k).MapRawKey)(k, e.as_ptr().cast(), out.as_mut_ptr(), out.len() as i16, null()) };
            out[..n.max(0) as usize].iter().map(|b| *b as char).collect::<String>()
        };
        let key = match raw {
            0x4c => Some(Key::ArrowUp), 0x4d => Some(Key::ArrowDown), 0x4e => Some(Key::ArrowRight), 0x4f => Some(Key::ArrowLeft),
            0x41 => Some(Key::Backspace), 0x42 => Some(Key::Tab), 0x43 | 0x44 => Some(Key::Enter), 0x45 => Some(Key::Escape), 0x46 => Some(Key::Delete), 0x40 => Some(Key::Space),
            0x47 => Some(Key::Insert), 0x48 => Some(Key::PageUp), 0x49 => Some(Key::PageDown), 0x70 => Some(Key::Home), 0x71 => Some(Key::End),
            0x50..=0x59 => Key::from_name(&format!("F{}", raw - 0x4f)),
            // The letter on the key, whatever is pressed with it.
            _ => Key::from_name(&typed(raw, q & 0x100).to_uppercase()),
        };
        if let Some(key) = key { self.events.push(Event::Key { key, physical_key: None, pressed, repeat: q & 0x200 != 0, modifiers: self.modifiers }) }
        if pressed && !self.modifiers.command {
            let t: String = typed(raw, q).chars().filter(|c| !c.is_control()).collect();
            // Cursor and function keys give a sequence that begins with 0x9b, which is a control character.
            if !t.is_empty() && !matches!(raw, 0x41..=0x59 | 0x70..=0x7f) { self.events.push(Event::Text(t)) }
        }
    }
}

/// When the next picture is due, because the program or one of its threads wants one.
struct Wake { target: Mutex<SignalTarget>, main: std::thread::ThreadId, due: Mutex<Option<Instant>> }

pub fn run(name: &str, options: NativeOptions, make: Make) -> Result {
    let error = |e| format!("{e:?}");
    let (il, gl, kl) = (Library::open("intuition.library", 54).map_err(error)?, Library::open("graphics.library", 54).map_err(error)?, Library::open("keymap.library", 50).map_err(error)?);
    let (i, g, k) = (il.interface::<IntuitionIFace>("main", 1).map_err(error)?, gl.interface::<GraphicsIFace>("main", 1).map_err(error)?, kl.interface::<KeymapIFace>("main", 1).map_err(error)?);
    let (signal, mut waiter) = (Signal::alloc().map_err(error)?, Waiter::new().map_err(error)?);
    let v = &options.viewport;
    let mut w = Window::open(i.as_ptr(), g.as_ptr(), v.title.as_deref().unwrap_or(name), v.inner_size.unwrap_or(vec2(800.0, 600.0)), v.min_inner_size.unwrap_or(vec2(320.0, 200.0)))?;

    let ctx = egui::Context::default();
    let wake = Arc::new(Wake { target: Mutex::new(signal.target()), main: std::thread::current().id(), due: Mutex::new(None) });
    let for_threads = wake.clone();
    ctx.set_request_repaint_callback(move |info| {
        // What the program itself wants is in the picture's result.
        if std::thread::current().id() == for_threads.main { return }
        let at = Instant::now() + info.delay;
        let mut due = for_threads.due.lock().unwrap();
        if due.is_none_or(|d| at < d) { *due = Some(at) }
        // SAFETY: the main program waits for its threads' signals until it ends, and the bit belongs to it as long.
        unsafe { for_threads.target.lock().unwrap().send() }
    });
    let mut app = make(&CreationContext { egui_ctx: ctx.clone() })?;
    // Each step of an animation would be a picture of its own.
    ctx.all_styles_mut(|s| { s.animation_time = 0.0; s.visuals.text_cursor.blink = false });

    let measure = std::env::var_os("STUDIO_TIMES").is_some();
    let (start, mut painter) = (Instant::now(), Painter::default());
    let mut input = Input { events: Vec::new(), modifiers: Modifiers::default(), focused: true, close: false, sized: false, mouse: None, down: false };
    let mut due = Some(Instant::now());
    loop {
        input.take(&w, k.as_ptr());
        if let Some(t) = wake.due.lock().unwrap().take() { due = Some(due.map_or(t, |d| d.min(t))) }
        let now = Instant::now();
        if input.events.is_empty() && !input.close && !input.sized && due.is_none_or(|d| d > now) {
            let time = due.map(|d| TimerVal::from_micros((d - now).as_micros().max(1000) as u64));
            // Ctrl-C is like the close gadget.
            match waiter.wait(w.signal() | signal.mask(), time) { Err(_) => input.close = true, Ok(Waited::TimedOut | Waited::Signals(_)) => {} }
            continue;
        }
        due = None;
        input.sized = false;
        let (_, _, wide, high) = w.inside();
        painter.size(wide, high);
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(wide as f32, high as f32))), time: Some(start.elapsed().as_secs_f64()), focused: input.focused, events: std::mem::take(&mut input.events), max_texture_side: Some(4096), ..Default::default() };
        let what = if measure { format!("{:?}", raw.events).chars().take(60).collect() } else { String::new() };
        let info = raw.viewports.entry(ViewportId::ROOT).or_default();
        info.native_pixels_per_point = Some(1.0);
        info.focused = Some(input.focused);
        let close = std::mem::take(&mut input.close);
        if close { info.events.push(ViewportEvent::Close) }

        let a = Instant::now();
        let mut full = ctx.run_ui(raw, |ui| { let c = ui.ctx().clone(); app.logic(&c, &mut Frame); app.ui(ui, &mut Frame) });
        let b = Instant::now();
        let (mut stay, mut end) = (false, false);
        for (_, o) in std::mem::take(&mut full.viewport_output) {
            if let Some(t) = b.checked_add(o.repaint_delay).filter(|_| o.repaint_delay < Duration::from_secs(3600)) { due = Some(t) }
            for c in o.commands { match c {
                ViewportCommand::Title(t) => w.set_title(&t),
                ViewportCommand::Close => end = true,
                ViewportCommand::CancelClose => stay = true,
                _ => {}
            } }
        }
        let l = painter.draw(&ctx, full);
        let c = Instant::now();
        w.show(&painter, &l);
        if measure { println!("{} ms: program {}, drawing {}, screen {}, {} pixels in {} places, {what}", a.elapsed().as_millis(), (b - a).as_millis(), (c - b).as_millis(), c.elapsed().as_millis(), l.iter().map(|p| (p.x1 - p.x0) * (p.y1 - p.y0)).sum::<usize>(), l.len()) }
        if end || close && !stay { break }
    }
    // The threads may still want to signal a program that has ended.
    ctx.set_request_repaint_callback(|_| {});
    let _ = null_mut::<u8>();
    Ok(())
}
