//! Windows, buttons, lists and fields that look and lie as those of ReAction do on AmigaOS 4. The colours and the lines are measured
//! on pictures of AmigaOS 4.1 with its usual settings. The background and the little pictures are our own.
use eframe::egui::{self, Align2, Color32, FontId, Id, Key, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, pos2, vec2};
use std::hash::Hash;

const fn hex(c: u32) -> Color32 { Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8) }
pub const TEXT: Color32 = hex(0x000000);
pub const OFF: Color32 = hex(0x8c8a8c);
pub const RED: Color32 = hex(0xff2018);
pub const WRONG: Color32 = hex(0xb01008);
pub const EDGE: Color32 = hex(0x42415a);
pub const WELL: Color32 = hex(0xcecfce);
pub const FILL: Color32 = hex(0x638ece);
const PAPER: Color32 = hex(0xf0ece8);
const SHINE: Color32 = hex(0xefefef);
const SHADOW: Color32 = hex(0x8c928c);
pub const SIZE: f32 = 12.7;
/// The height of a button or a field, and of a line in a list.
pub const HIGH: f32 = 22.0;
const LINE: f32 = 17.0;
pub const BAR: f32 = 17.0;

const USUAL: &str = "DejaVu Sans";
/// AmigaOS's usual letters, for the installer's window. Studio itself has the user's on AmigaOS.
pub fn usual(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name(USUAL.into())) }

pub fn style(ctx: &egui::Context) {
    use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
    ctx.add_font(FontInsert::new("DejaVu Sans", egui::FontData::from_static(include_bytes!("../fonts/DejaVuSans.ttf")), [egui::FontFamily::Proportional, egui::FontFamily::Name(USUAL.into())].map(|family| InsertFontFamily { family, priority: FontPriority::Highest }).into()));
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.visuals.hyperlink_color = hex(0x2f62b0);
        for (t, f) in s.text_styles.iter_mut() { f.size = if *t == egui::TextStyle::Monospace { 13.0 } else { SIZE } }
        s.spacing.item_spacing = vec2(4.0, 3.0);
        s.spacing.interact_size.y = HIGH;
        let v = &mut s.visuals;
        v.override_text_color = Some(TEXT);
        v.weak_text_color = Some(hex(0x505050));
        v.selection.bg_fill = FILL;
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.extreme_bg_color = WELL;
        v.text_edit_bg_color = Some(WELL);
        v.window_fill = hex(0xfffbe0);                              // the little help windows
        v.window_stroke = Stroke::new(1.0, EDGE);
        v.menu_corner_radius = 0.0.into();
        v.window_corner_radius = 0.0.into();
        v.popup_shadow = egui::Shadow::NONE;
        v.text_cursor.stroke = Stroke::new(2.0, hex(0x214d8c));
    });
}

/* ---- drawing ---- */

/// A line as thin as this screen can show it sharply.
pub fn unit(p: &Painter) -> f32 { let n = p.pixels_per_point(); n.round().max(1.0) / n }
fn sharp(p: &Painter, r: Rect) -> Rect { let n = p.pixels_per_point(); let f = |v: f32| (v * n).round() / n; Rect::from_min_max(pos2(f(r.min.x), f(r.min.y)), pos2(f(r.max.x), f(r.max.y))) }
pub fn shade(p: &Painter, r: Rect, stops: &[(f32, Color32)], upright: bool) {
    let mut m = egui::Mesh::default();
    for (t, c) in stops {
        let (a, b) = if upright { let y = egui::lerp(r.y_range(), *t); (pos2(r.left(), y), pos2(r.right(), y)) } else { let x = egui::lerp(r.x_range(), *t); (pos2(x, r.top()), pos2(x, r.bottom())) };
        m.colored_vertex(a, *c);
        m.colored_vertex(b, *c);
    }
    for i in 0..stops.len() as u32 - 1 { m.add_triangle(i * 2, i * 2 + 1, i * 2 + 3); m.add_triangle(i * 2, i * 2 + 3, i * 2 + 2) }
    p.add(m);
}
/// Two colours around a box: at the left and the top, and at the right and the bottom.
fn edges(p: &Painter, r: Rect, a: Color32, b: Color32) {
    let u = unit(p);
    p.rect_filled(Rect::from_min_max(r.min, pos2(r.right(), r.top() + u)), 0.0, a);
    p.rect_filled(Rect::from_min_max(r.min, pos2(r.left() + u, r.bottom())), 0.0, a);
    p.rect_filled(Rect::from_min_max(pos2(r.left(), r.bottom() - u), r.max), 0.0, b);
    p.rect_filled(Rect::from_min_max(pos2(r.right() - u, r.top()), r.max), 0.0, b);
}
#[derive(Clone, Copy, PartialEq)]
pub enum Look { Up, Down, Off }
/// The raised face of a button.
pub fn face(p: &Painter, r: Rect, look: Look, upright: bool) {
    let r = sharp(p, r);
    let (a, b) = match look { Look::Up => (hex(0xb3b1b3), hex(0xd8d8d8)), Look::Down => (hex(0x4a79b5), hex(0x9cbaef)), Look::Off => (hex(0xc4c2c4), hex(0xd8d8d8)) };
    shade(p, r, &[(0.0, a), (1.0, b)], upright);
    let u = unit(p);
    if look == Look::Down { edges(p, r.shrink(u), hex(0x214d8c), hex(0xbdd7f7)) } else { edges(p, r.shrink(u), hex(0xe7e3e7), hex(0x949694)) }
    let e = if look == Look::Off { hex(0x8c8a9c) } else { EDGE };
    edges(p, r, e, e);
}
/// The sunken box of a field or a list.
pub fn well(p: &Painter, r: Rect, fill: Color32) { let r = sharp(p, r); p.rect_filled(r, 0.0, fill); well_edge(p, r) }
fn well_edge(p: &Painter, r: Rect) { let r = sharp(p, r); edges(p, r.shrink(unit(p)), SHINE, SHADOW); edges(p, r, EDGE, EDGE) }
/// The arrow that goes round, on a chooser.
pub fn cycle(p: &Painter, c: Pos2, scale: f32, colour: Color32) {
    let s = Stroke::new(2.0 * scale, colour);
    let q = |x: f32, y: f32| c + vec2(x, y) * scale;
    p.add(Shape::line(vec![q(1.0, -5.0), q(-3.0, -5.0), q(-4.5, -3.5), q(-4.5, 3.5), q(-3.0, 5.0), q(2.5, 5.0), q(4.0, 3.5), q(4.0, 2.0)], s));
    p.add(Shape::convex_polygon(vec![q(0.5, -2.5), q(7.0, -2.5), q(3.8, 1.5)], colour, Stroke::NONE));
    p.line_segment([q(1.0, -5.0), q(3.8, -3.5)], s);
}
pub fn tick(p: &Painter, r: Rect, scale: f32, colour: Color32) {
    let q = |x: f32, y: f32| r.min + vec2(x, y) * scale;
    p.add(Shape::line(vec![q(6.0, 11.0), q(9.0, 15.5), q(10.0, 15.5), q(15.5, 5.0)], Stroke::new(2.2 * scale, colour)));
}
pub fn arrow(p: &Painter, c: Pos2, scale: f32, up: bool) {
    let d = if up { 3.5 } else { -3.5 } * scale;
    p.add(Shape::closed_line(vec![pos2(c.x - 4.0 * scale, c.y + d), pos2(c.x + 4.0 * scale, c.y + d), pos2(c.x, c.y - d)], Stroke::new(unit(p), TEXT)));
}
/// The slightly uneven paper behind everything.
pub fn paper(p: &Painter, r: Rect, scale: f32) {
    let id = Id::unique("reaction paper");
    let t: egui::TextureHandle = p.ctx().data(|d| d.get_temp(id)).unwrap_or_else(|| {
        const N: usize = 128;
        let mut seed = 0x2545_f491_u32;
        let mut next = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; (seed >> 8 & 0xff) as i32 - 128 };
        let fine: Vec<i32> = (0..N * N).map(|_| next()).collect();
        let at = |x: usize, y: usize| fine[y % N * N + x % N];
        // A little grain, and soft marks that are longer than high.
        let pixels = (0..N * N).map(|i| {
            let (x, y) = (i % N, i / N);
            let soft: i32 = (0..5).flat_map(|a| (0..3).map(move |b| (a, b))).map(|(a, b)| at(x + a, y + b)).sum::<i32>() / 15;
            let v = at(x, y) / 90 + soft / 11;
            let c = |b: u8| (b as i32 + v).clamp(0, 255) as u8;
            Color32::from_rgb(c(PAPER.r()), c(PAPER.g()), c(PAPER.b()))
        }).collect();
        let t = p.ctx().load_texture("reaction paper", egui::ColorImage::new([N, N], pixels), egui::TextureOptions::NEAREST_REPEAT);
        p.ctx().data_mut(|d| { d.insert_temp(id, t.clone()); });
        t
    });
    p.image(t.id(), r, Rect::from_min_size(Pos2::ZERO, r.size() / 128.0 / scale), Color32::WHITE);
}
#[derive(Clone, Copy, PartialEq)]
pub enum Gadget { Iconify, Zoom, Depth }
/// A window's borders and title. Gives what is inside, and the places of the gadgets: closing first, then those at the right.
pub fn borders(p: &Painter, r: Rect, title: &str, font: fn(f32) -> FontId, active: bool, scale: f32, right: &[Gadget]) -> (Rect, Vec<Rect>) {
    let r = sharp(p, r);
    let (dark, light, band, inner) = if active { (hex(0x18204a), hex(0x94beff), FILL, hex(0x214d8c)) } else { (hex(0x4a4a4a), hex(0xefefef), hex(0xbdbebd), hex(0x7b7d7b)) };
    p.rect_filled(r, 0.0, band);
    let u = unit(p);
    let top = Rect::from_min_size(r.min, vec2(r.width(), 30.0 * scale));
    if active { shade(p, top, &[(0.0, hex(0x4a79b5)), (0.4, hex(0x638ace)), (0.65, hex(0x8caee7)), (1.0, hex(0xbdd7f7))], true) } else { shade(p, top, &[(0.0, hex(0xa9a9a9)), (1.0, hex(0xdedfde))], true) }
    edges(p, r.shrink(u), light, inner);
    edges(p, r, dark, dark);
    let inside = sharp(p, Rect::from_min_max(pos2(r.left() + 5.0 * scale, r.top() + 31.0 * scale), pos2(r.right() - 5.0 * scale, r.bottom() - 22.0 * scale)));
    edges(p, inside.expand(u), dark, dark);
    let ink = if active { TEXT } else { hex(0x404040) };
    let line = Stroke::new(unit(p), ink);
    let boxed = |x: f32, y: f32, w: f32, h: f32, fill: Color32| { let b = sharp(p, Rect::from_min_size(pos2(x, y), vec2(w, h) * scale)); p.rect(b, 0.0, fill, line, StrokeKind::Inside); b };
    let pale = Color32::from_white_alpha(150);
    let y = r.top() + 11.0 * scale;
    // A question has no gadgets: one of its buttons has to be pressed.
    let indent = if right.is_empty() { 12.0 } else { boxed(r.left() + 12.0 * scale, y, 8.0, 8.0, hex(0xe8f0ff)); 36.0 };
    let mut places = vec![Rect::from_min_size(r.min, vec2(30.0, 30.0) * scale)];
    for (i, g) in right.iter().enumerate() {
        let x = r.right() - (7.0 + 14.0 + 19.5 * (right.len() - 1 - i) as f32) * scale;
        let y = r.top() + 8.5 * scale;
        match g {
            Gadget::Iconify => { boxed(x, y, 14.0, 14.0, pale); boxed(x, y + 7.0 * scale, 7.0, 7.0, Color32::WHITE); }
            Gadget::Zoom => { boxed(x, y, 14.0, 14.0, pale); boxed(x, y, 7.0, 7.0, Color32::WHITE); }
            Gadget::Depth => { boxed(x, y, 9.0, 9.0, pale); boxed(x + 5.0 * scale, y + 5.0 * scale, 9.0, 9.0, Color32::WHITE); }
        }
        places.push(Rect::from_center_size(pos2(x + 7.0 * scale, r.top() + 15.0 * scale), vec2(19.0, 26.0) * scale));
    }
    let end = r.right() - (12.0 + 20.0 * right.len() as f32) * scale;
    p.with_clip_rect(Rect::from_min_max(top.min, pos2(end, top.bottom())).intersect(p.clip_rect())).text(pos2(r.left() + indent * scale, top.center().y), Align2::LEFT_CENTER, title, font(SIZE * scale), ink);
    if right.is_empty() { return (inside, places) }
    let c = r.max - vec2(7.0, 6.0) * scale;
    p.add(Shape::convex_polygon(vec![c, c - vec2(11.0, 0.0) * scale, c - vec2(0.0, 11.0) * scale], pale, line));
    (inside, places)
}

/* ---- the program's own window ---- */

/// Each command to the window makes egui draw once more, so only a new title is sent. Otherwise Studio would never rest.
#[cfg_attr(not(any(test, target_os = "amigaos")), allow(dead_code))]
pub fn name_window(ctx: &egui::Context, title: &str) {
    let id = Id::unique("window title");
    if ctx.data(|d| d.get_temp::<String>(id)).as_deref() == Some(title) { return }
    ctx.data_mut(|d| { d.insert_temp(id, title.to_string()); });
    ctx.send_viewport_cmd(ViewportCommand::Title(title.into()));
}

/// Draws the frame of the program's window and does what a frame has to do. Gives what is inside, and true if it is to be closed.
pub fn window(ui: &mut Ui, title: &str) -> (Rect, bool) {
    let ctx = ui.ctx().clone();
    let r = ui.max_rect();
    // There it is a window of Intuition, with its own frame.
    if cfg!(target_os = "amigaos") {
        name_window(&ctx, title);
        paper(ui.painter(), r, 1.0);
        return (r, false);
    }
    let (active, large) = ctx.input(|i| (i.focused, i.viewport().maximized.unwrap_or(false)));
    let (inside, places) = borders(ui.painter(), r, title, FontId::proportional, active, 1.0, &[Gadget::Iconify, Gadget::Zoom]);
    paper(ui.painter(), inside, 1.0);
    let bar = ui.interact(Rect::from_min_size(r.min, vec2(r.width(), 30.0)), Id::unique("title bar"), Sense::click_and_drag());
    if bar.drag_started() { ctx.send_viewport_cmd(ViewportCommand::StartDrag) }
    let mut zoom = bar.double_clicked();
    let gadget = |ui: &mut Ui, n: usize, name: &str| {
        let g = ui.interact(places[n], Id::unique(("gadget", n)), Sense::click());
        g.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        if g.is_pointer_button_down_on() { ui.painter().rect_filled(places[n].shrink(3.0), 0.0, Color32::from_black_alpha(50)); }
        g.on_hover_text(name).clicked()
    };
    let close = gadget(ui, 0, "Close window");
    if gadget(ui, 1, "Minimise window") { ctx.send_viewport_cmd(ViewportCommand::Minimized(true)) }
    zoom |= gadget(ui, 2, if large { "Normal size" } else { "Full size" });
    if zoom { ctx.send_viewport_cmd(ViewportCommand::Maximized(!large)) }
    if !large {
        use egui::{CursorIcon as C, ResizeDirection as D};
        let (w, corner) = (5.0, 20.0);
        let b = |a: Pos2, c: Pos2| Rect::from_min_max(a, c);
        for (n, (at, way, look)) in [
            (b(r.left_top(), pos2(r.right(), r.top() + 3.0)), D::North, C::ResizeVertical), (b(pos2(r.left(), r.bottom() - w), r.max), D::South, C::ResizeVertical),
            (b(r.min, pos2(r.left() + w, r.bottom())), D::West, C::ResizeHorizontal), (b(pos2(r.right() - w, r.top()), r.max), D::East, C::ResizeHorizontal),
            (b(pos2(r.left(), r.bottom() - corner), pos2(r.left() + corner, r.bottom())), D::SouthWest, C::ResizeNeSw), (b(r.max - Vec2::splat(corner), r.max), D::SouthEast, C::ResizeNwSe),
        ].into_iter().enumerate() {
            let e = ui.interact(at, Id::unique(("window edge", n)), Sense::drag()).on_hover_cursor(look);
            if e.drag_started() { ctx.send_viewport_cmd(ViewportCommand::BeginResize(way)) }
        }
    }
    (inside, close)
}
/// Puts something into this place.
pub fn at<R>(ui: &mut Ui, r: Rect, salt: impl Hash + std::fmt::Debug, add: impl FnOnce(&mut Ui) -> R) -> R {
    let mut c = ui.new_child(UiBuilder::new().max_rect(r).id_salt(salt).layout(egui::Layout::top_down(egui::Align::Min)));
    c.set_clip_rect(r.expand(1.0).intersect(ui.clip_rect()));
    let a = add(&mut c);
    #[cfg(test)] assert!(c.min_rect().right() <= r.right() + 1.5, "too wide: {:?} in {r:?}", c.min_rect());
    a
}
/// A question in a window of its own. Gives the number of the button.
pub fn requester(ctx: &egui::Context, title: &str, text: &str, buttons: &[&str]) -> Option<usize> {
    let g = ctx.fonts_mut(|f| f.layout(text.into(), FontId::proportional(SIZE), TEXT, 520.0));
    let size = vec2(g.size().x.max(buttons.len() as f32 * 130.0).max(260.0) + 44.0, g.size().y + 116.0);
    panel(ctx, title, size, buttons, |ui| {
        let b = ui.max_rect();
        well(ui.painter(), b, WELL);
        ui.painter().galley(b.center() - g.size() / 2.0, g, TEXT);
        // The words are also there for those who can't see them.
        ui.interact(b, Id::unique("requester text"), Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    })
}
/// A window over the others, with a row of buttons at the bottom. Gives the number of the button.
pub fn panel(ctx: &egui::Context, title: &str, size: Vec2, buttons: &[&str], add: impl FnOnce(&mut Ui)) -> Option<usize> {
    let mut m = egui::Modal::new(Id::unique("requester")).frame(egui::Frame::NONE);
    m.backdrop_color = Color32::from_black_alpha(40);
    m.show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        let (inside, _) = borders(ui.painter(), r, title, FontId::proportional, true, 1.0, &[]);
        paper(ui.painter(), inside, 1.0);
        at(ui, Rect::from_min_max(inside.min + vec2(4.0, 4.0), pos2(inside.right() - 4.0, inside.bottom() - HIGH - 9.0)), "inside", add);
        at(ui, Rect::from_min_max(pos2(inside.left() + 4.0, inside.bottom() - HIGH - 4.0), inside.max - vec2(4.0, 4.0)), "buttons", |ui| spread(ui, buttons))
    }).inner
}

/* ---- gadgets ---- */

/// The letter after _ is underlined. It presses the button with Alt, or alone if no field is active, as on the Amiga.
pub fn key(ui: &Ui, label: &str) -> bool {
    let Some(k) = label.split_once('_').and_then(|x| x.1.chars().next()).and_then(|c| Key::from_name(&c.to_uppercase().to_string())) else { return false };
    // Behind a question nothing listens.
    if ui.memory(|m| m.top_modal_layer()).is_some_and(|l| l != ui.layer_id()) { return false }
    let free = ui.memory(|m| m.focused().is_none());
    ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, k) || free && i.modifiers.is_none() && i.consume_key(egui::Modifiers::NONE, k))
}
fn words(p: &Painter, c: Pos2, label: &str, colour: Color32, anchor: Align2) -> Rect {
    let plain = label.replacen('_', "", 1);
    let font = FontId::proportional(SIZE);
    let r = p.text(c, anchor, &plain, font.clone(), colour);
    if let Some(n) = label.find('_') && let Some(l) = label[n + 1..].chars().next() {
        let x = r.left() + p.layout_no_wrap(label[..n].into(), font.clone(), colour).size().x;
        let w = p.layout_no_wrap(l.to_string(), font, colour).size().x;
        p.rect_filled(sharp(p, Rect::from_min_size(pos2(x, r.bottom() - 2.0), vec2(w, unit(p)))), 0.0, colour);
    }
    r
}
/// name: what is read out for it, if that isn't its label.
pub fn press(ui: &mut Ui, size: Vec2, label: &str, name: &str, on: bool) -> Response {
    let (r, a) = ui.allocate_exact_size(size, if on { Sense::click() } else { Sense::hover() });
    let plain = label.replacen('_', "", 1);
    let name = if name.is_empty() { &plain } else { name };
    a.widget_info(|| WidgetInfo::labeled(Role::Button, on, name));
    let down = on && a.is_pointer_button_down_on();
    face(ui.painter(), r, if !on { Look::Off } else if down { Look::Down } else { Look::Up }, true);
    match label {
        "^" | "v" if on => arrow(ui.painter(), r.center(), 1.0, label == "^"),
        "^" | "v" | "<" | ">" => {
            let c = r.center();
            let (a, b) = match label { "^" => (vec2(4.0, 3.5), vec2(0.0, -3.5)), "v" => (vec2(4.0, -3.5), vec2(0.0, 3.5)), "<" => (vec2(3.5, 4.0), vec2(-3.5, 0.0)), _ => (vec2(-3.5, 4.0), vec2(3.5, 0.0)) };
            let other = if a.x.abs() > a.y.abs() { vec2(-a.x, a.y) } else { vec2(a.x, -a.y) };
            ui.painter().add(Shape::closed_line(vec![c + a, c + other, c + b], Stroke::new(1.0, if on { TEXT } else { OFF })));
        }
        "drawer" => glyph(ui.painter(), Glyph::Open, r.center(), 0.6, on),
        _ => { words(&ui.painter().with_clip_rect(r.shrink(3.0).intersect(ui.clip_rect())), r.center(), label, if on { TEXT } else { OFF }, Align2::CENTER_CENTER); }
    }
    if a.has_focus() { ui.painter().rect_stroke(r.shrink(3.0), 0.0, Stroke::new(1.0, FILL), StrokeKind::Inside); }
    let mut a = if name != plain { a.on_hover_text(name) } else { a };
    if on && key(ui, label) { a.flags.insert(egui::response::Flags::FAKE_PRIMARY_CLICKED) }
    a
}
pub fn button(ui: &mut Ui, label: &str, on: bool) -> Response {
    let w = ui.painter().layout_no_wrap(label.replacen('_', "", 1), FontId::proportional(SIZE), TEXT).size().x + 24.0;
    press(ui, vec2(w.max(66.0).round(), HIGH), label, "", on)
}
/// Buttons that share the whole width: (label, name, on). Those with an arrow are small.
pub fn buttons(ui: &mut Ui, l: &[(&str, String, bool)]) -> Option<usize> {
    let small = |b: &str| b == "^" || b == "v";
    let gap = 4.0;
    let few = l.iter().filter(|b| small(b.0)).count() as f32;
    let w = (ui.available_width() - gap * (l.len() - 1) as f32 - 36.0 * few) / (l.len() as f32 - few);
    let mut hit = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, (label, name, on)) in l.iter().enumerate() { if press(ui, vec2(if small(label) { 36.0 } else { w }, HIGH), label, name, *on).clicked() { hit = Some(i) } }
    });
    hit
}
/// The row at the bottom of a window: the first at the left, the last at the right, the others between them.
pub fn spread(ui: &mut Ui, l: &[&str]) -> Option<usize> {
    let r = ui.available_rect_before_wrap();
    let w = l.iter().map(|t| ui.painter().layout_no_wrap(t.replacen('_', "", 1), FontId::proportional(SIZE), TEXT).size().x + 24.0).fold(66.0, f32::max).round();
    let step = if l.len() > 1 { (r.width() - w) / (l.len() - 1) as f32 } else { 0.0 };
    let mut hit = None;
    for (i, t) in l.iter().enumerate() { at(ui, Rect::from_min_size(pos2(r.left() + step * i as f32, r.top()), vec2(w, HIGH)), i, |ui| if press(ui, vec2(w, HIGH), t, "", true).clicked() { hit = Some(i) }) }
    ui.allocate_space(vec2(r.width(), HIGH));
    hit
}
pub fn check(ui: &mut Ui, on: &mut bool, label: &str, name: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.into(), FontId::proportional(SIZE), TEXT);
    let (r, mut a) = ui.allocate_exact_size(vec2(26.0 + g.size().x, HIGH), Sense::click());
    if a.clicked() { *on = !*on; a.mark_changed() }
    let now = *on;
    a.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, now, if name.is_empty() { label } else { name }));
    let b = Rect::from_min_size(r.min, Vec2::splat(HIGH));
    face(ui.painter(), b, if a.is_pointer_button_down_on() { Look::Down } else { Look::Up }, true);
    if now { tick(ui.painter(), b, 1.0, TEXT) }
    if a.has_focus() { ui.painter().rect_stroke(b.shrink(3.0), 0.0, Stroke::new(1.0, FILL), StrokeKind::Inside); }
    ui.painter().galley(pos2(r.left() + 26.0, r.center().y - g.size().y / 2.0), g, TEXT);
    a
}
/// One of several. Gives the number of the new choice.
pub fn chooser(ui: &mut Ui, name: &str, shown: &str, choices: &[&str], width: f32) -> Option<usize> {
    let (r, a) = ui.allocate_exact_size(vec2(width, HIGH), Sense::click());
    a.widget_info(|| { let mut w = WidgetInfo::labeled(Role::ComboBox, true, name); w.current_text_value = Some(shown.into()); w });
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    face(&p, r, if a.is_pointer_button_down_on() { Look::Down } else { Look::Up }, true);
    cycle(&p, r.left_center() + vec2(10.5, 0.0), 1.0, hex(0x303030));
    p.vline((r.left() + 21.0).round(), r.y_range().shrink(4.0), Stroke::new(1.0, hex(0x7b7d7b)));
    p.text(r.left_center() + vec2(27.0, 0.0), Align2::LEFT_CENTER, shown, FontId::proportional(SIZE), TEXT);
    let mut hit = None;
    egui::Popup::menu(&a).gap(0.0).frame(egui::Frame::new().fill(hex(0xe7e7e7)).stroke(Stroke::new(1.0, EDGE)).inner_margin(2)).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let w = choices.iter().map(|c| ui.painter().layout_no_wrap(c.to_string(), FontId::proportional(SIZE), TEXT).size().x).fold(width - 18.0, f32::max) + 12.0;
        // A long list scrolls in a small window.
        let most = ui.ctx().content_rect().height() - 12.0;
        egui::ScrollArea::vertical().max_height(most).min_scrolled_height(most).show(ui, |ui| for (i, c) in choices.iter().enumerate() {
            let (r, a) = ui.allocate_exact_size(vec2(w, 19.0), Sense::click());
            if a.gained_focus() { a.scroll_to_me(None) }
            a.widget_info(|| WidgetInfo::selected(Role::Button, true, *c == shown, *c));
            if a.hovered() || a.has_focus() { ui.painter().rect_filled(r, 0.0, FILL); }
            ui.painter().text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, c, FontId::proportional(SIZE), TEXT);
            if a.clicked() { hit = Some(i); ui.close() }
        });
    });
    hit
}
/// One menu: its name and its lines, each with its key and whether it can be chosen. An empty line is a groove.
pub type Menu<'a> = (&'a str, Vec<(&'a str, &'a str, bool)>);
/// The line with the menus. Gives the name of the line that was chosen. sub: a line that opens a menu of its own, and what is in it.
/// How much room they need. AmigaOS has them on its screen.
pub const MENUS: f32 = if cfg!(target_os = "amigaos") { 2.0 } else { 20.0 };
#[cfg(target_os = "amigaos")]
pub fn menus<'a>(ui: &mut Ui, l: &[Menu<'a>], sub: (&str, &'a [String])) -> Option<&'a str> {
    let all = l.iter().map(|(name, lines)| (name.to_string(), lines.iter().map(|x| (x.0.into(), x.1.into(), x.2, if x.0 == sub.0 { sub.1.to_vec() } else { Vec::new() })).collect())).collect();
    let hit = eframe::menus(ui.ctx(), all)?;
    l.iter().flat_map(|m| &m.1).map(|x| x.0).chain(sub.1.iter().map(|s| s.as_str())).find(|t| *t == hit)
}
#[cfg(not(target_os = "amigaos"))]
pub fn menus<'a>(ui: &mut Ui, l: &[Menu<'a>], sub: (&str, &'a [String])) -> Option<&'a str> {
    let mut hit = None;
    let font = || FontId::proportional(SIZE);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (name, lines) in l {
            let g = ui.painter().layout_no_wrap(name.to_string(), font(), TEXT);
            let (r, a) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 20.0), Sense::click());
            a.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{name} menu")));
            let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&a));
            if open || a.hovered() || a.has_focus() { ui.painter().rect_filled(r, 0.0, FILL); }
            ui.painter().galley(r.center() - g.size() / 2.0, g, TEXT);
            egui::Popup::menu(&a).gap(0.0).frame(egui::Frame::new().fill(hex(0xe7e7e7)).stroke(Stroke::new(1.0, EDGE)).inner_margin(2)).show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let painter = ui.painter().clone();
                let wide = |t: &str| painter.layout_no_wrap(t.into(), font(), TEXT).size().x;
                let w = lines.iter().map(|x| wide(x.0) + wide(x.1)).fold(110.0, f32::max) + 44.0;
                for (t, keys, on) in lines {
                    if t.is_empty() { let (r, _) = ui.allocate_exact_size(vec2(w, 7.0), Sense::hover()); groove(ui.painter(), r.left() + 2.0, r.right() - 2.0, r.center().y); continue }
                    let (r, a) = ui.allocate_exact_size(vec2(w, 19.0), if *on { Sense::click() } else { Sense::hover() });
                    a.widget_info(|| WidgetInfo::labeled(Role::Button, *on, format!("{name}: {t}")));
                    if *on && (a.hovered() || a.has_focus()) { ui.painter().rect_filled(r, 0.0, FILL); }
                    let c = if *on { TEXT } else { OFF };
                    ui.painter().text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, t, font(), c);
                    ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, keys, font(), c);
                    if *t == sub.0 {
                        let x = r.right_center() - vec2(8.0, 0.0);
                        ui.painter().add(Shape::convex_polygon(vec![x, x + vec2(-6.0, -4.0), x + vec2(-6.0, 4.0)], c, Stroke::NONE));
                        let look = |s: &mut egui::Style| { s.visuals.window_fill = hex(0xe7e7e7); s.spacing.menu_margin = 2.into(); s.spacing.item_spacing.y = 0.0 };
                        let config = egui::containers::menu::MenuConfig::new().style(look);
                        if *on { egui::containers::menu::SubMenu::new().config(config).show(ui, &a, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let w = sub.1.iter().map(|t| wide(t)).fold(110.0, f32::max) + 20.0;
                            for t in sub.1 {
                                let (r, a) = ui.allocate_exact_size(vec2(w, 19.0), Sense::click());
                                a.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{}: {t}", sub.0)));
                                if a.hovered() || a.has_focus() { ui.painter().rect_filled(r, 0.0, FILL); }
                                ui.painter().text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, t, font(), TEXT);
                                if a.clicked() { hit = Some(t.as_str()); ui.close() }
                            }
                        }); }
                        continue
                    }
                    if a.clicked() { hit = Some(*t); ui.close() }
                }
            });
        }
    });
    hit
}
/// A field for text, one line or several.
pub fn edit(ui: &mut Ui, e: TextEdit<'_>) -> Response {
    let a = ui.add(e.frame(egui::Frame::new().fill(WELL).inner_margin(egui::Margin { left: 5, right: 4, top: 4, bottom: 2 })).min_size(vec2(0.0, HIGH)));
    let p = ui.painter();
    well_edge(p, a.rect);
    if a.has_focus() { let r = sharp(p, a.rect).shrink(unit(p)); edges(p, r, FILL, FILL) }
    a
}
/// The red title of a group, with a line to its right.
pub fn title(ui: &mut Ui, t: &str) {
    ui.add_space(3.0);
    let (r, a) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    a.widget_info(|| WidgetInfo::labeled(Role::Label, true, t));
    let w = ui.painter().text(r.left_center() + vec2(1.0, 0.0), Align2::LEFT_CENTER, t, FontId::proportional(SIZE), RED).right() + 3.0;
    let y = r.center().y + 1.0;
    groove(ui.painter(), w, r.right() - 1.0, y);
}
pub fn groove(p: &Painter, a: f32, b: f32, y: f32) {
    let u = unit(p);
    p.rect_filled(sharp(p, Rect::from_min_max(pos2(a, y), pos2(b, y + u))), 0.0, hex(0x9c9a9c));
    p.rect_filled(sharp(p, Rect::from_min_max(pos2(a, y + u), pos2(b, y + 2.0 * u))), 0.0, Color32::WHITE);
}
pub fn gauge(ui: &mut Ui, done: f32, width: f32) {
    let (r, a) = ui.allocate_exact_size(vec2(width, HIGH), Sense::hover());
    let t = format!("{}%", (done * 100.0) as u32);
    a.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, &t));
    let p = ui.painter();
    well(p, r, WELL);
    let b = r.shrink(2.0);
    p.rect_filled(Rect::from_min_size(b.min, vec2(b.width() * done.clamp(0.0, 1.0), b.height())), 0.0, FILL);
    p.text(r.center(), Align2::CENTER_CENTER, t, FontId::proportional(SIZE), TEXT);
}

/// The bar beside a list. Changes how far it is scrolled.
pub fn scroller(ui: &mut Ui, r: Rect, salt: impl Hash + std::fmt::Debug, offset: &mut f32, all: f32, seen: f32) -> bool {
    let was = *offset;
    let id = ui.scope_id().with(("scroller", salt));
    let most = (all - seen).max(0.0);
    let bar = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 2.0 * (r.width() - 1.0)));
    let p = ui.painter().clone();
    shade(&p, bar, &[(0.0, hex(0x42458c)), (1.0, hex(0x8c8ace))], false);
    let u = unit(&p);
    edges(&p, sharp(&p, bar), EDGE, EDGE);
    let part = if all > seen { (seen / all).max(0.06) } else { 1.0 };
    let way = bar.height() * (1.0 - part);
    let a = ui.interact(bar, id, Sense::click_and_drag());
    if way > 0.0 && a.dragged() { *offset += a.drag_delta().y / way * most }
    let knob = Rect::from_min_size(bar.min + vec2(0.0, if most > 0.0 { way * (*offset / most).clamp(0.0, 1.0) } else { 0.0 }), vec2(bar.width(), bar.height() * part));
    if a.clicked() && let Some(c) = a.interact_pointer_pos() { if c.y < knob.top() { *offset -= seen * 0.9 } else if c.y > knob.bottom() { *offset += seen * 0.9 } }
    face(&p, knob, if a.dragged() { Look::Down } else { Look::Up }, false);
    if knob.height() > 24.0 { for y in -1..=1 { for x in [-2.0, 2.0] { let c = knob.center() + vec2(x, y as f32 * 3.0); p.rect_filled(sharp(&p, Rect::from_min_size(c, Vec2::splat(u))), 0.0, hex(0x7b7d7b)); } } }
    for (n, up) in [(2.0, true), (1.0, false)] {
        let b = Rect::from_min_size(pos2(r.left(), r.bottom() - n * (r.width() - 1.0)), Vec2::splat(r.width() - 1.0) + vec2(1.0, 0.0));
        let a = ui.interact(b, id.with(up), Sense::click());
        let down = a.is_pointer_button_down_on();
        if down { *offset += if up { -6.0 } else { 6.0 }; ui.ctx().request_repaint() }
        face(&p, b, if down { Look::Down } else { Look::Up }, true);
        arrow(&p, b.center(), r.width() / BAR, up);
    }
    *offset = offset.clamp(0.0, most);
    *offset != was
}
/// Where the bar was moved to in the last picture.
fn wanted(ui: &Ui, a: egui::ScrollArea, salt: &str) -> egui::ScrollArea {
    let id = ui.scope_id().with(("wanted", salt));
    match ui.data_mut(|d| d.remove_temp::<f32>(id)) { Some(o) => a.vertical_scroll_offset(o), None => a }
}
/// Everything in it can be scrolled. always: the bar is there even if nothing is hidden.
pub fn scroll<R>(ui: &mut Ui, salt: &str, always: bool, sideways: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let r = ui.available_rect_before_wrap();
    let inner = Rect::from_min_max(r.min, pos2(r.right() - BAR - 2.0, r.bottom()));
    let (out, value) = at(ui, inner, salt, |ui| {
        let a = if sideways { egui::ScrollArea::both() } else { egui::ScrollArea::vertical() };
        let a = wanted(ui, a.id_salt(salt), salt);
        let o = a.auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, add);
        #[cfg(test)] assert!(sideways || o.content_size.x <= o.inner_rect.width() + 1.5, "{salt} is too wide: {} in {}", o.content_size.x, o.inner_rect.width());
        ((ui.scope_id().with(("wanted", salt)), o.state, o.content_size.y, o.inner_rect.height()), o.inner)
    });
    let (id, state, all, seen) = out;
    if always || all > seen + 1.0 {
        let mut o = state.unclamped_offset().y;
        if scroller(ui, Rect::from_min_max(pos2(r.right() - BAR, r.top()), r.max), salt, &mut o, all, seen) { ui.data_mut(|d| { d.insert_temp(id, o); }); ui.ctx().request_repaint() }
    }
    ui.allocate_space(r.size());
    value
}

#[derive(Default)]
pub struct Row { pub cells: Vec<String>, /** What is read out, if not the first cell. */ pub name: String, pub tick: Option<bool>, pub wrong: bool }
/// A list with columns: their titles, and their parts of the width. Gives the line that was clicked.
pub fn list(ui: &mut Ui, salt: &str, height: f32, columns: &[(&str, f32)], n: usize, row: &dyn Fn(usize) -> Row, selected: Option<usize>) -> Option<usize> {
    let r = Rect::from_min_size(ui.available_rect_before_wrap().min, vec2(ui.available_width(), height));
    let b = Rect::from_min_max(r.min, pos2(r.right() - BAR - 2.0, r.bottom()));
    well(ui.painter(), b, WELL);
    let total: f32 = columns.iter().map(|c| c.1).sum();
    let mut x = b.left() + 5.0;
    let wide = b.width() - 10.0;
    let places: Vec<(f32, f32)> = columns.iter().map(|c| { let w = wide * c.1 / total; let at = (x, w); x += w; at }).collect();
    let mut top = b.top() + 3.0;
    if columns.iter().any(|c| !c.0.is_empty()) {
        for (c, (x, _)) in columns.iter().zip(&places) {
            ui.painter().text(pos2(*x + 1.0, b.top() + 11.0), Align2::LEFT_CENTER, c.0, FontId::proportional(SIZE), TEXT);
            if *x > b.left() + 6.0 { ui.painter().vline((*x - 4.0).round(), b.y_range().shrink(2.0), Stroke::new(1.0, hex(0xa5a2a5))); }
        }
        groove(ui.painter(), b.left() + 1.0, b.right() - 1.0, b.top() + 21.0);
        top = b.top() + 24.0;
    }
    let mut hit = None;
    let (id, state, all, seen) = at(ui, Rect::from_min_max(pos2(b.left() + 3.0, top), b.max - vec2(3.0, 3.0)), salt, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = LINE;
        let a = wanted(ui, egui::ScrollArea::vertical().id_salt(salt), salt);
        let o = a.auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show_rows(ui, LINE, n, |ui, rows| for i in rows {
            let l = row(i);
            let (r, a) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::click());
            let on = l.tick.unwrap_or(selected == Some(i));
            a.widget_info(|| WidgetInfo::selected(if l.tick.is_some() { Role::CheckBox } else { Role::Button }, true, on, if l.name.is_empty() { &l.cells[0] } else { &l.name }));
            if selected == Some(i) || a.has_focus() { ui.painter().rect_filled(r, 0.0, FILL); }
            let mut dx = 1.0;
            if let Some(t) = l.tick {
                let c = Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 1.5), Vec2::splat(14.0));
                face(ui.painter(), c, Look::Up, true);
                if t { tick(ui.painter(), c, 0.64, TEXT) }
                dx = 21.0;
            }
            for (k, t) in l.cells.iter().enumerate() {
                let (x, w) = places[k];
                let p = ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, r.top()), vec2(w - 6.0, LINE)).intersect(ui.clip_rect()));
                p.text(pos2(x + if k == 0 { dx } else { 1.0 }, r.center().y), Align2::LEFT_CENTER, t, FontId::proportional(SIZE), if l.wrong { WRONG } else { TEXT });
            }
            if a.clicked() { hit = Some(i) }
        });
        (ui.scope_id().with(("wanted", salt)), o.state, o.content_size.y, o.inner_rect.height())
    });
    let mut o = state.unclamped_offset().y;
    if scroller(ui, Rect::from_min_max(pos2(r.right() - BAR, r.top()), r.max), salt, &mut o, all, seen) { ui.data_mut(|d| { d.insert_temp(id, o); }); ui.ctx().request_repaint() }
    ui.allocate_space(r.size());
    hit
}

/* ---- the toolbar ---- */

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph { New, Open, Save, Undo, Redo, Check, Build, Preview, Tree, Unpack }
fn glyph(p: &Painter, g: Glyph, c: Pos2, s: f32, on: bool) {
    let f = |c: Color32| if on { c } else { c.gamma_multiply(0.35) };
    let q = |x: f32, y: f32| c + vec2(x, y) * s;
    let line = Stroke::new((1.2 * s).max(0.8), f(hex(0x303848)));
    let shape = |l: &[(f32, f32)], c: u32| { p.add(Shape::convex_polygon(l.iter().map(|a| q(a.0, a.1)).collect(), f(hex(c)), line)); };
    match g {
        Glyph::New => { shape(&[(-7.0, -10.0), (3.0, -10.0), (8.0, -5.0), (8.0, 10.0), (-7.0, 10.0)], 0xffffff); shape(&[(3.0, -10.0), (8.0, -5.0), (3.0, -5.0)], 0xffe08a) }
        Glyph::Open => { shape(&[(-11.0, -7.0), (-3.0, -7.0), (-1.0, -4.0), (9.0, -4.0), (9.0, 9.0), (-11.0, 9.0)], 0x3f6fb5); shape(&[(-7.0, 0.0), (12.0, 0.0), (9.0, 9.0), (-11.0, 9.0)], 0x8cb4ea) }
        Glyph::Save => { shape(&[(-9.0, -9.0), (7.0, -9.0), (9.0, -7.0), (9.0, 9.0), (-9.0, 9.0)], 0x5a7fbe); shape(&[(-5.0, -9.0), (5.0, -9.0), (5.0, -3.0), (-5.0, -3.0)], 0xe0e4ec); shape(&[(-6.0, 1.0), (6.0, 1.0), (6.0, 9.0), (-6.0, 9.0)], 0xffffff) }
        Glyph::Undo | Glyph::Redo => {
            let m = if g == Glyph::Undo { 1.0 } else { -1.0 };
            let arc: Vec<Pos2> = (0..=12).map(|i| { let a = -1.35 + i as f32 * 0.24; q(m * (1.0 + 8.0 * a.sin()), 2.0 - 7.0 * a.cos() + if i > 9 { (i - 9) as f32 } else { 0.0 }) }).collect();
            p.add(Shape::line(arc, Stroke::new(3.2 * s, f(hex(0x4a72b8)))));
            shape(&[(m * -11.0, 0.0), (m * -9.0, -9.0), (m * -2.0, -1.0)], 0x4a72b8);
        }
        Glyph::Check => { p.line_segment([q(3.0, 3.0), q(10.0, 10.0)], Stroke::new(4.0 * s, f(hex(0xc08040)))); p.circle(q(-2.0, -2.0), 7.0 * s, f(hex(0xd8ecff)), Stroke::new(2.0 * s, f(hex(0x505868)))); }
        // A box that leads to three others
        Glyph::Tree => {
            for x in [-9.0, 0.0, 9.0] { p.line_segment([q(0.0, -3.0), q(x, 4.0)], line); }
            shape(&[(-6.0, -10.0), (6.0, -10.0), (6.0, -3.0), (-6.0, -3.0)], 0xffe08a);
            for x in [-9.0, 0.0, 9.0] { shape(&[(x - 3.5, 4.0), (x + 3.5, 4.0), (x + 3.5, 10.0), (x - 3.5, 10.0)], 0x8cb4ea); }
        }
        // A small window with a list and a text
        Glyph::Preview => {
            shape(&[(-12.0, -9.0), (12.0, -9.0), (12.0, 9.0), (-12.0, 9.0)], 0xffffff);
            shape(&[(-12.0, -9.0), (12.0, -9.0), (12.0, -5.0), (-12.0, -5.0)], 0x638ace);
            shape(&[(-12.0, -5.0), (-5.0, -5.0), (-5.0, 9.0), (-12.0, 9.0)], 0xcecfce);
            for y in [-1.0, 2.0, 5.0] { p.line_segment([q(-2.0, y), q(if y > 4.0 { 5.0 } else { 9.0 }, y)], line); }
        }
        Glyph::Build | Glyph::Unpack => {
            shape(&[(-10.0, -1.0), (10.0, -1.0), (8.0, 10.0), (-8.0, 10.0)], 0xc89858);
            shape(&[(-10.0, -1.0), (-13.0, -5.0), (-3.0, -5.0), (0.0, -1.0)], 0xe0b87c);
            shape(&[(10.0, -1.0), (13.0, -5.0), (3.0, -5.0), (0.0, -1.0)], 0xe0b87c);
            let (a, b) = if g == Glyph::Build { (6.0, -1.0) } else { (-11.0, 1.0) };
            let blunt = if g == Glyph::Build { -11.0 } else { 5.0 };
            p.line_segment([q(0.0, blunt), q(0.0, (a + blunt) / 2.0)], Stroke::new(4.0 * s, f(hex(0x2f62b0))));
            let base = if g == Glyph::Build { b } else { -5.0 };
            shape(&[(-5.0, base), (5.0, base), (0.0, a)], 0x4a86d8);
        }
    }
}
pub fn tool(ui: &mut Ui, g: Glyph, label: &str, help: &str, on: bool) -> bool { hold(ui, g, label, help, on, None) }
/// down: for a button that stays down while what it opened is there, and None for the others.
pub fn hold(ui: &mut Ui, g: Glyph, label: &str, help: &str, on: bool, down: Option<bool>) -> bool {
    let (r, a) = ui.allocate_exact_size(vec2(56.0, 54.0), if on { Sense::click() } else { Sense::hover() });
    a.widget_info(|| { let mut w = WidgetInfo::labeled(Role::Button, on, label); w.selected = down; w });
    face(ui.painter(), r, if !on { Look::Off } else if a.is_pointer_button_down_on() || down == Some(true) { Look::Down } else { Look::Up }, true);
    glyph(ui.painter(), g, r.center_top() + vec2(0.0, 19.0), 1.0, on);
    ui.painter().text(r.center_bottom() - vec2(0.0, 11.0), Align2::CENTER_CENTER, label, FontId::proportional(SIZE - 0.7), if on { TEXT } else { OFF });
    a.on_hover_text(help).clicked()
}
