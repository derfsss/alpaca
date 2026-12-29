//! The sections "Languages" and "Script".
use alpaca::os::At;
use crate::forms::{Form, count, get, row, weak, wrong};
use crate::project::Project;
use crate::react::{self, Row};
use alpaca::language;
use eframe::egui::{self, RichText, TextEdit, Ui};

pub fn languages(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Languages");
    weak(ui, "The installer speaks the language that the user chose for the Amiga, or English. Write the package in English, and add translations here.");
    let codes = |p: &Project| (0..count(p, "language")).map(|i| get(p, &format!("language.{i}.code"))).collect::<Vec<_>>();
    let line = |p: &Project, at: &str| { let c = get(p, &format!("{at}.code")); Row { name: format!("Language {}", language::title(&c)), cells: vec![language::title(&c), get(p, &format!("{at}.texts"))], ..Default::default() } };
    let (_, i) = f.list(ui, "language", "language", 78.0, &[("Language", 1.0), ("Translations", 1.0)], &line, &[]);
    crate::forms::field_of("language.code");
    row(ui, "Add a language", "", |ui, _| {
        let have = codes(f.p);
        let mut free: Vec<_> = language::all().into_iter().filter(|l| !have.iter().any(|h| h == l.0)).collect();
        free.sort_by(|a, b| a.1.cmp(&b.1));
        let w = ui.available_width();
        if let Some(i) = react::chooser(ui, "Add a language", "Choose it", &free.iter().map(|l| l.1.as_str()).collect::<Vec<_>>(), w) {
            let file = format!("{}.toml", free[i].0);
            f.p.add("language", &[("code", free[i].0.into()), ("texts", file.as_str().into())]);
            start(f.p, &file, &free[i].1);
            f.at.insert("language".into(), have.len());
        }
    });
    let Some(i) = i else { return };
    let (code, file) = (get(f.p, &format!("language.{i}.code")), get(f.p, &format!("language.{i}.texts")));
    let name = language::title(&code);
    react::title(ui, &format!("Texts in {name}"));
    f.file(ui, &format!("language.{i}.texts"), "Its file", "Lines such as \"Next\" = \"Weiter\"", false);
    if file.is_empty() {
        if react::button(ui, "_Translate the texts", true).clicked() { let file = format!("{code}.toml"); f.p.set(&format!("language.{i}.texts"), Some(file.as_str().into())); start(f.p, &file, &name) }
    } else { translations(ui, f, &code, &name, &file) }
    pages(ui, f, &code, &name);
}
fn start(p: &mut Project, file: &str, name: &str) {
    if p.text(file).is_ok_and(str::is_empty) { p.set_text(file, format!("# {name}\n")) }
}

fn translations(ui: &mut Ui, f: &mut Form, code: &str, name: &str, file: &str) {
    let text = match f.p.text(file) { Ok(t) => t.to_string(), Err(e) => return wrong(ui, e) };
    let doc = match alpaca::edit::Doc::new(&text) {
        Ok(d) => d,
        Err(e) => { wrong(ui, format!("This file has a mistake, so correct it here: {e}")); return editor(ui, f, file, "The translations", true) }
    };
    let have = doc.pairs("");
    let script = get(f.p, "scripts.file");
    let script = if script.is_empty() { Vec::new() } else { f.p.text(&script).map(language::of_script).unwrap_or_default() };
    let own = language::own(code);
    let all = language::own("de");
    let id = format!("words {code}");
    let ours = f.at.get("whose words") == Some(&1);
    row(ui, "Show", "Alpaca's own words are the same for every package", |ui, _| {
        let w = ui.available_width();
        const WHOSE: [&str; 2] = ["The texts of this package", "Alpaca's own words"];
        if let Some(n) = react::chooser(ui, "Whose texts", WHOSE[ours as usize], &WHOSE, w) { f.at.insert("whose words".into(), n); f.at.remove(&id); }
    });
    // What a script says can't always be found in it, so there a line without a use isn't a mistake.
    let used: Vec<String> = f.p.settings.iter().flat_map(|s| language::of_package(s)).map(String::from).chain(script.iter().cloned()).collect();
    let no_script = get(f.p, "scripts.file").is_empty();
    let old = |k: &str| no_script && !used.iter().any(|u| u == k) && !all.contains_key(k);
    let list: Vec<String> = if ours { all.keys().cloned().collect() } else {
        let mut l: Vec<String> = f.p.settings.iter().flat_map(|s| language::of_package(s).into_iter().filter(|t| *t != s.package.name)).map(String::from).collect();
        for t in script.into_iter().chain(have.iter().map(|x| x.0.clone()).filter(|k| !all.contains_key(k))) { if !l.contains(&t) { l.push(t) } }
        l
    };
    let theirs = |k: &str| have.iter().find(|x| x.0 == k).map(|x| x.1.clone());
    let missing = |k: &str| theirs(k).is_none() && !own.contains_key(k);
    let mut at = f.at.get(&id).copied().unwrap_or(0).min(list.len().saturating_sub(1));
    let one_line = |t: &str| t.replace('\n', " ");
    if let Some(n) = react::list(ui, &id, 146.0, &[("English", 1.0), (name, 1.0)], list.len(), &|i| {
        let k = &list[i];
        Row { cells: vec![one_line(k), theirs(k).or(own.get(k).cloned()).map_or("not translated".into(), |t| one_line(&t))], name: format!("Text {}", one_line(k)), wrong: missing(k) || old(k), tick: None }
    }, (!list.is_empty()).then_some(at)) { at = n }
    f.at.insert(id, at);
    let n = list.iter().filter(|k| old(k)).count();
    if n > 0 { wrong(ui, format!("{n} of these texts aren't in the installer any more. Write the translation for the new text, and empty the old one.")) }
    let n = list.iter().filter(|k| missing(k)).count();
    weak(ui, if n == 0 { format!("All {} texts are translated.", list.len()) } else { format!("{n} of {} texts aren't translated. The installer shows them in English.", list.len()) });
    let Some(k) = list.get(at) else { return };
    row(ui, "English", "", |ui, _| ui.add(egui::Label::new(k).wrap()));
    row(ui, name, "", |ui, l| {
        let mut t = theirs(k).unwrap_or_default();
        let w = ui.available_width();
        let hint = RichText::new(own.get(k).map_or("", String::as_str)).color(react::OFF);
        let edit = if k.contains('\n') { TextEdit::multiline(&mut t).desired_rows(3) } else { TextEdit::singleline(&mut t) };
        if react::edit(ui, edit.id_salt(("translation", k)).hint_text(hint).desired_width(w)).labelled_by(l).changed() && let Ok(new) = alpaca::edit::set_key(&text, k, (!t.is_empty()).then_some(t.as_str())) { f.p.set_word(file, k, new) }
    });
    if ours && theirs(k).is_some_and(|t| language::formats(&t) != language::formats(k)) { wrong(ui, "This needs the same % signs as the English text, in the same order.") }
}

/// The pages with a text of their own. A translated one is a file beside it.
fn pages(ui: &mut Ui, f: &mut Form, code: &str, name: &str) {
    let files: Vec<String> = (0..count(f.p, "page")).map(|i| get(f.p, &format!("page.{i}.file"))).filter(|n| !n.is_empty()).fold(Vec::new(), |mut l, n| { if !l.contains(&n) { l.push(n) } l });
    if files.is_empty() { return }
    react::title(ui, &format!("Pages in {name}"));
    let id = format!("pages {code}");
    let there = |p: &Project, n: &str| { let at = p.root.at(language::page(n, code)); p.texts.get(&at).map_or_else(|| at.exists(), |t| !t.text().is_empty()) };
    let mut at = f.at.get(&id).copied().unwrap_or(0).min(files.len() - 1);
    if let Some(n) = react::list(ui, &id, 78.0, &[("Page", 1.0), (name, 1.0)], files.len(), &|i| {
        let has = there(f.p, &files[i]);
        Row { cells: vec![files[i].clone(), if has { language::page(&files[i], code) } else { "not translated".into() }], name: format!("Translate {}", files[i]), wrong: !has, tick: None }
    }, Some(at)) { at = n }
    f.at.insert(id, at);
    let other = language::page(&files[at], code);
    if there(f.p, &files[at]) { editor(ui, f, &other, &format!("The page in {name}"), false) }
    else if react::button(ui, "_Begin with the English text", true).clicked() && let Ok(t) = f.p.text(&files[at]).map(String::from) && f.p.text(&other).is_ok() { f.p.set_text(&other, t) }
}

/// A text file of the package.
pub fn editor(ui: &mut Ui, f: &mut Form, name: &str, about: &str, code: bool) {
    match f.p.text(name).map(String::from) {
        Err(e) => wrong(ui, e),
        Ok(mut t) => {
            let w = ui.available_width();
            let e = TextEdit::multiline(&mut t).id_salt(name).desired_rows(if code { 19 } else { 15 }).desired_width(w);
            let r = react::edit(ui, if code { e.code_editor().desired_width(w) } else { e });
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, about));
            if r.changed() { f.p.set_text(name, t) }
        }
    }
}

const PARTS: [(&str, &str, &str); 3] = [
    ("start", "start(): first, before the user sees a page", "-- Before the first page. alpaca.stop(\"why\") ends the installer, and alpaca.skip(\"question\") leaves out a page.\nfunction start()\nend\n"),
    ("check", "check(): when a page with questions is left", "-- When a page with questions is left. alpaca.value(\"question\") is an answer, and alpaca.stop(\"why\") stays on the page.\nfunction check()\nend\n"),
    ("plan", "plan(): when the changes are listed", "-- When the changes are listed, for example: alpaca.startup(\"a line\"), alpaca.write(\"file\", \"text\"), alpaca.say(\"text\")\nfunction plan()\nend\n"),
];
pub fn script(ui: &mut Ui, f: &mut Form) {
    react::title(ui, "Script");
    weak(ui, "Advanced: a script is only needed for what the other settings can't do, such as looking at the Amiga first. It is written in Lua. Uninstalling takes back what it adds, except for commands. The guide lists all functions.");
    let name = get(f.p, "scripts.file");
    if name.is_empty() {
        if react::button(ui, "_Add a script", true).clicked() {
            let name = (1..).map(|n| if n == 1 { "install.lua".to_string() } else { format!("install-{n}.lua") }).find(|n| !f.p.root.at(n).exists() && !f.p.texts.contains_key(&f.p.root.at(n))).unwrap();
            // The text first, so that the settings never name a file that isn't there.
            if f.p.text(&name).is_ok() { f.p.set_text(&name, PARTS[2].2.into()); f.p.set("scripts.file", Some(name.as_str().into())) }
        }
        return;
    }
    f.file(ui, "scripts.file", "File", "Without a name there is no script", false);
    let Ok(text) = f.p.text(&name).map(String::from) else { return editor(ui, f, &name, "The script", true) };
    let free: Vec<_> = PARTS.iter().filter(|p| !text.lines().any(|l| l.strip_prefix("function ").is_some_and(|l| l.trim_start().starts_with(&format!("{}(", p.0))))).collect();
    if !free.is_empty() {
        row(ui, "Add a function", "Alpaca calls these if they are there", |ui, _| {
            let w = ui.available_width();
            if let Some(i) = react::chooser(ui, "Add a function", "Choose when it runs", &free.iter().map(|p| p.1).collect::<Vec<_>>(), w) {
                f.p.set_text(&name, format!("{}{}{}", text.trim_end(), if text.trim().is_empty() { "" } else { "\n\n" }, free[i].2));
            }
        });
    }
    editor(ui, f, &name, "The script", true);
    match alpaca::script::check(&f.p.text(&name).map(String::from).unwrap_or_default()) {
        Err(e) => wrong(ui, format!("Lua can't read it: {}", e.replacen("line:", "line ", 1))),
        Ok(()) => weak(ui, "Lua can read it. Whether it does the right thing shows only on an Amiga."),
    }
}
