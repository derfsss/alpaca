//! Getting the files out of a finished installer.
use crate::{Studio, Want, react, size};
use alpaca::unpack::{Package, by_drawer};
use eframe::egui::Ui;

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
        react::title(ui, &format!("Unpack {}", u.title));
        ui.label("Choose the files that you want, or none to unpack them all. Files on this computer are never replaced.");
        crate::forms::row(ui, "Search", "", |ui, l| { let w = ui.available_width(); crate::forms::field(ui, &mut u.search, "part of a name", w, l); });
        let search = u.search.to_lowercase();
        let shown: Vec<usize> = (0..u.list.len()).filter(|i| u.list[*i].0.to_lowercase().contains(&search)).collect();
        let h = ui.available_height() - react::HIGH - 13.0;
        let row = |i: usize| { let (name, bytes, _) = &u.list[shown[i]]; react::Row { cells: vec![name.clone(), size(*bytes)], tick: Some(u.on[shown[i]]), ..Default::default() } };
        if let Some(i) = react::list(ui, "files", h, &[("File", 5.0), ("Size", 1.0)], shown.len(), &row, None) { let k = shown[i]; u.on[k] = !u.on[k] }
        let r = ui.available_rect_before_wrap();
        react::groove(ui.painter(), r.left(), r.right(), r.top() + 2.0);
        ui.add_space(6.0);
        let n = u.on.iter().filter(|o| **o).count();
        let all = if n == 0 { "_Unpack everything...".to_string() } else { format!("_Unpack {n} chosen...") };
        if free { match react::spread(ui, &[&all, "Choose _none", "_Close"]) { Some(0) => go = true, Some(1) => u.on.fill(false), Some(_) => close = true, None => {} } }
        if go { self.pick(Want::UnpackTo) }
        if close { self.package = None; self.said = None }
    }
}
