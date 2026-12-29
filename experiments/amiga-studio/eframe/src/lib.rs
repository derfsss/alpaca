//! A trial: draws the program without a window, on the CPU alone, and measures it.
pub use egui;
use egui::{epaint::{ImageData, Primitive, Vertex}, *};
use std::{collections::HashMap, time::Instant};
pub struct Frame;
pub trait App { fn logic(&mut self, _: &Context, _: &mut Frame) {} fn ui(&mut self, ui: &mut Ui, frame: &mut Frame); }
pub mod icon_data { pub fn from_png_bytes(_: &[u8]) -> Result<egui::IconData, String> { Ok(Default::default()) } }
pub struct CreationContext { pub egui_ctx: Context }
#[derive(Default)] pub struct NativeOptions { pub viewport: ViewportBuilder, pub centered: bool }
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T = (), E = Error> = std::result::Result<T, E>;
type Tex = (usize, usize, Vec<Color32>);
const W: usize = 1400; const H: usize = 800;
fn blend(d: &mut [u8; 4], s: [u32; 4]) { let k = 255 - s[3]; for i in 0..3 { d[i] = (s[i] + (d[i] as u32 * k + 127) / 255).min(255) as u8 } }
fn tri(out: &mut [[u8; 4]], c: Rect, t: &Tex, v: [&Vertex; 3]) {
    let e = |a: Pos2, b: Pos2, p: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let area = e(v[0].pos, v[1].pos, v[2].pos);
    if area == 0.0 { return }
    let lo = |f: fn(&Vertex) -> f32, m: f32| v.iter().map(|v| f(v)).fold(f32::MAX, f32::min).max(m).floor().max(0.0) as usize;
    let hi = |f: fn(&Vertex) -> f32, m: f32| v.iter().map(|v| f(v)).fold(0.0, f32::max).min(m).ceil() as usize;
    let (x0, x1, y0, y1) = (lo(|v| v.pos.x, c.min.x), hi(|v| v.pos.x, c.max.x).min(W), lo(|v| v.pos.y, c.min.y), hi(|v| v.pos.y, c.max.y).min(H));
    let flat = v[0].color == v[1].color && v[1].color == v[2].color;
    let plain = v[0].uv == v[1].uv && v[1].uv == v[2].uv;
    let look = |u: f32, w: f32| t.2[((w * t.1 as f32) as usize).min(t.1 - 1) * t.0 + ((u * t.0 as f32) as usize).min(t.0 - 1)];
    let one = look(v[0].uv.x, v[0].uv.y);
    let mul = |a: Color32, b: [f32; 4]| { let a = a.to_array(); std::array::from_fn::<u32, 4, _>(|i| (a[i] as f32 * b[i] / 255.0) as u32) };
    let solid = mul(one, v[0].color.to_array().map(|c| c as f32));
    // Spans: for each line where it begins and ends, and then whole numbers (16.16) that grow with each pixel.
    let (ux, uy, cx): (f32, f32, [f32; 4]);
    let d = |f: &dyn Fn(&Vertex) -> f32| { let (a, b, c) = (f(v[0]), f(v[1]), f(v[2])); let (p, q, r) = (v[0].pos, v[1].pos, v[2].pos);
        (((b - a) * (r.y - p.y) - (c - a) * (q.y - p.y)) / area, ((c - a) * (q.x - p.x) - (b - a) * (r.x - p.x)) / area, a) };
    let (du, dv) = (d(&|v| v.uv.x * t.0 as f32), d(&|v| v.uv.y * t.1 as f32));
    let dc: [(f32, f32, f32); 4] = std::array::from_fn(|i| d(&|v| v.color[i] as f32));
    let _ = (&mut (0.0f32), ); ux = du.0; uy = dv.0; cx = dc.map(|c| c.0);
    let fix = |f: f32| (f * 65536.0) as i32;
    let s = if area > 0.0 { 1.0 } else { -1.0 };
    for y in y0..y1 {
        let py = y as f32 + 0.5;
        let (mut l, mut r) = (x0 as f32, x1 as f32);
        for (a, b) in [(v[0].pos, v[1].pos), (v[1].pos, v[2].pos), (v[2].pos, v[0].pos)] {
            let (g, k) = (-(b.y - a.y) * s, ((b.x - a.x) * (py - a.y) + (b.y - a.y) * a.x) * s);
            if g > 0.0 { l = l.max((-k / g - 0.5).ceil()) } else if g < 0.0 { r = r.min((-k / g - 0.5).floor() + 1.0) } else if k < 0.0 { r = l }
        }
        if r <= l { continue }
        let (l, r) = (l as usize, (r as usize).min(x1));
        if l >= r { continue }
        let line = &mut out[y * W + l..y * W + r];
        if flat && plain { if solid[3] == 255 { line.fill(solid.map(|c| c as u8)) } else { for d in line { blend8(d, solid) } } continue }
        let (ox, oy) = (l as f32 + 0.5 - v[0].pos.x, py - v[0].pos.y);
        let at = |c: (f32, f32, f32)| c.2 + c.0 * ox + c.1 * oy;
        let (mut u, mut w, su, sw) = (fix(at(du)), fix(at(dv)), fix(ux), fix(uy));
        let mut c: [i32; 4] = dc.map(|c| fix(at(c))); let sc = cx.map(fix);
        let (tw, th) = (t.0 as i32 - 1, t.1 as i32 - 1);
        for d in line {
            let tx = if plain { one } else { t.2[((w >> 16).clamp(0, th) * (tw + 1) + (u >> 16).clamp(0, tw)) as usize] }.to_array();
            if tx != [0; 4] { blend8(d, std::array::from_fn(|i| (tx[i] as u32 * ((c[i] >> 16).clamp(0, 255) as u32 + 1)) >> 8)) }
            u += su; w += sw; for i in 0..4 { c[i] += sc[i] }
        }
    }
}
#[inline(always)] fn blend8(d: &mut [u8; 4], s: [u32; 4]) { if s[3] >= 254 { *d = s.map(|c| c as u8); return } let k = 256 - s[3]; for i in 0..3 { d[i] = (s[i] + ((d[i] as u32 * k) >> 8)).min(255) as u8 } }
pub fn run_native(_: &str, _: NativeOptions, make: Box<dyn FnOnce(&CreationContext) -> Result<Box<dyn App>>>) -> Result {
    let ctx = Context::default();
    let start = Instant::now();
    let mut app = make(&CreationContext { egui_ctx: ctx.clone() })?;
    println!("start {} ms", start.elapsed().as_millis());
    let mut tex: HashMap<TextureId, Tex> = HashMap::new();
    let mut out = vec![[0u8; 4]; W * H];
    let n: usize = std::env::args().nth(3).and_then(|n| n.parse().ok()).unwrap_or(12);
    for i in 0..n {
        let mut input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(W as f32, H as f32))), time: Some(i as f64 * 0.05), focused: true, ..Default::default() };
        input.events.push(Event::PointerMoved(pos2(40.0 + i as f32 * 9.0, 90.0)));
        let a = Instant::now();
        let mut full = ctx.run_ui(input, |ui| { let c = ui.ctx().clone(); app.logic(&c, &mut Frame); app.ui(ui, &mut Frame) });
        let b = Instant::now();
        for (id, all) in std::mem::take(&mut full.textures_delta.set) {
            for d in all.iter() {
                let ImageData::Color(im) = &d.image;
                match d.pos {
                    None => { tex.insert(id, (im.size()[0], im.size()[1], im.pixels().to_vec())); }
                    Some([x, y]) => { let t = tex.get_mut(&id).unwrap(); for r in 0..im.size()[1] { let to = (y + r) * t.0 + x; t.2[to..to + im.size()[0]].copy_from_slice(&im.pixels()[r * im.size()[0]..(r + 1) * im.size()[0]]) } }
                }
            }
        }
        let l = ctx.tessellate(full.shapes, 1.0);
        let c = Instant::now();
        let mut k = 0;
        for p in &l {
            if let Primitive::Mesh(m) = &p.primitive && let Some(t) = tex.get(&m.texture_id) {
                k += m.indices.len() / 3;
                for x in m.indices.chunks_exact(3) { tri(&mut out, p.clip_rect, t, [&m.vertices[x[0] as usize], &m.vertices[x[1] as usize], &m.vertices[x[2] as usize]]) }
            }
        }
        println!("frame {i}: ui {} ms, shapes {} ms, pixels {} ms, {k} triangles", (b - a).as_millis(), (c - b).as_millis(), c.elapsed().as_millis());
    }
    if let Some(f) = std::env::args().nth(2) {
        let mut d = format!("P6 {W} {H} 255\n").into_bytes();
        for p in &out { d.extend(&p[..3]) }
        std::fs::write(f, d)?;
    }
    Ok(())
}
