//! The settings in the middle of the window. Each field reads the settings file and writes into it, so there is no second copy.
use crate::project::Project;
use crate::{Section, Studio, Want, bad, size};
use alpaca::check::{Finding, report};
use alpaca::edit::Val;
use eframe::egui::{self, Color32, Id, RichText, Ui, vec2};

/// The room for the three buttons of a list, right of a field.
const SIDE: f32 = 116.0;

/// A name on the left, and what belongs to it on the right.
pub fn row<R>(ui: &mut Ui, name: &str, help: &str, add: impl FnOnce(&mut Ui, Id) -> R) -> R {
    ui.horizontal(|ui| {
        let r = ui.allocate_ui_with_layout(vec2(140.0, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(140.0);
            let l = ui.add(egui::Label::new(name).truncate());
            if help.is_empty() { l.id } else { l.on_hover_text(help).id }
        });
        add(ui, r.inner)
    }).inner
}
/// A reminder, as long as the identifier is the one that Alpaca made up.
pub fn example_id(ui: &mut Ui, id: &str) {
    if id.starts_with("org.example.") { row(ui, "", "", |ui, _| ui.label(RichText::new("Change this to an address of yours before the first release.").color(bad(ui)))); }
}
fn weak(ui: &mut Ui, t: impl Into<String>) { ui.add(egui::Label::new(RichText::new(t).weak()).wrap()); }
fn get(p: &Project, path: &str) -> String { p.doc.as_ref().and_then(|d| d.text(path)).unwrap_or_default() }
fn count(p: &Project, path: &str) -> usize { p.doc.as_ref().map_or(0, |d| d.count(path)) }
fn yes(p: &Project, path: &str) -> Option<bool> { p.doc.as_ref().and_then(|d| d.yes(path)) }

/// needed: an empty one stays in the file, so the reader sees that something is missing there.
fn field(ui: &mut Ui, p: &mut Project, path: &str, hint: &str, wide: f32, needed: bool, label: Id) {
    let mut t = get(p, path);
    let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text(hint).desired_width(wide)).labelled_by(label);
    if r.changed() { p.set(path, (needed || !t.is_empty()).then(|| t.as_str().into())) }
}
fn text(ui: &mut Ui, p: &mut Project, path: &str, name: &str, help: &str, hint: &str, needed: bool) {
    row(ui, name, help, |ui, l| { let w = ui.available_width() - 6.0; field(ui, p, path, hint, w, needed, l) });
}
fn file(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>, path: &str, name: &str, help: &str, needed: bool) {
    row(ui, name, help, |ui, l| {
        let w = ui.available_width() - 90.0;
        field(ui, p, path, "", w, needed, l);
        let b = ui.button("Choose...");
        b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Choose {name}")));
        if b.clicked() { *pick = Some(Want::Set(path.into())) }
    });
}
/// usual: what it means if the setting isn't there. Choosing that removes the setting.
fn check(ui: &mut Ui, p: &mut Project, path: &str, name: &str, help: &str, usual: bool) {
    let mut on = yes(p, path).unwrap_or(usual);
    let r = ui.checkbox(&mut on, name);
    let changed = r.changed();
    if !help.is_empty() { r.on_hover_text(help); }
    if changed { p.set(path, (on != usual).then_some(Val::Yes(on))) }
}
/// The first choice is what it means without the setting.
fn choice(ui: &mut Ui, p: &mut Project, path: &str, name: &str, help: &str, choices: &[(&str, &str)]) {
    row(ui, name, help, |ui, l| pick_one(ui, p, path, choices, 260.0, l));
}
fn pick_one(ui: &mut Ui, p: &mut Project, path: &str, choices: &[(&str, &str)], wide: f32, label: Id) {
    let now = yes(p, path).map(|b| b.to_string()).or(p.doc.as_ref().and_then(|d| d.text(path))).unwrap_or(choices[0].0.into());
    let shown = choices.iter().find(|c| c.0 == now).map_or(now.as_str(), |c| c.1);
    egui::ComboBox::from_id_salt(path).width(wide).selected_text(shown).show_ui(ui, |ui| for (i, (value, t)) in choices.iter().enumerate() {
        if ui.selectable_label(*value == now, *t).clicked() { p.set(path, (i > 0).then(|| match *value { "true" => true.into(), "false" => false.into(), v => v.into() })) }
    }).response.labelled_by(label);
}
/// A list of texts, one in each line. While it is being written its empty lines stay.
fn list(ui: &mut Ui, p: &mut Project, path: &str, name: &str, help: &str, hint: &str) {
    row(ui, name, help, |ui, l| {
        let id = ui.scope_id().with(("list", path));
        let saved = p.doc.as_ref().map(|d| d.list(path)).unwrap_or_default();
        let full = |t: &str| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect::<Vec<_>>();
        let mut t = ui.data(|d| d.get_temp::<String>(id)).filter(|t| full(t) == saved).unwrap_or_else(|| saved.join("\n"));
        let w = ui.available_width() - 6.0;
        if ui.add(egui::TextEdit::multiline(&mut t).hint_text(hint).desired_rows(2).desired_width(w)).labelled_by(l).changed() {
            let new = full(&t);
            p.set(path, (!new.is_empty()).then_some(Val::List(new)));
            ui.data_mut(|d| d.insert_temp(id, t));
        }
    });
}
/// Buttons for one of a list. Returns true if the list has changed, so that the rest is drawn the next time.
fn order(ui: &mut Ui, p: &mut Project, of: &str, i: usize, what: &str) -> bool {
    let n = count(p, of);
    let button = |ui: &mut Ui, t: &str, on: bool, about: String| {
        let r = ui.add_enabled(on, egui::Button::new(t).small());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, &about));
        r.on_hover_text(&about).clicked()
    };
    if button(ui, "\u{2191}", i > 0, format!("Move {what} up")) { p.swap(of, i - 1); return true }
    if button(ui, "\u{2193}", i + 1 < n, format!("Move {what} down")) { p.swap(of, i); return true }
    if button(ui, "\u{2715}", true, format!("Remove {what}")) { p.remove(&format!("{of}.{i}")); return true }
    false
}
fn group(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut Ui)) {
    ui.push_id(id, |ui| egui::Frame::group(ui.style()).show(ui, |ui| { ui.set_min_width(ui.available_width()); add(ui) }));
    ui.add_space(4.0);
}
fn title(ui: &mut Ui, t: &str, about: &str) { ui.add_space(8.0); ui.heading(t); if !about.is_empty() { weak(ui, about) } ui.add_space(4.0); }

const PLACES: [(&str, &str); 9] = [("{drawer}", "The program's own drawer"), ("LIBS:", "Libraries"), ("SOBJS:", "Shared objects (.so)"), ("C:", "Shell commands"), ("DEVS:", "Devices"), ("FONTS:", "Fonts"), ("LOCALE:", "Catalogs"), ("ENVARC:", "Settings"), ("SYS:", "Other places on the system volume")];

impl Studio {
    pub fn settings(&mut self, ui: &mut Ui) {
        let Some(mut p) = self.project.take() else { return };
        let mut pick = None;
        if self.section == Section::Text { everything(ui, &mut p) } else if self.section != Section::Build {
            egui::ScrollArea::vertical().id_salt(self.section as usize).auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 12.0);
                if p.doc.is_none() { ui.colored_label(bad(ui), "The settings file has a mistake, so its settings can't be shown. Correct it in \"All settings\"."); return }
                match self.section {
                    Section::Program => program(ui, &mut p, &mut pick),
                    Section::Files => files(ui, &mut p, &mut pick),
                    Section::Pages => pages(ui, &mut p, &mut pick, &mut self.page),
                    Section::Look => look(ui, &mut p, &mut pick),
                    Section::Needs => needs(ui, &mut p),
                    Section::Earlier => earlier(ui, &mut p),
                    Section::Build | Section::Text => {}
                }
                ui.add_space(30.0);
            });
        }
        let page = self.page;
        self.project = Some(p);
        if self.section == Section::Build { self.finish(ui) }
        if self.section == Section::Pages && ui.ctx().input(|i| i.pointer.any_click()) { self.show_page(page) }
        if let Some(w) = pick { self.pick(w) }
    }

    fn finish(&mut self, ui: &mut Ui) {
        let free = self.busy.is_none();
        title(ui, "Check and build", "Both save the changes first.");
        ui.horizontal(|ui| {
            if ui.add_enabled(free, egui::Button::new("Look for missing files")).clicked() { self.check(None) }
            if ui.add_enabled(free, egui::Button::new("Compare with a test run...")).on_hover_text("The file that AlpacaTrace wrote on a test Amiga. It shows what the program really opened").clicked() { self.pick(Want::Trace) }
        });
        ui.add_space(6.0);
        if ui.add_enabled(free, egui::Button::new(RichText::new("Make the installer").size(16.0)).min_size(vec2(220.0, 36.0))).clicked() { self.build() }
        ui.add_space(10.0);
        let red = bad(ui);
        egui::ScrollArea::vertical().id_salt("results").auto_shrink(false).show(ui, |ui| {
            match &self.built {
                Some(Ok(l)) => {
                    ui.colored_label(crate::GOOD, "The installer is made:");
                    for t in l { ui.add(egui::Label::new(t).wrap()); }
                    if ui.button("Open its folder").clicked() && let Some(p) = &self.project { show_folder(&p.root) }
                }
                Some(Err(e)) => { ui.add(egui::Label::new(RichText::new(e).color(red)).wrap()); }
                None => {}
            }
            let mut add: Option<(&str, String)> = None;
            match &self.checked {
                Some(Ok(l)) => {
                    let missing: Vec<_> = l.iter().filter_map(|f| if let Finding::Missing { name, by, certain } = f { Some((name, by, *certain)) } else { None }).collect();
                    for (certain, about) in [(true, "These are missing. Programs in the package can't start without them:"), (false, "Perhaps these are missing. A program has their names in it, but it may work without them:")] {
                        if !missing.iter().any(|m| m.2 == certain) { continue }
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(about).wrap());
                        for (name, by, _) in missing.iter().filter(|m| m.2 == certain) {
                            group(ui, name, |ui| {
                                ui.horizontal_wrapped(|ui| { ui.strong(*name); weak(ui, format!("for {}", by.join(", "))) });
                                ui.horizontal(|ui| {
                                    if ui.button("The user needs it").on_hover_text("Adds it to the requirements. The installer then tells the user if it is missing").clicked() { add = Some(("requires", name.to_string())) }
                                    if ui.button("It isn't needed").clicked() { add = Some(("ignore", name.to_string())) }
                                });
                            });
                        }
                    }
                    let rest: Vec<Finding> = l.iter().filter_map(|f| match f { Finding::Missing { .. } => None, Finding::Note(t) => Some(Finding::Note(t.clone())), Finding::Opened(t) => Some(Finding::Opened(t.clone())), Finding::Sought(t) => Some(Finding::Sought(t.clone())) }).collect();
                    if !rest.is_empty() || missing.is_empty() { ui.add(egui::Label::new(report(&rest).0).wrap()); }
                }
                Some(Err(e)) => { ui.add(egui::Label::new(RichText::new(e).color(red)).wrap()); }
                None => {}
            }
            if let (Some((what, name)), Some(p)) = (add, &mut self.project) {
                if what == "requires" { p.add(what, &[("library", name.as_str().into()), ("later", true.into())]) } else { p.add(what, &[("name", name.as_str().into()), ("reason", "The program works without it".into())]) }
                if let Some(Ok(l)) = &mut self.checked { l.retain(|f| !matches!(f, Finding::Missing { name: n, .. } if *n == name)) }
            }
        });
    }
}

pub fn show_folder(f: &std::path::Path) {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(program).arg(f).spawn();
}

fn program(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>) {
    title(ui, "Program", "");
    text(ui, p, "package.name", "Name", "As the user sees it", "My Program", true);
    text(ui, p, "package.version", "Version", "major.minor, or with a third number", "1.0", true);
    text(ui, p, "package.drawer", "Drawer", "The name of the drawer that the program gets", "MyProgram", true);
    text(ui, p, "package.id", "Identifier", "Updating and uninstalling use it, so never change it after the first release", "io.github.yourname.yourprogram", true);
    example_id(ui, &get(p, "package.id"));
    let part_of = p.doc.as_ref().is_some_and(|d| d.has("part_of"));
    if part_of { weak(ui, format!("It goes into the drawer of {}: [part_of] in \"All settings\".", get(p, "part_of.name"))) }
    title(ui, "The installer", "");
    row(ui, "Make", "The .lha holds the installer and its icon", |ui, _| {
        let was = p.doc.as_ref().map(|d| d.list("output.make")).filter(|l| !l.is_empty()).unwrap_or(vec!["file".into()]);
        let (mut one, mut lha) = (was.iter().any(|k| k == "file"), was.iter().any(|k| k == "lha"));
        let changed = ui.checkbox(&mut one, "The installer alone").changed() | ui.checkbox(&mut lha, "An .lha with it").changed();
        if changed && (one || lha) { p.set("output.make", Some(Val::List([(one, "file"), (lha, "lha")].iter().filter(|x| x.0).map(|x| x.1.into()).collect()))) }
    });
    text(ui, p, "output.name", "Its name", "What comes after Install_. Without it, that is the name of the drawer", &get(p, "package.drawer"), false);
    row(ui, "Date of the files", "All files get this date, so the same files always make the same installer. Without it each file keeps its own", |ui, l| {
        let id = ui.scope_id().with("date");
        let now = get(p, "package.date");
        let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or(now.clone());
        let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text("2026-12-28").desired_width(110.0)).labelled_by(l);
        if r.changed() { if t.is_empty() { p.set("package.date", None) } else if t.len() >= 10 && Val::Date(t.clone()) != Val::Date(now.clone()) { p.set("package.date", Some(Val::Date(t.clone()))) } }
        if r.has_focus() { ui.data_mut(|d| { d.insert_temp(id, t); }) } else { ui.data_mut(|d| d.remove::<String>(id)) }
    });
    file(ui, p, pick, "package.manual", "Manual installation", "A text for people who unpack the installer and install the files themselves. Without it, Alpaca writes one", false);
    title(ui, "On the user's Amiga", "");
    text(ui, p, "package.place", "Fixed place", "Only for things that always go to the same place. The user isn't asked then", "none: the user chooses the drawer", false);
    choice(ui, p, "package.backups", "Replaced files", "Files of others that are replaced, changed or removed", &[("false", "Keep no copies"), ("true", "Keep a copy beside the new file"), ("ask", "Ask the user")]);
    choice(ui, p, "package.restart", "Restart", "", &[("auto", "Alpaca finds out if it is needed"), ("none", "Never"), ("warm", "Always, warm"), ("cold", "Always, cold")]);
    check(ui, p, "package.uninstall", "It can be uninstalled", "Leave this out only for what the Amiga may need to start, such as a graphics driver", true);
}

fn files(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>) {
    title(ui, "Files", "With more than one component, the user can choose what to install.");
    for c in 0..count(p, "component") {
        let of = format!("component.{c}");
        group(ui, &of, |ui| {
            let mut moved = false;
            ui.horizontal(|ui| {
                let w = ui.available_width() - SIDE;
                ui.allocate_ui_with_layout(vec2(w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_width(w); ui.add(egui::Label::new(RichText::new(get(p, &format!("{of}.name"))).strong()).truncate()) });
                moved = order(ui, p, "component", c, "this component");
            });
            if moved { return }
            text(ui, p, &format!("{of}.name"), "Name", "", "", true);
            text(ui, p, &format!("{of}.description"), "Description", "", "", false);
            text(ui, p, &format!("{of}.id"), "Identifier", "Keep it in every version: updates use it", "a-z, 0-9 and -", true);
            ui.horizontal_wrapped(|ui| {
                check(ui, p, &format!("{of}.required"), "Always installed", "The user can't leave it out", false);
                if yes(p, &format!("{of}.required")) != Some(true) { check(ui, p, &format!("{of}.selected"), "Chosen at first", "", true) }
            });
            text(ui, p, &format!("{of}.drawer"), "Own drawer", "If this component goes to another place than the program, for example Work:SDK. The user can change it. Its files then go to {component}", "none", false);
            let list = format!("{of}.files");
            for i in 0..count(p, &list) {
                ui.separator();
                let f = format!("{list}.{i}");
                let mut moved = false;
                row(ui, "Files", "A file, or a pattern: * means any name, and ** goes into folders too", |ui, l| {
                    let w = ui.available_width() - SIDE;
                    field(ui, p, &format!("{f}.from"), "files/**", w, true, l);
                    moved = order(ui, p, &list, i, "these files");
                });
                if moved { break }
                row(ui, "Go to", "", |ui, l| {
                    let own = !get(p, &format!("{of}.drawer")).is_empty();
                    let w = ui.available_width() - SIDE;
                    field(ui, p, &format!("{f}.to"), "{drawer}", w, false, l);
                    ui.menu_button("Places", |ui| {
                        if own && ui.button("{component}   This component's own drawer").clicked() { p.set(&format!("{f}.to"), Some("{component}".into())) }
                        for (n, about) in PLACES { if ui.button(format!("{n}   {about}")).clicked() { p.set(&format!("{f}.to"), (n != "{drawer}").then(|| n.into())) } }
                    });
                });
                row(ui, "Protection bits", "Programs get rwed, scripts srwed and other files rw-d, unless you say something else", |ui, l| {
                    pick_one(ui, p, &format!("{f}.protect"), &[("", "Alpaca decides"), ("rwed", "rwed: a program"), ("rwd", "rw-d: no program"), ("srwed", "srwed: a script"), ("prwed", "prwed: a pure command")], 170.0, l);
                    pick_one(ui, p, &format!("{f}.replace"), &[("", "Replace: as usual"), ("always", "Replace always"), ("older", "Replace older ones"), ("never", "Never replace")], 170.0, l);
                });
                match p.found.get(&get(p, &format!("{f}.from"))) {
                    None => weak(ui, "Looking for the files..."),
                    Some(Err(e)) => { let c = bad(ui); ui.add(egui::Label::new(RichText::new(e).color(c)).wrap()); }
                    Some(Ok(l)) if l.is_empty() => { let c = bad(ui); ui.colored_label(c, "There are no such files."); }
                    Some(Ok(l)) => {
                        let bytes = l.iter().map(|f| f.1).sum();
                        egui::CollapsingHeader::new(format!("{} {}, {}", l.len(), if l.len() == 1 { "file" } else { "files" }, size(bytes))).id_salt(&f).show(ui, |ui| {
                            for (n, s) in l.iter().take(300) { ui.horizontal(|ui| { ui.add_sized([90.0, 16.0], egui::Label::new(RichText::new(size(*s)).weak())); ui.label(n); }); }
                            if l.len() > 300 { weak(ui, format!("and {} more", l.len() - 300)) }
                        });
                    }
                }
            }
            ui.horizontal(|ui| {
                if ui.button("Add a folder...").clicked() { *pick = Some(Want::Folder(c)) }
                if ui.button("Add files...").clicked() { *pick = Some(Want::Files(c)) }
            });
        });
    }
    if ui.button("Add a component").clicked() {
        let n = count(p, "component");
        let id = (n + 1..).map(|i| format!("part{i}")).find(|id| !(0..n).any(|c| get(p, &format!("component.{c}.id")) == *id)).unwrap();
        p.add("component", &[("id", id.as_str().into()), ("name", "New component".into()), ("files", Val::List(Vec::new()))]);
    }
}

fn kind_name(k: &str) -> &'static str { match k { "text" => "Text", "licence" => "Licence", "form" => "Questions", "progress" => "Under the progress bar", "finish" => "Last page", _ => "?" } }
fn new_page(p: &mut Project, kind: &str) {
    if kind == "form" {
        p.add("page", &[("type", "form".into()), ("title", "Settings".into())]);
        let n = count(p, "page") - 1;
        add_question(p, n);
        return;
    }
    let (name, start) = match kind { "licence" => ("licence.txt", ""), "progress" => ("legal.md", "All trademarks belong to their owners.\n"), "finish" => ("finish.md", "# Finished\n\nDouble-click the program's icon to start it.\n"), _ => ("page.md", "# A new page\n\nWrite your text here.\n") };
    let (a, b) = name.split_once('.').unwrap();
    let file = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{a}-{n}.{b}") }).find(|f| !p.root.join(f).exists() && !p.texts.contains_key(&p.root.join(f))).unwrap();
    p.add("page", &[("type", kind.into()), ("file", file.as_str().into())]);
    if p.text(&file).is_ok() { p.set_text(&file, start.into()) }
}
fn add_question(p: &mut Project, page: usize) {
    let taken: Vec<String> = p.settings.iter().flat_map(|s| s.pages.iter().flat_map(|g| g.fields.iter().map(|f| f.id.clone()))).collect();
    let id = (1..).map(|n| format!("answer{n}")).find(|i| !taken.contains(i)).unwrap();
    p.add(&format!("page.{page}.field"), &[("id", id.as_str().into()), ("label", "Question".into()), ("type", "text".into())]);
}
fn pages(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>, page: &mut usize) {
    title(ui, "Pages", "In this order. Alpaca adds the pages for components, the drawer and the installation itself.");
    let n = count(p, "page");
    *page = (*page).min(n.saturating_sub(1));
    for i in 0..n {
        let of = format!("page.{i}");
        let kind = get(p, &format!("{of}.type"));
        let name = p.settings.as_ref().and_then(|s| s.pages.get(i)).map(|g| g.title.clone().unwrap_or_else(|| alpaca::pages::usual_title(g.kind).into())).unwrap_or_default();
        let mut moved = false;
        ui.push_id(i, |ui| ui.horizontal(|ui| {
            let w = ui.available_width() - SIDE;
            let r = ui.add_sized([w, 24.0], egui::Button::selectable(*page == i, format!("{name}   ({})", kind_name(&kind).to_lowercase())).right_text(""));
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *page == i, format!("Page {name}")));
            if r.clicked() { *page = i }
            moved = order(ui, p, "page", i, &format!("page {name}"));
        }));
        if moved { return }
    }
    ui.menu_button("Add a page", |ui| for k in ["text", "licence", "form", "progress", "finish"] {
        // There can be only one of these.
        let there = ["progress", "finish"].contains(&k) && (0..n).any(|i| get(p, &format!("page.{i}.type")) == k);
        if ui.add_enabled(!there, egui::Button::new(kind_name(k))).clicked() { new_page(p, k); *page = count(p, "page") - 1 }
    });
    if n > 0 {
        let of = format!("page.{page}");
        ui.separator();
        text(ui, p, &format!("{of}.title"), "Title", "In the list on the left", &p.settings.as_ref().and_then(|s| s.pages.get(*page)).map(|g| alpaca::pages::usual_title(g.kind)).unwrap_or("").to_string(), false);
        if get(p, &format!("{of}.type")) == "form" { questions(ui, p, *page) } else { page_text(ui, p, pick, &of) }
    }
    title(ui, "Other people's licences", "For code of others in your program. They are shown behind \"Licences\", and the user doesn't have to agree to them.");
    for i in 0..count(p, "licence") {
        let of = format!("licence.{i}");
        let mut moved = false;
        group(ui, &of, |ui| {
            row(ui, "What it is for", "", |ui, l| { let w = ui.available_width() - SIDE; field(ui, p, &format!("{of}.name"), "zlib", w, true, l); moved = order(ui, p, "licence", i, "this licence") });
            if !moved { file(ui, p, pick, &format!("{of}.file"), "File", "", true) }
        });
        if moved { return }
    }
    if ui.button("Add a licence").clicked() { p.add("licence", &[("name", "".into()), ("file", "".into())]) }
}
fn page_text(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>, of: &str) {
    file(ui, p, pick, &format!("{of}.file"), "File", "A .md file can have headings, bold text, lists, links and pictures. Any other file is shown as it is", true);
    let f = get(p, &format!("{of}.file"));
    if f.is_empty() { return }
    match p.text(&f).map(String::from) {
        Err(e) => { let c = bad(ui); ui.colored_label(c, e); }
        Ok(mut t) => {
            if f.to_ascii_lowercase().ends_with(".md") { weak(ui, "# Title   ## Heading   **bold**   *italic*   - list   [text](https://address)   ![](picture.png)") }
            let w = ui.available_width();
            let r = ui.add(egui::TextEdit::multiline(&mut t).id_salt(&f).desired_rows(16).desired_width(w));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "Text of the page"));
            if r.changed() { p.set_text(&f, t) }
        }
    }
}
fn questions(ui: &mut Ui, p: &mut Project, page: usize) {
    text(ui, p, &format!("page.{page}.intro"), "Introduction", "One line above the questions", "", false);
    let list_of = format!("page.{page}.field");
    let n = count(p, &list_of);
    for i in 0..n {
        let of = format!("{list_of}.{i}");
        let mut moved = false;
        group(ui, &of, |ui| {
            row(ui, "Question", "", |ui, l| { let w = ui.available_width() - SIDE; field(ui, p, &format!("{of}.label"), "", w, true, l); moved = order(ui, p, &list_of, i, "this question") });
            if moved { return }
            text(ui, p, &format!("{of}.id"), "Identifier", "{identifier} stands for the answer in text files, startup lines and so on", "a-z, 0-9 and -", true);
            let kind = get(p, &format!("{of}.type"));
            row(ui, "Answer", "", |ui, l| {
                let mut new = kind.clone();
                egui::ComboBox::from_id_salt(&of).width(260.0).selected_text(match kind.as_str() { "text" => "Text", "check" => "Yes or no", "choice" => "One of a list", k => k }).show_ui(ui, |ui| for (k, t) in [("text", "Text"), ("check", "Yes or no"), ("choice", "One of a list")] { ui.selectable_value(&mut new, k.into(), t); }).response.labelled_by(l);
                if new != kind {
                    p.set(&format!("{of}.default"), None);
                    p.set(&format!("{of}.choices"), (new == "choice").then(|| Val::List(vec!["First".into(), "Second".into()])));
                    p.set(&format!("{of}.type"), Some(new.as_str().into()));
                }
            });
            match kind.as_str() {
                "check" => choice(ui, p, &format!("{of}.default"), "At first", "", &[("", "No"), ("yes", "Yes")]),
                "choice" => { list(ui, p, &format!("{of}.choices"), "Choices", "One in each line, 2 to 30", ""); text(ui, p, &format!("{of}.default"), "At first", "One of the choices", "the first one", false) }
                _ => { text(ui, p, &format!("{of}.default"), "At first", "", "", false); check(ui, p, &format!("{of}.required"), "It can't be left empty", "", false) }
            }
        });
        if moved { return }
    }
    if ui.add_enabled(n < 8, egui::Button::new("Add a question")).on_disabled_hover_text("A page can have 8").clicked() { add_question(p, page) }
}

fn look(ui: &mut Ui, p: &mut Project, pick: &mut Option<Want>) {
    title(ui, "Pictures", "PNG files.");
    file(ui, p, pick, "look.banner", "Banner", "Across the top of the window, 680 pixels wide or a little more", false);
    file(ui, p, pick, "look.icon", "Installer's icon", "In the .lha. Without it, there is one that Alpaca brings", false);
    title(ui, "Icons", "Made on the user's Amiga, for the drawer and for programs that don't bring their own.");
    for i in 0..count(p, "icon") {
        let of = format!("icon.{i}");
        let mut moved = false;
        group(ui, &of, |ui| {
            row(ui, "Icon for", "{drawer} is the program's drawer, and {drawer}/Name a file in it", |ui, l| { let w = ui.available_width() - SIDE; field(ui, p, &format!("{of}.for"), "{drawer}", w, true, l); moved = order(ui, p, "icon", i, "this icon") });
            if moved { return }
            file(ui, p, pick, &format!("{of}.picture"), "Picture", "A PNG, or a finished .info file", true);
            if get(p, &format!("{of}.picture")).to_ascii_lowercase().ends_with(".info") { weak(ui, "A finished icon stays as it is."); return }
            file(ui, p, pick, &format!("{of}.selected"), "When selected", "Another picture for when it is clicked", false);
            if get(p, &format!("{of}.for")) == "{drawer}" { return }
            choice(ui, p, &format!("{of}.type"), "Kind", "", &[("tool", "A program"), ("project", "A document"), ("drawer", "A drawer")]);
            if get(p, &format!("{of}.type")) == "project" { text(ui, p, &format!("{of}.tool"), "Opened with", "", "SYS:Utilities/MultiView", false) }
            list(ui, p, &format!("{of}.tooltypes"), "Tooltypes", "One in each line", "");
        });
        if moved { return }
    }
    if ui.button("Add an icon").clicked() {
        let first = !(0..count(p, "icon")).any(|i| get(p, &format!("icon.{i}.for")) == "{drawer}");
        p.add("icon", &[("for", if first { "{drawer}" } else { "{drawer}/" }.into()), ("picture", "".into())]);
    }
}

fn needs(ui: &mut Ui, p: &mut Project) {
    title(ui, "Requirements", "The installer looks for these before anything is changed. \"Check and build\" finds out what your programs need.");
    for i in 0..count(p, "requires") {
        let of = format!("requires.{i}");
        let has = |p: &Project, k: &str| p.doc.as_ref().is_some_and(|d| d.has(&format!("{of}.{k}")));
        let mut moved = false;
        group(ui, &of, |ui| {
            let kind = if has(p, "memory") { "memory" } else if has(p, "file") { "file" } else { "library" };
            row(ui, match kind { "memory" => "Memory", "file" => "File", _ => "Library" }, "", |ui, l| {
                let w = ui.available_width() - SIDE;
                if kind == "memory" {
                    let mut n = get(p, &format!("{of}.memory")).parse::<i64>().unwrap_or(0);
                    if ui.add(egui::DragValue::new(&mut n).range(1..=2048).suffix(" MB")).labelled_by(l).changed() { p.set(&format!("{of}.memory"), Some(Val::Number(n))) }
                } else { field(ui, p, &format!("{of}.{kind}"), if kind == "file" { "FONTS:x.font" } else { "name.library" }, w, true, l) }
                moved = order(ui, p, "requires", i, "this requirement");
            });
            if moved || kind == "memory" { return }
            text(ui, p, &format!("{of}.version"), "Version", "This one or newer", "any", false);
            let later = yes(p, &format!("{of}.later")) == Some(true);
            choice(ui, p, &format!("{of}.later"), "If it is missing", "", &[("false", "Nothing can be installed"), ("true", "The user can install it later")]);
            if !later { return }
            text(ui, p, &format!("{of}.note"), "Note", "What it is, or where to get it. It can have a link: [text](https://address)", "", false);
            check(ui, p, &format!("{of}.optional"), "The program also works without it", "", false);
            if has(p, "download") { weak(ui, "The installer can download it: see \"All settings\".") }
        });
        if moved { return }
    }
    ui.horizontal(|ui| {
        if ui.button("Add a library").clicked() { p.add("requires", &[("library", "".into()), ("later", true.into())]) }
        if ui.button("Add a file").clicked() { p.add("requires", &[("file", "".into()), ("later", true.into())]) }
        if ui.button("Add memory").clicked() { p.add("requires", &[("memory", Val::Number(64))]) }
    });
    title(ui, "Not needed", "Names that the check found in your programs, and that nobody needs.");
    for i in 0..count(p, "ignore") {
        let of = format!("ignore.{i}");
        let mut moved = false;
        group(ui, &of, |ui| {
            row(ui, "Name", "", |ui, l| { let w = ui.available_width() - SIDE; field(ui, p, &format!("{of}.name"), "", w, true, l); moved = order(ui, p, "ignore", i, "this name") });
            if !moved { text(ui, p, &format!("{of}.reason"), "Why not", "", "", true) }
        });
        if moved { return }
    }
}

fn earlier(ui: &mut Ui, p: &mut Project) {
    title(ui, "Old installations", "Alpaca updates its own installations by itself. This is for a program that was distributed without Alpaca before.");
    let was = p.doc.as_ref().is_some_and(|d| d.has("earlier"));
    let mut on = was;
    ui.checkbox(&mut on, "Look for an installation made without Alpaca");
    if on != was { if on { p.set("earlier.program", Some("".into())) } else { p.remove("earlier") } return }
    if on {
        text(ui, p, "earlier.program", "Program", "The name it had then, in its drawer. AmigaOS remembers where a program of this name was started last", "MyProgram", true);
        list(ui, p, "earlier.files", "Files beside it", "They have to be there too, because other programs can have the same name. One in each line", "data/levels.dat");
        list(ui, p, "earlier.remove", "Remove", "Files and drawers that nobody needs any more. A copy stays. One in each line", "");
        list(ui, p, "earlier.startup", "Startup blocks", "Names of blocks that the old installer made in S:User-Startup, as they stand after ;BEGIN", "");
        weak(ui, "The window shows the drawer it found and offers to update it. The user can choose another one.");
    }
    title(ui, "What belongs to the user", "Settings and saved games that your program makes. Uninstalling asks whether to keep, copy or remove them.");
    for i in 0..count(p, "settings") {
        let mut moved = false;
        ui.push_id(i, |ui| row(ui, "File or drawer", "{drawer}/ is the program's drawer, and ENVARC: the place for settings", |ui, l| { let w = ui.available_width() - SIDE; field(ui, p, &format!("settings.{i}.path"), "{drawer}/saves", w, true, l); moved = order(ui, p, "settings", i, "this one") }));
        if moved { return }
    }
    if ui.button("Add one").clicked() { p.add("settings", &[("path", "{drawer}/".into())]) }
}

fn everything(ui: &mut Ui, p: &mut Project) {
    title(ui, "All settings", "The file alpaca.toml itself. Everything that has no form yet is changed here: menus, AmiDock, web addresses, assigns, startup lines, scripts, languages and more. README.md explains them.");
    let mut t = p.toml.text().to_string();
    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let r = ui.add(egui::TextEdit::multiline(&mut t).code_editor().desired_width(f32::INFINITY).desired_rows(30).text_color(if ui.visuals().dark_mode { Color32::from_gray(220) } else { Color32::from_gray(30) }));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "The settings file"));
        if r.changed() { p.set_all(t) }
    });
}
