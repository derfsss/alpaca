#![windows_subsystem = "windows"]
//! The window for making installers. What it does with a package is in the builder's library, so another window can do the same.

mod amiga;
mod forms;
mod project;
mod unpacking;

use alpaca::check::Finding;
use alpaca::new::Answers;
use alpaca::unpack::Package;
use eframe::egui::{self, Color32, RichText, TextureHandle, Ui, vec2};
use project::{Matches, Project};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, mpsc::{Receiver, Sender, channel}};
use std::time::{Duration, Instant};

const NAME: &str = concat!("Alpaca Studio ", env!("CARGO_PKG_VERSION"));
const GOOD: Color32 = Color32::from_rgb(46, 150, 67);
fn bad(ui: &Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(255, 120, 110) } else { Color32::from_rgb(190, 30, 30) } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section { Program, Files, Pages, Look, Needs, Earlier, Build, Text }
const SECTIONS: [(Section, &str, &str); 8] = [
    (Section::Program, "Program", "Its name, its version and where it goes"),
    (Section::Files, "Files", "What is installed, and the choices the user has"),
    (Section::Pages, "Pages", "Welcome, licence, questions and the last page"),
    (Section::Look, "Pictures and icons", "The banner and the icons"),
    (Section::Needs, "Requirements", "What the user's Amiga needs"),
    (Section::Earlier, "Updating", "Old installations, and what belongs to the user"),
    (Section::Build, "Check and build", "Look for missing files, and make the installer"),
    (Section::Text, "All settings", "The settings file itself"),
];

/// What a chosen file or folder is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Want { Open, Unpack, UnpackTo, NewFolder, NewFiles, NewLicence, Set(String), Folder(usize), Files(usize), Trace }
/// What to do when the changes are saved or given up.
#[derive(Clone, Debug, PartialEq)]
pub enum After { Close, Start, Open(PathBuf) }

pub enum Done {
    Picked(Want, Vec<PathBuf>),
    Found(u64, Vec<(String, Matches)>),
    Checked(Result<Vec<Finding>, String>),
    Built(Result<Vec<String>, String>),
    Opened(Result<Box<Package>, String>),
    Progress(u64, u64),
    Unpacked(Box<Package>, Result<(usize, PathBuf), String>),
}

pub struct Studio {
    ctx: egui::Context,
    pub project: Option<Project>,
    pub section: Section,
    pub step: usize,
    scroll: f32,
    /// The page whose settings are shown.
    pub page: usize,
    pub new: Option<(Answers, Option<PathBuf>, bool)>,
    pub package: Option<unpacking::Unpacking>,
    pub said: Option<(bool, String)>,
    pub ask: Option<After>,
    pub outside: Vec<PathBuf>,
    pub checked: Option<Result<Vec<Finding>, String>>,
    pub built: Option<Result<Vec<String>, String>>,
    pub busy: Option<&'static str>,
    pub progress: (u64, u64),
    stop: Arc<AtomicBool>,
    look: Arc<AtomicU64>,
    asked: Vec<String>,
    searching: bool,
    changed: Instant,
    focused: bool,
    closing: bool,
    pictures: HashMap<PathBuf, (Option<std::time::SystemTime>, Result<TextureHandle, String>)>,
    send: Sender<Done>,
    receive: Receiver<Done>,
}

impl Studio {
    pub fn new(ctx: &egui::Context) -> Studio {
        use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
        ctx.add_font(FontInsert::new("DejaVu Sans", egui::FontData::from_static(include_bytes!("../fonts/DejaVuSans.ttf")), vec![InsertFontFamily { family: egui::FontFamily::Proportional, priority: FontPriority::Highest }]));
        ctx.all_styles_mut(|s| {
            s.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(if s.visuals.dark_mode { 205 } else { 40 });
            s.spacing.item_spacing = vec2(8.0, 6.0);
            s.spacing.button_padding = vec2(8.0, 3.0);
            s.spacing.interact_size.y = 24.0;
            for (t, size) in [(egui::TextStyle::Body, 13.0), (egui::TextStyle::Button, 13.0), (egui::TextStyle::Small, 11.0), (egui::TextStyle::Heading, 19.0), (egui::TextStyle::Monospace, 13.0)] { if let Some(f) = s.text_styles.get_mut(&t) { f.size = size } }
        });
        let (send, receive) = channel();
        Studio {
            ctx: ctx.clone(), project: None, section: Section::Program, step: 0, scroll: 0.0, page: 0, new: None, package: None, said: None, ask: None, outside: Vec::new(), checked: None, built: None, busy: None,
            progress: (0, 0), stop: Default::default(), look: Default::default(), asked: Vec::new(), searching: false, changed: Instant::now(), focused: true, closing: false, pictures: HashMap::new(), send, receive,
        }
    }

    /* ---- work that takes time ---- */

    fn job(&self, work: impl FnOnce(&Sender<Done>) -> Done + Send + 'static) {
        let (send, ctx) = (self.send.clone(), self.ctx.clone());
        std::thread::spawn(move || { let d = work(&send); let _ = send.send(d); ctx.request_repaint(); });
    }
    /// Lets the user choose a file or a folder. The window goes on meanwhile.
    pub fn pick(&mut self, want: Want) {
        if self.busy.is_some() { return }
        let from = self.project.as_ref().map(|p| p.root.clone());
        self.busy = Some("Waiting for your choice");
        self.job(move |_| {
            let mut d = rfd::FileDialog::new();
            if let Some(f) = from.filter(|_| !matches!(want, Want::Open | Want::Unpack | Want::UnpackTo)) { d = d.set_directory(f) }
            let one = |p: Option<PathBuf>| p.into_iter().collect();
            let l = match &want {
                Want::Open => one(d.set_title("Open a package").add_filter("Alpaca settings", &["toml"]).pick_file()),
                Want::Unpack => one(d.set_title("Choose an installer that Alpaca made, or an .lha with one").pick_file()),
                Want::UnpackTo => one(d.set_title("Where should the files go?").pick_folder()),
                Want::NewFolder => one(d.set_title("The folder for the installer's settings").pick_folder()),
                Want::NewFiles => one(d.set_title("The folder with the program's files").pick_folder()),
                Want::Folder(_) => one(d.set_title("The folder with the files").pick_folder()),
                Want::Files(_) => d.set_title("Choose files").pick_files().unwrap_or_default(),
                Want::Set(p) if p.ends_with("picture") || p.ends_with("selected") => one(d.set_title("Choose a picture").add_filter("PNG or finished icon", &["png", "info"]).pick_file()),
                Want::Set(p) if p.starts_with("look.") => one(d.set_title("Choose a picture").add_filter("PNG", &["png"]).pick_file()),
                Want::NewLicence | Want::Set(_) | Want::Trace => one(d.set_title("Choose a file").pick_file()),
            };
            Done::Picked(want, l)
        });
    }
    pub fn picked(&mut self, want: Want, l: Vec<PathBuf>) {
        let Some(first) = l.first().cloned() else { return };
        let way = |p: &Project, f: &Path| alpaca::new::way(&p.root, f);
        match want {
            Want::Open => self.leave(After::Open(first)),
            Want::Unpack => { self.busy = Some("Opening the installer"); self.job(move |_| Done::Opened(Package::open(&first).map(Box::new))) }
            Want::UnpackTo => self.unpack_to(first),
            Want::NewFolder => if let Some(n) = &mut self.new { n.1 = Some(first) },
            Want::NewFiles => if let Some(n) = &mut self.new { if n.0.name.is_empty() { n.0.name = first.file_name().unwrap_or_default().to_string_lossy().into() } n.0.files = Some(first) },
            Want::NewLicence => if let Some(n) = &mut self.new { n.0.licence = Some(first) },
            Want::Set(path) => if let Some(p) = &mut self.project { let w = way(p, &first); p.set(&path, Some(w.as_str().into())) },
            Want::Folder(c) => if let Some(p) = &mut self.project { let w = format!("{}/**", way(p, &first)); p.add(&format!("component.{c}.files"), &[("from", w.as_str().into())]) },
            Want::Files(c) => if let Some(p) = &mut self.project { for f in &l { let w = way(p, f); p.add(&format!("component.{c}.files"), &[("from", w.as_str().into())]) } },
            Want::Trace => self.check(Some(first)),
        }
    }
    /// Counts the files of new patterns, a moment after the last change.
    fn find_files(&mut self) {
        let Some(p) = &self.project else { return };
        let l = p.unknown();
        if l.is_empty() { return }
        if l != self.asked { self.asked = l; self.forget_search(); self.changed = Instant::now(); self.ctx.request_repaint_after(Duration::from_millis(350)); return }
        if self.searching { return }
        if self.changed.elapsed() < Duration::from_millis(300) { self.ctx.request_repaint_after(Duration::from_millis(100)); return }
        self.searching = true;
        let (root, look) = (p.root.clone(), self.look.clone());
        let mine = look.load(Relaxed);
        self.job(move |_| {
            let stop = || look.load(Relaxed) != mine;
            Done::Found(mine, l_found(&root, l, &stop))
        });
    }
    /// A search that still runs notices that its number isn't the newest any more, and stops.
    fn forget_search(&mut self) { self.look.fetch_add(1, Relaxed); self.searching = false }
    pub fn check(&mut self, trace: Option<PathBuf>) {
        let Some(p) = &mut self.project else { return };
        if self.busy.is_some() { return }
        if let Err(e) = p.save(false) { self.said = Some((true, e)); return }
        self.busy = Some("Looking for missing files");
        let file = p.toml.path.clone();
        self.job(move |_| Done::Checked(alpaca::check(&file, trace.as_deref())));
    }
    pub fn build(&mut self) {
        let Some(p) = &mut self.project else { return };
        if self.busy.is_some() { return }
        if let Err(e) = p.save(false) { self.said = Some((true, e)); return }
        self.busy = Some("Making the installer");
        self.built = None;
        let file = p.toml.path.clone();
        self.job(move |_| Done::Built(alpaca::write(&file, alpaca::RUNTIME, None).map(|(sum, l)| {
            std::iter::once(format!("{} files, {}", sum.files, size(sum.unpacked))).chain(l.into_iter().map(|(f, n)| format!("{} ({})", f.display(), size(n as u64)))).collect()
        })));
    }
    fn unpack_to(&mut self, folder: PathBuf) {
        let Some(u) = &mut self.package else { return };
        let chosen = u.chosen();
        let Some(mut p) = u.package.take() else { return };
        // All of it goes into a new folder of its own.
        let to = if chosen.as_ref().is_some_and(|c| c.len() == 1) { folder } else {
            let name: String = p.drawer.chars().map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
            (1..).map(|n| folder.join(if n == 1 { format!("{name} files") } else { format!("{name} files {n}") })).find(|f| !f.exists()).unwrap()
        };
        self.busy = Some("Unpacking");
        self.progress = (0, 1);
        self.stop.store(false, Relaxed);
        let (stop, ctx) = (self.stop.clone(), self.ctx.clone());
        self.job(move |send| {
            let mut last = Instant::now();
            let r = p.unpack(&to, chosen.as_deref(), &mut |done, all| {
                if last.elapsed() > Duration::from_millis(50) { last = Instant::now(); let _ = send.send(Done::Progress(done, all)); ctx.request_repaint() }
                !stop.load(Relaxed)
            });
            Done::Unpacked(p, r.map(|n| (n, to)))
        });
    }
    fn hear(&mut self) {
        while let Ok(d) = self.receive.try_recv() {
            if !matches!(d, Done::Progress(..) | Done::Found(..)) { self.busy = None }
            match d {
                Done::Picked(w, l) => self.picked(w, l),
                Done::Found(n, l) => {
                    if self.look.load(Relaxed) == n { self.searching = false; if let Some(p) = &mut self.project { p.found.extend(l); p.draw() } }
                }
                Done::Checked(r) => self.checked = Some(r),
                Done::Built(r) => self.built = Some(r),
                Done::Opened(Ok(p)) => { self.said = None; self.package = Some(unpacking::Unpacking::new(p)) }
                Done::Opened(Err(e)) => self.said = Some((true, e)),
                Done::Progress(a, b) => self.progress = (a, b),
                Done::Unpacked(p, r) => {
                    if let Some(u) = &mut self.package { u.package = Some(p) }
                    self.said = match r { Ok((n, to)) => Some((false, format!("{n} files are in {}", to.display()))), Err(e) if e == "stopped" => Some((false, "Stopped. Nothing was left behind.".into())), Err(e) => Some((true, e)) };
                }
            }
        }
    }

    /* ---- opening and closing ---- */

    pub fn open(&mut self, file: &Path) {
        match Project::open(file) {
            Ok(p) => { self.project = Some(p); self.new = None; self.package = None; self.said = None; self.checked = None; self.built = None; self.step = 0; self.page = 0; self.scroll = 0.0; self.section = Section::Program; self.pictures.clear(); self.asked.clear(); self.forget_search() }
            Err(e) => self.said = Some((true, e)),
        }
    }
    /// Does this, but asks first if there are changes that aren't saved.
    pub fn leave(&mut self, to: After) {
        if self.project.as_ref().is_some_and(Project::changed) { self.ask = Some(to); return }
        match to {
            After::Close => { self.closing = true; self.ctx.send_viewport_cmd(egui::ViewportCommand::Close) }
            After::Start => { self.project = None; self.said = None }
            After::Open(f) => self.open(&f),
        }
    }
    pub fn save(&mut self) {
        let Some(p) = &mut self.project else { return };
        match p.save(false) { Ok(()) => self.said = None, Err(e) => self.said = Some((true, e)) }
        self.outside = p.look_outside();
    }
    fn questions(&mut self, ui: &mut Ui) {
        if let Some(to) = self.ask.clone() {
            egui::Modal::new(egui::Id::unique("unsaved")).show(ui.ctx(), |ui| {
                ui.set_max_width(420.0);
                ui.heading("Save the changes?");
                ui.label("There are changes that aren't saved yet.");
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() { self.ask = None; self.save(); if !self.project.as_ref().is_some_and(Project::changed) { self.leave(to.clone()) } }
                    if ui.button("Don't save").clicked() { self.ask = None; self.project = None; self.leave(to) }
                    if ui.button("Cancel").clicked() { self.ask = None }
                });
            });
        } else if !self.outside.is_empty() {
            egui::Modal::new(egui::Id::unique("outside")).show(ui.ctx(), |ui| {
                ui.set_max_width(520.0);
                ui.heading("Changed by another program too");
                ui.label("You have changed these files here, and another program has changed them as well:");
                for f in &self.outside { ui.label(f.display().to_string()); }
                ui.horizontal(|ui| {
                    let Some(p) = &mut self.project else { return };
                    let r = if ui.button("Read them again").on_hover_text("Undo gets your changes back").clicked() { p.take_theirs() } else if ui.button("Save mine over them").clicked() { p.save(true) } else { return };
                    self.outside.clear();
                    if let Err(e) = r { self.said = Some((true, e)) }
                });
            });
        }
    }

    /* ---- the window ---- */

    fn start(&mut self, ui: &mut Ui) {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.heading(RichText::new("Alpaca Studio").size(30.0));
            ui.label("Makes installers for AmigaOS 4");
            ui.add_space(24.0);
            let big = |ui: &mut Ui, t: &str, about: &str| { let r = ui.add_sized([340.0, 40.0], egui::Button::new(RichText::new(t).size(16.0))); ui.label(RichText::new(about).weak()); ui.add_space(12.0); r.clicked() };
            if big(ui, "New installer...", "A few questions, and it can be built") { self.new = Some((Answers { version: "1.0".into(), lha: true, ..Default::default() }, None, false)); self.said = None }
            if big(ui, "Open a package...", "Its alpaca.toml") { self.pick(Want::Open) }
            if big(ui, "Unpack an installer...", "Gets the files out of a finished installer") { self.pick(Want::Unpack) }
            ui.label(RichText::new("You can also drop an alpaca.toml or an installer on this window.").weak());
        });
    }
    fn guide(&mut self, ui: &mut Ui) {
        let Some((a, folder, own_id)) = &mut self.new else { return };
        let mut pick = None;
        let mut end = false;
        let mut make = false;
        ui.add_space(12.0);
        ui.heading("New installer");
        ui.label("You can change all of this later.");
        ui.add_space(8.0);
        let chosen = |p: &Option<PathBuf>, none: &str| p.as_ref().map_or(none.to_string(), |p| p.display().to_string());
        forms::row(ui, "Program files", "The folder with everything that is installed. The files stay where they are.", |ui, _| { if ui.button("Choose folder...").clicked() { pick = Some(Want::NewFiles) } ui.label(chosen(&a.files, "none yet: an example file is used")); });
        forms::row(ui, "Name", "As the user sees it", |ui, l| { ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(300.0)).labelled_by(l); });
        forms::row(ui, "Version", "major.minor, for example 1.0", |ui, l| { ui.add(egui::TextEdit::singleline(&mut a.version).desired_width(100.0)).labelled_by(l); });
        if !*own_id { a.id = format!("org.example.{}", a.name.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()) }
        forms::row(ui, "Identifier", "Updating and uninstalling use it, so it can never change after the first release. Use an address of yours backwards, for example io.github.yourname.yourprogram", |ui, l| { if ui.add(egui::TextEdit::singleline(&mut a.id).desired_width(300.0)).labelled_by(l).changed() { *own_id = true } });
        forms::example_id(ui, &a.id);
        forms::row(ui, "Licence", "The user has to agree to it", |ui, _| { if ui.button("Choose file...").clicked() { pick = Some(Want::NewLicence) } ui.label(chosen(&a.licence, "none yet: a text to fill in")); });
        forms::row(ui, "Also an .lha", "An archive that holds the installer and its icon, for example for OS4Depot", |ui, l| { ui.checkbox(&mut a.lha, "").labelled_by(l); });
        forms::row(ui, "Save it in", "A new folder for the settings and the texts of the pages", |ui, _| { if ui.button("Choose folder... ").clicked() { pick = Some(Want::NewFolder) } ui.label(chosen(folder, "choose a folder")); });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            make = ui.add_enabled(folder.is_some() && !a.name.trim().is_empty(), egui::Button::new("Make it")).clicked();
            end = ui.button("Cancel").clicked();
        });
        if make && let Some(f) = folder.clone() {
            match alpaca::new::make(&f, a) { Ok(t) => { self.open(&t); return } Err(e) => self.said = Some((true, e)) }
        }
        if end { self.new = None; self.said = None }
        if let Some(w) = pick { self.pick(w) }
    }
    fn top(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let Some(p) = &mut self.project else { return };
            let (changed, undo, redo) = (p.changed(), p.can_undo(), p.can_redo());
            if ui.button("Start page").clicked() { self.leave(After::Start); return }
            if ui.add_enabled(changed, egui::Button::new("Save")).on_hover_text("Ctrl S").clicked() { self.save(); return }
            if ui.add_enabled(undo, egui::Button::new("Undo")).clicked() { p.undo() }
            if ui.add_enabled(redo, egui::Button::new("Redo")).clicked() { p.redo() }
            ui.add(egui::Label::new(RichText::new(format!("{}{}", p.toml.path.display(), if changed { "   (not saved)" } else { "" })).weak()).truncate());
        });
    }
    fn status(&mut self, ui: &mut Ui) {
        let red = bad(ui);
        ui.horizontal(|ui| {
            if let Some(b) = self.busy {
                ui.spinner();
                ui.label(b);
                if b == "Unpacking" {
                    ui.add(egui::ProgressBar::new(self.progress.0 as f32 / self.progress.1.max(1) as f32).desired_width(200.0).show_percentage());
                    if ui.button("Stop").clicked() { self.stop.store(true, Relaxed) }
                }
            } else if let Some((wrong, t)) = self.said.clone() {
                if ui.small_button("OK").clicked() { self.said = None }
                ui.add(egui::Label::new(RichText::new(t).color(if wrong { red } else { ui.visuals().text_color() })).wrap());
            } else if let Some(p) = &self.project {
                let none = p.missing();
                match p.error.as_ref().or(p.preview.problems.first()).or(none.as_ref()) {
                    Some(e) => ui.add(egui::Label::new(RichText::new(e).color(red)).wrap()),
                    None => ui.label(RichText::new("The settings are complete.").color(GOOD)),
                };
            } else { ui.label(NAME); }
        });
    }
    fn preview(&mut self, ui: &mut Ui) {
        let Some(p) = &mut self.project else { return };
        ui.horizontal(|ui| {
            ui.strong("Preview");
            ui.label(RichText::new("Nearly as on an Amiga with its usual fonts").weak());
            let codes: Vec<String> = p.settings.iter().flat_map(|s| s.languages.iter().map(|l| l.code.clone())).collect();
            if !codes.is_empty() {
                let was = p.code.clone();
                let name = |c: &str| if c.is_empty() { "English".to_string() } else { alpaca::language::names(c).ok().and_then(|n| n.split('|').next()).unwrap_or(c).to_string() };
                let choice = egui::ComboBox::from_id_salt("language").selected_text(name(&p.code)).show_ui(ui, |ui| {
                    ui.selectable_value(&mut p.code, String::new(), "English");
                    for c in &codes { ui.selectable_value(&mut p.code, c.clone(), name(c)); }
                });
                choice.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Language of the preview"));
                if p.code != was { p.draw() }
            }
        });
        let (ctx, pictures) = (self.ctx.clone(), &mut self.pictures);
        let mut textures = |f: &Path| picture(&ctx, pictures, f);
        let was = self.step;
        amiga::show(ui, &p.preview, &mut self.step, &mut self.scroll, &mut textures);
        // The settings follow the page that is shown.
        if was != self.step && self.section == Section::Pages && let Some(n) = p.preview.steps.get(self.step).and_then(|s| s.page) { self.page = n }
    }
    /// Shows the page with this number in the preview.
    pub fn show_page(&mut self, n: usize) { if let Some(i) = self.project.as_ref().and_then(|p| p.preview.steps.iter().position(|s| s.page == Some(n))) && i != self.step { self.step = i; self.scroll = 0.0 } }
}

fn l_found(root: &Path, l: Vec<String>, stop: &dyn Fn() -> bool) -> Vec<(String, Matches)> {
    l.into_iter().map(|p| { let r = alpaca::files::find(root, &p, stop).map(|l| l.into_iter().map(|(f, names)| (names.join("/"), f.metadata().map_or(0, |m| m.len()))).collect()); (p, r) }).collect()
}
pub fn size(n: u64) -> String { if n < 10240 { format!("{n} bytes") } else if n < 10240 << 10 { format!("{} KB", n >> 10) } else { format!("{} MB", n >> 20) } }

type Pictures = HashMap<PathBuf, (Option<std::time::SystemTime>, Result<TextureHandle, String>)>;
fn picture(ctx: &egui::Context, all: &mut Pictures, f: &Path) -> Result<TextureHandle, String> {
    let time = f.metadata().and_then(|m| m.modified()).ok();
    if all.get(f).is_none_or(|p| p.0 != time) {
        let r = alpaca::pages::picture(f).map(|r| {
            let (w, h) = r.picture.unwrap_or_default();
            let pixels = r.data.chunks(4).map(|c| Color32::from_rgba_unmultiplied(c[1], c[2], c[3], c[0])).collect();
            ctx.load_texture(f.to_string_lossy(), egui::ColorImage::new([w as usize, h as usize], pixels), egui::TextureOptions::LINEAR)
        });
        all.insert(f.into(), (time, r));
    }
    all[f].1.clone()
}

impl eframe::App for Studio {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.hear();
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && self.project.as_ref().is_some_and(Project::changed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask = Some(After::Close);
        }
        // Back from another program, which may have changed something.
        let focused = ctx.input(|i| i.focused);
        if focused && !self.focused && self.outside.is_empty() && let Some(p) = &mut self.project { self.outside = p.look_outside() }
        self.focused = focused;
        self.find_files();
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) { self.save() }
        for f in ui.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>()) {
            if self.busy.is_none() { self.picked(if f.extension().is_some_and(|e| e == "toml") { Want::Open } else { Want::Unpack }, vec![f]) }
        }
        egui::Panel::bottom("status").show(ui, |ui| self.status(ui));
        if self.package.is_some() { egui::CentralPanel::default().show(ui, |ui| self.unpacking(ui)); self.questions(ui); return }
        if self.project.is_none() {
            egui::CentralPanel::default().show(ui, |ui| if self.new.is_some() { self.guide(ui) } else { self.start(ui) });
            self.questions(ui);
            return;
        }
        egui::Panel::top("top").show(ui, |ui| self.top(ui));
        egui::Panel::left("sections").resizable(false).exact_size(170.0).show(ui, |ui| {
            ui.add_space(6.0);
            for (s, name, about) in SECTIONS {
                let r = ui.add_sized([ui.available_width(), 30.0], egui::Button::selectable(self.section == s, name).right_text("")).on_hover_text(about);
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.section == s, name));
                if r.clicked() { self.section = s; if s == Section::Pages { self.show_page(self.page) } }
            }
        });
        if self.project.is_some() && self.section != Section::Text {
            let wide = (ui.available_width() * 0.52).min(712.0);
            egui::Panel::right("preview").default_size(wide).min_size(300.0).show(ui, |ui| self.preview(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| self.settings(ui));
        self.questions(ui);
    }
}

fn main() -> eframe::Result {
    let view = egui::ViewportBuilder::default().with_inner_size([1400.0, 800.0]).with_min_inner_size([900.0, 500.0]).with_drag_and_drop(true);
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    eframe::run_native(NAME, eframe::NativeOptions { viewport: view, ..Default::default() }, Box::new(move |cc| {
        let mut s = Studio::new(&cc.egui_ctx);
        if let Some(f) = given { s.picked(if f.extension().is_some_and(|e| e == "toml") { Want::Open } else { Want::Unpack }, vec![f]) }
        Ok(Box::new(s))
    }))
}

#[cfg(test)]
mod tests;
