//! What this program is, how old it is, and the licences of everything in it.
use crate::react;
use eframe::egui::{self, RichText, vec2};
use std::sync::LazyLock;

/// Of what everything is made: name, version, where it is from, and its licence.
pub struct Part { pub name: &'static str, pub version: &'static str, pub from: &'static str, pub text: &'static str }
pub static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut l = vec![Part { name: "Alpaca Studio", version: VERSION, from: "", text: include_str!("../../LICENSE") }];
    let all = if cfg!(target_os = "amigaos") { include_str!("../../LICENCES-AMIGA.txt") } else { include_str!("../../LICENCES-STUDIO.txt") };
    let line = "=".repeat(100);
    let mut others: Vec<Part> = all.split(line.as_str()).skip(1).filter_map(|t| t.trim_start().split_once("\n\n")).flat_map(|(users, text)| users.lines().filter_map(move |u| {
        let (what, from) = u.split_once("  ")?;
        let (name, version) = what.split_once(' ')?;
        Some(Part { name, version, from, text })
    })).collect();
    others.sort_by_key(|p| p.name.to_lowercase());
    l.append(&mut others);
    l
});
pub const VERSION: &str = env!("STUDIO_VERSION");
pub const MADE: &str = env!("STUDIO_MADE");

/// The height of the last part.
const GIFTS: f32 = 66.0;

/// The program's icon.
pub fn icon() -> egui::IconData { eframe::icon_data::from_png_bytes(include_bytes!("../art/studio.png")).expect("our own picture") }
pub fn picture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("studio's icon");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return t }
    let i = icon();
    let o = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
    let t = ctx.load_texture("icon", egui::ColorImage::from_rgba_unmultiplied([i.width as usize, i.height as usize], &i.rgba), o);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// Gives false when it is closed.
pub fn show(ctx: &egui::Context, at: &mut usize) -> bool {
    let all = ctx.content_rect().size();
    let size = vec2(660.0f32.min(all.x - 20.0), 660.0f32.min(all.y - 20.0));
    let closed = react::panel(ctx, "About Alpaca Studio", size, &["_Close"], |ui| {
        let r = egui::Rect::from_min_size(ui.max_rect().min + vec2(18.0, 6.0), vec2(84.0, 84.0));
        egui::Image::new(&picture(ui.ctx())).alt_text("The icon of Alpaca Studio").paint_at(ui, r);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Alpaca Studio").size(22.0));
            ui.label("Makes installers for AmigaOS 4");
            ui.add_space(4.0);
            ui.label(format!("Version {VERSION}"));
            ui.label(format!("Made on {MADE}"));
            ui.label("Copyright (c) 2026 Richard Gibbs. MIT licence");
        });
        react::title(ui, "What is in it");
        let h = (ui.available_height() - 26.0 - GIFTS) * 0.42;
        if let Some(i) = react::list(ui, "parts", h, &[("Name", 0.3), ("Version", 0.24), ("From", 0.46)], PARTS.len(), &|i| { let p = &PARTS[i]; react::Row { cells: vec![p.name.into(), p.version.into(), p.from.trim_start_matches("https://").into()], ..Default::default() } }, Some(*at)) { *at = i }
        react::title(ui, &format!("Licence of {}", PARTS[*at].name));
        let mut r = ui.available_rect_before_wrap();
        r.max.y -= GIFTS;
        react::at(ui, r, "licence", |ui| react::scroll(ui, &format!("licence {at}"), true, false, |ui| { ui.add(egui::Label::new(PARTS[*at].text).wrap()); }));
        r = egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() + 2.0), ui.max_rect().max);
        react::at(ui, r, "gifts", |ui| {
            react::title(ui, "Gifts");
            ui.horizontal(|ui| {
                ui.label("Alpaca Studio is free. If you would like to send a gift, please use");
                if ui.link("paypal.me/derfsss").clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab("https://paypal.me/derfsss")) }
            });
            ui.label("Thank you.");
        });
    }).is_some();
    !closed && !ctx.input(|i| i.key_pressed(egui::Key::Escape))
}
