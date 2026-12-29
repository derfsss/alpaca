//! AmigaOS 4 icons with true colour pictures. The layout is that of icon.library 53, as in Installers\tools\mkinfo.py.
use crate::os::Show;
use crate::pages::picture;
use std::{io::Write, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type { Drawer = 2, Tool = 3, Project = 4 }

pub struct Icon<'a> {
    pub kind: Type,
    pub picture: Picture,
    pub selected: Option<Picture>,
    pub tool: &'a str,
    pub tooltypes: &'a [String],
    pub stack: u32,
}

/// Width, height, and rows of alpha, red, green, blue.
#[derive(Clone)]
pub struct Picture(pub u32, pub u32, pub Vec<u8>);

pub fn load(file: &Path) -> Result<Picture, String> {
    let p = picture(file)?;
    let (w, h) = p.picture.unwrap_or_default();
    if w > 256 || h > 256 { return Err(format!("picture {}: an icon can't be larger than 256 x 256", file.show())) }
    Ok(Picture(w.into(), h.into(), p.data))
}

struct Out(Vec<u8>);
impl Out {
    fn w(&mut self, v: &[u16]) { for v in v { self.0.extend(v.to_be_bytes()) } }
    fn l(&mut self, v: &[u32]) { for v in v { self.0.extend(v.to_be_bytes()) } }
    fn str(&mut self, s: &[u8]) {
        self.l(&[s.len() as u32 + 1]);
        self.0.extend(s);
        self.0.push(0);
    }
    fn chunk(&mut self, id: &[u8], data: &[u8]) {
        self.0.extend(id);
        self.l(&[data.len() as u32]);
        self.0.extend(data);
        if data.len() % 2 == 1 { self.0.push(0) }
    }
    fn argb(&mut self, p: &Picture) {
        let visible: Vec<u8> = p.2.chunks(4).flat_map(|c| if c[0] == 0 { [0; 4] } else { [c[0], c[1], c[2], c[3]] }).collect();
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        let packed = z.write_all(&visible).and_then(|()| z.finish()).expect("writing to memory");
        let mut o = Out(Vec::new());
        o.w(&[0, 1]);
        o.l(&[packed.len() as u32 - 1]);
        o.w(&[0]);
        o.0.extend(packed);
        self.chunk(b"ARGB", &o.0);
    }
}

pub fn make(i: &Icon) -> Result<Vec<u8>, String> {
    let nowhere = 0x8000_0000; // Workbench finds a place for it
    let drawer = i.kind == Type::Drawer;
    let mut o = Out(Vec::new());
    o.w(&[0xE310, 1]);
    // The gadget. Its real size is in the FACE chunk; this is the size of the small picture for very old systems.
    o.l(&[0]);
    o.w(&[0, 0, 4, 4, 4, 1, 1]);
    o.l(&[1, 0, 0, 0, 0]);
    o.w(&[0]);
    o.l(&[1]);
    o.0.extend([i.kind as u8, 0]);
    o.l(&[!i.tool.is_empty() as u32, !i.tooltypes.is_empty() as u32, nowhere, nowhere, drawer as u32, 0, i.stack]);
    if drawer {
        o.w(&[80, 50, 440, 260]);
        o.0.extend([0; 48]);
    }
    o.w(&[0, 0, 4, 4, 1]);
    o.l(&[1]);
    o.0.extend([1, 0]);
    o.l(&[0]);
    o.w(&[0xF000; 4]);
    if !i.tool.is_empty() { o.str(&crate::files::amiga_text(i.tool)?) }
    if !i.tooltypes.is_empty() {
        o.l(&[(i.tooltypes.len() as u32 + 1) * 4]);
        for t in i.tooltypes { o.str(&crate::files::amiga_text(t)?) }
    }
    if drawer { o.l(&[3]); o.w(&[1]) }
    let Picture(w, h, _) = i.picture;
    let mut form = Out(b"ICON".to_vec());
    form.chunk(b"FACE", &[(w - 1) as u8, (h - 1) as u8, 2, 0, 0, 1]);
    form.argb(&i.picture);
    // Like the system's own icons, a selected one is darker.
    let dark = || Picture(w, h, i.picture.2.chunks(4).flat_map(|c| [c[0], c[1].saturating_sub(84), c[2].saturating_sub(84), c[3].saturating_sub(84)]).collect());
    let second = i.selected.clone().unwrap_or_else(dark);
    if (second.0, second.1) != (w, h) { return Err("both pictures of an icon need the same size".into()) }
    form.argb(&second);
    o.chunk(b"FORM", &form.0);
    Ok(o.0)
}
