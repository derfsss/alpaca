//! Draws the installer's window as an Amiga shows it. The sizes are measured on pictures of AmigaOS 4.1 with its usual settings.
//! A user's Amiga can have other fonts and colours, so this is only nearly right.
use alpaca::preview::{Body, Line, Preview, Row, Span};
use alpaca::settings::FieldKind;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2};
use std::path::Path;

const fn grey(n: u8) -> Color32 { Color32::from_gray(n) }
const INK: Color32 = grey(0x20);
const FAINT: Color32 = grey(0x8a);
const ACCENT: Color32 = Color32::from_rgb(0x2a, 0x5a, 0x9a);
const LINKED: Color32 = Color32::from_rgb(0x1a, 0x4f, 0xc0);
const BLUE: Color32 = Color32::from_rgb(0x63, 0x8f, 0xd2);
const BACK: Color32 = Color32::from_rgb(0xf1, 0xee, 0xe9);
/// The window without its banner, and the letters: text, heading, title. A line is as high as the font and 3 more.
const W: f32 = 692.0;
const H: f32 = 551.0;
const FONTS: [(f32, f32); 3] = [(12.7, 16.0), (15.9, 20.0), (21.9, 27.0)];
const MARGIN: f32 = 14.0;

pub type Textures<'a> = &'a mut dyn FnMut(&Path) -> Result<TextureHandle, String>;

struct Pen { painter: egui::Painter, at: Pos2, scale: f32 }
impl Pen {
    fn p(&self, x: f32, y: f32) -> Pos2 { self.at + vec2(x, y) * self.scale }
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect { Rect::from_min_size(self.p(x, y), vec2(w, h) * self.scale) }
    fn fill(&self, r: Rect, c: Color32) { self.painter.rect_filled(r, 0.0, c); }
    fn frame(&self, r: Rect, c: Color32) { self.painter.rect_stroke(r, 0.0, Stroke::new(1.0, c), StrokeKind::Inside); }
    fn shade(&self, r: Rect, top: Color32, bottom: Color32) {
        let mut m = egui::Mesh::default();
        for (p, c) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), bottom), (r.left_bottom(), bottom)] { m.colored_vertex(p, c) }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        self.painter.add(m);
    }
    fn width(&self, t: &str, font: usize) -> f32 { self.painter.layout_no_wrap(t.into(), FontId::proportional(FONTS[font].0 * self.scale), INK).size().x / self.scale }
    /// y is the top of the line. Bold is drawn as AmigaOS does it: twice, one pixel apart.
    fn text(&self, x: f32, y: f32, t: &str, font: usize, c: Color32, bold: bool, italic: bool) -> f32 {
        let (size, high) = FONTS[font];
        let mut job = egui::text::LayoutJob::simple_singleline(t.into(), FontId::proportional(size * self.scale), c);
        job.sections[0].format.italics = italic;
        let g = self.painter.layout_job(job);
        let at = pos2(self.p(x, y).x, self.p(x, y + high / 2.0).y - g.size().y / 2.0);
        let w = g.size().x / self.scale;
        if bold { self.painter.galley(at + vec2(self.scale.max(0.5), 0.0), g.clone(), c) }
        self.painter.galley(at, g, c);
        w
    }
    /// In the middle of a box, and never wider than it.
    fn middle(&self, r: Rect, t: &str, c: Color32) {
        let p = self.painter.with_clip_rect(r.intersect(self.painter.clip_rect()));
        p.text(r.center(), Align2::CENTER_CENTER, t, FontId::proportional(FONTS[0].0 * self.scale), c);
    }
    fn button(&self, r: Rect, t: &str, on: bool) {
        self.shade(r, grey(0xd8), grey(0xb0));
        self.frame(r, grey(0x50));
        self.middle(r, t, if on { INK } else { grey(0x98) });
    }

    /// A paragraph, wrapped at words. Returns the y below it.
    fn paragraph(&self, spans: &[Span], font: usize, c: Color32, left: f32, right: f32, mut y: f32) -> f32 {
        let high = FONTS[font].1 + 3.0;
        // Words can change their style on the way, so the pieces of a word stay together.
        let mut words: Vec<(f32, Vec<(&str, &Span)>)> = vec![(0.0, Vec::new())];
        for s in spans {
            for (i, part) in s.text.split(' ').enumerate() {
                if i > 0 { let w = self.width(" ", font); if words.last().unwrap().1.is_empty() { words.last_mut().unwrap().0 += w } else { words.push((w, Vec::new())) } }
                if !part.is_empty() { words.last_mut().unwrap().1.push((part, s)) }
            }
        }
        let mut x = left;
        for (gap, pieces) in words {
            let wide: f32 = pieces.iter().map(|p| self.width(p.0, font)).sum();
            if x > left && x + gap + wide > right { x = left; y += high } else { x += gap }
            for (t, s) in pieces {
                let mut rest = t;
                while !rest.is_empty() {                         // a word longer than a line is divided
                    let mut n = rest.len();
                    while x + self.width(&rest[..n], font) > right && rest[..n].chars().count() > 1 { n = rest[..n].char_indices().last().unwrap().0 }
                    let c = if s.link.is_some() { LINKED } else { c };
                    let w = self.text(x, y, &rest[..n], font, c, s.bold, s.italic);
                    if s.link.is_some() { self.painter.hline(self.p(x, y).x..=self.p(x + w, y).x, self.p(x, y + FONTS[font].1 - 2.0).y, Stroke::new(1.0, c)); }
                    x += w;
                    rest = &rest[n..];
                    if !rest.is_empty() { x = left; y += high }
                }
            }
        }
        y + high
    }
    fn lines(&self, l: &[Line], left: f32, right: f32, mut y: f32, textures: Textures) -> f32 {
        let (left, right) = (left + MARGIN, right - MARGIN);
        let high = FONTS[0].1;
        for (i, line) in l.iter().enumerate() {
            let more = |same: fn(&Line) -> bool| if l.get(i + 1).is_some_and(same) { 3.0 } else { high / 2.0 };
            y = match line {
                Line::Title(s) => self.paragraph(s, 2, ACCENT, left, right, y) + 8.0,
                Line::Heading(s) => self.paragraph(s, 1, ACCENT, left, right, y + 4.0) + 4.0,
                Line::Text(s) => self.paragraph(s, 0, INK, left, right, y) + high / 2.0,
                Line::Plain(s) => self.paragraph(s, 0, INK, left, right, y),
                Line::Gap => y + high * 2.0 / 3.0,
                Line::Item(s) => {
                    self.fill(self.r(left + 6.0, y + high / 2.0 - 1.0, 4.0, 4.0), ACCENT);
                    self.paragraph(s, 0, INK, left + 20.0, right, y) + more(|l| matches!(l, Line::Item(_)))
                }
                Line::Number(n, s) => {
                    self.text(left + 4.0, y, n, 0, ACCENT, false, false);
                    self.paragraph(s, 0, INK, left + 4.0 + high * 2.0, right, y) + more(|l| matches!(l, Line::Number(..)))
                }
                Line::Picture(f) => match textures(f) {
                    Ok(t) => { let s = t.resolution_vec2(); let r = self.r(left, y, s.x, s.y); self.picture(&t, r, self.r(left, y, s.x.min(right - left), s.y)); y + s.y + 8.0 }
                    Err(e) => self.paragraph(&[Span { text: e, ..Default::default() }], 0, Color32::DARK_RED, left, right, y) + high / 2.0,
                },
            }
        }
        y
    }
    fn picture(&self, t: &TextureHandle, r: Rect, visible: Rect) {
        self.painter.with_clip_rect(visible.intersect(self.painter.clip_rect())).image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    /// A field for a text. Returns the y below it.
    fn field(&self, x: f32, y: f32, w: f32, t: &str) -> f32 {
        let r = self.r(x, y, w, 20.0);
        self.fill(r, grey(0xcf));
        self.frame(r, grey(0x50));
        Pen { painter: self.painter.with_clip_rect(r.intersect(self.painter.clip_rect())), at: self.at, scale: self.scale }.text(x + 4.0, y + 2.0, t, 0, INK, false, false);
        y + 23.0
    }
    fn chooser(&self, x: f32, y: f32, w: f32, t: &str) -> f32 {
        let r = self.r(x, y, w, 21.0);
        self.shade(r, grey(0xd8), grey(0xb0));
        self.frame(r, grey(0x50));
        self.painter.circle_stroke(self.p(x + 11.0, y + 10.5), 4.0 * self.scale, Stroke::new(1.5, INK));
        self.painter.vline(self.p(x + 21.0, y).x, r.y_range(), Stroke::new(1.0, grey(0x90)));
        self.text(x + 26.0, y + 2.5, t, 0, INK, false, false);
        y + 24.0
    }
    fn check(&self, x: f32, y: f32, on: bool, fixed: bool) {
        let r = self.r(x, y, 20.0, 20.0);
        self.shade(r, grey(if fixed { 0xe8 } else { 0xd8 }), grey(if fixed { 0xd8 } else { 0xb0 }));
        self.frame(r, grey(if fixed { 0xa0 } else { 0x50 }));
        if on { self.painter.line(vec![self.p(x + 5.0, y + 11.0), self.p(x + 9.0, y + 15.0), self.p(x + 15.0, y + 4.0)], Stroke::new(2.0 * self.scale, if fixed { FAINT } else { INK })); }
    }
}

/// Shows it as large as there is room, but not larger than on the Amiga. step: the page that is shown. scroll: how far it is scrolled.
pub fn show(ui: &mut Ui, p: &Preview, step: &mut usize, scroll: &mut f32, textures: Textures) {
    let banner = p.banner.as_ref().map(|b| textures(b));
    let extra = banner.as_ref().and_then(|b| b.as_ref().ok()).map_or(0.0, |t| t.resolution_vec2().y + 4.0);
    let room = ui.available_size();
    let scale = (room.x / W).min(room.y / (H + extra)).clamp(0.3, 1.0);
    let (all, _) = ui.allocate_exact_size(vec2(W, H + extra) * scale, Sense::hover());
    let pen = Pen { painter: ui.painter_at(all), at: all.min, scale };
    pen.fill(all, BLUE);
    pen.shade(pen.r(0.0, 0.0, W, 30.0), Color32::from_rgb(0x9c, 0xbd, 0xee), Color32::from_rgb(0x50, 0x7c, 0xc2));
    pen.painter.add(egui::Shape::closed_line(vec![pen.p(W - 18.0, H + extra - 6.0), pen.p(W - 7.0, H + extra - 6.0), pen.p(W - 7.0, H + extra - 17.0)], Stroke::new(1.0, INK)));
    pen.frame(all, Color32::from_rgb(0x20, 0x30, 0x55));
    pen.frame(pen.r(12.0, 10.0, 9.0, 9.0), INK);
    pen.frame(pen.r(W - 40.0, 8.0, 13.0, 13.0), INK);
    pen.frame(pen.r(W - 20.0, 8.0, 13.0, 13.0), INK);
    pen.text(36.0, 6.5, &p.title, 0, INK, false, false);
    pen.fill(pen.r(5.0, 30.0, W - 10.0, H + extra - 53.0), BACK);
    if let Some(Ok(t)) = &banner {
        let s = t.resolution_vec2();
        let r = pen.r(6.0, 32.0, W - 12.0, s.y);
        // In a wider window the colours of its right edge go on.
        if s.x < W - 12.0 { let e = 1.0 - 0.5 / s.x; pen.painter.image(t.id(), r, Rect::from_min_max(pos2(e, 0.0), pos2(e, 1.0)), Color32::WHITE); }
        pen.picture(t, pen.r(6.0, 32.0, s.x, s.y), r);
    }
    if p.steps.is_empty() { return }
    *step = (*step).min(p.steps.len() - 1);
    let top = 33.0 + extra;
    let low = H + extra - 50.0;                                  // below the pages
    let now = *step;
    let mut go = |r: Rect, name: String, to: usize| {
        let a = ui.interact(r, ui.scope_id().with(("installer", &name)), Sense::click());
        a.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if a.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { *step = to; *scroll = 0.0 }
    };
    for (i, t) in [(2, &p.buttons[2]), (1, &p.buttons[3])] { pen.button(pen.r(6.0, low - 24.0 * i as f32 + 2.0, 129.0, 22.0), t, true) }
    let left = pen.r(6.0, top, 129.0, low - top - 48.0);
    pen.fill(left, Color32::WHITE);
    pen.frame(left, grey(0x50));
    for (i, s) in p.steps.iter().enumerate() {
        let y = top + 15.0 + 24.0 * i as f32;
        let clip = Pen { painter: pen.painter.with_clip_rect(left.shrink(1.0).intersect(pen.painter.clip_rect())), at: pen.at, scale };
        if i == now { clip.fill(pen.r(13.0, y, 4.0, 16.0), ACCENT) }
        clip.text(23.0, y, &s.title, 0, if i == now { ACCENT } else if i < now { INK } else { FAINT }, i == now, false);
        go(pen.r(7.0, y - 4.0, 127.0, 24.0), format!("Installer page: {}", s.title), i);
    }
    let third = (W - 12.0 - 4.0) / 3.0;
    let s = &p.steps[now];
    let last = p.steps.len() - 1;
    for (i, (t, on)) in [(&p.buttons[0], now > 0 && now < last), (&s.next, true), (&p.buttons[1], now < last)].into_iter().enumerate() {
        let r = pen.r(6.0 + (third + 2.0) * i as f32, low + 3.0, third, 22.0);
        pen.button(r, t, on);
        if on && i == 0 { go(r, "Installer: back".into(), now - 1) }
        if on && i == 1 { go(r, "Installer: next".into(), if now == last { 0 } else { now + 1 }) }
    }
    let (x, right) = (139.0, W - 6.0);
    match &s.body {
        Body::Text(l) => {
            let page = pen.r(x, top, right - 17.0 - x, low - top);
            pen.fill(page, Color32::WHITE);
            pen.frame(page, grey(0x50));
            let inner = Pen { painter: pen.painter.with_clip_rect(page.shrink(1.0).intersect(pen.painter.clip_rect())), at: pen.at, scale };
            let high = inner.lines(l, x + 2.0, right - 17.0, top + MARGIN - *scroll, textures) + *scroll - top;
            let seen = low - top;
            let r = ui.interact(page, ui.scope_id().with("installer text"), Sense::hover());
            if r.contains_pointer() { *scroll -= ui.input(|i| i.smooth_scroll_delta().y) / scale }
            *scroll = scroll.clamp(0.0, (high - seen).max(0.0));
            let bar = pen.r(right - 16.0, top, 16.0, seen - 34.0);
            pen.fill(bar, grey(0xe4));
            pen.frame(bar, grey(0x50));
            let part = (seen / high.max(seen)).min(1.0);
            let knob = Rect::from_min_size(bar.min + vec2(0.0, bar.height() * *scroll / high.max(seen)), vec2(bar.width(), bar.height() * part));
            pen.shade(knob, grey(0xd0), grey(0xb8));
            pen.frame(knob, grey(0x50));
            let d = ui.interact(bar, ui.scope_id().with("installer bar"), Sense::drag());
            if d.dragged() { *scroll = (*scroll + d.drag_delta().y / bar.height() * high).clamp(0.0, (high - seen).max(0.0)) }
            for (i, up) in [(2.0, true), (1.0, false)] {
                pen.button(pen.r(right - 16.0, low - 17.0 * i, 16.0, 16.0), "", true);
                let (cx, cy) = (right - 8.0, low - 17.0 * i + 8.0);
                let d = if up { 3.5 } else { -3.5 };
                pen.painter.add(egui::Shape::closed_line(vec![pen.p(cx - 4.0, cy + d), pen.p(cx + 4.0, cy + d), pen.p(cx, cy - d)], Stroke::new(1.0, INK)));
            }
        }
        Body::Form(intro, questions) => {
            let mut y = top + 2.0;
            if !intro.is_empty() { pen.text(x + 1.0, y, intro, 0, INK, false, false); y += 22.0 }
            for q in questions {
                if q.kind == FieldKind::Check { pen.check(x + 1.0, y, q.value == "yes", false); pen.text(x + 27.0, y + 2.0, &q.label, 0, INK, false, false); y += 24.0; continue }
                pen.text(x + 1.0, y, &q.label, 0, INK, false, false);
                y = if q.kind == FieldKind::Text { pen.field(x + 1.0, y + 21.0, right - x - 2.0, &q.value) } else { pen.chooser(x + 1.0, y + 21.0, right - x - 2.0, &q.value) };
            }
        }
        Body::Drawer(rows) => {
            let mut y = top + 2.0;
            for r in rows {
                y = match r {
                    Row::Label(t) => pen.paragraph(&[Span { text: t.clone(), ..Default::default() }], 0, INK, x + 1.0, right, y) + 3.0,
                    Row::Drawer(t) => { pen.button(pen.r(right - 104.0, y, 103.0, 21.0), &p.buttons[4], true); pen.field(x + 1.0, y, right - x - 109.0, t) }
                    Row::Choice(t) => pen.chooser(x + 1.0, y, right - x - 2.0, t),
                }
            }
        }
        Body::Parts(titles, parts) => {
            let list = pen.r(x, top, right - x, low - top);
            pen.fill(list, Color32::WHITE);
            let wide = right - x;
            let columns = [(x, 0.45 * wide), (x + 0.45 * wide, 0.15 * wide), (x + 0.6 * wide, 0.4 * wide)];
            let cell = |i: usize, y: f32, dx: f32, t: &str, c: Color32| {
                let r = pen.r(columns[i].0, y, columns[i].1, 24.0);
                Pen { painter: pen.painter.with_clip_rect(r.intersect(list).intersect(pen.painter.clip_rect())), at: pen.at, scale }.text(columns[i].0 + dx, y + 3.0, t, 0, c, false, false);
            };
            for (i, t) in titles.iter().enumerate() { pen.button(pen.r(columns[i].0, top, columns[i].1, 21.0), "", true); cell(i, top, 5.0, t, INK) }
            for (n, part) in parts.iter().enumerate() {
                let y = top + 23.0 + 23.0 * n as f32;
                if y > low - 20.0 { break }
                pen.check(x + 3.0, y, part.chosen, part.fixed);
                cell(0, y, 28.0, &part.name, INK);
                cell(1, y, 5.0, &part.size, INK);
                cell(2, y, 5.0, &part.about, INK);
            }
            pen.frame(list, grey(0x50));
        }
        Body::Work(t, l) => {
            pen.text(x + 1.0, top + 2.0, t, 0, INK, false, false);
            let bar = pen.r(x + 1.0, top + 24.0, right - x - 2.0, 20.0);
            pen.fill(bar, Color32::WHITE);
            pen.shade(pen.r(x + 1.0, top + 24.0, (right - x - 2.0) * 0.4, 20.0), Color32::from_rgb(0x9c, 0xbd, 0xee), BLUE);
            pen.frame(bar, grey(0x50));
            pen.middle(bar, "40%", INK);
            if !l.is_empty() {
                let page = pen.r(x + 1.0, top + 48.0, right - x - 2.0, low - top - 48.0);
                pen.fill(page, Color32::WHITE);
                pen.frame(page, grey(0x50));
                Pen { painter: pen.painter.with_clip_rect(page.shrink(1.0).intersect(pen.painter.clip_rect())), at: pen.at, scale }.lines(l, x + 1.0, right, top + 48.0 + MARGIN, textures);
            }
        }
    }
}
