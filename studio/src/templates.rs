//! The folder "Templates" beside the program, and the window that lists what is in it.
use crate::{own_file, react};
use alpaca::new::Found;
use eframe::egui;
use std::path::{Path, PathBuf};

/// PROGDIR: on the Amiga.
pub fn program_folder() -> Option<PathBuf> {
    if cfg!(test) { return Some(own_file()?.parent()?.join("program")) }
    Some(std::env::current_exe().ok()?.parent()?.into())
}
/// Alpaca's own templates are put there the first time. If nothing can be written beside the program, the folder is where Studio
/// keeps what it remembers.
fn folder() -> Result<PathBuf, String> {
    let places: Vec<PathBuf> = [program_folder(), own_file().and_then(|f| Some(f.parent()?.into()))].into_iter().flatten().map(|p| p.join("Templates")).collect();
    if let Some(p) = places.iter().find(|p| p.is_dir()) { return Ok(p.clone()) }
    let mut why = "There is no place for the templates".to_string();
    for p in places { match alpaca::new::standard(&p) { Ok(()) => return Ok(p), Err(e) => why = e } }
    Err(why)
}

pub struct Templates { pub folder: PathBuf, pub list: Vec<Found>, pub at: usize }
impl Templates {
    pub fn open() -> Result<Templates, String> { let folder = folder()?; Ok(Templates { list: alpaca::new::found(&folder)?, folder, at: 0 }) }
    /// After something may have been copied into the folder.
    pub fn again(&mut self) { if let Ok(l) = alpaca::new::found(&self.folder) { self.list = l; self.at = self.at.min(self.list.len().saturating_sub(1)) } }
    /// Gives the template that was chosen, or None in it when the window is closed.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Option<PathBuf>> {
        let all = ctx.content_rect().size();
        let done = react::panel(ctx, "Open template", egui::vec2(620.0f32.min(all.x - 20.0), 420.0f32.min(all.y - 20.0)), &["_Use it", "_Show folder", "_Cancel"], |ui| {
            react::title(ui, "Templates");
            crate::forms::weak(ui, format!("From {}", self.folder.display()));
            crate::forms::weak(ui, "A new installer begins as a copy of the template. A folder with an alpaca.toml in it is one, so you can add your own.");
            let h = ui.available_height() - 24.0;
            if let Some(i) = react::list(ui, "templates", h, &[("Name", 0.3), ("For", 0.7)], self.list.len(), &|i| { let t = &self.list[i]; react::Row { cells: vec![t.name.clone(), t.wrong.clone().unwrap_or(t.about.clone())], wrong: t.wrong.is_some(), ..Default::default() } }, Some(self.at)) { self.at = i }
            ui.label(match self.list.get(self.at) { None => "There are no templates in the folder.".into(), Some(t) if t.wrong.is_some() => "This one can't be used: there is a mistake in its settings.".to_string(), Some(t) => t.file.strip_prefix(&self.folder).unwrap_or(&t.file).display().to_string() });
        });
        match done {
            Some(0) => self.list.get(self.at).filter(|t| t.wrong.is_none()).map(|t| Some(t.file.clone())),
            Some(1) => { crate::forms::show_folder(&self.folder); None }
            Some(_) => Some(None),
            None => ctx.input(|i| i.key_pressed(egui::Key::Escape)).then_some(None),
        }
    }
}

/// The last files that were opened, saved or unpacked, the newest first.
pub const LAST: usize = 5;
pub fn history(t: &str) -> Vec<PathBuf> { alpaca::edit::Doc::new(t).map_or(Vec::new(), |d| d.list("history").into_iter().map(PathBuf::from).take(LAST).collect()) }
pub fn newest(mut l: Vec<PathBuf>, f: &Path) -> Vec<PathBuf> {
    l.retain(|x| !same(x, f));
    l.insert(0, f.into());
    l.truncate(LAST);
    l
}
pub fn same(a: &Path, b: &Path) -> bool { let t = |p: &Path| p.to_string_lossy().replace('\\', "/"); if cfg!(windows) { t(a).to_lowercase() == t(b).to_lowercase() } else { a == b } }
/// A line of the menu. The middle of a long path is left out, since its end tells the most.
pub fn line(i: usize, f: &Path) -> String {
    let c: Vec<char> = f.to_string_lossy().chars().collect();
    let t: String = if c.len() <= 64 { c.into_iter().collect() } else { c[..16].iter().chain(&['.', '.', '.']).chain(&c[c.len() - 45..]).collect() };
    format!("{}  {t}", i + 1)
}
