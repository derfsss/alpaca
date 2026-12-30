//! The sections "System" and "Workbench": what the installer changes outside the program's drawer.
use crate::forms::{Form, count, get, weak};
use crate::project::Project;
use crate::react::{self, Row};
use alpaca::edit::Val;
use eframe::egui::Ui;

/// A list whose lines show these settings. Gives the way to the chosen one.
fn many(ui: &mut Ui, f: &mut Form, of: &str, what: &str, columns: &[(&str, f32, &str)], new: &[(&str, Val)]) -> Option<String> {
    let line = |p: &Project, at: &str| Row { cells: columns.iter().map(|c| { let t = get(p, &format!("{at}.{}", c.2)).replace('\n', " "); if t.is_empty() && of == "assign" && c.2 == "path" { "{drawer}".into() } else if t.is_empty() && of == "startup" && c.2 == "file" { "User-Startup".into() } else { t } }).collect(), name: format!("Entry {what} {}", get(p, &format!("{at}.{}", columns[0].2))), ..Default::default() };
    let (add, i) = f.list(ui, of, what, 78.0, &columns.iter().map(|c| (c.0, c.1)).collect::<Vec<_>>(), &line, &["Add"]);
    if add.is_some() { f.p.add(of, new) }
    i.map(|i| format!("{of}.{i}"))
}
/// Only if there is something to choose.
pub fn component(ui: &mut Ui, f: &mut Form, of: &str) {
    let n = count(f.p, "component");
    if n < 2 && get(f.p, &format!("{of}.component")).is_empty() { return }
    let l: Vec<(String, String)> = (0..n).map(|i| (get(f.p, &format!("component.{i}.id")), format!("Only with {}", get(f.p, &format!("component.{i}.name"))))).collect();
    let l: Vec<(&str, &str)> = std::iter::once(("", "Always")).chain(l.iter().map(|x| (x.0.as_str(), x.1.as_str()))).collect();
    f.choice(ui, &format!("{of}.component"), "When", "It can belong to one of the components", &l);
}
/// What uninstalling does with it. leads: the setting that says where it is or what it needs, if that can be the program's drawer.
/// Then there is nothing to choose, because it goes with the program.
pub fn uninstalling(ui: &mut Ui, f: &mut Form, of: &str, leads: &str) {
    let now = get(f.p, &format!("{of}.uninstall"));
    let place = if leads.is_empty() { String::new() } else { get(f.p, &format!("{of}.{leads}")) };
    let inside = !leads.is_empty() && (place.contains("{drawer}") || place.contains("{component}") || place.is_empty());
    if inside && now.is_empty() || !["", "true", "user"].contains(&get(f.p, "package.uninstall").as_str()) && now.is_empty() { return }
    f.choice(ui, &format!("{of}.uninstall"), "Uninstalling", "What happens to it when the user uninstalls the program", &[("", "As usual"), ("ask", "Ask the user, and keep it without a yes"), ("keep", "Keep it"), ("remove", "Remove it")]);
    if !now.is_empty() { f.text(ui, &format!("{of}.reason"), "Reason", "The user sees it beside the question, or on the last page if it is kept", "Other programs of ours use it too", false) }
    if inside { crate::forms::wrong(ui, "It is in the program's drawer or needs it, so it goes with the program. Choose \"As usual\".") }
}
/// The answers that can be part of a text.
fn answers(ui: &mut Ui, p: &Project) {
    let l: Vec<String> = p.settings.iter().flat_map(|s| s.pages.iter().flat_map(|g| &g.fields)).map(|f| format!("{{{}}}", f.id)).collect();
    weak(ui, if l.is_empty() { "{drawer} stands for the program's drawer.".to_string() } else { format!("{{drawer}} stands for the program's drawer, and these for the answers to your questions: {}", l.join(" ")) });
}

pub fn system(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Assigns");
    weak(ui, "Uninstalling takes back everything in this section except the commands, unless you choose something else.");
    if let Some(at) = many(ui, f, "assign", "assign", &[("Name", 1.0, "name"), ("Place", 2.0, "path")], &[("name", "".into()), ("path", "{drawer}".into())]) {
        f.text(ui, &format!("{at}.name"), "Name", "Without the colon", "MYPROGRAM", true);
        f.text(ui, &format!("{at}.path"), "Place", "", "{drawer}", false);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "path");
    }
    react::title(ui, "Lines in startup files");
    if let Some(at) = many(ui, f, "startup", "startup line", &[("Line", 2.0, "line"), ("File", 1.0, "file")], &[("line", "".into())]) {
        f.text(ui, &format!("{at}.line"), "Line", "It runs each time the Amiga starts", "Run >NIL: \"{drawer}/MyProgram\"", true);
        f.choice(ui, &format!("{at}.file"), "File", "Most programs need nothing but User-Startup", &[("", "S:User-Startup"), ("Network-Startup", "S:Network-Startup"), ("Startup-Sequence", "S:Startup-Sequence")]);
        let file = get(f.p, &format!("{at}.file"));
        let has = |k: &str| !get(f.p, &format!("{at}.{k}")).is_empty();
        let (place, needed) = (has("before") || has("after"), has("needed"));      // after another choice they are still there to be taken out
        if file == "Startup-Sequence" || place {
            crate::forms::wrong(ui, if file != "Startup-Sequence" { "Before and After are only for S:Startup-Sequence. Empty them." } else { "A wrong line in S:Startup-Sequence can keep the user's Amiga from starting. Use it only if User-Startup is too late for the program, and test it first." });
            f.text(ui, &format!("{at}.before"), "Before", "The beginning of the line that it goes before. If the user's file doesn't have it exactly once, the file isn't changed, and the last page shows your line", "LoadWB", false);
            f.text(ui, &format!("{at}.after"), "After", "Or the line that it goes after. Fill in only one of them", "", false);
        }
        if ["Startup-Sequence", "Network-Startup"].contains(&file.as_str()) || needed {
            f.check(ui, &format!("{at}.needed"), "The program needs this line", "The user sees the lines of this file and has to agree. With this, nothing is installed without a yes. Otherwise the rest is installed, and the last page shows the line", false);
        }
        component(ui, f, &at);
        uninstalling(ui, f, &at, "line");
        answers(ui, f.p);
    }
    react::title(ui, "Variables");
    if let Some(at) = many(ui, f, "variable", "variable", &[("Name", 1.0, "name"), ("Value", 1.0, "value")], &[("name", "".into()), ("value", "".into())]) {
        f.text(ui, &format!("{at}.name"), "Name", "In ENV: and ENVARC:. It can be in a drawer there", "myprogram/language", true);
        f.text(ui, &format!("{at}.value"), "Value", "", "", true);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "");
        answers(ui, f.p);
    }
    react::title(ui, "Text files made by the installer");
    if let Some(at) = many(ui, f, "write", "text file", &[("File", 1.0, "file"), ("Text", 1.0, "text")], &[("file", "{drawer}/".into()), ("text", "".into())]) {
        f.text(ui, &format!("{at}.file"), "File", "In the program's drawer, or in a system place such as ENVARC:", "{drawer}/settings", true);
        f.block(ui, &format!("{at}.text"), "Text", "For example settings with the user's answers", "TOWN={town}");
        component(ui, f, &at);
        uninstalling(ui, f, &at, "file");
        answers(ui, f.p);
    }
    react::title(ui, "Empty drawers");
    if let Some(at) = many(ui, f, "drawer", "drawer", &[("Drawer", 1.0, "path")], &[("path", "{drawer}/".into())]) {
        f.text(ui, &format!("{at}.path"), "Drawer", "Made even if nothing is put into it. Uninstalling removes it only if it is empty", "{drawer}/levels", true);
        component(ui, f, &at);
    }
    react::title(ui, "Commands");
    weak(ui, "They run after the installation. Alpaca can't undo what they do, so use them only if nothing else helps.");
    if let Some(at) = many(ui, f, "run", "command", &[("Command", 1.0, "command")], &[("command", "".into())]) {
        f.text(ui, &format!("{at}.command"), "Command", "As in the Shell", "\"{drawer}/Setup\" QUIET", true);
        component(ui, f, &at);
        answers(ui, f.p);
    }
}

pub fn workbench(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Context menu");
    weak(ui, "For users of the commodity ContextMenus. If there is no place for an entry, the rest is installed all the same.");
    if let Some(at) = many(ui, f, "menu", "menu entry", &[("Name", 1.0, "name"), ("Program", 2.0, "program")], &[("name", "".into()), ("program", "{drawer}/".into())]) {
        f.text(ui, &format!("{at}.name"), "Name", "As the menu shows it", "My Prefs", true);
        f.text(ui, &format!("{at}.program"), "Program", "", "SYS:Prefs/MyPrefs", true);
        f.text(ui, &format!("{at}.submenu"), "In the submenu", "It has to be there already", "none", false);
        f.text(ui, &format!("{at}.before"), "Before", "The entry that it stands before", "none: it is the last one", false);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "program");
    }
    react::title(ui, "AmiDock");
    if let Some(at) = many(ui, f, "dock", "AmiDock entry", &[("Name", 1.0, "name"), ("Program", 2.0, "program")], &[("name", "".into()), ("program", "{drawer}/".into())]) {
        f.text(ui, &format!("{at}.name"), "Name", "", "MyDocky", true);
        f.text(ui, &format!("{at}.program"), "Program", "A docky, or a program that has an icon", "{drawer}/MyDocky.docky", true);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "program");
    }
    react::title(ui, "Start with Workbench");
    weak(ui, "Workbench starts these each time, as in SYS:Prefs/WBStartup. The user decides about it, so each belongs to a component that can be left out.");
    let line = |p: &Project, at: &str| { let t = get(p, &format!("{at}.program")); Row { name: format!("Entry program {t}"), cells: vec![t], ..Default::default() } };
    let (add, i) = f.list(ui, "autostart", "program that starts with Workbench", 78.0, &[("Program", 1.0)], &line, &["Add"]);
    if add.is_some() {
        let has = (0..count(f.p, "component")).any(|c| get(f.p, &format!("component.{c}.id")) == "autostart");
        if !has { f.p.add("component", &[("id", "autostart".into()), ("name", "Start with the Amiga".into()), ("description", "The program starts each time the Amiga starts".into()), ("selected", false.into()), ("files", Val::List(Vec::new()))]) }
        f.p.add("autostart", &[("program", "{drawer}/".into()), ("component", "autostart".into())]);
    }
    if let Some(i) = i {
        let at = format!("autostart.{i}");
        f.text(ui, &format!("{at}.program"), "Program", "Its icon needs the tool type DONOTWAIT, or Workbench waits until the program ends", "{drawer}/MyProgram", true);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "program");
    }
    react::title(ui, "Web addresses");
    weak(ui, "For browsers, mail programs and others that open addresses. They are added in SYS:Prefs/URL, and the user's own ones stay.");
    if let Some(at) = many(ui, f, "url", "program for addresses", &[("Name", 1.0, "name"), ("Program", 2.0, "program")], &[("name", "".into()), ("program", "{drawer}/".into())]) {
        f.text(ui, &format!("{at}.name"), "Name", "As AmigaOS shows it when it asks which program to use", "My Browser", true);
        f.text(ui, &format!("{at}.program"), "Program", "Its name can't have spaces. Its drawer can", "{drawer}/MyBrowser", true);
        f.lines(ui, &format!("{at}.protocols"), "Kinds", "One in each line. www is for addresses without http://", "http\nhttps\nwww");
        f.text(ui, &format!("{at}.arguments"), "Arguments", "What the program is started with. {url} is the whole address, and {address} the part after the protocol", "\"{url}\"", false);
        component(ui, f, &at);
        uninstalling(ui, f, &at, "program");
    }
}
