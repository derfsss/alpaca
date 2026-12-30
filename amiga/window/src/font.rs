//! The font that the user has chosen for the screen, for egui. Nothing here calls AmigaOS.
use super::egui::{self, FontData, FontDefinitions, FontFamily, FontId, epaint::text::{FontInsert, FontPriority, InsertFontFamily}};

/// The program's own font looks as AmigaOS's usual one does at this height, and it is drawn this large then.
const HIGH: f32 = 16.0;
const SIZE: f32 = 12.7;
/// Its width is measured on both sides. It has letters of all widths, so that rounding each one doesn't matter.
pub const SAMPLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 the quick brown fox jumps over the lazy dog";

/// The file with the letters, from the description of an outline font (FONTS:<name>.otag): pairs of a tag and a value. Some values
/// are the place of a text in the same file.
pub fn file(otag: &[u8]) -> Option<String> {
    let n = |at: usize| otag.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()));
    // OT_FileIdent comes first, with the size of the file.
    if n(0)? != 0x8000_1001 || n(4)? as usize != otag.len() { return None }
    let place = (1..).map(|i| i * 8).map_while(|at| Some((n(at)?, n(at + 4)?))).take_while(|t| t.0 != 0).find(|t| t.0 == 0x8000_a024)?.1 as usize;
    let text = otag.get(place..)?.split(|b| *b == 0).next()?;
    // Names are ISO 8859-1.
    (!text.is_empty()).then(|| text.iter().map(|b| *b as char).collect())
}

/// How much larger than usual everything is, so that the letters are as high as the user wants. The smallest window has to fit on the screen.
pub fn zoom(high: u16, room: egui::Vec2, least: egui::Vec2) -> f32 {
    let most = (room.x / least.x).min(room.y / least.y).clamp(1.0, 2.5);
    (high as f32 / HIGH).clamp(0.8, most)
}

/// These letters for all texts, if egui can read them. `wide` is how wide AmigaOS draws SAMPLE, in pixels.
pub fn insert(data: Vec<u8>, wide: f32, zoom: f32) -> Option<FontInsert> {
    // egui ends the program if one of these two can't read the file.
    if skrifa::FontRef::from_index(&data, 0).is_err() || harfrust::Font::new(harfrust::font::Blob::from(data.clone()), 0).is_none() { return None }
    let mut data = FontData::from_owned(data);
    let mut all = FontDefinitions::empty();
    all.font_data.insert("user".into(), std::sync::Arc::new(data.clone()));
    all.families.insert(FontFamily::Proportional, vec!["user".into()]);
    all.families.insert(FontFamily::Monospace, vec!["user".into()]);
    let ctx = egui::Context::default();
    ctx.set_fonts(all);
    let mut one = None;
    let mut o = ctx.run_ui(egui::RawInput::default(), |ui| {
        let id = FontId::proportional(100.0);
        one = ui.ctx().fonts_mut(|f| f.has_glyphs(&id, SAMPLE).then(|| f.layout_no_wrap(SAMPLE.into(), id.clone(), egui::Color32::BLACK).size().x / 100.0));
    });
    o.textures_delta.clear();
    let size = wide / one.filter(|w| *w > 1.0)?;
    // Another font with the same height can need larger or smaller letters.
    data.tweak.scale = (size / (SIZE * zoom)).clamp(0.6, 1.6);
    Some(FontInsert::new("The user's font", data, vec![InsertFontFamily { family: FontFamily::Proportional, priority: FontPriority::Highest }]))
}
