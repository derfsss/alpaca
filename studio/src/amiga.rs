//! Draws the installer's window as an Amiga shows it. The sizes are measured on pictures of AmigaOS 4.1 with its usual settings.
//! A user's Amiga can have other fonts and colours, so this is only nearly right.
use alpaca::preview::{Body, Line, Preview, Row, Span};
use alpaca::settings::FieldKind;
use crate::react::{self, Gadget, Look};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2};
use std::path::Path;

const fn grey(n: u8) -> Color32 { Color32::from_gray(n) }
const INK: Color32 = grey(0x20);
const FAINT: Color32 = grey(0x8a);
const ACCENT: Color32 = Color32::from_rgb(0x2a, 0x5a, 0x9a);
const LINKED: Color32 = Color32::from_rgb(0x1a, 0x4f, 0xc0);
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
    fn width(&self, t: &str, font: usize) -> f32 { self.painter.layout_no_wrap(t.into(), react::usual(FONTS[font].0 * self.scale), INK).size().x / self.scale }
    /// y is the top of the line. Bold is drawn as AmigaOS does it: twice, one pixel apart.
    fn text(&self, x: f32, y: f32, t: &str, font: usize, c: Color32, bold: bool, italic: bool) -> f32 {
        let (size, high) = FONTS[font];
        let mut job = egui::text::LayoutJob::simple_singleline(t.into(), react::usual(size * self.scale), c);
        job.sections[0].format.italics = italic;
        let g = self.painter.layout_job(job);
        // Whole pixels, or the two of a bold text could come to lie two apart.
        let n = self.painter.ctx().pixels_per_point();
        let at = pos2((self.p(x, y).x * n).round() / n, self.p(x, y + high / 2.0).y - g.size().y / 2.0);
        let w = g.size().x / self.scale;
        if bold { self.painter.galley(at + vec2((self.scale * n).round().max(1.0) / n, 0.0), g.clone(), c) }
        self.painter.galley(at, g, c);
        w
    }
    /// In the middle of a box, and never wider than it.
    fn middle(&self, r: Rect, t: &str, c: Color32) {
        let p = self.painter.with_clip_rect(r.intersect(self.painter.clip_rect()));
        p.text(r.center(), Align2::CENTER_CENTER, t, react::usual(FONTS[0].0 * self.scale), c);
    }
    fn button(&self, r: Rect, t: &str, on: bool) {
        react::face(&self.painter, r, Look::Up, true);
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
        react::well(&self.painter, r, react::WELL);
        Pen { painter: self.painter.with_clip_rect(r.intersect(self.painter.clip_rect())), at: self.at, scale: self.scale }.text(x + 4.0, y + 2.0, t, 0, INK, false, false);
        y + 23.0
    }
    fn chooser(&self, x: f32, y: f32, w: f32, t: &str) -> f32 {
        let r = self.r(x, y, w, 21.0);
        react::face(&self.painter, r, Look::Up, true);
        react::cycle(&self.painter, self.p(x + 10.5, y + 10.5), self.scale, INK);
        self.painter.vline(self.p(x + 21.0, y).x, r.y_range(), Stroke::new(1.0, grey(0x90)));
        self.text(x + 26.0, y + 2.5, t, 0, INK, false, false);
        y + 24.0
    }
    fn check(&self, x: f32, y: f32, on: bool, fixed: bool) {
        let r = self.r(x, y, 20.0, 20.0);
        react::face(&self.painter, r, if fixed { Look::Off } else { Look::Up }, true);
        if on { react::tick(&self.painter, r, self.scale * 0.9, if fixed { FAINT } else { INK }) }
    }
}

/// Shows it as large as there is room, but not larger than on the Amiga. step: the page that is shown. scroll: how far it is scrolled.
pub fn show(ui: &mut Ui, p: &Preview, step: &mut usize, case: usize, scroll: &mut f32, textures: Textures) {
    let banner = p.banner.as_ref().map(|b| textures(b));
    let extra = banner.as_ref().and_then(|b| b.as_ref().ok()).map_or(0.0, |t| t.resolution_vec2().y + 4.0);
    let room = ui.available_size();
    let scale = (room.x / W).min(room.y / (H + extra)).clamp(0.3, 1.0);
    // In the middle, below its text.
    let size = vec2(W, H + extra) * scale;
    let all = Rect::from_min_size(ui.available_rect_before_wrap().min + vec2(((room.x - size.x) / 2.0).max(0.0).round(), 0.0), size);
    ui.allocate_rect(all, Sense::hover());
    let pen = Pen { painter: ui.painter_at(all), at: all.min, scale };
    let (inside, _) = react::borders(&pen.painter, all, &p.title, react::usual, true, scale, &[Gadget::Zoom, Gadget::Depth]);
    react::paper(&pen.painter, inside, scale);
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
        let a = ui.interact(r, ui.scope_id().with(("installer", &name, to)), Sense::click());
        a.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if a.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { *step = to; *scroll = 0.0 }
    };
    for (i, t) in [(2, &p.buttons[2]), (1, &p.buttons[3])] { pen.button(pen.r(6.0, low - 24.0 * i as f32 + 2.0, 129.0, 22.0), t, true) }
    let left = pen.r(6.0, top, 129.0, low - top - 48.0);
    react::well(&pen.painter, left, Color32::WHITE);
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
    let c = p.levels.get(now).and_then(|l| l.cases.get(case));
    // The buttons are only a picture: the arrows below it lead to the other pages.
    let next = c.and_then(|c| c.next.as_ref()).unwrap_or(&s.next);
    let cancel = c.and_then(|c| c.cancel.as_ref()).unwrap_or(&p.buttons[1]);
    for (i, (t, on)) in [(&p.buttons[0], now > 0 && now + 1 < last), (if next.is_empty() { &s.next } else { next }, !next.is_empty() && now + 1 != last), (if cancel.is_empty() { &p.buttons[1] } else { cancel }, now < last || c.is_some_and(|c| c.cancel.as_ref().is_some_and(|t| !t.is_empty())))].into_iter().enumerate() {
        pen.button(pen.r(6.0 + (third + 2.0) * i as f32, low + 3.0, third, 22.0), t, on);
    }
    let (x, right) = (139.0, W - 6.0);
    if let Some(c) = c.filter(|c| !c.shown) {
        let page = pen.r(x, top, right - x, low - top);
        react::well(&pen.painter, page, react::WELL);
        let t = if c.then == alpaca::flow::Then::End { "No page: the installer ends here" } else { "This page is left out" };
        let g = pen.painter.layout(t.into(), react::usual(FONTS[1].0 * scale), INK, page.width() - 20.0);
        pen.painter.galley(page.center() - g.size() / 2.0, g, INK);
        return;
    }
    match c.and_then(|c| c.body.as_ref()).unwrap_or(&s.body) {
        Body::Text(l) => {
            let page = pen.r(x, top, right - 17.0 - x, low - top);
            react::well(&pen.painter, page, Color32::WHITE);
            let inner = Pen { painter: pen.painter.with_clip_rect(page.shrink(1.0).intersect(pen.painter.clip_rect())), at: pen.at, scale };
            let high = inner.lines(l, x + 2.0, right - 17.0, top + MARGIN - *scroll, textures) + *scroll - top;
            let seen = low - top;
            let r = ui.interact(page, ui.scope_id().with("installer text"), Sense::hover());
            if r.contains_pointer() { *scroll -= ui.input(|i| i.smooth_scroll_delta().y) / scale }
            *scroll = scroll.clamp(0.0, (high - seen).max(0.0));
            react::scroller(ui, pen.r(right - 16.0, top, 16.0, low - top), "installer", scroll, high * scale, seen * scale);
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
            react::well(&pen.painter, bar, react::WELL);
            pen.fill(pen.r(x + 2.0, top + 25.0, (right - x - 4.0) * 0.4, 18.0), react::FILL);
            pen.middle(bar, "40%", INK);
            if !l.is_empty() {
                let page = pen.r(x + 1.0, top + 48.0, right - x - 2.0, low - top - 48.0);
                react::well(&pen.painter, page, Color32::WHITE);
                Pen { painter: pen.painter.with_clip_rect(page.shrink(1.0).intersect(pen.painter.clip_rect())), at: pen.at, scale }.lines(l, x + 1.0, right, top + 48.0 + MARGIN, textures);
            }
        }
    }
    let Some(a) = c.and_then(|c| c.ask.as_ref()) else { return };
    let g = pen.painter.layout(a.text.clone(), react::usual(FONTS[0].0 * scale), INK, 430.0 * scale);
    let w = (a.buttons.iter().map(|t| pen.width(t, 0)).fold(96.0, f32::max) + 24.0) * scale;
    let wide = (g.size().x / scale + 44.0).max(a.buttons.len() as f32 * (w / scale + 10.0) + 20.0).max(264.0);
    let high = g.size().y / scale + 116.0;
    let r = pen.r((W - wide) / 2.0, (H + extra - high) / 2.0, wide, high);
    pen.fill(r.translate(vec2(4.0, 4.0) * scale), Color32::from_black_alpha(60));
    let (inside, _) = react::borders(&pen.painter, r, "Alpaca", react::usual, true, scale, &[]);
    react::paper(&pen.painter, inside, scale);
    let text = Rect::from_min_max(inside.min + vec2(4.0, 4.0) * scale, inside.max - vec2(4.0, 31.0) * scale);
    react::well(&pen.painter, text, react::WELL);
    pen.painter.galley(text.center() - g.size() / 2.0, g, INK);
    let n = a.buttons.len() as f32;
    for (i, t) in a.buttons.iter().enumerate() {
        let left = if n < 2.0 { inside.center().x - w / 2.0 } else { inside.left() + 4.0 * scale + (inside.width() - 8.0 * scale - w) / (n - 1.0) * i as f32 };
        pen.button(Rect::from_min_size(pos2(left, inside.bottom() - 26.0 * scale), vec2(w, 22.0 * scale)), t, true);
    }
}
