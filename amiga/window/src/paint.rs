//! Draws egui's shapes into memory, and only where something has changed. Nothing here is about AmigaOS.
use super::egui::{Color32, Context, FullOutput, Pos2, Rect, Shape, TextureId, TextureWrapMode, epaint::{ClippedShape, ColorMode, ImageData, Primitive, Vertex}, pos2};
use std::collections::HashMap;

/// A place in pixels: left, top, and the first ones that don't belong to it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place { pub x0: usize, pub y0: usize, pub x1: usize, pub y1: usize }

struct Texture { w: usize, h: usize, pixels: Vec<u32>, /** Begins again at its end, as the background does. */ repeat: bool }

/// Changes are looked for in squares of this size.
const TILE: usize = 32;
/// More places than this are drawn as fewer, larger ones.
const PLACES: usize = 6;

#[derive(Default)]
pub struct Painter {
    pub w: usize,
    pub h: usize,
    /// 0xAARRGGBB
    pub pixels: Vec<u32>,
    textures: HashMap<TextureId, Texture>,
    /// For each square a number made of everything in it.
    tiles: Vec<u64>,
    /// The last picture's shapes. A text is recognised by its address, so it has to stay alive until the next picture is made.
    shapes: Vec<ClippedShape>,
    /// Pixels for each unit.
    scale: f32,
}

fn argb(c: Color32) -> u32 { let [r, g, b, a] = c.to_array(); u32::from_be_bytes([a, r, g, b]) }
/// All four parts times n / 256.
#[inline(always)]
fn times(c: u32, n: u32) -> u32 { (((c & 0xff00ff) * n >> 8) & 0xff00ff) | (((c >> 8) & 0xff00ff) * n & 0xff00ff00) }
/// Puts a colour over another one. Its parts are already multiplied by its alpha.
#[inline(always)]
fn over(d: &mut u32, s: u32) { let a = s >> 24; *d = if a == 255 { s } else { s + times(*d, 256 - a) } }
/// Each part of one with the same part of the other.
#[inline(always)]
fn both(a: u32, b: u32) -> u32 {
    let p = |n: u32| (((a >> n) & 255) * (((b >> n) & 255) + 1) >> 8) << n;
    p(24) | p(16) | p(8) | p(0)
}

/* ---- what has changed ---- */

struct Sum(u64);
impl Sum {
    fn n(&mut self, n: u32) { self.0 = (self.0 ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23) }
    fn f(&mut self, f: f32) { self.n(f.to_bits()) }
    fn p(&mut self, p: Pos2) { self.f(p.x); self.f(p.y) }
    fn r(&mut self, r: Rect) { self.p(r.min); self.p(r.max) }
    fn c(&mut self, c: Color32) { self.n(argb(c)) }
    fn text(&mut self, t: &str) { for b in t.as_bytes().chunks(4) { self.n(b.iter().fold(b.len() as u32, |n, b| n << 8 | *b as u32)) } }
    fn shape(&mut self, s: &Shape) {
        match s {
            Shape::Noop => {}
            Shape::Vec(l) => for s in l { self.shape(s) },
            Shape::Circle(c) => { self.n(1); self.p(c.center); self.f(c.radius); self.c(c.fill); self.f(c.stroke.width); self.c(c.stroke.color) }
            Shape::LineSegment { points, stroke } => { self.n(2); self.p(points[0]); self.p(points[1]); self.f(stroke.width); self.c(stroke.color) }
            Shape::Path(p) if let ColorMode::Solid(c) = p.stroke.color => {
                self.n(3 + p.closed as u32); for p in &p.points { self.p(*p) }
                self.c(p.fill); self.f(p.stroke.width); self.c(c); self.n(p.stroke.kind as u32)
            }
            Shape::Rect(r) if r.brush.is_none() => {
                self.n(5); self.r(r.rect); self.c(r.fill); self.f(r.stroke.width); self.c(r.stroke.color); self.n(r.stroke_kind as u32);
                let k = r.corner_radius; self.n(u32::from_be_bytes([k.nw, k.ne, k.sw, k.se])); self.f(r.blur_width); self.f(r.angle)
            }
            Shape::Text(t) => {
                self.n(6); self.p(t.pos); self.n(std::sync::Arc::as_ptr(&t.galley) as usize as u32); self.f(t.underline.width); self.c(t.underline.color);
                self.c(t.fallback_color); if let Some(c) = t.override_text_color { self.c(c) } self.f(t.opacity_factor); self.f(t.angle)
            }
            Shape::Mesh(m) => {
                self.n(7); self.text(&format!("{:?}", m.texture_id));
                for v in &m.vertices { self.p(v.pos); self.p(v.uv); self.c(v.color) }
                for i in &m.indices { self.n(*i) }
            }
            // Studio hardly has others.
            s => { self.n(8); self.text(&format!("{s:?}")) }
        }
    }
}

impl Painter {
    pub fn size(&mut self, w: usize, h: usize) {
        if (w, h) != (self.w, self.h) { self.w = w; self.h = h; self.pixels = vec![0xff000000; w * h]; self.tiles.clear() }
    }
    /// The next picture is drawn completely.
    pub fn again(&mut self) { self.tiles.clear() }
    fn textures(&mut self, full: &mut FullOutput) {
        for (id, all) in std::mem::take(&mut full.textures_delta.set) {
            for d in all.iter() {
                let ImageData::Color(im) = &d.image;
                let [w, h] = im.resolution();
                let pixels = im.pixels().iter().map(|c| argb(*c));
                match d.pos {
                    None => if self.textures.insert(id, Texture { w, h, pixels: pixels.collect(), repeat: d.options.wrap_mode != TextureWrapMode::ClampToEdge }).is_some() { self.tiles.clear() },
                    Some([x, y]) => if let Some(t) = self.textures.get_mut(&id) {
                        let mut pixels = pixels;
                        for y in y..y + h { for d in &mut t.pixels[y * t.w + x..][..w] { *d = pixels.next().unwrap_or(0) } }
                    }
                }
            }
        }
    }
    /// Draws what is different from the last picture, and says where that was.
    pub fn draw(&mut self, ctx: &Context, mut full: FullOutput) -> Vec<Place> {
        self.textures(&mut full);
        // Shapes and vertices are in the program's units, and everything else is in pixels.
        let n = ctx.pixels_per_point();
        if n != self.scale { self.scale = n; self.tiles.clear() }
        let (across, down) = (self.w.div_ceil(TILE), self.h.div_ceil(TILE));
        let whole = Rect::from_min_max(Pos2::ZERO, pos2(self.w as f32, self.h as f32));
        let mut tiles = vec![0u64; across * down];
        let places: Vec<Option<Rect>> = full.shapes.iter().map(|s| {
            let moved = s.transform_after_tessellation;
            let r = ((moved * s.shape.visual_bounding_rect()).expand(1.0).intersect(s.clip_rect) * n).intersect(whole);
            if !r.is_positive() { return None }
            let mut n = Sum(0); n.r(s.clip_rect); n.shape(&s.shape); n.f(moved.scaling); n.f(moved.translation.x); n.f(moved.translation.y);
            for y in r.min.y as usize / TILE..(r.max.y.ceil() as usize).div_ceil(TILE) {
                for t in &mut tiles[y * across + r.min.x as usize / TILE..y * across + (r.max.x.ceil() as usize).div_ceil(TILE)] { *t = (*t ^ n.0).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) }
            }
            Some(r)
        }).collect();
        let changed = |x: usize, y: usize| self.tiles.get(y * across + x) != Some(&tiles[y * across + x]);
        let l = join(across, down, changed);
        let l: Vec<Place> = l.into_iter().map(|p| Place { x0: p.x0 * TILE, y0: p.y0 * TILE, x1: (p.x1 * TILE).min(self.w), y1: (p.y1 * TILE).min(self.h) }).collect();
        self.tiles = tiles;
        for p in &l {
            let r = Rect::from_min_max(pos2(p.x0 as f32, p.y0 as f32), pos2(p.x1 as f32, p.y1 as f32));
            let some = full.shapes.iter().zip(&places).filter(|(_, at)| at.is_some_and(|a| { let b = a.intersect(r); b.is_positive() }))
                .map(|(s, _)| ClippedShape { clip_rect: s.clip_rect.intersect(r / n), ..s.clone() }).collect();
            for y in p.y0..p.y1 { self.pixels[y * self.w + p.x0..y * self.w + p.x1].fill(0xff000000) }
            for mut c in ctx.tessellate(some, n) {
                let Primitive::Mesh(m) = &mut c.primitive else { continue };
                if n != 1.0 { for v in &mut m.vertices { v.pos *= n } }
                let Some(t) = self.textures.get(&m.texture_id).filter(|t| !t.pixels.is_empty()) else { continue };
                let c = c.clip_rect * n;
                let clip = Place { x0: (c.min.x.round().max(0.0) as usize).max(p.x0), y0: (c.min.y.round().max(0.0) as usize).max(p.y0), x1: (c.max.x.round().max(0.0) as usize).min(p.x1), y1: (c.max.y.round().max(0.0) as usize).min(p.y1) };
                if clip.x0 >= clip.x1 || clip.y0 >= clip.y1 { continue }
                let v = |i: u32| &m.vertices[i as usize];
                let mut i = 0;
                while i + 3 <= m.indices.len() {
                    if let Some(&[a, b, c, c2, b2, d]) = m.indices.get(i..i + 6) && c == c2 && b == b2 && rect(&mut self.pixels, self.w, clip, t, [v(a), v(b), v(c), v(d)]) { i += 6; continue }
                    triangle(&mut self.pixels, self.w, clip, t, [v(m.indices[i]), v(m.indices[i + 1]), v(m.indices[i + 2])]);
                    i += 3;
                }
            }
        }
        for id in &full.textures_delta.free { self.textures.remove(id); }
        self.shapes = full.shapes;
        l
    }
}
/// The changed squares as a few places.
fn join(across: usize, down: usize, changed: impl Fn(usize, usize) -> bool) -> Vec<Place> {
    let mut l: Vec<Place> = Vec::new();
    for y in 0..down {
        let mut x = 0;
        while x < across {
            if !changed(x, y) { x += 1; continue }
            let x0 = x;
            while x < across && changed(x, y) { x += 1 }
            if let Some(p) = l.iter_mut().find(|p| p.y1 == y && p.x0 == x0 && p.x1 == x) { p.y1 = y + 1 } else { l.push(Place { x0, y0: y, x1: x, y1: y + 1 }) }
        }
    }
    let around = |a: Place, b: Place| Place { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) };
    let area = |p: Place| (p.x1 - p.x0) * (p.y1 - p.y0);
    // Two become one where that adds the least. If places overlap, that part is only drawn twice.
    loop {
        let mut best: Option<(isize, usize, usize)> = None;
        for i in 0..l.len() { for k in i + 1..l.len() {
            let more = area(around(l[i], l[k])) as isize - area(l[i]) as isize - area(l[k]) as isize;
            if (more <= 2 || l.len() > PLACES) && best.is_none_or(|(m, ..)| more < m) { best = Some((more, i, k)) }
        } }
        let Some((_, i, k)) = best else { return l };
        let b = l.swap_remove(k);
        l[i] = around(l[i], b);
    }
}

/* ---- pixels ---- */

/// The first pixel whose middle is not before this place.
fn first(f: f32) -> i32 { (f - 0.5).ceil() as i32 }

/// Two triangles that are one upright rectangle in one colour: letters, pictures and areas. False if they are something else.
fn rect(out: &mut [u32], width: usize, clip: Place, t: &Texture, [a, b, c, d]: [&Vertex; 4]) -> bool {
    if a.pos.x != c.pos.x || b.pos.x != d.pos.x || a.pos.y != b.pos.y || c.pos.y != d.pos.y || a.uv.x != c.uv.x || b.uv.x != d.uv.x || a.uv.y != b.uv.y || c.uv.y != d.uv.y
        || a.color != b.color || a.color != c.color || a.color != d.color || b.pos.x <= a.pos.x || c.pos.y <= a.pos.y { return false }
    let (x0, x1) = (first(a.pos.x).max(clip.x0 as i32), first(b.pos.x).min(clip.x1 as i32));
    let (y0, y1) = (first(a.pos.y).max(clip.y0 as i32), first(c.pos.y).min(clip.y1 as i32));
    if x0 >= x1 || y0 >= y1 { return true }
    let color = argb(a.color);
    let (tw, th) = (t.w as f32, t.h as f32);
    let one = |f: f32| (f * 65536.0) as i32;
    let (su, sv) = ((b.uv.x - a.uv.x) * tw / (b.pos.x - a.pos.x), (c.uv.y - a.uv.y) * th / (c.pos.y - a.pos.y));
    let (u0, v0) = (a.uv.x * tw + (x0 as f32 + 0.5 - a.pos.x) * su, a.uv.y * th + (y0 as f32 + 0.5 - a.pos.y) * sv);
    let n = (x1 - x0) as usize;
    if su == 0.0 && sv == 0.0 {
        let s = both(t.pixels[(v0 as usize).min(t.h - 1) * t.w + (u0 as usize).min(t.w - 1)], color);
        for y in y0..y1 { span(&mut out[y as usize * width + x0 as usize..][..n], s) }
        return true;
    }
    let (white, gray) = (color == 0xffffffff, color >> 24 == 255);
    for y in y0..y1 {
        let v = (v0 + (y - y0) as f32 * sv).floor() as i32;
        let v = if t.repeat { v.rem_euclid(t.h as i32) } else { v.clamp(0, t.h as i32 - 1) } as usize;
        let from = &t.pixels[v * t.w..][..t.w];
        let to = &mut out[y as usize * width + x0 as usize..][..n];
        // As large as in the texture: letters, and most pictures.
        if (su - 1.0).abs() < 0.001 && u0 >= 0.0 && u0 as usize + n <= t.w {
            let from = &from[u0 as usize..][..n];
            if white { for (d, s) in to.iter_mut().zip(from) { if *s != 0 { over(d, *s) } } }
            // A letter is white, and only its alpha counts.
            else { for (d, s) in to.iter_mut().zip(from) { if *s != 0 { let a = *s >> 24; over(d, if *s == 0xffffffff { color } else if gray && *s == a * 0x01010101 { times(color, a + 1) } else { both(*s, color) }) } } }
        } else if t.repeat && (su - 1.0).abs() < 0.001 {
            let mut u = (u0.floor() as i32).rem_euclid(t.w as i32) as usize;
            let mut to = to;
            while !to.is_empty() {
                let (now, later) = to.split_at_mut((t.w - u).min(to.len()));
                for (d, s) in now.iter_mut().zip(&from[u..]) { over(d, if white { *s } else { both(*s, color) }) }
                (to, u) = (later, 0);
            }
        } else {
            let (mut u, su) = (one(u0), one(su));
            for d in to { let at = u >> 16; let s = from[if t.repeat { at.rem_euclid(t.w as i32) } else { at.clamp(0, t.w as i32 - 1) } as usize]; if s != 0 { over(d, if white { s } else { both(s, color) }) } u += su }
        }
    }
    true
}
#[inline(always)]
fn span(to: &mut [u32], s: u32) { if s >> 24 == 255 { to.fill(s) } else if s != 0 { for d in to { over(d, s) } } }

fn triangle(out: &mut [u32], width: usize, clip: Place, t: &Texture, mut v: [&Vertex; 3]) {
    v.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
    let [a, b, c] = v;
    let (y0, y1) = (first(a.pos.y).max(clip.y0 as i32), first(c.pos.y).min(clip.y1 as i32));
    let area = (b.pos.x - a.pos.x) * (c.pos.y - a.pos.y) - (b.pos.y - a.pos.y) * (c.pos.x - a.pos.x);
    if y0 >= y1 || area == 0.0 { return }
    let flat = a.color == b.color && b.color == c.color;
    let plain = a.uv == b.uv && b.uv == c.uv;
    let (tw, th) = (t.w as f32, t.h as f32);
    let texel = |u: i32, v: i32| t.pixels[v.clamp(0, t.h as i32 - 1) as usize * t.w + u.clamp(0, t.w as i32 - 1) as usize];
    let one = texel((a.uv.x * tw) as i32, (a.uv.y * th) as i32);
    let color = argb(a.color);
    let solid = both(one, color);
    if flat && plain && solid == 0 { return }
    // How much a value changes with each pixel to the right and down.
    let slope = |f: &dyn Fn(&Vertex) -> f32| {
        let (p, q) = (f(b) - f(a), f(c) - f(a));
        ((p * (c.pos.y - a.pos.y) - q * (b.pos.y - a.pos.y)) / area, (q * (b.pos.x - a.pos.x) - p * (c.pos.x - a.pos.x)) / area, f(a))
    };
    let (du, dv) = if plain { ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0)) } else { (slope(&|v| v.uv.x * tw), slope(&|v| v.uv.y * th)) };
    let dc: [(f32, f32, f32); 4] = if flat { [(0.0, 0.0, 0.0); 4] } else { std::array::from_fn(|i| slope(&|v| v.color[i] as f32)) };
    let edge = |p: &Vertex, q: &Vertex, y: f32| if q.pos.y == p.pos.y { p.pos.x } else { p.pos.x + (y - p.pos.y) * (q.pos.x - p.pos.x) / (q.pos.y - p.pos.y) };
    let fix = |f: f32| (f * 65536.0) as i32;
    for y in y0..y1 {
        let m = y as f32 + 0.5;
        let (p, q) = (edge(a, c, m), if m < b.pos.y { edge(a, b, m) } else { edge(b, c, m) });
        let (l, r) = (first(p.min(q)).max(clip.x0 as i32), first(p.max(q)).min(clip.x1 as i32));
        if l >= r { continue }
        let to = &mut out[y as usize * width + l as usize..y as usize * width + r as usize];
        if flat && plain { span(to, solid); continue }
        let at = |d: (f32, f32, f32)| fix(d.2 + d.0 * (l as f32 + 0.5 - a.pos.x) + d.1 * (m - a.pos.y));
        let (mut u, mut w) = (at(du), at(dv));
        let (su, sw) = (fix(du.0), fix(dv.0));
        let mut k = dc.map(at);
        let sk = dc.map(|c| fix(c.0));
        for d in to {
            let s = if plain { one } else { texel(u >> 16, w >> 16) };
            if s != 0 {
                let c = if flat { color } else { let k = k.map(|k| (k >> 16).clamp(0, 255) as u8); u32::from_be_bytes([k[3], k[0], k[1], k[2]]) };
                over(d, both(s, c))
            }
            u += su; w += sw;
            for i in 0..4 { k[i] += sk[i] }
        }
    }
}
