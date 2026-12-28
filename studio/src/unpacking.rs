//! Getting the files out of a finished installer.
use crate::{Studio, Want, size};
use alpaca::unpack::{Package, by_drawer};
use eframe::egui::{self, RichText, Ui};

pub struct Unpacking {
    /// Nothing while it is being unpacked.
    pub package: Option<Box<Package>>,
    title: String,
    /// The name, the size and the number of each file, in order.
    list: Vec<(String, u64, usize)>,
    pub on: Vec<bool>,
    pub search: String,
}
impl Unpacking {
    pub fn new(p: Box<Package>) -> Unpacking {
        let list: Vec<_> = by_drawer(&p).into_iter().map(|(n, i)| (n, p.files[i].size, i)).collect();
        Unpacking { title: format!("{} {}", p.name, p.version), on: vec![false; list.len()], list, package: Some(p), search: String::new() }
    }
    /// The chosen files, or None for all of them.
    pub fn chosen(&self) -> Option<Vec<usize>> {
        let l: Vec<usize> = self.list.iter().zip(&self.on).filter(|x| *x.1).map(|x| x.0.2).collect();
        (!l.is_empty()).then_some(l)
    }
}

impl Studio {
    pub fn unpacking(&mut self, ui: &mut Ui) {
        let free = self.busy.is_none();
        let Some(u) = &mut self.package else { return };
        let (mut close, mut go) = (false, false);
        ui.add_space(6.0);
        ui.heading(format!("Unpack {}", u.title));
        ui.label("Choose files, or none to unpack them all. Nothing on this computer is replaced.");
        ui.horizontal(|ui| {
            let l = ui.label("Search");
            ui.add(egui::TextEdit::singleline(&mut u.search).desired_width(220.0)).labelled_by(l.id);
            let n = u.on.iter().filter(|o| **o).count();
            go = ui.add_enabled(free, egui::Button::new(if n == 0 { "Unpack everything...".into() } else { format!("Unpack {n} chosen...") })).clicked();
            if ui.add_enabled(n > 0, egui::Button::new("Choose none")).clicked() { u.on.fill(false) }
            close = ui.add_enabled(free, egui::Button::new("Close")).clicked();
        });
        ui.separator();
        let search = u.search.to_lowercase();
        let shown: Vec<usize> = (0..u.list.len()).filter(|i| u.list[*i].0.to_lowercase().contains(&search)).collect();
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 24.0, shown.len(), |ui, rows| for i in &shown[rows] {
            let (name, bytes, _) = &u.list[*i];
            ui.horizontal(|ui| {
                ui.checkbox(&mut u.on[*i], name);
                ui.label(RichText::new(size(*bytes)).weak());
            });
        });
        if go { self.pick(Want::UnpackTo) }
        if close { self.package = None; self.said = None }
    }
}
