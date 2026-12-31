#![windows_subsystem = "windows"]
//! The window for making installers. What it does with a package is in the builder's library, so another window can do the same.

mod about;
mod amiga;
mod tree;
mod forms;
mod system;
mod templates;
mod words;
mod project;
mod react;
mod unpacking;

use alpaca::os::{At, Show};
use alpaca::check::Finding;
use alpaca::new::Answers;
use alpaca::unpack::Package;
use eframe::egui::{self, Color32, RichText, TextureHandle, Ui, vec2};
use project::{Matches, Project};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, mpsc::{Receiver, Sender, channel}};
use std::time::{Duration, Instant};

// AmigaOS takes the first of these in the file, for the stack and for "version AlpacaStudio". The runtime in here has its own.
#[cfg(target_os = "amigaos")]
const TEXT: &str = concat!("\0$STACK: 1000000\0$VER: AlpacaStudio ", env!("STUDIO_VERSION"), env!("STUDIO_DATE"), "\0");
#[cfg(target_os = "amigaos")]
#[unsafe(link_section = ".text.alpaca_version")]
static VERSION: [u8; TEXT.len()] = *TEXT.as_bytes().first_chunk().unwrap();
const NAME: &str = concat!("Alpaca Studio ", env!("STUDIO_VERSION"));
/// How each title bar begins.
const TITLE: &str = concat!("Alpaca Studio v", env!("STUDIO_VERSION"));

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section { Program, Files, Pages, Licences, Look, Needs, Earlier, System, Workbench, Languages, Script, Build, Text }
impl Section { pub fn name(self) -> &'static str { SECTIONS.iter().find(|s| s.0 == self).unwrap().1 } }
const SECTIONS: [(Section, &str, &str); 13] = [
    (Section::Program, "Program", "The program's name and version, and where it is installed"),
    (Section::Files, "Files", "What is installed, and what the user can choose"),
    (Section::Pages, "Pages", "What the user sees: welcome, licence, questions and the last page"),
    (Section::Licences, "Licences", "Licences of other people's code in your program"),
    (Section::Look, "Pictures and icons", "The banner, and icons for the drawer and the programs"),
    (Section::Needs, "Requirements", "What the user's Amiga needs"),
    (Section::Earlier, "Updating", "Older installations, and files that belong to the user"),
    (Section::System, "System", "Assigns, startup lines, variables, text files and commands"),
    (Section::Workbench, "Workbench", "The context menu, AmiDock and web addresses"),
    (Section::Languages, "Languages", "Translations of the installer's texts and pages"),
    (Section::Script, "Script", "Advanced: for what the other settings can't do"),
    (Section::Build, "Check and build", "Look for missing files, and build the installer"),
    (Section::Text, "All settings", "Advanced: edit the settings file directly"),
];

/// What a chosen file or folder is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Want { Open, Unpack, UnpackTo, NewFolder, NewFiles, NewLicence, Set(String), /** The file that is downloaded, for its size and checksum */ Sum(String), Folder(usize), Files(usize), Trace }
/// What to do when the changes are saved or given up.
#[derive(Clone, Debug, PartialEq)]
pub enum After { Close, New, Template(PathBuf), Open(PathBuf) }

pub enum Done {
    Picked(Want, Vec<PathBuf>),
    Found(usize, Vec<(String, Matches)>),
    Checked(Result<Vec<Finding>, String>),
    /// The lines to show, and the installer that an Amiga can start.
    Built(Result<(Vec<String>, Option<PathBuf>), String>),
    Kept(Result<PathBuf, String>),
    Opened(Result<(Box<Package>, PathBuf), String>),
    Progress(u64, u64),
    Summed(String, Result<(String, i64), String>),
    Unpacked(Box<Package>, Result<(usize, PathBuf), String>),
}

pub struct Studio {
    ctx: egui::Context,
    pub project: Option<Project>,
    pub section: Section,
    pub step: usize,
    scroll: f32,
    /// How the user's identifiers begin, from the last time.
    pub mine: String,
    /// The installer's pages have the whole window.
    pub viewing: bool,
    /// Instead of them, everything that can happen.
    pub tree: bool,
    /// What happens on the page that is shown: the level, and which of its cases. On another level it is the first.
    pub case: (usize, usize),
    /// The chosen line of each list.
    pub at: HashMap<String, usize>,
    /// The page whose settings are shown.
    pub page: usize,
    pub new: Option<(Answers, Option<PathBuf>, bool)>,
    pub package: Option<unpacking::Unpacking>,
    pub said: Option<(bool, String)>,
    pub ask: Option<After>,
    /// The About window is open, with this licence.
    pub about: Option<usize>,
    /// The window that lists the templates.
    pub templates: Option<templates::Templates>,
    pub saving: Option<templates::Save>,
    pub history: Vec<PathBuf>,
    pub outside: Vec<PathBuf>,
    pub checked: Option<Result<Vec<Finding>, String>>,
    pub built: Option<Result<(Vec<String>, Option<PathBuf>), String>>,
    pub busy: Option<&'static str>,
    pub progress: (u64, u64),
    stop: Arc<AtomicBool>,
    look: Arc<AtomicUsize>,
    asked: Vec<String>,
    searching: bool,
    changed: Instant,
    /// What the window showed before this picture of it.
    was: project::Place,
    focused: bool,
    closing: bool,
    pictures: HashMap<PathBuf, (Option<std::time::SystemTime>, Result<TextureHandle, String>)>,
    send: Sender<Done>,
    receive: Receiver<Done>,
}

impl Studio {
    pub fn new(ctx: &egui::Context) -> Studio {
        react::style(ctx);
        // The same at any time, also while a requester is open: a file T:fail1 for this program, T:fail2 for a thread.
        if option_env!("STUDIO_FAILS").is_some() {
            let c = ctx.clone();
            std::thread::spawn(move || loop {
                std::thread::park_timeout(std::time::Duration::from_secs(1));
                if std::path::Path::new("T:fail2").exists() { panic!("on purpose, in a thread") }
                if std::path::Path::new("T:fail1").exists() { c.request_repaint() }
            });
        }
        let (send, receive) = channel();
        Studio {
            ctx: ctx.clone(), project: None, section: Section::Program, step: 0, scroll: 0.0, mine: remembered().unwrap_or("org.example".into()), viewing: false, tree: false, case: (0, 0), at: HashMap::new(), page: 0, new: None, package: None, said: None, about: None, templates: None, saving: None, history: templates::history(&own_text()), ask: None, outside: Vec::new(), checked: None, built: None, busy: None,
            progress: (0, 0), stop: Default::default(), look: Default::default(), asked: Vec::new(), searching: false, changed: Instant::now(), was: project::Place { section: Section::Program, viewing: false, tree: false, page: 0, step: 0, case: (0, 0), at: HashMap::new() }, focused: true, closing: false, pictures: HashMap::new(), send, receive,
        }
    }

    /* ---- work that takes time ---- */

    fn job(&self, work: impl FnOnce(&Sender<Done>) -> Done + Send + 'static) {
        self.beside(move |send| {
            // On an Amiga with one core everything else would wait for it.
            #[cfg(target_os = "amigaos")] eframe::background();
            // For a test of what happens then: amiga/build.sh with STUDIO_FAILS=1.
            if option_env!("STUDIO_FAILS").is_some() { panic!("100% on purpose, in a thread") }
            work(send)
        });
    }
    fn beside(&self, work: impl FnOnce(&Sender<Done>) -> Done + Send + 'static) {
        let (send, ctx) = (self.send.clone(), self.ctx.clone());
        std::thread::spawn(move || { let d = work(&send); let _ = send.send(d); ctx.request_repaint(); });
    }
    /// Lets the user choose a file or a folder. The window goes on meanwhile.
    pub fn pick(&mut self, want: Want) {
        if self.busy.is_some() { return }
        // Without a package, the drawer in which Studio's own one is: with nothing given, AmigaOS shows an empty requester.
        let from = self.project.as_ref().map(|p| p.root.clone()).or_else(|| templates::program_folder().filter(|_| cfg!(target_os = "amigaos"))?.parent().map(Path::to_path_buf));
        self.busy = Some("Waiting for your choice");
        self.beside(move |_| {
            let mut d = rfd::FileDialog::new();
            if matches!(want, Want::Open) && let Some(f) = templates::program_folder() { d = d.set_directory(f) }
            if let Some(f) = from.filter(|_| !matches!(want, Want::Open) && (cfg!(target_os = "amigaos") || !matches!(want, Want::Unpack | Want::UnpackTo))) { d = d.set_directory(f) }
            let one = |p: Option<PathBuf>| p.into_iter().collect();
            let l = match &want {
                Want::Open => one(d.set_title("Open a package").add_filter("Alpaca settings", &["toml"]).pick_file()),
                Want::Unpack => one(d.set_title("Choose an installer made with Alpaca, or an .lha archive that contains one").pick_file()),
                Want::UnpackTo => one(d.set_title("Where should the files go?").pick_folder()),
                Want::NewFolder => one(d.set_title("Choose a drawer for the new package").pick_folder()),
                Want::NewFiles => one(d.set_title("Choose the drawer with your program's files").pick_folder()),
                Want::Folder(_) => d.set_title("Batch: choose one or more drawers. Everything in them is added").pick_folders().unwrap_or_default(),
                Want::Files(_) => d.set_title("Choose files").pick_files().unwrap_or_default(),
                Want::Set(p) if p.ends_with("picture") || p.ends_with("selected") => one(d.set_title("Choose a picture").add_filter("PNG or finished icon", &["png", "info"]).pick_file()),
                Want::Set(p) if p.starts_with("look.") => one(d.set_title("Choose a picture").add_filter("PNG", &["png"]).pick_file()),
                Want::Sum(_) => one(d.set_title("Choose the file that you downloaded, unchanged").pick_file()),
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
            Want::Unpack => { self.busy = Some("Opening the installer"); self.job(move |_| Done::Opened(Package::open(&first).map(|p| (Box::new(p), first)))) }
            Want::UnpackTo => self.unpack_to(first),
            Want::NewFolder => if let Some(n) = &mut self.new { n.1 = Some(first) },
            Want::NewFiles => if let Some(n) = &mut self.new { if n.0.name.is_empty() { n.0.name = first.file_name().unwrap_or_default().show().into() } n.0.files = Some(first) },
            Want::NewLicence => if let Some(n) = &mut self.new { n.0.licence = Some(first) },
            Want::Set(path) => if let Some(p) = &mut self.project { let w = way(p, &first); p.set(&path, Some(w.as_str().into())) },
            Want::Folder(c) | Want::Files(c) => if let Some(p) = &mut self.project {
                let of = format!("component.{c}.files");
                let n = crate::forms::count(p, &of);
                for f in &l { let w = way(p, f) + if matches!(want, Want::Folder(_)) { "/**" } else { "" }; p.add(&of, &[("from", w.as_str().into())]) }
                // The first new line is chosen, to say where it goes.
                self.at.insert(of, n);
            },
            Want::Trace => self.check(Some(first)),
            Want::Sum(of) => {
                self.busy = Some("Reading the file");
                self.job(move |_| Done::Summed(of, std::fs::read(&first).map(|d| (alpaca::format::sha256(&d), d.len() as i64)).map_err(|e| format!("{}: {e}", first.show()))));
            }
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
        self.busy = Some("Building the installer");
        self.built = None;
        let file = p.toml.path.clone();
        self.stop.store(false, Relaxed);
        let stop = self.stop.clone();
        self.job(move |_| { alpaca::os::listen(Some(stop)); Done::Built(alpaca::write(&file, alpaca::RUNTIME, None).map(|(mut sum, l)| {
            let note = sum.note.take().map(|n| format!("Note: {n}"));
            let installer = l.iter().map(|(f, _)| f).find(|f| !f.extension().is_some_and(|e| e.eq_ignore_ascii_case("lha"))).cloned();
            (std::iter::once(format!("{} file{}, {}", sum.files, if sum.files == 1 { "" } else { "s" }, size(sum.unpacked))).chain(l.into_iter().map(|(f, n)| format!("{} ({})", f.show(), size(n as u64)))).chain(note).collect(), installer)
        })) });
    }
    fn unpack_to(&mut self, folder: PathBuf) {
        let Some(u) = &mut self.package else { return };
        let chosen = u.chosen();
        let Some(mut p) = u.package.take() else { return };
        // All of it goes into a new folder of its own.
        let to = if chosen.as_ref().is_some_and(|c| c.len() == 1) { folder } else {
            let name: String = p.drawer.chars().map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
            (1..).map(|n| folder.at(if n == 1 { format!("{name} files") } else { format!("{name} files {n}") })).find(|f| !f.exists()).unwrap()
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
                Done::Built(Err(e)) if e == "stopped" => self.said = Some((false, "Stopped. No installer was built.".into())),
                Done::Built(r) => self.built = Some(r),
                Done::Summed(of, Ok((sum, size))) => if let Some(p) = &mut self.project && p.doc.as_ref().is_some_and(|d| d.has(&of)) { p.set_many(&[(&format!("{of}.sha256"), sum.as_str().into()), (&format!("{of}.size"), alpaca::edit::Val::Number(size))]) }
                Done::Summed(_, Err(e)) => self.said = Some((true, e)),
                Done::Opened(Ok((p, f))) => { self.said = None; self.package = Some(unpacking::Unpacking::new(p)); self.note(&f) }
                Done::Kept(r) => self.said = Some(match r { Ok(f) => (false, format!("The template is in {}", f.parent().unwrap_or(&f).show())), Err(e) => (true, e) }),
                Done::Opened(Err(e)) => self.said = Some((true, e)),
                Done::Progress(a, b) => self.progress = (a, b),
                Done::Unpacked(p, r) => {
                    if let Some(u) = &mut self.package { u.package = Some(p) }
                    self.said = match r { Ok((n, to)) => Some((false, format!("{n} files are in {}", to.show()))), Err(e) if e == "stopped" => Some((false, "Stopped. Nothing was left behind.".into())), Err(e) => Some((true, e)) };
                }
            }
        }
    }

    /* ---- opening and closing ---- */

    pub fn open(&mut self, file: &Path) {
        let r = Project::open(file);
        if r.is_ok() { self.note(file) }
        match r {
            Ok(p) => { self.project = Some(p); self.new = None; self.package = None; self.said = None; self.checked = None; self.built = None; self.step = 0; self.page = 0; self.scroll = 0.0; self.section = Section::Program; self.viewing = false; self.at.clear(); self.pictures.clear(); self.asked.clear(); self.forget_search() }
            Err(e) => self.said = Some((true, e)),
        }
    }
    /// Does this, but asks first if there are changes that aren't saved.
    pub fn leave(&mut self, to: After) {
        if self.project.as_ref().is_some_and(Project::changed) { self.ask = Some(to); return }
        match to {
            After::Close => { self.closing = true; self.ctx.send_viewport_cmd(egui::ViewportCommand::Close) }
            After::New => { self.project = None; self.viewing = false; self.said = None; self.new = Some((Answers { version: "1.0".into(), lha: true, instructions: true, ..Default::default() }, None, false)) }
            After::Template(t) => { self.package = None; self.leave(After::New); if let Some(n) = &mut self.new { n.0.own = Some(t) } }
            After::Open(f) => self.open(&f),
        }
    }
    /// Puts a file at the top of the history. Another window of Studio may have added something.
    fn note(&mut self, f: &Path) {
        let f = std::path::absolute(f).unwrap_or(f.into());
        let now = own_text();
        self.history = templates::newest(if now.is_empty() { std::mem::take(&mut self.history) } else { templates::history(&now) }, &f);
        self.keep_history();
    }
    fn keep_history(&self) { keep("history", alpaca::edit::Val::List(self.history.iter().map(|f| f.show()).collect())) }
    fn from_history(&mut self, f: PathBuf) {
        if !f.is_file() {
            self.said = Some((true, format!("{} no longer exists, so it was removed from the history", f.show())));
            self.history.retain(|x| *x != f);
            return self.keep_history();
        }
        if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("toml")) { self.leave(After::Open(f)) } else { self.picked(Want::Unpack, vec![f]) }
    }
    fn save_template(&mut self) {
        let Some(p) = &self.project else { return };
        if let Some(e) = &p.error { self.said = Some((true, format!("Please correct this first. A template can't have mistakes: {e}"))); return }
        let name = p.doc.as_ref().and_then(|d| d.text("package.name")).unwrap_or_default();
        match templates::Save::new(&name) { Ok(s) => self.saving = Some(s), Err(e) => self.said = Some((true, e)) }
    }
    fn open_templates(&mut self) { match templates::Templates::open() { Ok(t) => self.templates = Some(t), Err(e) => self.said = Some((true, e)) } }
    pub fn save(&mut self) {
        let Some(p) = &mut self.project else { return };
        let saved = p.save(false);
        self.outside = p.look_outside();
        let file = p.toml.path.clone();
        match saved { Ok(()) => { self.said = None; self.note(&file) } Err(e) => self.said = Some((true, e)) }
        let Some(p) = &self.project else { return };
        // Somebody else's package doesn't change what is known already.
        let id = p.doc.as_ref().and_then(|d| d.text("package.id")).unwrap_or_default();
        if self.mine == "org.example" { self.remember(&id) }
    }
    /// The beginning of this identifier is offered for the next program.
    fn remember(&mut self, id: &str) {
        let Some((mine, _)) = id.rsplit_once('.').filter(|m| m.0.contains('.') && m.0 != "org.example" && m.0 != self.mine) else { return };
        self.mine = mine.into();
        keep("identifier", mine.into());
    }
    fn questions(&mut self, ui: &mut Ui) {
        if let Some(to) = self.ask.clone() {
            match react::requester(ui.ctx(), "Alpaca Studio", "You have unsaved changes.\n\nDo you want to save them?", &["_Save", "_Don't save", "_Cancel"]) {
                Some(0) => { self.ask = None; self.save(); if !self.project.as_ref().is_some_and(Project::changed) { self.leave(to) } }
                Some(1) => { self.ask = None; self.project = None; self.leave(to) }
                Some(_) => self.ask = None,
                None => {}
            }
        } else if !self.outside.is_empty() {
            let l: Vec<String> = self.outside.iter().map(|f| f.show()).collect();
            let text = format!("These files were changed here and also by another program:\n\n{}\n\nIf you load them again, Undo brings your changes back.", l.join("\n"));
            let Some(n) = react::requester(ui.ctx(), "Alpaca Studio", &text, &["_Load them again", "_Keep my changes"]) else { return };
            self.outside.clear();
            let Some(p) = &mut self.project else { return };
            if let Err(e) = if n == 0 { p.take_theirs() } else { p.save(true) } { self.said = Some((true, e)) }
        } else if let Some(at) = &mut self.about && !about::show(ui.ctx(), at) { self.about = None }
        else if self.about.is_none() && let Some(t) = &mut self.templates && let Some(chosen) = t.show(ui.ctx()) {
            self.templates = None;
            if let Some(f) = chosen { self.leave(After::Template(f)) }
        }
        else if self.about.is_none() && self.templates.is_none() && let Some(t) = &mut self.saving && let Some(chosen) = t.show(ui.ctx()) {
            let (name, folder) = (t.name.clone(), t.folder.clone());
            self.saving = None;
            if let (Some(replace), Some(p)) = (chosen, &self.project) {
                let (toml, files) = (p.toml.path.clone(), p.files());
                self.busy = Some("Copying the package");
                self.job(move |_| Done::Kept(alpaca::new::keep(&toml, files, &folder, &name, replace)));
            }
        }
    }

    /* ---- the window ---- */

    /// The part in the middle of the window that has this size.
    fn centre(ui: &Ui, w: f32, h: f32) -> egui::Rect { let r = ui.max_rect(); egui::Rect::from_center_size(r.center(), vec2(w.min(r.width()), h.min(r.height()))) }
    fn start(&mut self, ui: &mut Ui) {
        react::at(ui, Self::centre(ui, 440.0, 340.0), "start", |ui| {
            ui.vertical_centered(|ui| { ui.add(egui::Image::new(&about::picture(ui.ctx(), 96)).alt_text("The icon of Alpaca Studio").fit_to_exact_size(vec2(96.0, 96.0))); ui.label(RichText::new("Alpaca Studio").size(22.0)); ui.label("Create installers for AmigaOS 4 software"); });
            ui.add_space(10.0);
            for (t, about, want) in [("_New installer...", "Create an installer for your program, step by step", 0), ("_Open a package...", "Continue with a package that you saved", 1), ("_Unpack an installer...", "Extract the files from a finished installer", 2)] {
                react::title(ui, about);
                if react::press(ui, vec2(ui.available_width(), react::HIGH), t, "", self.busy.is_none()).clicked() { match want { 0 => self.leave(After::New), 1 => self.pick(Want::Open), _ => self.pick(Want::Unpack) } }
            }
            ui.add_space(8.0);
            ui.label(RichText::new("You can also drop an alpaca.toml or an installer onto this window.").weak());
        });
    }
    fn guide(&mut self, ui: &mut Ui) {
        let Some((a, folder, own_id)) = &mut self.new else { return };
        let mut pick = None;
        let chosen = |p: &Option<PathBuf>| p.as_ref().map_or(String::new(), |p| p.show());
        let r = Self::centre(ui, 640.0, 425.0);
        let done = react::at(ui, r, "guide", |ui| {
            // The path can't be typed: the button beside it asks for the folder.
            let mut folder_row = |ui: &mut Ui, name: &str, help: &str, now: &Option<PathBuf>, hint: &str, want: Want| forms::row(ui, name, help, |ui, l| {
                let mut t = chosen(now);
                let w = ui.available_width() - 30.0;
                ui.add_enabled_ui(true, |ui| react::edit(ui, egui::TextEdit::singleline(&mut t).interactive(false).hint_text(RichText::new(hint).color(react::OFF)).desired_width(w)).labelled_by(l));
                if react::press(ui, vec2(26.0, react::HIGH), "drawer", &format!("Choose {name}"), true).clicked() { pick = Some(want) }
            });
            let low = r.bottom() - react::HIGH - 7.0;
            react::at(ui, egui::Rect::from_min_max(r.min, egui::pos2(r.right(), low - 3.0)), "answers", |ui| react::scroll(ui, "answers", false, false, |ui| {
            react::title(ui, "New installer");
            forms::row(ui, "Kind", "The kind of software decides what the package starts with. You can change everything later", |ui, _| {
                let l = &alpaca::new::TEMPLATES;
                let own = a.own.as_ref().map(|f| format!("Template: {}", if f.ends_with("alpaca.toml") { f.parent().and_then(Path::file_name) } else { f.file_stem() }.unwrap_or_default().show()));
                let now = own.as_deref().unwrap_or(l.iter().find(|t| t.name == a.template).unwrap_or(&l[0]).title);
                let w = ui.available_width();
                if let Some(i) = react::chooser(ui, "Kind", now, &l.iter().map(|t| t.title).collect::<Vec<_>>(), w) { a.template = l[i].name.into(); a.own = None }
            });
            folder_row(ui, "Program files", "The drawer with everything that is to be installed. Your files stay where they are.", &a.files, "empty: an example file is used", Want::NewFiles);
            forms::row(ui, "Name", "The name that the user sees", |ui, l| { let w = ui.available_width(); forms::field(ui, &mut a.name, "My Program", w, l); });
            forms::row(ui, "Version", "major.minor, for example 1.0", |ui, l| { forms::field(ui, &mut a.version, "1.0", 110.0, l); });
            if !*own_id { a.id = format!("{}.{}", self.mine, a.name.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()) }
            forms::row(ui, "Identifier", "Updates and uninstalling use it, so never change it after the first release. Write your web address backwards, and then the program's name: com.github.yourname.yourprogram", |ui, l| { let w = ui.available_width(); if forms::field(ui, &mut a.id, "", w, l).changed() { *own_id = true } });
            forms::example_id(ui, &a.id);
            forms::row(ui, "Licence", "What people may do with your program", |ui, _| {
                let known = alpaca::known::all();
                let mut names = vec!["My own text".to_string()];
                names.extend(known.iter().map(|k| k.title()));
                let id = a.known.trim_end_matches("-or-later").trim_end_matches("-only").to_string();
                let now = known.iter().position(|k| k.id == id).map_or(0, |i| i + 1);
                let w = ui.available_width();
                if let Some(i) = react::chooser(ui, "Licence", &names[now], &names.iter().map(String::as_str).collect::<Vec<_>>(), w) { a.known = if i == 0 { String::new() } else { known[i - 1].id.clone() }; a.licence = None }
            });
            if a.known.is_empty() { folder_row(ui, "Its file", "The user has to agree to it", &a.licence, "empty: a text for you to fill in", Want::NewLicence) }
            else if let Some(k) = alpaca::known::all().iter().find(|k| a.known.starts_with(&k.id)) {
                if k.asks_later() { forms::row(ui, "Versions", "Whether people may also use later versions of this licence", |ui, _| { let w = ui.available_width(); if let Some(v) = forms::versions(ui, &a.known, w) { a.known = v } }); }
                if k.asks_copyright() { forms::row(ui, "Copyright", "The year and who has the rights", |ui, l| { let w = ui.available_width(); forms::field(ui, &mut a.copyright, "2026 Your Name", w, l); }); }
                if k.asks_source() { forms::row(ui, "Source code", "This licence gives users a right to the source code. Say where they can get it", |ui, l| { let w = ui.available_width(); forms::field(ui, &mut a.source, "https://...", w, l); }); }
            }
            forms::row(ui, "", "", |ui, _| { react::check(ui, &mut a.lha, "Also create an .lha archive, for example for OS4Depot", ""); });
            forms::row(ui, "", "", |ui, _| { react::check(ui, &mut a.instructions, "Add manual installation instructions", ""); });
            react::title(ui, "Package");
            folder_row(ui, "Save it in", "A new drawer for the settings and the texts of the pages", folder, "a new or empty drawer", Want::NewFolder);
            }));
            react::groove(ui.painter(), r.left(), r.right(), low);
            react::at(ui, egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - react::HIGH), r.max), "end", |ui| react::spread(ui, &["C_reate", "_Cancel"]))
        });
        if done == Some(0) {
            let why = if a.name.trim().is_empty() { Some("Please enter a name for the program") } else if folder.is_none() { Some("Please choose a drawer to save the package in") } else { None };
            if let Some(w) = why { self.said = Some((true, w.into())) } else if let Some(w) = unanswered(a) { self.said = Some((true, w)) } else if let Some(f) = folder.clone() {
                match alpaca::new::make(&f, a) { Ok(t) => { let id = a.id.clone(); self.remember(&id); self.open(&t); return } Err(e) => self.said = Some((true, e)) }
            }
        }
        if done == Some(1) { self.new = None; self.said = None }
        if let Some(w) = pick { self.pick(w) }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        use react::Glyph as G;
        let free = self.busy.is_none();
        let p = self.project.as_ref().filter(|_| self.package.is_none() && self.new.is_none());
        let (open, changed, undo, redo) = (p.is_some(), p.is_some_and(Project::changed), p.is_some_and(Project::can_undo), p.is_some_and(Project::can_redo));
        let made = |place: Option<&project::Place>| place.map_or(String::new(), |x| if x.viewing && x.tree { ", in the decision tree".into() } else { format!(", in the section \"{}\"", x.section.name()) });
        let (back, again) = (p.map(|p| made(p.undo_place())).unwrap_or_default(), p.map(|p| made(p.redo_place())).unwrap_or_default());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = -1.0;
            if react::tool(ui, G::New, "New", "Create a new package", free) { self.package = None; self.leave(After::New) }
            if react::tool(ui, G::Open, "Open", "Open a package (its file alpaca.toml)", free) { self.pick(Want::Open) }
            if react::tool(ui, G::Save, "Save", "Ctrl S", changed) { self.save() }
            ui.add_space(10.0);
            if react::tool(ui, G::Undo, "Undo", &format!("Undo the last change{back} (Ctrl Z)"), undo) { self.back(false) }
            if react::tool(ui, G::Redo, "Redo", &format!("Repeat the change that was undone{again} (Ctrl Y)"), redo) { self.back(true) }
            ui.add_space(10.0);
            if react::tool(ui, G::Check, "Check", "Look for libraries and other files that your programs need", open && free) { self.viewing = false; self.section = Section::Build; self.check(None) }
            if react::tool(ui, G::Build, "Build", "Build the installer", open && free) { self.viewing = false; self.section = Section::Build; self.build() }
            if react::hold(ui, G::Preview, "Preview", "Go through the installer's pages as the user will see them (F5)", open, Some(self.viewing && !self.tree)) { self.look_at(false) }
            if react::hold(ui, G::Tree, "Tree", "Show everything that can happen in the installer as a decision tree. Press it again to go back (F6)", open, Some(self.viewing && self.tree)) { self.look_at(true) }
            ui.add_space(10.0);
            if react::tool(ui, G::Unpack, "Unpack", "Extract the files from a finished installer", free) { self.pick(Want::Unpack) }
        });
    }
    /// The same as the toolbar and more, in menus.
    fn menus(&mut self, ui: &mut Ui) {
        let free = self.busy.is_none();
        let p = self.project.as_ref().filter(|_| self.package.is_none() && self.new.is_none());
        let (open, changed, undo, redo) = (p.is_some(), p.is_some_and(Project::changed), p.is_some_and(Project::can_undo), p.is_some_and(Project::can_redo));
        let sections: Vec<(&str, &str, bool)> = SECTIONS.iter().map(|s| (s.1, "", open)).collect();
        let last: Vec<String> = self.history.iter().enumerate().map(|(i, f)| templates::line(i, f)).collect();
        let chosen = react::menus(ui, &[
            ("Project", vec![("New...", "Ctrl N", free), ("Open...", "Ctrl O", free), ("Open template...", "", free), ("Save", "Ctrl S", changed), ("Save as template...", "", open && free), ("", "", false), ("Unpack an installer...", "", free), ("", "", false), ("History", "", free && !last.is_empty()), ("", "", false), ("About...", "", true), ("Quit", "", true)]),
            ("Edit", vec![("Undo", "Ctrl Z", undo), ("Redo", "Ctrl Y", redo)]),
            ("Settings", sections),
            ("Installer", vec![("Preview", "F5", open), ("Decision tree", "F6", open), ("", "", false), ("Look for missing files", "", open && free), ("Compare a test run...", "", open && free), ("Build the installer", "", open && free)]),
        ], ("History", &last));
        // Behind a question nothing listens.
        let quiet = self.ask.is_none() && self.outside.is_empty() && self.about.is_none() && self.templates.is_none() && self.saving.is_none();
        let key = |ui: &Ui, m, k| quiet && ui.input_mut(|i| i.consume_key(m, k));
        use egui::{Key as K, Modifiers as M};
        // Before a text field sees them: it would only know about itself. With Shift first, because Ctrl Z would take that too.
        let again = open && (key(ui, M::COMMAND | M::SHIFT, K::Z) || key(ui, M::COMMAND, K::Y));
        let back = open && key(ui, M::COMMAND, K::Z);
        let chosen = chosen.or(if again { Some("Redo") } else if back { Some("Undo") } else if key(ui, M::NONE, K::F5) && open { Some("Preview") } else if key(ui, M::NONE, K::F6) && open { Some("Decision tree") } else if key(ui, M::COMMAND, K::N) && free { Some("New...") } else if key(ui, M::COMMAND, K::O) && free { Some("Open...") } else if key(ui, M::COMMAND, K::S) && changed { Some("Save") } else { None });
        match chosen {
            Some("New...") => { self.package = None; self.leave(After::New) }
            Some("Open...") => self.pick(Want::Open),
            Some("Open template...") => self.open_templates(),
            Some("Save") => self.save(),
            Some("Save as template...") => self.save_template(),
            Some("Unpack an installer...") => self.pick(Want::Unpack),
            Some("About...") => { if option_env!("STUDIO_FAILS").is_some() { panic!("on purpose") } self.about = Some(0) }
            Some("Quit") => self.leave(After::Close),
            Some("Undo") => self.back(false),
            Some("Redo") => self.back(true),
            Some("Preview") => self.look_at(false),
            Some("Decision tree") => self.look_at(true),
            Some("Look for missing files") => { self.viewing = false; self.section = Section::Build; self.check(None) }
            Some("Compare a test run...") => { self.viewing = false; self.section = Section::Build; self.pick(Want::Trace) }
            Some("Build the installer") => { self.viewing = false; self.section = Section::Build; self.build() }
            Some(t) if let Some(i) = last.iter().position(|l| l == t) => { let f = self.history[i].clone(); self.from_history(f) }
            Some(t) => if let Some(s) = SECTIONS.iter().find(|s| s.1 == t) { self.viewing = false; self.section = s.0; if s.0 == Section::Pages { self.show_page(self.page) } },
            None => {}
        }
    }
    fn place(&self) -> project::Place { project::Place { section: self.section, viewing: self.viewing, tree: self.tree, page: self.page, step: self.step, case: self.case, at: self.at.clone() } }
    /// Undo or redo, and show where that was.
    fn back(&mut self, again: bool) {
        let Some(p) = &mut self.project else { return };
        let to = if again { p.redo_place() } else { p.undo_place() }.cloned();
        if again { p.redo() } else { p.undo() }
        // In the text of all settings everything can be seen.
        let Some(x) = to.filter(|_| self.viewing || self.section != Section::Text) else { return };
        project::Place { section: self.section, viewing: self.viewing, tree: self.tree, page: self.page, step: self.step, case: self.case, at: self.at } = x;
        self.scroll = 0.0;
    }
    /// Opens the pages or the tree in the whole window, or closes what is open.
    fn look_at(&mut self, tree: bool) { if self.viewing && self.tree == tree { self.viewing = false } else { self.viewing = true; self.tree = tree } }
    /// The installer's pages in the whole window: the list of them at the left, and the page as large as it is on an Amiga, or larger.
    fn view(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let Some(p) = &self.project else { return };
        let steps: Vec<String> = p.preview.steps.iter().map(|s| s.title.clone()).collect();
        let left = r.left() + 158.0;
        react::at(ui, egui::Rect::from_min_max(r.min, egui::pos2(left, r.bottom())), "view pages", |ui| {
            react::title(ui, "Pages");
            let h = ui.available_height() - react::HIGH - 6.0;
            if let Some(i) = react::list(ui, "view", h, &[("", 1.0)], steps.len(), &|i| react::Row { cells: vec![steps[i].clone()], name: format!("Show {}", steps[i]), ..Default::default() }, Some(self.step)) { self.step = i; self.scroll = 0.0; self.case = (i, 0) }
            if react::press(ui, vec2(ui.available_width(), react::HIGH), "Close _preview", "", true).clicked() { self.viewing = false }
        });
        react::at(ui, egui::Rect::from_min_max(egui::pos2(left + 5.0, r.top()), r.max), "view", |ui| self.preview(ui));
    }
    fn status(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            if let Some(b) = self.busy {
                ui.label(format!("{b}..."));
                if b == "Unpacking" { react::gauge(ui, self.progress.0 as f32 / self.progress.1.max(1) as f32, 240.0); }
                if matches!(b, "Unpacking" | "Building the installer") {
                    if react::button(ui, "_Stop", true).clicked() { self.stop.store(true, Relaxed) }
                }
                ui.ctx().request_repaint_after(Duration::from_millis(100));
                return;
            }
            let none = self.project.as_ref().and_then(Project::missing);
            let (wrong, t) = if let Some((w, t)) = &self.said { (*w, t.clone()) } else if let Some(p) = self.project.as_ref().filter(|_| self.package.is_none()) {
                match p.error.as_ref().or(p.preview.problems.first()).or(none.as_ref()) { Some(e) => (true, e.clone()), None => (false, if p.changed() { "Not saved yet" } else { "The settings are complete" }.into()) }
            } else { (false, NAME.into()) };
            let l = ui.add(egui::Label::new(RichText::new(t.replace('\n', " ")).color(if wrong { react::WRONG } else { react::TEXT })).truncate().sense(egui::Sense::click()));
            if l.on_hover_text(t).clicked() { self.said = None }
        });
    }
    fn preview(&mut self, ui: &mut Ui) {
        let Some(p) = &mut self.project else { return };
        react::title(ui, "Preview");
        let count = p.preview.levels.len();
        self.step = self.step.min(count.saturating_sub(1));
        let level = p.preview.levels.get(self.step).cloned();
        let now = if self.case.0 == self.step { self.case.1 } else { 0 };
        let now = now.min(level.as_ref().map_or(0, |l| l.cases.len() - 1));
        ui.horizontal(|ui| {
            let codes: Vec<String> = p.settings.iter().flat_map(|s| s.languages.iter().map(|l| l.code.clone())).collect();
            let amigas = p.settings.as_ref().is_some_and(|s| s.knows_amigas());
            let w = if codes.is_empty() { 0.0 } else { 140.0 };
            let w2 = if amigas { 148.0 } else { 0.0 };
            let middle = ui.available_rect_before_wrap().center().x;
            let (r, a) = ui.allocate_exact_size(vec2(ui.available_width() - w - w2 - 8.0, react::HIGH), egui::Sense::hover());
            if let Some(l) = &level {
                let t = if l.cases.len() > 1 { format!("{}: {}", l.title, l.cases[now].name) } else { l.title.clone() };
                a.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("This page is {t}")));
                // In the middle of the preview, unless the language is in the way.
                let g = ui.painter().layout_no_wrap(t, egui::FontId::proportional(15.0), react::TEXT);
                let left = (middle - g.size().x / 2.0).min(r.right() - g.size().x).max(r.left());
                ui.painter().with_clip_rect(r).galley(egui::pos2(left, r.center().y - g.size().y / 2.0), g, react::TEXT);
            }
            a.on_hover_text("Close to how it looks on an Amiga with the standard fonts");
            if amigas {
                let all = alpaca::settings::EXAMPLES;
                if let Some(i) = react::chooser(ui, "Amiga of the preview", all[p.amiga].0, &all.iter().map(|a| a.0).collect::<Vec<_>>(), 140.0) { p.amiga = i; p.draw() }
            }
            if !codes.is_empty() {
                let name = |c: &str| if c.is_empty() { "English".to_string() } else { alpaca::language::title(c) };
                let all: Vec<String> = std::iter::once(String::new()).chain(codes).collect();
                let names: Vec<String> = all.iter().map(|c| name(c)).collect();
                if let Some(i) = react::chooser(ui, "Language of the preview", &name(&p.code), &names.iter().map(String::as_str).collect::<Vec<_>>(), w) { p.code = all[i].clone(); p.draw() }
            }
        });
        let Some(level) = level else { return };
        // Always the same height, so that the picture stays where it is.
        let all = ui.available_rect_before_wrap();
        let words = p.preview.levels.iter().flat_map(|l| &l.cases).map(|c| ui.painter().layout(c.about.clone(), egui::TextStyle::Body.resolve(ui.style()), react::TEXT, all.width()).size().y).fold(0.0, f32::max) + 6.0;
        react::at(ui, egui::Rect::from_min_size(all.min, vec2(all.width(), words)), "about", |ui| {
            ui.vertical_centered(|ui| ui.add(egui::Label::new(RichText::new(&level.cases[now].about).weak()).wrap()));
            #[cfg(test)] assert!(ui.min_rect().height() <= words, "too long: {}", level.cases[now].about);
        });
        let (ctx, pictures) = (self.ctx.clone(), &mut self.pictures);
        let mut textures = |f: &Path| picture(&ctx, pictures, f);
        let was = self.step;
        let place = egui::Rect::from_min_max(egui::pos2(all.left(), all.top() + words), egui::pos2(all.right(), all.bottom() - react::HIGH - 8.0));
        let drawn = react::at(ui, place, "installer", |ui| { amiga::show(ui, &p.preview, &mut self.step, now, &mut self.scroll, &mut textures); ui.min_rect() });
        let half = drawn.right() - all.center().x;
        let row_width = (2.0 * half).max(all.width().min(330.0));
        // Level 1 is at the top, as in the tree. At one level there is everything that can happen there.
        let n = level.cases.len();
        let row = egui::Rect::from_min_size(egui::pos2(all.center().x - row_width / 2.0, drawn.bottom() + 6.0), vec2(row_width, react::HIGH));
        let mut go = None;
        react::at(ui, row, "arrows", |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(((row.width() - 4.0 * 40.0) / 2.0).max(0.0));
            for (label, name, to) in [("<", "Case before", (now > 0).then(|| (self.step, now - 1))), ("^", "Level above", (was > 0).then(|| (was - 1, 0))), ("v", "Level below", (was + 1 < count).then(|| (was + 1, 0))), (">", "Next case", (now + 1 < n).then(|| (self.step, now + 1)))] {
                if react::press(ui, vec2(36.0, react::HIGH), label, name, to.is_some()).clicked() { go = to }
            }
        }));
        let place = ui.painter();
        let font = egui::FontId::proportional(react::SIZE);
        let left = place.text(row.left_center(), egui::Align2::LEFT_CENTER, format!("Level {} of {count}", was + 1), font.clone(), react::TEXT);
        let right = place.text(row.right_center(), egui::Align2::RIGHT_CENTER, format!("Case {} of {n}", now + 1), font, react::TEXT);
        let _ = (left, right);
        #[cfg(test)] assert!(left.right() < row.center().x - 80.0 && right.left() > row.center().x + 80.0, "the arrows have no room: {}", row.width());
        if let Some((s, c)) = go { self.step = s; self.case = (s, c); self.scroll = 0.0 } else if self.step != was { self.case = (self.step, 0) }
        // The settings follow the page that is shown.
        if was != self.step && self.section == Section::Pages && let Some(n) = p.preview.steps.get(self.step).and_then(|s| s.page) { self.page = n }
    }
    /// Shows the page with this number in the preview.
    pub fn show_page(&mut self, n: usize) { if let Some(i) = self.project.as_ref().and_then(|p| p.preview.steps.iter().position(|s| s.page == Some(n))) && i != self.step { self.step = i; self.scroll = 0.0 } }
}

/// What Alpaca Studio itself remembers.
fn own_file() -> Option<PathBuf> {
    if cfg!(test) { return std::thread::current().name().map(|n| std::env::temp_dir().join("alpaca-studio-tests").join(n.replace(':', "-")).join("studio.toml")) }
    if cfg!(target_os = "amigaos") { return Some(PathBuf::from("ENVARC:AlpacaStudio").join("studio.toml")) }
    let dir = if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from) } else { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))) };
    Some(dir?.join("Alpaca Studio").join("studio.toml"))
}
fn own_text() -> String { own_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default() }
/// Only a convenience, so it doesn't matter if it can't be written.
fn keep(what: &str, v: alpaca::edit::Val) {
    let (Some(f), now) = (own_file(), own_text()) else { return };
    let Ok(t) = alpaca::edit::set(&now, what, Some(&v)).or_else(|_| alpaca::edit::set("", what, Some(&v))) else { return };
    let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(f, t));
}
fn remembered() -> Option<String> {
    let id = alpaca::edit::Doc::new(&own_text()).ok()?.text("identifier")?;
    (id.contains('.') && id.len() < 80 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b))).then_some(id)
}
/// What the chosen licence still asks for.
fn unanswered(a: &Answers) -> Option<String> {
    if a.known.is_empty() { return None }
    let t = alpaca::known::Terms { known: &a.known, of: a.name.trim(), copyright: Some(&a.copyright), source: Some(&a.source), notice: None, copy: None };
    match t.missing() {
        Err(_) => Some("Please say whether later versions of the licence may be used too".into()),
        Ok(l) => l.first().map(|m| if m.0 == "copyright" { "The licence needs the year and your name, for example 2026 Your Name" } else { "The licence asks where the source code is: a web address, or a place in the package such as {drawer}/Source" }.into()),
    }
}
fn l_found(root: &Path, l: Vec<String>, stop: &dyn Fn() -> bool) -> Vec<(String, Matches)> {
    l.into_iter().map(|p| { let r = alpaca::files::find(root, &p, stop).map(|l| l.into_iter().map(|(f, names)| (names.join("/"), f.metadata().map_or(0, |m| m.len()))).collect()); (p, r) }).collect()
}
pub fn size(n: u64) -> String { if n == 1 { "1 byte".into() } else if n < 10240 { format!("{n} bytes") } else if n < 10240 << 10 { format!("{} KB", n >> 10) } else { format!("{} MB", n >> 20) } }

type Pictures = HashMap<PathBuf, (Option<std::time::SystemTime>, Result<TextureHandle, String>)>;
fn picture(ctx: &egui::Context, all: &mut Pictures, f: &Path) -> Result<TextureHandle, String> {
    let time = f.metadata().and_then(|m| m.modified()).ok();
    if all.get(f).is_none_or(|p| p.0 != time) {
        let r = alpaca::pages::picture(f).map(|r| {
            let (w, h) = r.picture.unwrap_or_default();
            let pixels = r.data.chunks(4).map(|c| Color32::from_rgba_unmultiplied(c[1], c[2], c[3], c[0])).collect();
            ctx.load_texture(f.show(), egui::ColorImage::new([w as usize, h as usize], pixels), egui::TextureOptions::LINEAR)
        });
        all.insert(f.into(), (time, r));
    }
    all[f].1.clone()
}

/// Without a window nobody waits for the result. AmigaOS keeps the program until its threads have ended.
impl Drop for Studio { fn drop(&mut self) { self.stop.store(true, Relaxed) } }
impl eframe::App for Studio {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if option_env!("STUDIO_FAILS").is_some() && std::path::Path::new("T:fail1").exists() { panic!("on purpose") }
        self.was = self.place();
        if let Some(p) = &mut self.project { p.begin() }
        self.hear();
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && self.project.as_ref().is_some_and(Project::changed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask = Some(After::Close);
        }
        // Back from another program, which may have changed something.
        let focused = ctx.input(|i| i.focused);
        if focused && !self.focused && self.outside.is_empty() && let Some(p) = &mut self.project { self.outside = p.look_outside() }
        if focused && !self.focused && let Some(t) = &mut self.templates { t.again() }
        self.focused = focused;
        self.find_files();
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
        let now = self.place();
        if let Some(p) = &mut self.project { p.end(&self.was, &now) }
    }
}
impl Studio {
    fn title(&self) -> String {
        match (&self.project, &self.package) {
            (_, Some(_)) => format!("{TITLE} [ Unpack ]"),
            (Some(p), _) => format!("{TITLE} [ {}{} ]", p.toml.path.show(), if p.changed() { " *" } else { "" }),
            _ => TITLE.into(),
        }
    }

    fn draw(&mut self, ui: &mut Ui) {
        for f in ui.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>()) {
            if self.busy.is_none() { self.picked(if f.extension().is_some_and(|e| e == "toml") { Want::Open } else { Want::Unpack }, vec![f]) }
        }
        let (r, close) = react::window(ui, &self.title());
        if close { self.leave(After::Close) }
        let r = r.shrink(4.0);
        let part = |x0: f32, y0: f32, x1: f32, y1: f32| egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
        let (bar, top, low) = (r.top() + react::MENUS, r.top() + react::MENUS + 60.0, r.bottom() - 25.0);
        react::at(ui, part(r.left(), r.top() - 3.0, r.right(), bar), "menus", |ui| self.menus(ui));
        react::at(ui, part(r.left(), bar, r.right(), top), "toolbar", |ui| self.toolbar(ui));
        react::at(ui, part(r.left(), low + 3.0, r.right() - 2.0, r.bottom()), "status", |ui| self.status(ui));
        let middle = part(r.left(), top, r.right(), low);
        if self.package.is_some() { react::at(ui, middle, "unpack", |ui| self.unpacking(ui)) }
        else if self.new.is_some() { react::at(ui, middle, "new", |ui| self.guide(ui)) }
        else if self.project.is_none() { react::at(ui, middle, "none", |ui| self.start(ui)) }
        else if self.viewing && self.tree { react::at(ui, middle, "tree", |ui| self.tree(ui)) }
        else if self.viewing { react::at(ui, middle, "viewing", |ui| self.view(ui)) }
        else {
            let left = middle.left() + 158.0;
            react::at(ui, part(middle.left(), middle.top(), left, middle.bottom()), "sections", |ui| {
                react::title(ui, "Settings");
                let now = SECTIONS.iter().position(|s| s.0 == self.section);
                let h = ui.available_height();
                if let Some(i) = react::list(ui, "sections", h, &[("", 1.0)], SECTIONS.len(), &|i| react::Row { cells: vec![SECTIONS[i].1.into()], ..Default::default() }, now) {
                    self.section = SECTIONS[i].0;
                    if self.section == Section::Pages { self.show_page(self.page) }
                }
            });
            let mut right = middle.right();
            // The settings need their width. In a very narrow window there is no preview.
            let wide = (middle.right() - left - 450.0).min(692.0);
            if self.section != Section::Text && wide > 320.0 {
                right -= wide;
                react::at(ui, part(right + 4.0, middle.top(), middle.right(), middle.bottom()), "preview", |ui| self.preview(ui));
            }
            react::at(ui, part(left + 5.0, middle.top(), right - 3.0, middle.bottom()), "settings", |ui| self.settings(ui));
        }
        self.questions(ui);
    }
}

fn main() -> eframe::Result {
    #[cfg(target_os = "amigaos")]
    std::hint::black_box(&VERSION);
    let view = egui::ViewportBuilder::default().with_icon(about::icon()).with_inner_size([1400.0, 800.0]).with_min_inner_size([640.0, 480.0]).with_drag_and_drop(true).with_decorations(false).with_resizable(true).with_title(TITLE);
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    eframe::run_native(NAME, eframe::NativeOptions { viewport: view, centered: true, ..Default::default() }, Box::new(move |cc| {
        let mut s = Studio::new(&cc.egui_ctx);
        if let Some(f) = given { s.picked(if f.extension().is_some_and(|e| e == "toml") { Want::Open } else { Want::Unpack }, vec![f]) }
        Ok(Box::new(s))
    }))
}

#[cfg(test)]
mod tests;
