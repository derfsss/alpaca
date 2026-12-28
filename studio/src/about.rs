//! What this program is, how old it is, and the licences of everything in it.
use crate::react;
use eframe::egui::{self, RichText, vec2};
use std::sync::LazyLock;

/// Of what everything is made: name, version, where it is from, and its licence.
pub struct Part { pub name: &'static str, pub version: &'static str, pub from: &'static str, pub text: &'static str }
pub static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut l = vec![Part { name: "Alpaca Studio", version: env!("CARGO_PKG_VERSION"), from: "", text: include_str!("../../LICENSE") }];
    let all = include_str!("../../LICENCES-STUDIO.txt");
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
pub const MADE: &str = env!("STUDIO_MADE");

/// Gives false when it is closed.
pub fn show(ctx: &egui::Context, at: &mut usize) -> bool {
    let all = ctx.content_rect().size();
    let size = vec2(660.0f32.min(all.x - 20.0), 600.0f32.min(all.y - 20.0));
    let closed = react::panel(ctx, "About Alpaca Studio", size, &["_Close"], |ui| {
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Alpaca Studio").size(22.0));
            ui.label("Makes installers for AmigaOS 4");
            ui.add_space(4.0);
            ui.label(format!("Version {}, with Alpaca {}", env!("CARGO_PKG_VERSION"), alpaca::VERSION));
            ui.label(format!("Made on {MADE}"));
            ui.label("Copyright (c) 2026 Richard Gibbs. MIT licence");
        });
        react::title(ui, "What is in it");
        let h = (ui.available_height() - 26.0) * 0.42;
        if let Some(i) = react::list(ui, "parts", h, &[("Name", 0.3), ("Version", 0.24), ("From", 0.46)], PARTS.len(), &|i| { let p = &PARTS[i]; react::Row { cells: vec![p.name.into(), p.version.into(), p.from.trim_start_matches("https://").into()], ..Default::default() } }, Some(*at)) { *at = i }
        react::title(ui, &format!("Licence of {}", PARTS[*at].name));
        react::scroll(ui, &format!("licence {at}"), true, false, |ui| { ui.add(egui::Label::new(PARTS[*at].text).wrap()); });
    }).is_some();
    !closed && !ctx.input(|i| i.key_pressed(egui::Key::Escape))
}
