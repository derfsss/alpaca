//! The folder "Templates" beside the program, and the window that lists what is in it.
use alpaca::os::{At, Show};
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
/// keeps what it remembers, but not on the Amiga, where ENVARC: is copied into memory at every start.
pub fn folder() -> Result<PathBuf, String> {
    let other = own_file().filter(|_| !cfg!(target_os = "amigaos")).and_then(|f| Some(f.parent()?.into()));
    let places: Vec<PathBuf> = [program_folder(), other].into_iter().flatten().map(|p| p.join("Templates")).collect();
    let given = |l: Vec<String>| crate::keep("templates", alpaca::edit::Val::List(l));
    if let Some(p) = places.iter().find(|p| p.is_dir()) {
        // A newer Studio may bring more of them. If they can't be written, the others are still there.
        let mut known = alpaca::edit::Doc::new(&crate::own_text()).map_or(Vec::new(), |d| d.list("templates"));
        if known.is_empty() { known = FIRST.map(String::from).into() }
        if alpaca::new::TEMPLATES.iter().any(|t| !known.iter().any(|k| k == t.name)) && let Ok(l) = alpaca::new::newer(p, &known) { given(l) }
        return Ok(p.clone())
    }
    let mut why = "There is no place for the templates".to_string();
    for p in places { match alpaca::new::standard(&p) { Ok(()) => { given(alpaca::new::TEMPLATES.iter().map(|t| t.name.into()).collect()); return Ok(p) } Err(e) => why = e } }
    Err(why)
}
/// Those that Studio put into the folder before it wrote down which.
const FIRST: [&str; 10] = ["simple", "choices", "full", "workbench", "game", "command", "library", "port", "addon", "documents"];

pub struct Templates { pub folder: PathBuf, pub list: Vec<Found>, pub at: usize }
impl Templates {
    pub fn open() -> Result<Templates, String> { let folder = folder()?; Ok(Templates { list: alpaca::new::found(&folder)?, folder, at: 0 }) }
    /// After something may have been copied into the folder.
    pub fn again(&mut self) { if let Ok(l) = alpaca::new::found(&self.folder) { self.list = l; self.at = self.at.min(self.list.len().saturating_sub(1)) } }
    /// Gives the template that was chosen, or None in it when the window is closed.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Option<PathBuf>> {
        let all = ctx.content_rect().size();
        let done = react::panel(ctx, "Open template", egui::vec2(620.0f32.min(all.x - 20.0), 420.0f32.min(all.y - 20.0)), &["_Use it", "_Show drawer", "_Cancel"], |ui| {
            react::title(ui, "Templates");
            crate::forms::weak(ui, format!("From {}", self.folder.show()));
            crate::forms::weak(ui, "A template is a starting point: your package begins as a copy of it. Every drawer with an alpaca.toml is a template, so you can add your own.");
            let h = ui.available_height() - 24.0;
            if let Some(i) = react::list(ui, "templates", h, &[("Name", 0.3), ("For", 0.7)], self.list.len(), &|i| { let t = &self.list[i]; react::Row { cells: vec![t.name.clone(), t.wrong.clone().unwrap_or(t.about.clone())], wrong: t.wrong.is_some(), ..Default::default() } }, Some(self.at)) { self.at = i }
            ui.label(match self.list.get(self.at) { None => "There are no templates in the drawer.".into(), Some(t) if t.wrong.is_some() => "This one can't be used: there is a mistake in its settings.".to_string(), Some(t) => t.file.strip_prefix(&self.folder).unwrap_or(&t.file).show() });
        });
        match done {
            Some(0) => self.list.get(self.at).filter(|t| t.wrong.is_none()).map(|t| Some(t.file.clone())),
            Some(1) => { crate::forms::show_folder(&self.folder); None }
            Some(_) => Some(None),
            None => ctx.input(|i| i.key_pressed(egui::Key::Escape)).then_some(None),
        }
    }
}

/// Asks for the name of a template that is made from the open package.
pub struct Save { pub name: String, pub folder: PathBuf, first: bool }
impl Save {
    pub fn new(name: &str) -> Result<Save, String> {
        let name: String = name.chars().filter(|c| !":/\\<>\"|?*".contains(*c)).take(60).collect();
        Ok(Save { name: name.trim().into(), folder: folder()?, first: true })
    }
    /// Gives whether to save it and whether that replaces one, or None in it when the window is closed.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Option<bool>> {
        let there = self.folder.at(&self.name).is_dir();
        let alone = self.folder.at(format!("{}.toml", self.name)).is_file();
        let why = alpaca::new::template_name(&self.name).err().filter(|_| !self.name.is_empty()).or(alone.then(|| "There is a .toml file with this name in the drawer. Choose another name.".into()));
        let buttons = [if there { "_Replace it" } else { "_Save" }, "_Cancel"];
        let done = react::panel(ctx, "Save as template", egui::vec2(560.0f32.min(ctx.content_rect().width() - 20.0), 250.0), &buttons, |ui| {
            react::title(ui, "New template");
            crate::forms::row(ui, "Name", "Its name in the list of templates", |ui, l| {
                let w = ui.available_width();
                let r = crate::forms::field(ui, &mut self.name, "My template", w, l);
                if std::mem::take(&mut self.first) { r.request_focus() }
            });
            match &why {
                Some(w) => crate::forms::wrong(ui, w),
                None if there => crate::forms::wrong(ui, "There is a template with this name already. All of its files are replaced, and Undo can't bring them back."),
                None => {}
            }
            crate::forms::weak(ui, "The whole drawer of the package is copied, with your changes, but without finished installers. Files outside that drawer aren't copied: the template uses them where they are.");
            crate::forms::weak(ui, format!("It goes into {}", self.folder.show()));
        });
        let can = why.is_none() && !self.name.is_empty();
        let enter = !there && ctx.input(|i| i.key_pressed(egui::Key::Enter));
        match done { Some(0) => can.then_some(Some(there)), Some(_) => Some(None), None if enter && can => Some(Some(false)), None => ctx.input(|i| i.key_pressed(egui::Key::Escape)).then_some(None) }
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
pub fn same(a: &Path, b: &Path) -> bool { let t = |p: &Path| p.show().replace('\\', "/"); if cfg!(any(windows, target_os = "amigaos")) { t(a).to_lowercase() == t(b).to_lowercase() } else { a == b } }
/// A line of the menu. The middle of a long path is left out, since its end tells the most.
pub fn line(i: usize, f: &Path) -> String {
    let c: Vec<char> = f.show().chars().collect();
    let t: String = if c.len() <= 64 { c.into_iter().collect() } else { c[..16].iter().chain(&['.', '.', '.']).chain(&c[c.len() - 45..]).collect() };
    format!("{}  {t}", i + 1)
}
