//! The settings in the middle of the window. Each field reads the settings file and writes into it, so there is no second copy.
use alpaca::os::At;
use crate::project::Project;
use crate::react::{self, Row};
use crate::{Section, Studio, Want, size};
use alpaca::check::{Finding, report};
use alpaca::edit::Val;
use alpaca::places::{COMMON, special, usual};
use eframe::egui::{self, Id, RichText, TextEdit, Ui, vec2};
use std::collections::HashMap;

const LABEL: f32 = 128.0;

/// What the forms work on: the package, the file that is to be chosen, and the chosen line of each list.
pub struct Form<'a> { pub p: &'a mut Project, pub pick: Option<Want>, pub at: &'a mut HashMap<String, usize>, pub page: &'a mut usize }

/// A name at the left, beside its gadget, and what belongs to it at the right.
pub fn row<R>(ui: &mut Ui, name: &str, help: &str, add: impl FnOnce(&mut Ui, Id) -> R) -> R {
    ui.horizontal(|ui| {
        let r = ui.allocate_ui_with_layout(vec2(LABEL, react::HIGH), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.set_min_width(LABEL);
            let l = ui.add(egui::Label::new(if name.is_empty() { String::new() } else { format!("{name}:") }).truncate());
            if help.is_empty() { l.id } else { l.on_hover_text(help).id }
        });
        add(ui, r.inner)
    }).inner
}
pub fn field(ui: &mut Ui, t: &mut String, hint: &str, wide: f32, label: Id) -> egui::Response {
    let hint = RichText::new(hint).color(react::OFF);
    react::edit(ui, TextEdit::singleline(t).hint_text(hint).desired_width(wide)).labelled_by(label)
}
/// A reminder, as long as the identifier is the one that Alpaca made up.
pub fn example_id(ui: &mut Ui, id: &str) {
    if id.starts_with("org.example.") { row(ui, "", "", |ui, _| wrong(ui, "Replace org.example with your own web address, written backwards, such as com.github.yourname. Never change it after the first release.")); }
}
pub fn weak(ui: &mut Ui, t: impl Into<String>) { ui.add(egui::Label::new(RichText::new(t).weak()).wrap()); }
pub fn wrong(ui: &mut Ui, t: impl Into<String>) { ui.add(egui::Label::new(RichText::new(t).color(react::WRONG)).wrap()); }
pub fn get(p: &Project, path: &str) -> String { p.doc.as_ref().and_then(|d| d.text(path)).unwrap_or_default() }
pub fn count(p: &Project, path: &str) -> usize { p.doc.as_ref().map_or(0, |d| d.count(path)) }
fn yes(p: &Project, path: &str) -> Option<bool> { p.doc.as_ref().and_then(|d| d.yes(path)) }

// For the test that looks whether every setting has a field.
#[cfg(test)]
thread_local! { pub static FIELDS: std::cell::RefCell<std::collections::BTreeSet<String>> = Default::default(); }
pub fn field_of(_path: &str) {
    #[cfg(test)]
    FIELDS.with(|f| { f.borrow_mut().insert(_path.split('.').filter(|p| p.parse::<usize>().is_err()).collect::<Vec<_>>().join(".")); });
}

impl Form<'_> {
    /// needed: an empty one stays in the file, so the reader sees that something is missing there.
    pub fn text(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, hint: &str, needed: bool) {
        field_of(path);
        row(ui, name, help, |ui, l| {
            let mut t = get(self.p, path);
            let w = ui.available_width();
            if field(ui, &mut t, hint, w, l).changed() { self.p.set(path, (needed || !t.is_empty()).then(|| t.as_str().into())) }
        });
    }
    pub fn file(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, needed: bool) {
        field_of(path);
        row(ui, name, help, |ui, l| {
            let mut t = get(self.p, path);
            let w = ui.available_width() - 30.0;
            if field(ui, &mut t, "", w, l).changed() { self.p.set(path, (needed || !t.is_empty()).then(|| t.as_str().into())) }
            if react::press(ui, vec2(26.0, react::HIGH), "drawer", &format!("Choose {name}"), true).clicked() { self.pick = Some(Want::Set(path.into())) }
        });
    }
    /// usual: what it means if the setting isn't there. Choosing that removes the setting.
    pub fn check(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, usual: bool) {
        field_of(path);
        row(ui, "", "", |ui, _| {
            let mut on = yes(self.p, path).unwrap_or(usual);
            let r = react::check(ui, &mut on, name, "");
            if r.changed() { self.p.set(path, (on != usual).then_some(Val::Yes(on))) }
            if !help.is_empty() { r.on_hover_text(help); }
        });
    }
    /// The first choice is what it means without the setting.
    pub fn choice(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, choices: &[(&str, &str)]) {
        row(ui, name, help, |ui, _| { let w = ui.available_width(); self.one(ui, path, name, choices, w) });
    }
    fn one(&mut self, ui: &mut Ui, path: &str, name: &str, choices: &[(&str, &str)], wide: f32) {
        field_of(path);
        let now = yes(self.p, path).map(|b| b.to_string()).or(self.p.doc.as_ref().and_then(|d| d.text(path))).unwrap_or(choices[0].0.into());
        let shown = choices.iter().find(|c| c.0 == now).map_or(now.as_str(), |c| c.1);
        if let Some(i) = react::chooser(ui, name, shown, &choices.iter().map(|c| c.1).collect::<Vec<_>>(), wide) {
            self.p.set(path, (i > 0).then(|| match choices[i].0 { "true" => true.into(), "false" => false.into(), v => v.into() }))
        }
    }
    /// A list of texts, one in each line. While it is being written its empty lines stay.
    pub fn lines(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, hint: &str) {
        field_of(path);
        row(ui, name, help, |ui, l| {
            let id = ui.scope_id().with(("list", path));
            let saved = self.p.doc.as_ref().map(|d| d.list(path)).unwrap_or_default();
            let full = |t: &str| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect::<Vec<_>>();
            let mut t = ui.data(|d| d.get_temp::<String>(id)).filter(|t| full(t) == saved).unwrap_or_else(|| saved.join("\n"));
            let w = ui.available_width();
            if react::edit(ui, TextEdit::multiline(&mut t).hint_text(RichText::new(hint).color(react::OFF)).desired_rows(2).desired_width(w)).labelled_by(l).changed() {
                let new = full(&t);
                self.p.set(path, (!new.is_empty()).then_some(Val::List(new)));
                ui.data_mut(|d| { d.insert_temp(id, t); });
            }
        });
    }
    /// The Amigas that something is for. None is ticked if it is for all.
    pub fn amigas(&mut self, ui: &mut Ui, path: &str, help: &str) {
        field_of(path);
        row(ui, "Only for", help, |ui, _| {
            let mut now: Vec<String> = self.p.doc.as_ref().map(|d| d.text(path).map_or_else(|| d.list(path), |t| vec![t])).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                for (word, name) in alpaca::settings::AMIGAS.iter() {
                    let mut on = now.iter().any(|w| w == word);
                    let about = match *word { "altivec" => "Every Amiga whose processor has AltiVec", "spe" => "The instructions that only the processor of an A1222 has", _ => "This machine" };
                    if react::check(ui, &mut on, name, "").on_hover_text(about).changed() {
                        if on { now.push(word.to_string()) } else { now.retain(|w| w != word) }
                        self.p.set(path, match &now[..] { [] => None, [one] => Some(one.as_str().into()), l => Some(Val::List(l.to_vec())) });
                    }
                }
            });
        });
    }
    /// A text of several lines.
    pub fn block(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, hint: &str) {
        field_of(path);
        row(ui, name, help, |ui, l| {
            let mut t = get(self.p, path);
            let w = ui.available_width();
            if react::edit(ui, TextEdit::multiline(&mut t).id_salt(path).hint_text(RichText::new(hint).color(react::OFF)).desired_rows(5).desired_width(w)).labelled_by(l).changed() { self.p.set(path, Some(t.as_str().into())) }
        });
    }
    /// Old and new names, one pair in each line. While it is being written, lines that aren't finished stay.
    fn names(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str) {
        field_of(path);
        row(ui, name, help, |ui, l| {
            let id = ui.scope_id().with(("names", path));
            let saved = self.p.doc.as_ref().map(|d| d.pairs(path)).unwrap_or_default();
            let full = |t: &str| t.lines().filter_map(|l| l.split_once("->")).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).filter(|x| !x.0.is_empty()).fold(Vec::new(), |mut l: Vec<(String, String)>, x| { if !l.iter().any(|y| y.0 == x.0) { l.push(x) } l });
            let mut t = ui.data(|d| d.get_temp::<String>(id)).filter(|t| full(t) == saved).unwrap_or_else(|| saved.iter().map(|(a, b)| format!("{a} -> {b}")).collect::<Vec<_>>().join("\n"));
            let w = ui.available_width();
            if react::edit(ui, TextEdit::multiline(&mut t).hint_text(RichText::new("speed -> SPEED").color(react::OFF)).desired_rows(3).desired_width(w)).labelled_by(l).changed() {
                self.p.set(path, Some(Val::Table(full(&t).into_iter().map(|(a, b)| (a, Val::Text(b))).collect())));
                ui.data_mut(|d| { d.insert_temp(id, t); });
            }
        });
    }
    fn number(&mut self, ui: &mut Ui, path: &str, name: &str, help: &str, hint: &str) {
        field_of(path);
        row(ui, name, help, |ui, l| { let mut t = get(self.p, path); if field(ui, &mut t, hint, 110.0, l).changed() { if let Ok(n) = t.parse::<i64>() { self.p.set(path, Some(Val::Number(n))) } else if t.is_empty() && !hint.is_empty() { self.p.set(path, None) } } });
    }
    /// A list from the settings with its buttons under it: those that add, then Remove and the arrows.
    /// Gives the button that adds, if one was pressed, and the chosen line.
    pub fn list(&mut self, ui: &mut Ui, of: &str, what: &str, high: f32, columns: &[(&str, f32)], line: &dyn Fn(&Project, &str) -> Row, add: &[&str]) -> (Option<usize>, Option<usize>) {
        let n = count(self.p, of);
        let mut at = self.at.get(of).copied().unwrap_or(0).min(n.saturating_sub(1));
        if let Some(i) = react::list(ui, of, high, columns, n, &|i| line(self.p, &format!("{of}.{i}")), (n > 0).then_some(at)) { at = i }
        let mut b: Vec<(&str, String, bool)> = add.iter().map(|a| (*a, if *a == "Add" { format!("Add {what}") } else { String::new() }, true)).collect();
        b.extend([("Remove", format!("Remove {what}"), n > 0), ("^", format!("Move {what} up"), at > 0), ("v", format!("Move {what} down"), at + 1 < n)]);
        let hit = react::buttons(ui, &b);
        let mut added = None;
        match hit {
            Some(i) if i < add.len() => { added = Some(i); at = n }
            Some(i) => match i - add.len() { 0 => { self.p.remove(&format!("{of}.{at}")); at = at.min((n - 1).saturating_sub(1)) } 1 => { self.p.swap(of, at - 1); at -= 1 } _ => { self.p.swap(of, at); at += 1 } },
            None => {}
        }
        self.at.insert(of.into(), at);
        ui.add_space(2.0);
        // After a change the fields are drawn the next time, with the new list.
        (added, (hit.is_none() && n > 0).then_some(at))
    }
}

impl Studio {
    pub fn settings(&mut self, ui: &mut Ui) {
        let Some(mut p) = self.project.take() else { return };
        let mut f = Form { p: &mut p, pick: None, at: &mut self.at, page: &mut self.page };
        let was = *f.page;
        if self.section == Section::Text { everything(ui, f.p) } else if self.section != Section::Build {
            react::scroll(ui, &format!("{:?}", self.section), false, false, |ui| {
                if f.p.doc.is_none() { wrong(ui, "The settings file has a mistake, so its settings can't be shown. Correct it in \"All settings\"."); return }
                match self.section {
                    Section::Program => program(ui, &mut f),
                    Section::Files => files(ui, &mut f),
                    Section::Pages => pages(ui, &mut f),
                    Section::Licences => licences(ui, &mut f),
                    Section::Look => look(ui, &mut f),
                    Section::Needs => needs(ui, &mut f),
                    Section::Earlier => earlier(ui, &mut f),
                    Section::System => crate::system::system(ui, &mut f),
                    Section::Workbench => crate::system::workbench(ui, &mut f),
                    Section::Languages => crate::words::languages(ui, &mut f),
                    Section::Script => crate::words::script(ui, &mut f),
                    Section::Build | Section::Text => {}
                }
                ui.add_space(8.0);
            });
        }
        let pick = f.pick;
        self.project = Some(p);
        if self.section == Section::Build { self.finish(ui) }
        if self.section == Section::Pages && was != self.page { self.show_page(self.page) }
        if let Some(w) = pick { self.pick(w) }
    }

    fn finish(&mut self, ui: &mut Ui) {
        let free = self.busy.is_none();
        react::title(ui, "Check and build");
        weak(ui, "Your changes are saved first.");
        match react::buttons(ui, &[("_Look for missing files", String::new(), free), ("_Compare a test run...", String::new(), free), ("_Build the installer", String::new(), free)]) {
            Some(0) => self.check(None),
            Some(1) => self.pick(Want::Trace),
            Some(2) => self.build(),
            _ => {}
        }
        react::title(ui, "Result");
        react::scroll(ui, "results", false, false, |ui| {
            match &self.built {
                Some(Ok((l, installer))) => {
                    ui.label("The installer is ready:");
                    for t in l { ui.add(egui::Label::new(t).wrap()); }
                    ui.horizontal(|ui| {
                        if react::button(ui, "_Open its drawer", true).clicked() && let Some(p) = &self.project { show_folder(&p.root) }
                        #[cfg(target_os = "amigaos")]
                        if let Some(f) = installer && react::button(ui, "_Start it", true).on_hover_text("Starts the real installer, which installs the program on this Amiga").clicked() && !eframe::start(f) {
                            self.said = Some((true, "The installer can't be started".into()));
                        }
                        #[cfg(not(target_os = "amigaos"))]
                        let _ = installer;
                    });
                }
                Some(Err(e)) => wrong(ui, e),
                None if self.checked.is_none() => weak(ui, "Nothing has been checked or built yet. \"Compare a test run\" is for experts: it reads the file that AlpacaTrace wrote on a test Amiga, and shows which files the program really opened."),
                None => {}
            }
            let mut add: Option<(&str, String)> = None;
            // What the settings say already. Undo brings a question back.
            let answered = |name: &str| self.project.as_ref().is_some_and(|p| [("requires", "library"), ("ignore", "name")].iter().any(|(l, k)| (0..count(p, l)).any(|i| get(p, &format!("{l}.{i}.{k}")).eq_ignore_ascii_case(name))));
            match &self.checked {
                Some(Ok(l)) => {
                    let missing: Vec<_> = l.iter().filter_map(|f| if let Finding::Missing { name, by, certain } = f { Some((name, by, *certain)) } else { None }).filter(|m| !answered(m.0)).collect();
                    for (certain, about) in [(true, "Missing. Programs in the package can't start without these:"), (false, "Possibly missing. A program mentions these names, but it may work without them:")] {
                        if !missing.iter().any(|m| m.2 == certain) { continue }
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(about).wrap());
                        for (name, by, _) in missing.iter().filter(|m| m.2 == certain) {
                            ui.push_id(name, |ui| {
                                react::groove(ui.painter(), ui.max_rect().left(), ui.max_rect().right(), ui.cursor().top());
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| { ui.label(*name); weak(ui, format!("for {}", by.join(", "))) });
                                match react::buttons(ui, &[("The user needs it", format!("The user needs {name}"), true), ("It isn't needed", format!("{name} isn't needed"), true)]) {
                                    Some(0) => add = Some(("requires", name.to_string())),
                                    Some(_) => add = Some(("ignore", name.to_string())),
                                    None => {}
                                }
                            });
                        }
                    }
                    let rest: Vec<Finding> = l.iter().filter_map(|f| match f { Finding::Missing { .. } => None, Finding::Note(t) => Some(Finding::Note(t.clone())), Finding::Opened(t) => Some(Finding::Opened(t.clone())), Finding::Sought(t) => Some(Finding::Sought(t.clone())) }).collect();
                    if !rest.is_empty() || missing.is_empty() { ui.add(egui::Label::new(report(&rest).0).wrap()); }
                }
                Some(Err(e)) => wrong(ui, e),
                None => {}
            }
            if let (Some((what, name)), Some(p)) = (add, &mut self.project) {
                if what == "requires" { p.add(what, &[("library", name.as_str().into()), ("later", true.into())]) } else { p.add(what, &[("name", name.as_str().into()), ("reason", "The program works without it".into())]) }
            }
        });
    }
}

#[cfg(target_os = "amigaos")]
pub fn show_folder(f: &std::path::Path) { eframe::show_drawer(f) }
#[cfg(not(target_os = "amigaos"))]
pub fn show_folder(f: &std::path::Path) {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(program).arg(f).spawn();
}

fn program(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Program");
    f.text(ui, "package.name", "Name", "The name that the user sees", "My Program", true);
    f.text(ui, "package.version", "Version", "major.minor, or with a third number", "1.0", true);
    f.text(ui, "package.drawer", "Drawer", "The drawer that is created for the program", "MyProgram", true);
    f.text(ui, "package.id", "Identifier", "Updates and uninstalling use it, so never change it after the first release", "com.github.yourname.yourprogram", true);
    example_id(ui, &get(f.p, "package.id"));
    react::title(ui, "Installer");
    field_of("output.make");
    row(ui, "Build", "The .lha holds the installer and its icon", |ui, _| {
        let was = f.p.doc.as_ref().map(|d| d.list("output.make")).filter(|l| !l.is_empty()).unwrap_or(vec!["file".into()]);
        let (mut one, mut lha) = (was.iter().any(|k| k == "file"), was.iter().any(|k| k == "lha"));
        let changed = react::check(ui, &mut one, "The installer", "").changed() | react::check(ui, &mut lha, "An .lha archive", "").changed();
        if changed && (one || lha) { f.p.set("output.make", Some(Val::List([(one, "file"), (lha, "lha")].iter().filter(|x| x.0).map(|x| x.1.into()).collect()))) }
    });
    f.text(ui, "output.name", "File name", "The part after Install_. If it is empty, the name of the drawer is used", &get(f.p, "package.drawer"), false);
    if !get(f.p, "output.beside").is_empty() || f.p.doc.as_ref().is_some_and(|d| d.list("output.make").iter().any(|k| k == "lha") || !d.list("output.beside").is_empty() || d.has("output.amiupdate")) {
        f.lines(ui, "output.beside", "Also in the .lha", "Files that lie beside the installer in the .lha, one in each line, for example a text to read first. They aren't installed", "ReadMe.txt");
        f.check(ui, "output.amiupdate", "Updates with AmiUpdate", "The .lha gets the script AutoInstall. AmiUpdate runs it, and the installer updates the program where it is installed", false);
        if yes(f.p, "output.amiupdate") == Some(true) && let Some(why) = f.p.settings.as_ref().and_then(|s| s.asks_the_user()) {
            weak(ui, format!("AmiUpdate can't install this package by itself, because the user has to agree to {why}. So the .lha gets no AutoInstall, and AmiUpdate gives the archive to the user to install by hand."));
        }
    }
    field_of("package.date");
    row(ui, "Date of the files", "All files get this date, so the same files always give the same installer. If it is empty, each file keeps its own date", |ui, l| {
        let id = ui.scope_id().with("date");
        let now = get(f.p, "package.date");
        let mut t = ui.data(|d| d.get_temp::<(String, String)>(id)).filter(|x| x.0 == now).map_or(now.clone(), |x| x.1);
        let r = field(ui, &mut t, "2026-12-28", 110.0, l);
        if r.changed() { if t.is_empty() { f.p.set("package.date", None) } else if t.len() >= 10 && t != now { f.p.set("package.date", Some(Val::Date(t.clone()))) } }
        if r.has_focus() { ui.data_mut(|d| { d.insert_temp(id, (get(f.p, "package.date"), t)); }) } else { ui.data_mut(|d| d.remove::<(String, String)>(id)) }
    });
    let own = !get(f.p, "package.manual").is_empty();
    if !own {
        f.check(ui, "package.instructions", "Add manual installation instructions", "How to install and remove the program without the installer. Anyone who unpacks the installer gets them as \"Manual installation.txt\". Alpaca writes them each time you build", false);
    }
    if own || yes(f.p, "package.instructions") != Some(true) { f.file(ui, "package.manual", "Own instructions", "Your own text about manual installation and removal, used instead of Alpaca's", false) }
    react::title(ui, "On the user's Amiga");
    let pack = f.p.doc.as_ref().is_some_and(|d| d.has("part_of"));
    row(ui, "", "", |ui, _| {
        let mut on = pack;
        react::check(ui, &mut on, "Install into another program's drawer", "").on_hover_text("For add-ons that have their own installer, such as levels or languages");
        if on != pack { if on { f.p.set_many(&[("part_of.id", "".into()), ("part_of.name", "".into()), ("part_of.file", "".into())]) } else { f.p.remove("part_of") } }
    });
    if pack {
        f.text(ui, "part_of.name", "Other program", "Its name, for messages such as: MyGame is not in this drawer", "MyGame", true);
        f.text(ui, "part_of.id", "Its identifier", "The one in the program's own Alpaca package", "com.github.yourname.mygame", true);
        f.text(ui, "part_of.file", "A file of it", "In its drawer. It shows that the program is there if it was installed without Alpaca", "MyGame", true);
    }
    if !pack || !get(f.p, "package.place").is_empty() { f.text(ui, "package.place", "Fixed place", "Only for files that always go to the same place. The user isn't asked", "empty: the user chooses the drawer", false) }
    if get(f.p, "package.place").is_empty() && !pack || !get(f.p, "package.suggest").is_empty() { f.text(ui, "package.suggest", "Suggested place", "For a program that people expect somewhere else, such as SYS:. The user can choose another", "Work:", false) }
    f.choice(ui, "package.backups", "Replaced files", "Files of other programs that are replaced, changed or removed", &[("false", "Keep no copies"), ("true", "Keep a copy beside the new file"), ("ask", "Ask the user")]);
    f.amigas(ui, "package.only_on", "On other Amigas the installer says that it can't be installed. Usually nothing is ticked");
    f.choice(ui, "package.restart", "Restart", "", &[("auto", "Only if it is needed"), ("none", "Never"), ("warm", "Always, warm"), ("cold", "Always, cold")]);
    let inside = f.p.settings.as_ref().is_some_and(|s| s.only_drawer());
    if inside && matches!(get(f.p, "package.uninstall").as_str(), "" | "true" | "user") { row(ui, "Uninstalling", "Everything is in the program's drawer, so there is no uninstaller", |ui, _| { weak(ui, "The user deletes the drawer. The installer has a page that says so."); }) }
    else { f.choice(ui, "package.uninstall", "Uninstalling", "\"Not possible\" is only for files that the Amiga may need to start, such as a graphics driver", &[("true", "Alpaca removes the program"), ("user", "No uninstaller: the user deletes it by hand"), ("false", "Not possible")]) }
}

fn files(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Components");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.name")), match (yes(p, &format!("{at}.required")), yes(p, &format!("{at}.selected"))) { (Some(true), _) => "Always", (_, Some(false)) => "If chosen", _ => "Unless left out" }.into()], name: format!("Component {}", get(p, &format!("{at}.name"))), ..Default::default() };
    let (add, c) = f.list(ui, "component", "component", 78.0, &[("Name", 3.0), ("Installed", 2.0)], &line, &["Add"]);
    if add.is_some() {
        let n = count(f.p, "component");
        let id = (n + 1..).map(|i| format!("part{i}")).find(|id| !(0..n).any(|c| get(f.p, &format!("component.{c}.id")) == *id)).unwrap();
        f.p.add("component", &[("id", id.as_str().into()), ("name", "New component".into()), ("files", Val::List(Vec::new()))]);
    }
    let Some(c) = c else { return };
    let of = format!("component.{c}");
    f.text(ui, &format!("{of}.name"), "Name", "", "", true);
    f.text(ui, &format!("{of}.description"), "Description", "", "", false);
    f.text(ui, &format!("{of}.id"), "Identifier", "Keep it in every version: updates use it", "a-z, 0-9 and -", true);
    f.text(ui, &format!("{of}.drawer"), "Own drawer", "If this component goes to another place than the program, for example Work:SDK. The user can change it. Its files then go to {component}", "none", false);
    f.check(ui, &format!("{of}.required"), "Always installed", "The user can't leave it out", false);
    if yes(f.p, &format!("{of}.required")) != Some(true) { f.check(ui, &format!("{of}.selected"), "Chosen at first", "", true) }
    f.amigas(ui, &format!("{of}.only_on"), "On other Amigas it is shown, but it can't be chosen. For versions of the same file, use Only for in the entries under Files instead");

    react::title(ui, &format!("Files of {}", get(f.p, &format!("{of}.name"))));
    let line = |p: &Project, at: &str| {
        let from = get(p, &format!("{at}.from"));
        let to = get(p, &format!("{at}.to"));
        let (n, wrong) = match p.found.get(&from) { None => ("...".into(), false), Some(Err(_)) => ("none".into(), true), Some(Ok(l)) if l.is_empty() => ("none".into(), true), Some(Ok(l)) => (format!("{}, {}", l.len(), size(l.iter().map(|f| f.1).sum())), false) };
        Row { name: format!("Files {from}"), cells: vec![from, if to.is_empty() { "{drawer}".into() } else { to }, n], wrong, tick: None }
    };
    let list = format!("{of}.files");
    let (add, i) = f.list(ui, &list, "files", 95.0, &[("From", 3.0), ("To", 2.0), ("Found", 1.6)], &line, &["Batch...", "Add files..."]);
    weak(ui, "\"Batch\" adds a whole drawer and everything in it. Files that you put there later are included automatically.");
    if let Some(n) = add { f.pick = Some(if n == 0 { Want::Folder(c) } else { Want::Files(c) }) }
    let Some(i) = i else { return };
    let at = format!("{list}.{i}");
    f.text(ui, &format!("{at}.from"), "From", "A file, or a pattern: * means any name, and ** includes the drawers inside", "files/**", true);
    field_of("component.files.to");
    row(ui, "To", "", |ui, l| {
        let mut t = get(f.p, &format!("{at}.to"));
        let w = ui.available_width() - 154.0;
        if field(ui, &mut t, "{drawer}", w, l).changed() { f.p.set(&format!("{at}.to"), (!t.is_empty()).then(|| t.as_str().into())) }
        let mut places: Vec<(&str, String)> = [("{drawer}", "The program's own drawer")].into_iter().chain(COMMON.iter().map(|p| (p.at, p.what))).map(|(n, about)| (n, format!("{n}   {about}"))).collect();
        if !get(f.p, &format!("{of}.drawer")).is_empty() { places.insert(1, ("{component}", "{component}   This component's own drawer".into())) }
        if let Some(n) = react::chooser(ui, "Places", "Places", &places.iter().map(|p| p.1.as_str()).collect::<Vec<_>>(), 150.0) { f.p.set(&format!("{at}.to"), (n > 0).then(|| places[n].0.into())) }
    });
    // Only a suggestion: a program can have its own copy in its drawer, and then nobody else uses it.
    if get(f.p, &format!("{at}.to")).is_empty() && let Some((to, p)) = usual(&get(f.p, &format!("{at}.from"))) {
        row(ui, "", "", |ui, _| {
            if react::button(ui, &format!("Use {to}"), true).clicked() { f.p.set(&format!("{at}.to"), Some(to.as_str().into())) }
        });
        weak(ui, format!("That is where AmigaOS looks for these. {}: {}.", p.at, p.what));
    }
    if let Some((drawer, _)) = special(&get(f.p, &format!("{at}.to"))) { weak(ui, format!("{drawer} is a special drawer, so the installer asks the user to agree to these files.")) }
    f.choice(ui, &format!("{at}.protect"), "Protection bits", "Programs get rwed, scripts srwed and other files rw-d, unless you say something else", &[("", "Alpaca decides"), ("rwed", "rwed: a program"), ("rwd", "rw-d: no program"), ("srwed", "srwed: a script"), ("prwed", "prwed: a pure command")]);
    f.choice(ui, &format!("{at}.replace"), "If it is there", "A file with this name that somebody else installed", &[("", "As usual"), ("always", "Replace it always"), ("older", "Replace an older one"), ("never", "Never replace it")]);
    f.choice(ui, &format!("{at}.restart"), "Restart", "If one of these files is written", &[("auto", "Only if it is needed"), ("none", "Not because of these files"), ("warm", "Warm restart"), ("cold", "Cold restart: for files in SYS:Kickstart")]);
    f.amigas(ui, &format!("{at}.only_on"), "For versions of a file that only some Amigas can use. The others get the entry with the same name that has nothing ticked here");
    f.text(ui, &format!("{at}.comment"), "Comment", "The comment of the files, as AmigaOS shows it", "none", false);
    crate::system::uninstalling(ui, f, &at, "to");
    match f.p.found.get(&get(f.p, &format!("{at}.from"))) {
        None => weak(ui, "Looking for the files..."),
        Some(Err(e)) => wrong(ui, e),
        Some(Ok(l)) if l.is_empty() => wrong(ui, "There are no such files."),
        Some(Ok(l)) => { react::list(ui, "found", 112.0, &[("Found files", 4.0), ("Size", 1.0)], l.len(), &|i| Row { cells: vec![l[i].0.clone(), size(l[i].1)], ..Default::default() }, None); }
    }
}

pub fn kind_name(k: &str) -> &'static str { match k { "text" => "Text", "licence" => "Licence", "form" => "Questions", "progress" => "Under the progress bar", "finish" => "Last page", _ => "?" } }
/// A new page as number at in the list, or as the last one.
pub fn new_page(p: &mut Project, kind: &str, at: Option<usize>) {
    use alpaca::edit;
    let n = count(p, "page");
    let place = |t: String| match at { Some(at) if at < n => edit::shift(&t, "page", n, at), _ => Ok(t) };
    if kind == "form" {
        let id = free_id(p);
        p.several(|t| edit::add(t, "page", &[("type", "form".into()), ("title", "Settings".into())]).and_then(|t| edit::add(&t, &format!("page.{n}.field"), &question(&id))).and_then(place));
        return;
    }
    let (name, start) = match kind { "licence" => ("licence.txt", "Put your licence here.\n"), "progress" => ("legal.md", "All trademarks belong to their owners.\n"), "finish" => ("finish.md", "# Finished\n\nDouble-click the program's icon to start it.\n"), _ => ("page.md", "# A new page\n\nWrite your text here.\n") };
    let (a, b) = name.split_once('.').unwrap();
    let file = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{a}-{n}.{b}") }).find(|f| !p.root.at(f).exists() && !p.texts.contains_key(&p.root.at(f))).unwrap();
    // The text first, so that the settings never name a file that isn't there.
    if p.text(&file).is_ok() { p.set_text(&file, start.into()) }
    p.several(|t| edit::add(t, "page", &[("type", kind.into()), ("file", file.as_str().into())]).and_then(place));
}
/// The kinds of pages that can still be added: there can be only one of the last two.
pub fn free_kinds(p: &Project) -> Vec<&'static str> { KINDS.into_iter().filter(|k| !["progress", "finish"].contains(k) || !(0..count(p, "page")).any(|i| get(p, &format!("page.{i}.type")) == *k)).collect() }
fn question(id: &str) -> [(&'static str, Val); 3] { [("id", id.into()), ("label", "Question".into()), ("type", "text".into())] }
fn free_id(p: &Project) -> String {
    let taken: Vec<String> = p.settings.iter().flat_map(|s| s.pages.iter().flat_map(|g| g.fields.iter().map(|f| f.id.clone()))).collect();
    (1..).map(|n| format!("answer{n}")).find(|i| !taken.contains(i)).unwrap()
}
const KINDS: [&str; 5] = ["text", "licence", "form", "progress", "finish"];
fn pages(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Pages");
    let line = |p: &Project, at: &str| {
        let i: usize = at.rsplit('.').next().and_then(|n| n.parse().ok()).unwrap_or(0);
        let name = p.settings.as_ref().and_then(|s| s.pages.get(i)).map(|g| g.title.clone().unwrap_or_else(|| alpaca::pages::usual_title(g.kind).into())).unwrap_or_default();
        Row { name: format!("Page {name}"), cells: vec![name, kind_name(&get(p, &format!("{at}.type"))).into(), get(p, &format!("{at}.file")) + &get(p, &format!("{at}.known"))], ..Default::default() }
    };
    f.at.insert("page".into(), *f.page);
    let (_, at) = f.list(ui, "page", "page", 129.0, &[("Title", 2.0), ("Kind", 2.0), ("Text", 2.0)], &line, &[]);
    *f.page = f.at["page"];
    field_of("page.type");
    row(ui, "Add a page", "Alpaca adds the pages for components, the drawer and the installation automatically", |ui, _| {
        let free = free_kinds(f.p);
        let w = ui.available_width();
        if let Some(i) = react::chooser(ui, "Add a page", "Choose its kind", &free.iter().map(|k| kind_name(k)).collect::<Vec<_>>(), w) { new_page(f.p, free[i], None); *f.page = count(f.p, "page") - 1 }
    });
    let Some(at) = at else { return };
    let of = format!("page.{at}");
    let kind = get(f.p, &format!("{of}.type"));
    react::title(ui, kind_name(&kind));
    f.text(ui, &format!("{of}.title"), "Title", "In the list on the left", &f.p.settings.as_ref().and_then(|s| s.pages.get(at)).map(|g| alpaca::pages::usual_title(g.kind)).unwrap_or("").to_string(), false);
    if kind == "form" { questions(ui, f, at) } else if kind == "licence" {
        if !terms(ui, f, &of, "{drawer}/LICENCE") { page_text(ui, f, &of) }
        f.check(ui, &format!("{of}.agree"), "The user has to agree to it", "Most open licences don't ask for this: using the program is allowed without agreeing", true);
    } else { page_text(ui, f, &of) }
}
fn page_text(ui: &mut Ui, f: &mut Form, of: &str) {
    f.file(ui, &format!("{of}.file"), "File", "A .md file can have headings, bold text, lists, links and pictures. Any other file is shown as it is", true);
    let name = get(f.p, &format!("{of}.file"));
    if name.is_empty() { return }
    match f.p.text(&name).map(String::from) {
        Err(e) => wrong(ui, e),
        Ok(mut t) => {
            let w = ui.available_width();
            let r = react::edit(ui, TextEdit::multiline(&mut t).id_salt(&name).desired_rows(15).desired_width(w));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "Text of the page"));
            if r.changed() { f.p.set_text(&name, t) }
            if name.to_ascii_lowercase().ends_with(".md") { weak(ui, "# Title   ## Heading   **bold**   *italic*   - list   [text](https://address)   ![](picture.png)") }
        }
    }
}
fn questions(ui: &mut Ui, f: &mut Form, page: usize) {
    f.text(ui, &format!("page.{page}.intro"), "Introduction", "One line above the questions", "", false);
    let list = format!("page.{page}.field");
    let kinds = [("text", "Text"), ("check", "Yes or no"), ("choice", "One of a list")];
    let line = |p: &Project, at: &str| { let k = get(p, &format!("{at}.type")); Row { name: format!("Question {}", get(p, &format!("{at}.label"))), cells: vec![get(p, &format!("{at}.label")), kinds.iter().find(|x| x.0 == k).map_or(k.clone(), |x| x.1.into())], ..Default::default() } };
    let (add, i) = f.list(ui, &list, "question", 95.0, &[("Question", 3.0), ("Answer", 2.0)], &line, &["Add"]);
    // A page can have eight.
    if add.is_some() && count(f.p, &list) < 8 { let id = free_id(f.p); f.p.add(&list, &question(&id)) }
    let Some(i) = i else { return };
    let of = format!("{list}.{i}");
    f.text(ui, &format!("{of}.label"), "Question", "", "", true);
    f.text(ui, &format!("{of}.id"), "Identifier", "{identifier} stands for the answer in text files, startup lines and so on", "a-z, 0-9 and -", true);
    let kind = get(f.p, &format!("{of}.type"));
    field_of("page.field.type");
    row(ui, "Answer", "", |ui, _| {
        let w = ui.available_width();
        if let Some(n) = react::chooser(ui, "Answer", kinds.iter().find(|x| x.0 == kind).map_or(kind.as_str(), |x| x.1), &kinds.map(|k| k.1), w) && kinds[n].0 != kind {
            f.p.set(&format!("{of}.default"), None);
            f.p.set(&format!("{of}.choices"), (n == 2).then(|| Val::List(vec!["First".into(), "Second".into()])));
            f.p.set(&format!("{of}.type"), Some(kinds[n].0.into()));
        }
    });
    match kind.as_str() {
        "check" => f.choice(ui, &format!("{of}.default"), "At first", "", &[("", "No"), ("yes", "Yes")]),
        "choice" => { f.lines(ui, &format!("{of}.choices"), "Choices", "One in each line, 2 to 30", ""); f.text(ui, &format!("{of}.default"), "At first", "One of the choices", "the first one", false) }
        _ => { f.text(ui, &format!("{of}.default"), "At first", "", "", false); f.check(ui, &format!("{of}.required"), "It can't be left empty", "", false) }
    }
}
/// Whether later versions of a licence are allowed too. Nothing is chosen at first, because only the author can say it.
pub fn versions(ui: &mut Ui, known: &str, wide: f32) -> Option<String> {
    let id = known.trim_end_matches("-or-later").trim_end_matches("-only");
    let shown = if known.ends_with("-or-later") { "This version or any later one" } else if known.ends_with("-only") { "Only this version" } else { "Please choose" };
    react::chooser(ui, "Versions", shown, &["This version or any later one", "Only this version"], wide).map(|i| format!("{id}{}", if i == 0 { "-or-later" } else { "-only" }))
}
/// Which licence it is, and for one that Alpaca knows, everything that it asks for. False if it is a file.
fn terms(ui: &mut Ui, f: &mut Form, of: &str, copy: &str) -> bool {
    use alpaca::known;
    let at = |k: &str| format!("{of}.{k}");
    let now = get(f.p, &at("known"));
    let id = now.trim_end_matches("-or-later").trim_end_matches("-only");
    let k = known::all().iter().find(|k| k.id.eq_ignore_ascii_case(id));
    field_of(&at("known"));
    row(ui, "Licence", "Alpaca brings the official texts of these", |ui, _| {
        let names: Vec<String> = std::iter::once("A text of your own".into()).chain(known::all().iter().map(|k| k.title())).collect();
        let w = ui.available_width();
        let shown = k.map(|k| k.title()).unwrap_or_else(|| if now.is_empty() { names[0].clone() } else { now.clone() });
        let Some(i) = react::chooser(ui, "Licence", &shown, &names.iter().map(String::as_str).collect::<Vec<_>>(), w) else { return };
        if names[i] == shown { return }
        if i == 0 {
            for x in ["known", "copyright", "source", "notice", "copy"] { f.p.set(&at(x), None) }
            f.p.set(&at("file"), Some("licence.txt".into()));
            if of.starts_with("licence") { f.p.set(&at("copy"), Some(copy.into())) }
        } else {
            let k = &known::all()[i - 1];
            // A new text that was never saved isn't needed any more.
            let old = get(f.p, &at("file"));
            if !old.is_empty() && !f.p.root.at(&old).exists() && f.p.text(&old).is_ok() { f.p.set_text(&old, String::new()) }
            f.p.set(&at("file"), None);
            f.p.set(&at("known"), Some(k.id.as_str().into()));
            if !k.has_notice() { f.p.set(&at("notice"), None) }
            if !k.asks_source() { f.p.set(&at("source"), None) }
            if now.is_empty() {
                f.p.set(&at("copy"), Some(copy.into()));
                if of.starts_with("page") { f.p.set(&at("agree"), Some(false.into())) }
            }
        }
    });
    if now.is_empty() { return false }
    let Some(k) = k else { wrong(ui, format!("Alpaca doesn't know the licence \"{now}\".")); return true };
    row(ui, "", "", |ui, _| weak(ui, format!("By {}. {}.", k.by, k.origin())));
    if k.asks_later() {
        row(ui, "Versions", "Whether people may also use later versions of this licence", |ui, _| { let w = ui.available_width(); if let Some(v) = versions(ui, &now, w) { f.p.set(&at("known"), Some(v.as_str().into())) } });
        if id == now { row(ui, "", "", |ui, _| wrong(ui, "This licence needs your choice.")); }
    }
    let texts = ["copyright", "source"].map(|x| get(f.p, &at(x)));
    let asked = known::Terms { known: &if id == now && k.asks_later() { format!("{id}-only") } else { now.clone() }, of: "", copyright: Some(&texts[0]), source: Some(&texts[1]), notice: None, copy: None }.missing().unwrap_or_default();
    let say = |ui: &mut Ui, what: &str, t: &str| if asked.iter().any(|a| a.0 == what) { row(ui, "", "", |ui, _| wrong(ui, t)); };
    f.text(ui, &at("copyright"), "Copyright", "The year and who has the rights", if k.asks_copyright() { "2026 Your Name" } else { "not needed" }, k.asks_copyright());
    say(ui, "copyright", "This licence needs a year and a name.");
    if k.asks_source() {
        f.text(ui, &at("source"), "Source code", "Who gets the program can also get its source code. A web address, or a place in the package", "https://...  or  {drawer}/Source", true);
        say(ui, "source", "This licence asks where the source code is: a web address, or {drawer}/ and a place in the package.");
    }
    if k.has_notice() { f.file(ui, &at("notice"), "NOTICE file", "If the program has one, it has to go with it", false) }
    f.text(ui, &at("copy"), "Install it as", "The text is also a file in the program's drawer", "no file", false);
    true
}
fn licences(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Other people's licences");
    weak(ui, "For code of others in your program. Their texts are installed as files, and behind \"Licences\" the installer says where they are. Your own licence is a page, and is shown whole.");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.name")), get(p, &format!("{at}.file")) + &get(p, &format!("{at}.known"))], ..Default::default() };
    let (add, i) = f.list(ui, "licence", "licence", 180.0, &[("For", 1.0), ("File", 1.0)], &line, &["Add"]);
    let of_name = |n: &str| format!("{{drawer}}/Licences/{}", n.replace([':', '/', '\\'], "-"));
    if add.is_some() { f.p.add("licence", &[("name", "".into()), ("file", "".into()), ("copy", of_name("").as_str().into())]) }
    let Some(i) = i else { return };
    let of = format!("licence.{i}");
    let before = of_name(&get(f.p, &format!("{of}.name")));
    f.text(ui, &format!("{of}.name"), "What it is for", "", "zlib", true);
    let copy = of_name(&get(f.p, &format!("{of}.name")));
    // The file is called like that too, until the user gives it another name.
    if copy != before && get(f.p, &format!("{of}.copy")) == before { f.p.set(&format!("{of}.copy"), Some(copy.as_str().into())) }
    if !terms(ui, f, &of, &copy) {
        f.file(ui, &format!("{of}.file"), "File", "", true);
        f.text(ui, &format!("{of}.copy"), "Install it as", "The installer then only says where the text is. Without it, it shows the whole text", "no file", false);
    }
}

fn look(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Pictures");
    f.file(ui, "look.banner", "Banner", "A PNG across the top of the window, 680 pixels wide or a little more", false);
    f.file(ui, "look.icon", "Installer's icon", "A PNG for the icon in the .lha. Without it, there is one that Alpaca brings", false);
    react::title(ui, "Icons");
    if matches!(get(f.p, "package.uninstall").as_str(), "" | "true") && !f.p.settings.as_ref().is_some_and(|s| s.only_drawer()) { let usual = count(f.p, "icon") > 0; f.check(ui, "package.uninstall_icon", "An icon that uninstalls the program", "In its drawer", usual) }
    weak(ui, "Made on the user's Amiga, for the drawer and for programs that don't bring their own.");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.for")), get(p, &format!("{at}.picture"))], name: format!("Icon for {}", get(p, &format!("{at}.for"))), ..Default::default() };
    let (add, i) = f.list(ui, "icon", "icon", 129.0, &[("For", 1.0), ("Picture", 1.0)], &line, &["Add"]);
    if add.is_some() {
        let first = !(0..count(f.p, "icon")).any(|i| get(f.p, &format!("icon.{i}.for")) == "{drawer}");
        f.p.add("icon", &[("for", if first { "{drawer}" } else { "{drawer}/" }.into()), ("picture", "".into())]);
    }
    let Some(i) = i else { return };
    let of = format!("icon.{i}");
    f.text(ui, &format!("{of}.for"), "Icon for", "{drawer} is the program's drawer, and {drawer}/Name a file in it", "{drawer}", true);
    f.file(ui, &format!("{of}.picture"), "Picture", "A PNG, or a finished .info file", true);
    crate::system::component(ui, f, &of);
    if get(f.p, &format!("{of}.picture")).to_ascii_lowercase().ends_with(".info") { weak(ui, "A finished icon stays as it is."); return }
    f.file(ui, &format!("{of}.selected"), "When selected", "Another picture for when it is clicked", false);
    if get(f.p, &format!("{of}.for")) == "{drawer}" { return }
    let document = |p: &Project| get(p, &format!("{of}.type")) == "project";
    let was = document(f.p);
    f.choice(ui, &format!("{of}.type"), "Kind", "", &[("tool", "A program"), ("project", "A document"), ("drawer", "A drawer")]);
    // A document always needs the program that opens it.
    if !was && document(f.p) && get(f.p, &format!("{of}.tool")).is_empty() { f.p.set(&format!("{of}.tool"), Some("SYS:Utilities/MultiView".into())) }
    if get(f.p, &format!("{of}.type")) == "project" { f.text(ui, &format!("{of}.tool"), "Opened with", "", "SYS:Utilities/MultiView", true) }
    f.lines(ui, &format!("{of}.tooltypes"), "Tooltypes", "One in each line", "");
    f.number(ui, &format!("{of}.stack"), "Stack", "In bytes, for a program that needs more than usual", "as usual");
}

fn needs(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Requirements");
    weak(ui, "The installer looks for these before anything is changed. \"Check\" finds out what your programs need.");
    let kind_of = |p: &Project, at: &str| { let has = |k: &str| p.doc.as_ref().is_some_and(|d| d.has(&format!("{at}.{k}"))); if has("memory") { "memory" } else if has("file") { "file" } else { "library" } };
    let line = |p: &Project, at: &str| {
        let k = kind_of(p, at);
        let what = if k == "memory" { format!("{} MB of memory", get(p, &format!("{at}.memory"))) } else { format!("{} {}", get(p, &format!("{at}.{k}")), get(p, &format!("{at}.version"))) };
        Row { cells: vec![what, if k == "memory" || yes(p, &format!("{at}.later")) != Some(true) { "Needed to install" } else if yes(p, &format!("{at}.optional")) == Some(true) { "Optional" } else { "Can come later" }.into()], ..Default::default() }
    };
    let (add, i) = f.list(ui, "requires", "requirement", 129.0, &[("What", 3.0), ("When", 2.0)], &line, &["Add library", "Add file", "Add memory"]);
    match add {
        Some(0) => f.p.add("requires", &[("library", "".into()), ("later", true.into())]),
        Some(1) => f.p.add("requires", &[("file", "".into()), ("later", true.into())]),
        Some(_) => f.p.add("requires", &[("memory", Val::Number(64))]),
        None => {}
    }
    if let Some(i) = i {
        let of = format!("requires.{i}");
        let kind = kind_of(f.p, &of);
        if kind == "memory" {
            f.number(ui, &format!("{of}.memory"), "Memory in MB", "", "");
        } else {
            f.text(ui, &format!("{of}.{kind}"), if kind == "file" { "File" } else { "Library" }, "", if kind == "file" { "FONTS:x.font" } else { "name.library" }, true);
            f.text(ui, &format!("{of}.version"), "Version", "This one or newer", "any", false);
            f.choice(ui, &format!("{of}.later"), "If it is missing", "", &[("false", "Nothing can be installed"), ("true", "The user can install it later")]);
            if yes(f.p, &format!("{of}.later")) == Some(true) {
                f.text(ui, &format!("{of}.note"), "Note", "What it is, or where to get it. It can have a link: [text](https://address)", "", false);
                f.check(ui, &format!("{of}.optional"), "The program also works without it", "", false);
download(ui, f, &of);
            }
        }
        f.amigas(ui, &format!("{of}.only_on"), "Other Amigas don't need it");
    }
    react::title(ui, "Not needed");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.name")), get(p, &format!("{at}.reason"))], ..Default::default() };
    let (add, i) = f.list(ui, "ignore", "name", 78.0, &[("Name", 2.0), ("Reason", 3.0)], &line, &["Add"]);
    if add.is_some() { f.p.add("ignore", &[("name", "".into()), ("reason", "".into())]) }
    if let Some(i) = i {
        f.text(ui, &format!("ignore.{i}.name"), "Name", "A name that the check found in your programs, and that nobody needs", "", true);
        f.text(ui, &format!("ignore.{i}.reason"), "Reason", "", "", true);
    }
}

/// For a requirement that can come later.
fn download(ui: &mut Ui, f: &mut Form, of: &str) {
    let at = format!("{of}.download");
    let was = f.p.doc.as_ref().is_some_and(|d| d.has(&at));
    row(ui, "", "", |ui, _| {
        let mut on = was;
        react::check(ui, &mut on, "The installer can download it", "").on_hover_text("Only if the user wants that. Make sure that its licence allows it");
        if on != was { f.p.set(&at, on.then(|| Val::Table(vec![("from".into(), "https://".into()), ("sha256".into(), "".into()), ("size".into(), Val::Number(0))]))) }
    });
    if !was { return }
    f.text(ui, &format!("{at}.from"), "Address", "Of the file itself, not of a page about it. The file there must never change, or its checksum is wrong", "https://...", true);
    row(ui, "", "", |ui, _| if react::button(ui, "_Read size and checksum...", true).on_hover_text("Download the file yourself first, then choose it here").clicked() { f.pick = Some(Want::Sum(at.clone())) });
    f.number(ui, &format!("{at}.size"), "Size in bytes", "", "");
    f.text(ui, &format!("{at}.sha256"), "Checksum", "SHA-256. The installer uses the download only if it is exactly this file", "64 digits and letters", true);
    f.text(ui, &format!("{at}.file"), "In the archive", "Its name in an .lha, for example Libs/x.library", "none: the download is the file itself", false);
    f.text(ui, &format!("{at}.to"), "Goes to", "", "where it is looked for", false);
}

fn earlier(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Old installations");
    weak(ui, "Alpaca updates its own installations automatically. Use this if your program was distributed without Alpaca before.");
    let was = f.p.doc.as_ref().is_some_and(|d| d.has("earlier"));
    let mut on = was;
    react::check(ui, &mut on, "Look for an installation made without Alpaca", "");
    if on != was { if on { f.p.set("earlier.program", Some("".into())) } else { f.p.remove("earlier") } return }
    if on {
        f.text(ui, "earlier.program", "Program", "The name it had then, in its drawer. AmigaOS remembers where a program of this name was started last", "MyProgram", true);
        f.lines(ui, "earlier.files", "Files beside it", "They have to be there too, because other programs can have the same name. One in each line", "data/levels.dat");
        f.lines(ui, "earlier.remove", "Remove", "Files and drawers that nobody needs any more. A copy stays. One in each line", "");
        f.lines(ui, "earlier.startup", "Startup blocks", "Names of blocks that the old installer made in S:User-Startup, as they stand after ;BEGIN", "");
        weak(ui, "The window shows the drawer it found and offers to update it. The user can choose another one.");
    }
    react::title(ui, "What belongs to the user");
    weak(ui, "Settings and saved games that your program makes. Uninstalling deletes the program's drawer, and offers to copy these files to another place first. Without an uninstaller, the installer names them, so that the user can copy them before deleting the drawer.");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.path"))], ..Default::default() };
    let (add, i) = f.list(ui, "settings", "file or drawer", 129.0, &[("", 1.0)], &line, &["Add"]);
    if add.is_some() { f.p.add("settings", &[("path", "{drawer}/".into())]) }
    if let Some(i) = i { f.text(ui, &format!("settings.{i}.path"), "File or drawer", "{drawer}/ is the program's drawer, and ENVARC: the place for settings", "{drawer}/saves", true) }
    react::title(ui, "Left behind outside the drawer");
    weak(ui, "Files and drawers that the installer doesn't make, but your program or an older version. Uninstalling shows them apart from the rest, and removes only what the user ticks.");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.path")), get(p, &format!("{at}.reason"))], ..Default::default() };
    let (add, i) = f.list(ui, "leftover", "left file or drawer", 78.0, &[("File or drawer", 1.0), ("What it is", 1.0)], &line, &["Add"]);
    if add.is_some() { f.p.add("leftover", &[("path", "ENVARC:".into())]) }
    if let Some(i) = i {
        f.text(ui, &format!("leftover.{i}.path"), "File or drawer", "A complete name. A drawer goes with everything in it", "ENVARC:MyProgram", true);
        f.text(ui, &format!("leftover.{i}.reason"), "What it is", "The user sees it beside the question", "The settings of version 1", false);
    }
    react::title(ui, "Settings with new names");
    weak(ui, "If this version calls its settings something else, the user's old file is changed to the new names. The old one stays as a copy.");
    let line = |p: &Project, at: &str| Row { cells: vec![get(p, &format!("{at}.file")), p.doc.as_ref().map_or(0, |d| d.pairs(&format!("{at}.names")).len()).to_string()], ..Default::default() };
    let (add, i) = f.list(ui, "convert", "settings file", 78.0, &[("File", 3.0), ("Names", 1.0)], &line, &["Add"]);
    if add.is_some() { f.p.add("convert", &[("file", "{drawer}/".into()), ("names", Val::Table(vec![("old".into(), "new".into())]))]) }
    let Some(i) = i else { return };
    f.text(ui, &format!("convert.{i}.file"), "File", "A text file with one setting in each line", "{drawer}/settings", true);
    f.names(ui, &format!("convert.{i}.names"), "Names", "old name -> new name, one in each line. Without a new name, the setting is taken out");
    f.text(ui, &format!("convert.{i}.separator"), "Between them", "What stands between a name and its value in the file: = or another character. A space means spaces and tabs", "=", false);
    crate::system::component(ui, f, &format!("convert.{i}"));
}

fn everything(ui: &mut Ui, p: &mut Project) {
    react::title(ui, "All settings");
    weak(ui, "This is the file alpaca.toml. You can change everything here, too, and the guide explains each setting. Comments and the order of the lines are kept.");
    let mut t = p.toml.text().to_string();
    react::scroll(ui, "all settings", true, true, |ui| {
        let r = react::edit(ui, TextEdit::multiline(&mut t).code_editor().desired_width(f32::INFINITY).desired_rows(38));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "The settings file"));
        if r.changed() { p.set_all(t) }
    });
}
