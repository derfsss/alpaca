//! The window. Everything about AmigaOS is here and in the crate amigaos4.
use crate::{Chosen, CreationContext, Frame, Make, Menus, NativeOptions, Result, paint::{Painter, Place}};
use amigaos4::{library::Library, menu::{Item, Menu, MenuTree, Strip}, port::AmigaMsgPort, signal::{Signal, SignalTarget}, sys::{self, APTR, DOSIFace, GraphicsIFace, IconIFace, IntuitionIFace, KeymapIFace, TagItem, TextClipIFace, WorkbenchIFace}, timer::{TimerVal, Waited, Waiter}};
use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportEvent, ViewportId, pos2, vec2};
use std::{io::Write, ffi::{CStr, OsString}, os::unix::ffi::{OsStrExt, OsStringExt}, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering::SeqCst}}, time::{Duration, Instant}};

/// Tags of intuition/intuition.h.
mod wa {
    const D: u32 = 0x8000_0000 + 99;
    pub const LEFT: u32 = D + 0x01; pub const TOP: u32 = D + 0x02; pub const IDCMP: u32 = D + 0x07; pub const TITLE: u32 = D + 0x0B;
    pub const MIN_WIDTH: u32 = D + 0x0F; pub const MIN_HEIGHT: u32 = D + 0x10; pub const MAX_WIDTH: u32 = D + 0x11; pub const MAX_HEIGHT: u32 = D + 0x12;
    pub const INNER_WIDTH: u32 = D + 0x13; pub const INNER_HEIGHT: u32 = D + 0x14; pub const PUB_SCREEN: u32 = D + 0x16;
    pub const SIZE_GADGET: u32 = D + 0x1E; pub const DRAG_BAR: u32 = D + 0x1F; pub const DEPTH_GADGET: u32 = D + 0x20; pub const CLOSE_GADGET: u32 = D + 0x21;
    pub const REPORT_MOUSE: u32 = D + 0x23; pub const NO_CARE_REFRESH: u32 = D + 0x24; pub const ACTIVATE: u32 = D + 0x26; pub const SMART_REFRESH: u32 = D + 0x2A;
    pub const SIZE_B_BOTTOM: u32 = D + 0x2C; pub const NEW_LOOK_MENUS: u32 = D + 0x30; pub const ICONIFY_GADGET: u32 = D + 0x60;
}
mod idcmp {
    pub const NEWSIZE: u32 = 0x2; pub const MENUPICK: u32 = 0x100; pub const MOUSEBUTTONS: u32 = 0x8; pub const MOUSEMOVE: u32 = 0x10; pub const CLOSEWINDOW: u32 = 0x200; pub const RAWKEY: u32 = 0x400;
    pub const ACTIVEWINDOW: u32 = 0x4_0000; pub const INACTIVEWINDOW: u32 = 0x8_0000; pub const EXTENDEDMOUSE: u32 = 0x0800_0000;
    pub const ALL: u32 = NEWSIZE | MOUSEBUTTONS | MOUSEMOVE | MENUPICK | CLOSEWINDOW | RAWKEY | ACTIVEWINDOW | INACTIVEWINDOW | EXTENDEDMOUSE;
}
const WHEEL: u16 = 1 << 15;
/// PIXF_A8R8G8B8
const ARGB: usize = 6;
const CLUT: usize = 1;

/// A field of one of AmigaOS's structures.
///
/// # Safety
/// `p` is a live structure that has a T at this offset.
unsafe fn at<T: Copy>(p: *const u8, offset: usize) -> T { unsafe { p.add(offset).cast::<T>().read_unaligned() } }

struct Window { i: *mut IntuitionIFace, g: *mut GraphicsIFace, w: *mut sys::Window, title: Vec<u8>, title_before: Vec<u8>, title_now: String, menus: Menus, tree: Option<MenuTree>, pens: Option<Pens>, /** Pixels for each of the program's own units. */ zoom: f32, font: Option<egui::epaint::text::FontInsert> }
impl Window {
    fn open(i: *mut IntuitionIFace, g: *mut GraphicsIFace, title: &str, size: egui::Vec2, least: egui::Vec2) -> Result<Window> {
        let mut own = latin(title);
        own.push(0);
        // SAFETY: the interfaces are open, the screen is locked until the window is there, and the title stays with the window.
        unsafe {
            let s = ((*i).LockPubScreen)(i, null());
            if s.is_null() { return Err("There is no public screen".into()) }
            let (sw, sh): (i16, i16) = (at(s.cast(), 12), at(s.cast(), 14));
            // Workbench's title and the window's have the height of the font.
            let (zoom, bar, font) = users_font(i, g, s, vec2(sw as f32 - 20.0, sh as f32), least);
            let (size, least) = (size * zoom, least * zoom);
            // Room for the borders, and for Workbench's title.
            let (w, h) = ((size.x as i32).min(sw as i32 - 20), (size.y as i32).min(sh as i32 - 3 * bar));
            let t = |tag: u32, data: i32| TagItem { ti_Tag: tag, ti_Data: data as u32 };
            let tags = [
                t(wa::PUB_SCREEN, s as i32), t(wa::LEFT, (sw as i32 - w) / 2), t(wa::TOP, ((sh as i32 - h) / 2 - 12).max(bar)), t(wa::INNER_WIDTH, w), t(wa::INNER_HEIGHT, h),
                t(wa::MIN_WIDTH, (least.x as i32).min(w)), t(wa::MIN_HEIGHT, (least.y as i32).min(h)), t(wa::MAX_WIDTH, -1), t(wa::MAX_HEIGHT, -1),
                t(wa::TITLE, own.as_ptr() as i32), t(wa::IDCMP, idcmp::ALL as i32), t(wa::CLOSE_GADGET, 1), t(wa::DRAG_BAR, 1), t(wa::DEPTH_GADGET, 1), t(wa::SIZE_GADGET, 1), t(wa::SIZE_B_BOTTOM, 1),
                t(wa::ACTIVATE, 1), t(wa::REPORT_MOUSE, 1), t(wa::SMART_REFRESH, 1), t(wa::NO_CARE_REFRESH, 1), t(wa::NEW_LOOK_MENUS, 1), t(wa::ICONIFY_GADGET, 1), t(0, 0),
            ];
            let w = ((*i).OpenWindowTagList)(i, null(), tags.as_ptr());
            ((*i).UnlockPubScreen)(i, null(), s);
            if w.is_null() { return Err("The window can't be opened".into()) }
            Ok(Window { i, g, w, title: own, title_before: Vec::new(), title_now: title.into(), menus: Menus(Vec::new()), tree: None, pens: Pens::new(g, w), zoom, font })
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
        // Programs that list the windows may still be reading the one before.
        self.title_before = std::mem::replace(&mut self.title, own);
        self.title_now = t.into();
    }
    /// The same menus with other lines switched off stay as they are, because the user may have them open.
    fn set_menus(&mut self, new: Menus) {
        if new == self.menus { return }
        let same = new.0.len() == self.menus.0.len() && new.0.iter().zip(&self.menus.0).all(|(a, b)| a.0 == b.0 && a.1.len() == b.1.len() && a.1.iter().zip(&b.1).all(|(a, b)| a.0 == b.0 && a.1 == b.1 && a.3 == b.3));
        if let (true, Some(t)) = (same, &self.tree) {
            for (m, (_, lines)) in new.0.iter().enumerate() { for (l, line) in lines.iter().enumerate() { if line.2 != self.menus.0[m].1[l].2 { t.set_disabled(number(m, l, 0), !line.2); } } }
            self.menus = new;
            return;
        }
        let mut strip = Strip::new();
        for (m, (name, lines)) in new.0.iter().enumerate() {
            let mut menu = Menu::new(&plain(name));
            for (l, (text, key, on, beside)) in lines.iter().enumerate() {
                let mut item = if text.is_empty() { Item::separator() }
                    else if beside.is_empty() { Item::action(number(m, l, 0), &plain(text)) }
                    else { Item::submenu(&plain(text), beside.iter().enumerate().map(|(n, t)| Item::action(number(m, l, n + 1), &plain(t))).collect()) };
                // "Ctrl N" is the Amiga key with N here. Ctrl does the same.
                if !key.is_empty() { item = item.key(key.strip_prefix("Ctrl ").unwrap_or(key)) }
                menu = menu.item(item.disabled(!on));
            }
            strip = strip.menu(menu);
        }
        let Ok(tree) = MenuTree::new(&strip) else { return };
        // SAFETY: our window. The old menus are taken away before they are given up, and the new ones stay with the window.
        unsafe { ((*self.i).ClearMenuStrip)(self.i, self.w); ((*self.i).SetMenuStrip)(self.i, self.w, tree.as_ptr() as *mut _); }
        self.tree = Some(tree);
        self.menus = new;
    }
    fn chosen(&self) -> Vec<String> {
        let name = |id: u32| { let (m, l, n) = ((id >> 16) as usize - 1, (id >> 8 & 255) as usize, (id & 255) as usize); let line = self.menus.0.get(m)?.1.get(l)?; if n == 0 { Some(line.0.clone()) } else { line.3.get(n - 1).cloned() } };
        self.tree.iter().flat_map(|t| t.selected()).filter_map(name).collect()
    }
    fn show(&mut self, p: &Painter, l: &[Place]) {
        let (left, top, w, h) = self.inside();
        for a in l {
            let (x1, y1) = (a.x1.min(w), a.y1.min(h));
            if a.x0 >= x1 || a.y0 >= y1 { continue }
            if let Some(pens) = &mut self.pens {
                let n = x1 - a.x0;
                let few: Vec<u8> = (a.y0..y1).flat_map(|y| &p.pixels[y * p.w + a.x0..][..n]).map(|c| pens.nearest(*c)).collect();
                // SAFETY: as below, with the numbers of the screen's colours.
                unsafe { ((*self.g).WritePixelArray)(self.g, few.as_ptr() as *mut u8, 0, 0, n as u32, CLUT as APTR, at(self.w.cast(), 50), left as u32 + a.x0 as u32, top as u32 + a.y0 as u32, n as u32, (y1 - a.y0) as u32) }
                continue;
            }
            // SAFETY: the place is inside both the picture and the window, whose RastPort is at 50.
            unsafe { ((*self.g).WritePixelArray)(self.g, p.pixels.as_ptr() as *mut u8, a.x0 as u32, a.y0 as u32, (p.w * 4) as u32, ARGB as APTR, at(self.w.cast(), 50), left as u32 + a.x0 as u32, top as u32 + a.y0 as u32, (x1 - a.x0) as u32, (y1 - a.y0) as u32) }
        }
    }
}
impl Drop for Window { fn drop(&mut self) { self.pens = None; unsafe { ((*self.i).ClearMenuStrip)(self.i, self.w); ((*self.i).CloseWindow)(self.i, self.w) } } }

/// Colours on a screen that has at most 256: shared ones of the screen, or its nearest.
struct Pens { g: *mut GraphicsIFace, map: *mut sys::ColorMap, known: Vec<i16>, ours: Vec<u32> }
impl Pens {
    /// None if the screen has enough colours.
    fn new(g: *mut GraphicsIFace, w: *mut sys::Window) -> Option<Pens> {
        // SAFETY: our open window: its RastPort (50) with a bitmap (4), and its screen (46) with the colours of its ViewPort (44 + 4). 4 is BMA_DEPTH.
        unsafe {
            let map: *mut u8 = at(at(w.cast(), 50), 4);
            if ((*g).GetBitMapAttr)(g, map.cast(), 4) > 8 { return None }
            Some(Pens { g, map: at(at(w.cast(), 46), 48), known: vec![-1; 1 << 15], ours: Vec::new() })
        }
    }
    fn nearest(&mut self, c: u32) -> u8 {
        let n = ((c >> 9 & 0x7c00) | (c >> 6 & 0x3e0) | (c >> 3 & 0x1f)) as usize;
        if self.known[n] >= 0 { return self.known[n] as u8 }
        let part = |n: u32| (c >> n & 0xff) * 0x01010101;
        // SAFETY: the colours of our window's screen.
        let pen = unsafe { ((*self.g).ObtainBestPenA)(self.g, self.map, part(16), part(8), part(0), null_mut()) };
        if pen as i32 >= 0 { self.ours.push(pen as u32) }
        self.known[n] = (pen as i32).clamp(0, 255) as i16;
        self.known[n] as u8
    }
}
impl Drop for Pens { fn drop(&mut self) { for p in &self.ours { unsafe { ((*self.g).ReleasePen)(self.g, self.map, *p as _); } } } }
/// The screen's font, as the installers use it: how much larger than usual, and its letters if they are in a file that can be read.
/// Without that the program keeps its own letters.
///
/// # Safety
/// The interfaces are open and the screen is locked.
unsafe fn users_font(i: *mut IntuitionIFace, g: *mut GraphicsIFace, s: *mut sys::Screen, room: egui::Vec2, least: egui::Vec2) -> (f32, i32, Option<egui::epaint::text::FontInsert>) {
    unsafe {
        let d = ((*i).GetScreenDrawInfo)(i, s);
        if d.is_null() { return (1.0, 30, None) }
        // struct DrawInfo: dri_Font. struct TextFont: its name and tf_YSize.
        let font: *mut u8 = at(d.cast(), 8);
        let name: *const std::ffi::c_char = at(font, 10);
        let name = if name.is_null() { Vec::new() } else { CStr::from_ptr(name).to_bytes().to_vec() };
        let bar = at::<u16>(font, 20) as i32 + 14;
        let zoom = crate::font::zoom(at(font, 20), room - vec2(0.0, 3.0 * bar as f32), least);
        // struct RastPort has 100 bytes.
        let mut port = [0u32; 32];
        ((*g).InitRastPort)(g, port.as_mut_ptr().cast());
        ((*g).SetFont)(g, port.as_mut_ptr().cast(), font.cast());
        let wide = ((*g).TextLength)(g, port.as_mut_ptr().cast(), crate::font::SAMPLE.as_ptr().cast(), crate::font::SAMPLE.len() as u16);
        ((*i).FreeScreenDrawInfo)(i, s, d);
        let name = name.strip_suffix(b".font").unwrap_or(&name);
        // The program has a newer copy of AmigaOS's usual font.
        if name.is_empty() || name == b"DejaVu Sans" { return (zoom, bar, None) }
        let read = |f: Vec<u8>| std::fs::read(OsString::from_vec(f)).ok();
        let font = read([b"FONTS:", name, b".otag"].concat()).and_then(|t| crate::font::file(&t)).and_then(|f| read(latin(&f))).and_then(|data| crate::font::insert(data, wide as f32, zoom));
        (zoom, bar, font)
    }
}
fn number(menu: usize, line: usize, beside: usize) -> u32 { ((menu + 1) << 16 | line << 8 | beside) as u32 }
/// The menus take only texts in UTF-8 and show them as ISO 8859-1.
fn plain(t: &str) -> String { t.chars().map(|c| if c.is_ascii() { c } else { '?' }).collect() }

/// What is on the clipboard, and what else belongs to the whole system.
struct System<'a> { i: *mut IntuitionIFace, wb: *mut WorkbenchIFace, icon: *mut IconIFace, dos: *mut DOSIFace, clip: *mut TextClipIFace, port: &'a AmigaMsgPort }
impl System<'_> {
    fn copy(&self, t: &str) { let t = latin(t); unsafe { ((*self.clip).WriteClipVector)(self.clip, t.as_ptr(), t.len() as u32); } }
    fn paste(&self) -> Option<String> {
        // SAFETY: both are filled if it works, and the text is given back after it was copied.
        unsafe {
            let (mut p, mut n): (*mut u8, u32) = (null_mut(), 0);
            if ((*self.clip).ReadClipVector)(self.clip, &mut p, &mut n) == 0 || p.is_null() { return None }
            let t = std::slice::from_raw_parts(p, n as usize).iter().map(|b| *b as char).collect();
            ((*self.clip).DisposeClipVector)(self.clip, p);
            Some(t)
        }
    }
    /// launch-handler starts the browser that the user has chosen.
    fn open_url(&self, url: &str) {
        let mut t = latin(&format!("URL:{url}"));
        t.push(0);
        unsafe { let f = ((*self.dos).Open)(self.dos, t.as_ptr(), 1006); if f != 0 { ((*self.dos).Close)(self.dos, f); } }
    }
    /// A message of Workbench: the files that were dropped, and if our icon was opened.
    fn message(&self) -> Option<(bool, Vec<PathBuf>)> {
        let m = self.port.get_raw()?;
        // SAFETY: Workbench's message (struct AppMessage) with its locks and names, read before it is answered.
        unsafe {
            let p: *const u8 = m.cast();
            let (n, list): (i32, *const u8) = (at(p, 30), at(p, 34));
            let mut files = Vec::new();
            for k in 0..if list.is_null() { 0 } else { n.clamp(0, 4096) as usize } {
                let (lock, name): (u32, *const u8) = (at(list, k * 8), at(list, k * 8 + 4));
                let mut path = vec![0u8; 4096];
                if lock != 0 && ((*self.dos).NameFromLock)(self.dos, lock, path.as_mut_ptr(), 4096) == 0 { continue }
                if !name.is_null() && ((*self.dos).AddPart)(self.dos, path.as_mut_ptr(), name, 4096) == 0 { continue }
                files.push(OsString::from_vec(CStr::from_bytes_until_nul(&path).unwrap_or_default().to_bytes().to_vec()).into());
            }
            let icon = at::<u16>(p, 20) == 8;
            sys::exec_reply_msg(m);
            Some((icon, files))
        }
    }
    /// Hides the window and waits for its icon to be opened, or for Ctrl-C.
    fn iconify(&self, w: &Window) -> Vec<PathBuf> {
        let mut files = Vec::new();
        // SAFETY: our window and port, and an icon that is ours until it is given back.
        unsafe {
            // The program's own icon, or the one that all programs have.
            let own = std::env::current_exe().ok().map(|f| { let mut f = f.into_os_string().into_vec(); f.push(0); f });
            let mut icon = own.map_or(null_mut(), |f| ((*self.icon).GetDiskObject)(self.icon, f.as_ptr()));
            if icon.is_null() { icon = ((*self.icon).GetDefDiskObject)(self.icon, 3) }
            if icon.is_null() { return files }
            let app = ((*self.wb).AddAppIconA)(self.wb, 2, 0, c"Alpaca Studio".as_ptr().cast(), self.port.as_ptr(), 0, icon, null());
            if !app.is_null() {
                ((*self.i).HideWindow)(self.i, w.w);
                let end = amigaos4::signal::Cancel::MASK;
                'wait: loop {
                    let got = amigaos4::signal::wait(self.port.signal_mask() | end);
                    while let Some((opened, dropped)) = self.message() { files.extend(dropped); if opened { break 'wait } }
                    if got & end != 0 { STOP.store(true, SeqCst); break }
                }
                ((*self.wb).RemoveAppIcon)(self.wb, app);
                // 1 is WINDOW_FRONTMOST.
                ((*self.i).ShowWindow)(self.i, w.w, 1 as *mut _);
                ((*self.i).ActivateWindow)(self.i, w.w);
            }
            ((*self.icon).FreeDiskObject)(self.icon, icon);
        }
        files
    }
}
#[derive(Debug)]
struct Dropped(PathBuf);
impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path { &self.0 }
    fn bytes(&self) -> std::result::Result<Vec<u8>, String> { std::fs::read(&self.0).map_err(|e| e.to_string()) }
}

/// AmigaOS has ISO 8859-1.
fn latin(t: &str) -> Vec<u8> { t.chars().filter(|c| *c != '\0').map(|c| u8::try_from(c).unwrap_or(b'?')).collect() }

/// Intuition's messages as events of egui.
struct Input { events: Vec<Event>, modifiers: Modifiers, focused: bool, close: bool, sized: bool, iconify: bool, chosen: Vec<String>, mouse: Option<Pos2>, down: bool }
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
    fn take(&mut self, w: &Window, k: *mut KeymapIFace, s: &System) {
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
            let p = pos2((x as i32 - left) as f32, (y as i32 - top) as f32) / w.zoom;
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
                idcmp::RAWKEY => self.key(code, q, extra, k, s),
                idcmp::MENUPICK => self.chosen.extend(w.chosen()),
                idcmp::CLOSEWINDOW if code == 1 => self.iconify = true,
                idcmp::CLOSEWINDOW => self.close = true,
                idcmp::NEWSIZE => self.sized = true,
                idcmp::ACTIVEWINDOW | idcmp::INACTIVEWINDOW => { self.focused = class == idcmp::ACTIVEWINDOW; self.events.push(Event::WindowFocused(self.focused)) }
                _ => {}
            }
        }
        self.moved();
    }
    fn key(&mut self, code: u16, q: u16, dead: u32, k: *mut KeymapIFace, s: &System) {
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
        if self.modifiers.command && matches!(key, Some(Key::C | Key::X | Key::V)) {
            if pressed { match key { Some(Key::C) => self.events.push(Event::Copy), Some(Key::X) => self.events.push(Event::Cut), _ => if let Some(t) = s.paste() { self.events.push(Event::Paste(t)) } } }
            return;
        }
        if let Some(key) = key { self.events.push(Event::Key { key, physical_key: None, pressed, repeat: q & 0x200 != 0, modifiers: self.modifiers }) }
        if pressed && !self.modifiers.command {
            let t: String = typed(raw, q).chars().filter(|c| !c.is_control()).collect();
            // Cursor and function keys give a sequence that begins with 0x9b, which is a control character.
            if !t.is_empty() && !matches!(raw, 0x41..=0x59 | 0x70..=0x7f) { self.events.push(Event::Text(t)) }
        }
    }
}

/// Ctrl-C. clib4 looks for it in calls such as print, and would end the program there with everything still open.
static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop(_: i32) { STOP.store(true, SeqCst) }
unsafe extern "C" { fn signal(number: i32, handler: extern "C" fn(i32)) -> usize; static mut IIntuition: *mut IntuitionIFace; }
/// The crate amigaos4 takes the program's own intuition.library if there is one. Its own would stay open for good.
struct Shared;
impl Drop for Shared { fn drop(&mut self) { unsafe { IIntuition = null_mut() } } }

/// What has to be closed if the program fails: the window and where it takes dropped files.
static OURS: Mutex<Option<Ours>> = Mutex::new(None);
#[derive(Clone, Copy)]
struct Ours { i: *mut IntuitionIFace, wb: *mut WorkbenchIFace, w: *mut sys::Window, app: *mut sys::AppWindow, main: SignalTarget }
// SAFETY: only the main program uses the pointers. The others only signal it.
unsafe impl Send for Ours {}
/// A thread has failed, with this message.
static FAILED: Mutex<Option<String>> = Mutex::new(None);

/// Rust ends a program that fails at once here. Its window would stay open for ever with a title that is no longer in memory, and
/// the next program that lists the windows would crash.
fn when_it_fails() {
    let main = std::thread::current().id();
    let shell = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |e| {
        let said = e.payload().downcast_ref::<&str>().map(|t| t.to_string()).or(e.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let said = format!("{said}\n({})", e.location().map(|l| l.to_string()).unwrap_or_default());
        let ours = OURS.try_lock().ok().and_then(|mut o| if std::thread::current().id() == main { o.take() } else { *o });
        let Some(o) = ours else { return shell(e) };
        if std::thread::current().id() != main {
            // The window belongs to the main program, which ends in the usual way.
            if let Ok(mut f) = FAILED.try_lock() { *f = Some(said) }
            // SAFETY: the main program is there until it has seen this.
            unsafe { o.main.send() }
            // Not sleep(): with some versions of clib4 (seen with 2.8) it tells the program, in a thread, that Ctrl-C was pressed.
            loop { std::thread::park() }
        }
        // SAFETY: the libraries stay open, because nothing is given back any more, and nothing else uses the window from now on.
        unsafe {
            if !o.app.is_null() { ((*o.wb).RemoveAppWindow)(o.wb, o.app); }
            // A requester runs in a thread and belongs to the window, so it has to go first. If it doesn't, the window stays without its title.
            for _ in 0..50 { if rfd::OPEN.load(SeqCst) == 0 { break } rfd::cancel(); std::thread::sleep(Duration::from_millis(100)) }
            if rfd::OPEN.load(SeqCst) == 0 { ((*o.i).ClearMenuStrip)(o.i, o.w); ((*o.i).CloseWindow)(o.i, o.w) } else { ((*o.i).SetWindowTitles)(o.i, o.w, null(), usize::MAX as _) }
        }
        tell(o.i, &said);
        shell(e)
    }));
}
fn tell(i: *mut IntuitionIFace, said: &str) {
    let text = |t: &str| { let mut t = latin(&t.replace('%', "%%")); t.push(0); t };
    let (title, body, button) = (text("Alpaca Studio"), text(&format!("Alpaca Studio has a fault and has to end.\nChanges since the last time you saved are lost.\n\n{said}")), text("OK"));
    // struct EasyStruct: size, flags, title, text, buttons, screen, tags
    let r = [28, 0, title.as_ptr() as u32, body.as_ptr() as u32, button.as_ptr() as u32, 0, 0];
    // SAFETY: the texts stay until it is answered, and have no places to fill in.
    unsafe { ((*i).EasyRequestArgs)(i, null_mut(), r.as_ptr().cast(), null_mut(), null_mut()); }
}

/// When the next picture is due, because the program or one of its threads wants one.
struct Wake { target: Mutex<SignalTarget>, main: std::thread::ThreadId, due: Mutex<Option<Instant>> }

pub fn show_drawer(f: &Path) {
    let Ok(l) = Library::open("workbench.library", 53) else { return };
    let Ok(i) = l.interface::<WorkbenchIFace>("main", 1) else { return };
    let mut name = f.as_os_str().as_bytes().to_vec();
    name.push(0);
    // WBOPENA_Show: DDFLAGS_SHOWALL
    let tags = [TagItem { ti_Tag: 0x8000_a000 + 75, ti_Data: 2 }, TagItem { ti_Tag: 0, ti_Data: 0 }];
    // SAFETY: the name and the tags stay until it returns.
    unsafe { ((*i.as_ptr()).OpenWorkbenchObjectA)(i.as_ptr(), name.as_ptr() as _, tags.as_ptr()); }
}
pub fn start(f: &Path) -> bool {
    let Ok(l) = Library::open("dos.library", 53) else { return false };
    let Ok(i) = l.interface::<DOSIFace>("main", 1) else { return false };
    let i = i.as_ptr();
    // In quotes "*" and the quote itself need a "*".
    let mut line = vec![b'"'];
    for b in f.as_os_str().as_bytes() { if matches!(b, b'*' | b'"') { line.push(b'*') } line.push(*b) }
    line.extend(b"\"\0");
    let t = |tag: u32, data: u32| TagItem { ti_Tag: 0x8000_0020 + tag, ti_Data: data };
    // SAFETY: the texts stay until it returns. With SYS_Asynch (3) the started program's Shell closes both files, unless it can't be started.
    unsafe {
        let (a, b) = (((*i).Open)(i, c"NIL:".as_ptr() as _, 1005), ((*i).Open)(i, c"NIL:".as_ptr() as _, 1006));
        let yes = ((*i).SystemTagList)(i, line.as_ptr() as _, [t(1, a), t(2, b), t(3, 1), TagItem { ti_Tag: 0, ti_Data: 0 }].as_ptr()) != -1;
        if !yes { for f in [a, b] { if f != 0 { ((*i).Close)(i, f); } } }
        yes
    }
}

pub fn run(name: &str, options: NativeOptions, make: Make) -> Result {
    let error = |e| format!("{e:?}");
    // SAFETY: 2 is SIGINT, and the function only sets a flag.
    unsafe { self::signal(2, stop); }
    let (il, gl, kl) = (Library::open("intuition.library", 54).map_err(error)?, Library::open("graphics.library", 54).map_err(error)?, Library::open("keymap.library", 50).map_err(error)?);
    let (i, g, k) = (il.interface::<IntuitionIFace>("main", 1).map_err(error)?, gl.interface::<GraphicsIFace>("main", 1).map_err(error)?, kl.interface::<KeymapIFace>("main", 1).map_err(error)?);
    let (wl, ol, dl, cl) = (Library::open("workbench.library", 53).map_err(error)?, Library::open("icon.library", 53).map_err(error)?, Library::open("dos.library", 53).map_err(error)?, Library::open("textclip.library", 0).map_err(error)?);
    let (wb, icon, dos, clip) = (wl.interface::<WorkbenchIFace>("main", 1).map_err(error)?, ol.interface::<IconIFace>("main", 1).map_err(error)?, dl.interface::<DOSIFace>("main", 1).map_err(error)?, cl.interface::<TextClipIFace>("main", 1).map_err(error)?);
    // SAFETY: only this thread uses it, and it is taken back before the library is closed.
    let _shared = unsafe { IIntuition.is_null() }.then(|| { unsafe { IIntuition = i.as_ptr() } Shared });
    let port = AmigaMsgPort::new().map_err(error)?;
    let system = System { i: i.as_ptr(), wb: wb.as_ptr(), icon: icon.as_ptr(), dos: dos.as_ptr(), clip: clip.as_ptr(), port: &port };
    let (signal, mut waiter) = (Signal::alloc().map_err(error)?, Waiter::new().map_err(error)?);
    let v = &options.viewport;
    let mut w = Window::open(i.as_ptr(), g.as_ptr(), v.title.as_deref().unwrap_or(name), v.inner_size.unwrap_or(vec2(800.0, 600.0)), v.min_inner_size.unwrap_or(vec2(320.0, 200.0)))?;

    // Files that are dropped on it. It is no error if the window isn't on Workbench's screen.
    // SAFETY: our window and port. The AppWindow is removed before the window is closed.
    let app_window = unsafe { ((*system.wb).AddAppWindowA)(system.wb, 1, 0, w.w, port.as_ptr(), null()) };
    rfd::PARENT.store(w.w, SeqCst);
    *OURS.lock().unwrap() = Some(Ours { i: i.as_ptr(), wb: wb.as_ptr(), w: w.w, app: app_window, main: signal.target() });
    when_it_fails();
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
    // After the program's own font, so before it. A letter that it doesn't have is taken from there.
    if let Some(f) = w.font.take() { ctx.add_font(f) }
    // Each step of an animation would be a picture of its own.
    ctx.all_styles_mut(|s| { s.animation_time = 0.0; s.visuals.text_cursor.blink = false });

    // How long each picture takes, for SetEnv STUDIO_TIMES <file>.
    let mut measure = std::env::var_os("STUDIO_TIMES").and_then(|f| std::fs::File::create(f).ok());
    let (start, mut painter) = (Instant::now(), Painter::default());
    let mut input = Input { events: Vec::new(), modifiers: Modifiers::default(), focused: true, close: false, sized: false, iconify: false, chosen: Vec::new(), mouse: None, down: false };
    let mut due = Some(Instant::now());
    let mut dropped: Vec<PathBuf> = Vec::new();
    loop {
        input.take(&w, k.as_ptr(), &system);
        while let Some((_, files)) = system.message() { dropped.extend(files) }
        if std::mem::take(&mut input.iconify) { dropped.extend(system.iconify(&w)); input.sized = true }
        if STOP.swap(false, SeqCst) { input.close = true }
        if FAILED.lock().unwrap().is_some() { if rfd::OPEN.load(SeqCst) == 0 { break } rfd::cancel() }
        if let Some(t) = wake.due.lock().unwrap().take() { due = Some(due.map_or(t, |d| d.min(t))) }
        let now = Instant::now();
        if input.events.is_empty() && !input.close && !input.sized && input.chosen.is_empty() && dropped.is_empty() && due.is_none_or(|d| d > now) {
            let time = due.map(|d| TimerVal::from_micros((d - now).as_micros().max(1000) as u64));
            // Ctrl-C is like the close gadget.
            match waiter.wait(w.signal() | signal.mask() | port.signal_mask(), time) { Err(_) => input.close = true, Ok(Waited::TimedOut | Waited::Signals(_)) => {} }
            continue;
        }
        due = None;
        input.sized = false;
        let (_, _, wide, high) = w.inside();
        painter.size(wide, high);
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(wide as f32, high as f32) / w.zoom)), time: Some(start.elapsed().as_secs_f64()), focused: input.focused, events: std::mem::take(&mut input.events), max_texture_side: Some(4096), dropped_files: std::mem::take(&mut dropped).into_iter().map(|f| Arc::new(Dropped(f)) as egui::DroppedFileHandle).collect(), ..Default::default() };
        let what = if measure.is_some() { format!("{:?}", raw.events).chars().take(60).collect() } else { String::new() };
        let info = raw.viewports.entry(ViewportId::ROOT).or_default();
        info.native_pixels_per_point = Some(w.zoom);
        info.focused = Some(input.focused);
        // Not while a requester belongs to the window. Only Ctrl-C can ask for that.
        let close = std::mem::take(&mut input.close) && rfd::OPEN.load(SeqCst) == 0;
        if close { info.events.push(ViewportEvent::Close) }

        // One for each picture.
        if !input.chosen.is_empty() { let c = Chosen(input.chosen.remove(0)); ctx.data_mut(|d| { d.insert_temp(egui::Id::NULL, c); }) }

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
        for c in &full.platform_output.commands { match c { egui::OutputCommand::CopyText(t) => system.copy(t), egui::OutputCommand::OpenUrl(u) => system.open_url(&u.url), _ => {} } }
        if let Some(m) = ctx.data_mut(|d| d.get_temp::<Menus>(egui::Id::NULL)) { w.set_menus(m) }
        let l = painter.draw(&ctx, full);
        let c = Instant::now();
        w.show(&painter, &l);
        if let Some(f) = &mut measure { let _ = writeln!(f, "{} ms: program {}, drawing {}, screen {}, {} pixels in {} places, {what}{}", a.elapsed().as_millis(), (b - a).as_millis(), (c - b).as_millis(), c.elapsed().as_millis(), l.iter().map(|p| (p.x1 - p.x0) * (p.y1 - p.y0)).sum::<usize>(), l.len(), if due.is_some_and(|d| d <= Instant::now()) { format!(", again at once: {:?}", ctx.repaint_causes()) } else { String::new() }); }
        if end || close && !stay { break }
    }
    // The threads may still want to signal a program that has ended.
    ctx.set_request_repaint_callback(|_| {});
    rfd::PARENT.store(null_mut(), SeqCst);
    *OURS.lock().unwrap() = None;
    // SAFETY: ours, and nothing else uses it.
    if !app_window.is_null() { unsafe { ((*system.wb).RemoveAppWindow)(system.wb, app_window); } }
    while system.message().is_some() {}
    if let Some(said) = FAILED.lock().unwrap().take() { drop(w); tell(i.as_ptr(), &said) }
    Ok(())
}
/// Studio's window has priority 0. A thread gets that of the one that starts it.
pub fn background() {
    // SAFETY: a task may always change its own priority.
    unsafe { sys::exec_set_task_pri(sys::exec_find_task(null()), -3); }
}
