//! The package that is open: its settings file, the texts of its pages, and what follows from them.
use alpaca::os::{At, Show};
use alpaca::edit::{self, Doc, TextFile, Val};
use alpaca::preview::{Preview, preview};
use alpaca::settings::Settings;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// The files that a pattern finds, with their names below it and their sizes.
pub type Matches = Result<Vec<(String, u64)>, String>;

/// What the window shows, so that Undo can go back to where something was changed.
#[derive(Clone)]
pub struct Place { pub section: crate::Section, pub viewing: bool, pub tree: bool, pub page: usize, pub step: usize, pub case: (usize, usize), pub at: HashMap<String, usize> }
/// Everything that one action of the user changed. A file can be there twice.
struct Step { files: Vec<PathBuf>, places: Option<(Place, Place)> }
/// All changes while one picture of the window is made belong to one action.
#[derive(PartialEq)]
enum Action { /** Each change is a step of its own */ Off, /** Nothing was changed yet */ Begun, /** The last step is that of this action */ Changed }

pub struct Project {
    pub root: PathBuf,
    pub toml: TextFile,
    pub doc: Option<Doc>,
    pub settings: Option<Settings>,
    /// Why no installer can be made from the settings as they are.
    pub error: Option<String>,
    pub texts: BTreeMap<PathBuf, TextFile>,
    pub found: HashMap<String, Matches>,
    pub preview: Preview,
    /// The preview is from before a mistake in the settings, so its numbers of pages may be wrong.
    pub old: bool,
    /// The language of the preview, or "" for English.
    pub code: String,
    /// The Amiga of the preview, a number in settings::EXAMPLES.
    pub amiga: usize,
    history: Vec<Step>,
    undone: Vec<Step>,
    action: Action,
    last_change: std::time::Instant,
}

impl Project {
    pub fn open(file: &Path) -> Result<Project, String> {
        let file = std::path::absolute(file).map_err(|e| format!("{}: {e}", file.show()))?;
        if !file.is_file() { return Err(format!("{}: there is no such file", file.show())) }
        let toml = TextFile::open(&file)?;
        let mut p = Project { root: alpaca::folder_of(&file).into(), toml, doc: None, settings: None, error: None, texts: BTreeMap::new(), found: HashMap::new(), preview: Preview::default(), code: String::new(), amiga: 0, history: Vec::new(), old: true, undone: Vec::new(), action: Action::Off, last_change: std::time::Instant::now() };
        p.refresh();
        Ok(p)
    }

    pub fn refresh(&mut self) {
        self.old = true;
        match Doc::new(self.toml.text()) {
            Ok(d) => self.doc = Some(d),
            Err(e) => { self.doc = None; self.error = Some(e); return }
        }
        match alpaca::settings::parse(self.toml.text()) {
            Ok(s) => {
                self.error = alpaca::actions::collect(&s).err().or_else(|| s.languages.iter().find_map(|l| alpaca::language::texts(&s, l, &self.root, &|p| self.read(p)).err()));
                self.settings = Some(s);
                self.old = false;
                self.draw()
            }
            Err(e) => self.error = Some(e),                      // the preview stays as it was
        }
    }
    /// A file as it would be saved. One that was never saved and is empty isn't there.
    fn read(&self, p: &Path) -> Result<String, String> {
        match self.texts.get(p) {
            Some(t) if t.on_disk() || !t.text().is_empty() => Ok(t.text().to_string()),
            Some(_) => Err("there is no such file".into()),
            None => std::fs::read(p).map(|b| String::from_utf8(b).unwrap_or_else(|e| e.into_bytes().iter().map(|b| *b as char).collect())).map_err(|e| e.to_string()),
        }
    }
    /// All files that were read here, as they are now, whether saved or not.
    pub fn files(&self) -> Vec<(PathBuf, Vec<u8>)> { std::iter::once(&self.toml).chain(self.texts.values().filter(|t| !self.forgotten(t))).map(|t| (t.path.clone(), t.bytes())).collect() }
    /// A new text that no setting names any more, for example of a language that was taken out again. It isn't saved.
    fn forgotten(&self, t: &TextFile) -> bool {
        let Some(d) = self.doc.as_ref().filter(|_| !t.on_disk() && t.path != self.toml.path) else { return false };
        let all = |list: &str, keys: &[&str]| (0..d.count(list)).flat_map(|i| keys.iter().filter_map(move |k| d.text(&format!("{list}.{i}.{k}"))).collect::<Vec<_>>()).collect::<Vec<_>>();
        let codes = all("language", &["code"]);
        let mut l = [all("page", &["file", "notice"]), all("licence", &["file", "notice"]), all("language", &["texts"])].concat();
        l.extend(["scripts.file", "package.manual"].iter().filter_map(|p| d.text(p)));
        l.extend(all("page", &["file"]).iter().flat_map(|f| codes.iter().map(|c| alpaca::language::page(f, c))).collect::<Vec<_>>());
        !l.iter().any(|f| self.root.at(f) == t.path)
    }
    pub fn draw(&mut self) {
        let Some(s) = &self.settings else { return };
        if !s.knows_amigas() { self.amiga = 0 }
        let amiga = alpaca::settings::EXAMPLES[self.amiga].1;
        // Of the versions of a file only the one that this Amiga gets.
        let sizes = s.components.iter().map(|c| {
            let mut names = HashMap::new();
            for special in [true, false] {
                for f in c.files.iter().filter(|f| f.only_on.is_empty() != special && alpaca::settings::fits(&f.only_on, amiga)) {
                    for (name, size) in self.found.get(&f.from).and_then(|l| l.as_ref().ok()).into_iter().flatten() { names.entry(format!("{}/{name}", f.to).to_lowercase()).or_insert(*size); }
                }
            }
            (names.len(), names.values().sum())
        }).collect();
        self.preview = preview(s, &self.root, &|p| self.read(p), &sizes, &self.code, amiga);
    }
    /// The patterns whose files are not known yet.
    pub fn unknown(&self) -> Vec<String> {
        let mut l: Vec<String> = self.settings.iter().flat_map(|s| s.components.iter().flat_map(|c| c.files.iter().map(|f| f.from.clone()))).filter(|p| !self.found.contains_key(p)).collect();
        l.sort();
        l.dedup();
        l
    }

    /// The first files that should be installed and aren't there.
    pub fn missing(&self) -> Option<String> {
        self.settings.iter().flat_map(|s| s.components.iter().flat_map(|c| &c.files)).find_map(|f| match self.found.get(&f.from)? { Ok(l) if l.is_empty() => Some(format!("{}: there are no such files", f.from)), Err(e) => Some(e.clone()), _ => None })
    }

    fn change(&mut self, path: Option<&Path>, what: &str, text: String) {
        let f = match path { None => &mut self.toml, Some(p) => self.texts.get_mut(p).expect("it is open") };
        if f.text() == text { return }
        // Something else or a pause came between, so this isn't the same typing any more.
        if self.history.last().and_then(|s| s.files.last()) != Some(&f.path) || self.last_change.elapsed().as_millis() > 1000 { f.stop_typing() }
        self.last_change = std::time::Instant::now();
        let before = f.undo_steps();
        f.change(what, text);
        if f.undo_steps() > before {
            let file = f.path.clone();
            match self.history.last_mut() {
                Some(s) if self.action == Action::Changed => s.files.push(file),
                _ => { self.history.push(Step { files: vec![file], places: None }); if self.action == Action::Begun { self.action = Action::Changed } }
            }
        }
        self.undone.clear();
        self.refresh();
    }
    pub fn set_all(&mut self, text: String) { self.change(None, "all", text) }
    pub fn set(&mut self, path: &str, to: Option<Val>) { let r = edit::set(self.toml.text(), path, to.as_ref()); self.done(path, r) }
    pub fn add(&mut self, list: &str, values: &[(&str, Val)]) { let r = edit::add(self.toml.text(), list, values); self.done("", r) }
    pub fn remove(&mut self, path: &str) { let r = edit::remove(self.toml.text(), path); self.done("", r) }
    pub fn swap(&mut self, list: &str, i: usize) { let r = edit::swap(self.toml.text(), list, i); self.done("", r) }
    /// Several changes of the settings as one step for Undo.
    pub fn several(&mut self, f: impl FnOnce(&str) -> Result<String, String>) { let r = f(self.toml.text()); self.done("", r) }
    fn done(&mut self, what: &str, r: Result<String, String>) { match r { Ok(t) => self.change(None, what, t), Err(e) => self.error = Some(e) } }

    /// The text of a page, to be changed. It is read when it is needed first.
    pub fn text(&mut self, file: &str) -> Result<&str, String> {
        let p = self.root.at(file);
        if !self.texts.contains_key(&p) { let t = TextFile::open(&p)?; self.texts.insert(p.clone(), t); }
        Ok(self.texts[&p].text())
    }
    pub fn set_text(&mut self, file: &str, text: String) { let p = self.root.at(file); if self.texts.contains_key(&p) { self.change(Some(&p), "text", text) } }

    /// One line of a texts file. Letters typed into the same one are undone together.
    pub fn set_word(&mut self, file: &str, key: &str, text: String) { let p = self.root.at(file); if self.texts.contains_key(&p) { self.change(Some(&p), &format!("word {key}"), text) } }
    /// Several settings in one step.
    pub fn set_many(&mut self, l: &[(&str, Val)]) { let r = l.iter().try_fold(self.toml.text().to_string(), |t, (path, v)| edit::set(&t, path, Some(v))); self.done("", r) }

    pub fn can_undo(&self) -> bool { !self.history.is_empty() }
    pub fn can_redo(&self) -> bool { !self.undone.is_empty() }
    /// What is changed from here to end() is one step.
    pub fn begin(&mut self) { self.action = Action::Begun }
    pub fn end(&mut self, before: &Place, after: &Place) {
        self.action = Action::Off;
        for s in self.history.iter_mut().rev().take_while(|s| s.places.is_none()) { s.places = Some((before.clone(), after.clone())) }
    }
    /// Where the next step to undo or redo was made.
    pub fn undo_place(&self) -> Option<&Place> { self.history.last()?.places.as_ref().map(|p| &p.0) }
    pub fn redo_place(&self) -> Option<&Place> { self.undone.last()?.places.as_ref().map(|p| &p.1) }
    pub fn undo(&mut self) {
        let Some(s) = self.history.pop() else { return };
        for p in s.files.iter().rev() { self.file(p, TextFile::undo) }
        self.undone.push(s);
        if self.action == Action::Changed { self.action = Action::Begun }
        self.refresh();
    }
    pub fn redo(&mut self) {
        let Some(s) = self.undone.pop() else { return };
        for p in &s.files { self.file(p, TextFile::redo) }
        self.history.push(s);
        self.refresh();
    }
    fn file(&mut self, p: &Path, f: fn(&mut TextFile)) { if *p == self.toml.path { f(&mut self.toml) } else if let Some(t) = self.texts.get_mut(p) { f(t) } }

    fn all(&mut self) -> impl Iterator<Item = &mut TextFile> { std::iter::once(&mut self.toml).chain(self.texts.values_mut()) }
    pub fn changed(&self) -> bool { self.toml.changed() || self.texts.values().any(|t| t.changed() && !self.forgotten(t)) }
    pub fn save(&mut self, over: bool) -> Result<(), String> {
        let not: Vec<PathBuf> = self.texts.values().filter(|t| self.forgotten(t)).map(|t| t.path.clone()).collect();
        for f in self.all().filter(|f| f.changed() && !not.contains(&f.path)) { f.save(over)? }
        Ok(())
    }
    /// Reads files again that another program changed. Those that were changed here too are returned, and stay as they are.
    pub fn look_outside(&mut self) -> Vec<PathBuf> {
        let (mut both, mut again) = (Vec::new(), Vec::new());
        for f in self.all().filter(|f| f.changed_outside()) { if f.changed() { both.push(f.path.clone()) } else if f.path.exists() { let n = f.undo_steps(); let _ = f.reload(); if f.undo_steps() > n { again.push(f.path.clone()) } } }
        self.read_again(again);
        self.found.clear();
        self.refresh();
        both
    }
    /// Reading a file again is a step that undo takes back, if its text is another one.
    fn read_again(&mut self, l: Vec<PathBuf>) { if !l.is_empty() { self.history.extend(l.into_iter().map(|f| Step { files: vec![f], places: None })); self.undone.clear() } }
    pub fn take_theirs(&mut self) -> Result<(), String> {
        let mut again = Vec::new();
        for f in self.all().filter(|f| f.changed_outside() && f.path.exists()) { let n = f.undo_steps(); f.reload()?; if f.undo_steps() > n { again.push(f.path.clone()) } }
        self.read_again(again);
        self.refresh();
        Ok(())
    }
}
