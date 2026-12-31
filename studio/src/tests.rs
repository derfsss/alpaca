//! The window without a screen: what is clicked and written has to arrive in the files.
use super::*;
use egui_kittest::{Harness, kittest::Queryable};

const TOML: &str = r##"# My own remark.
[package]
id = "org.example.prog"          # stays
name = "My Program"
version = "1.0"
drawer = "MyProgram"

[[component]]
id = "main"
name = "My Program"
required = true
[[component.files]]
from = "files/**"

[[page]]
type = "text"
file = "welcome.md"

[[page]]
type = "form"
title = "Settings"
[[page.field]]
id = "town"
label = "Your town"
type = "text"
default = "Berlin"

[[page]]
type = "finish"
file = "finish.md"
"##;

fn folder(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tmp/studio").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("files/data")).unwrap();
    for (f, t) in [("alpaca.toml", TOML), ("welcome.md", "# Welcome\n\nHello **there**.\n"), ("finish.md", "# Finished\n\nThank you.\n"), ("files/ReadMe", "x"), ("files/data/a.txt", "yy")] { std::fs::write(d.join(f), t).unwrap() }
    std::path::absolute(d).unwrap()
}
type H = Harness<'static, Studio>;
fn window(open: Option<PathBuf>) -> H {
    let mut h = Harness::builder().with_size(vec2(1400.0, 800.0)).with_max_steps(400).build_eframe(move |cc| {
        let mut s = Studio::new(&cc.egui_ctx);
        if let Some(f) = open { s.open(&f) }
        s
    });
    h.run_steps(5);
    h
}
fn wait(h: &mut H, what: &str, ready: impl Fn(&Studio) -> bool) {
    let start = Instant::now();
    while !ready(h.state()) { assert!(start.elapsed() < Duration::from_secs(20), "waited too long for {what}: {:?} {:?} {:?} {:?} {}", h.state().said, h.state().busy, h.state().section, h.state().built, h.state().package.is_some()); std::thread::sleep(Duration::from_millis(10)); h.step() }
    h.run_steps(3);
}
fn click(h: &mut H, name: &str) { h.get_all_by_role_and_label(egui::accesskit::Role::Button, name).last().unwrap().click(); h.run_steps(4) }
fn toml(h: &H) -> String { h.state().project.as_ref().unwrap().toml.text().into() }
/// Pictures go here if it is set.
fn picture(h: &mut H, name: &str) {
    if let Ok(d) = std::env::var("STUDIO_PICTURES") { std::fs::create_dir_all(&d).unwrap(); h.render().unwrap().save(Path::new(&d).join(format!("{name}.png"))).unwrap() }
}

#[test]
fn a_name_is_changed_saved_and_undone() {
    let d = folder("name");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name:").focus();
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name:").type_text(" 2");
    h.run_steps(4);
    assert_eq!(toml(&h), TOML.replacen("\"My Program\"", "\"My Program 2\"", 1));
    assert!(h.state().project.as_ref().unwrap().preview.title.contains("My Program 2"));
    click(&mut h, "Save");
    assert_eq!(std::fs::read_to_string(d.join("alpaca.toml")).unwrap(), toml(&h));
    click(&mut h, "Undo");
    assert_eq!(toml(&h), TOML);
    click(&mut h, "Redo");
    assert!(toml(&h).contains("My Program 2"));
}

#[test]
fn the_files_are_counted_and_the_installer_is_made() {
    let d = folder("build");
    let mut h = window(Some(d.join("alpaca.toml")));
    wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
    click(&mut h, "Files");
    let p = h.state().project.as_ref().unwrap();
    assert_eq!(p.found["files/**"].as_ref().unwrap().len(), 2);
    h.get_by_label("data/a.txt");
    click(&mut h, "Check and build");
    click(&mut h, "Build the installer");
    wait(&mut h, "the installer", |s| s.built.is_some());
    assert!(h.state().built.as_ref().unwrap().is_ok(), "{:?}", h.state().built);
    assert!(d.join("Install_MyProgram").is_file());
    click(&mut h, "Look for missing files");
    wait(&mut h, "the check", |s| s.checked.is_some());
    assert!(h.state().checked.as_ref().unwrap().is_ok());

    // And the files come out of it again.
    let mut h = window(None);
    h.state_mut().picked(Want::Unpack, vec![d.join("Install_MyProgram")]);
    wait(&mut h, "the installer", |s| s.package.is_some());
    h.get_by_label_contains("Unpack My Program 1.0");
    h.state_mut().picked(Want::UnpackTo, vec![d.clone()]);
    wait(&mut h, "the files", |s| s.busy.is_none());
    assert_eq!(std::fs::read(d.join("MyProgram files/MyProgram/data/a.txt")).unwrap(), b"yy", "{:?}", h.state().said);

    // One file goes straight into the folder, and nothing there is touched, also if that name is taken.
    let to = d.join("one");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("other"), "mine").unwrap();
    h.get_by_label_contains("a.txt").click();
    h.run_steps(3);
    for (n, wrong) in [(2, false), (2, true)] {
        if wrong { std::fs::write(to.join("a.txt"), "changed by me").unwrap() }
        h.state_mut().picked(Want::UnpackTo, vec![to.clone()]);
        wait(&mut h, "the file", |s| s.busy.is_none());
        assert_eq!(h.state().said.as_ref().unwrap().0, wrong, "{:?}", h.state().said);
        assert_eq!(std::fs::read_dir(&to).unwrap().count(), n);
        assert_eq!(std::fs::read(to.join("a.txt")).unwrap(), if wrong { b"changed by me".to_vec() } else { b"yy".to_vec() });
        assert_eq!(std::fs::read(to.join("other")).unwrap(), b"mine");
    }

    // An installer opened over a package with changes: closing still asks.
    h.state_mut().open(&d.join("alpaca.toml"));
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    h.state_mut().picked(Want::Unpack, vec![d.join("Install_MyProgram")]);
    wait(&mut h, "the installer", |s| s.package.is_some());
    h.state_mut().leave(After::Close);
    h.run_steps(3);
    h.get_by_label_contains("You have unsaved changes.");
}

#[test]
fn the_text_of_a_page_shows_in_the_preview() {
    let d = folder("page");
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Pages");
    h.get_by_label("Text of the page").focus();
    h.run_steps(2);
    h.get_by_label("Text of the page").type_text("New ");
    h.run_steps(4);
    let p = h.state().project.as_ref().unwrap();
    assert!(p.changed() && !p.toml.changed());
    let shown = format!("{:?}", p.preview.steps[0].body);
    assert!(shown.contains("New"), "{shown}");
    // Another page of the installer brings its settings with it.
    click(&mut h, "Installer page: Settings");
    assert_eq!((h.state().step, h.state().page), (1, 1));
    click(&mut h, "Add question");
    assert_eq!(h.state().project.as_ref().unwrap().doc.as_ref().unwrap().count("page.1.field"), 2);
    // The changes are only given up after a question.
    click(&mut h, "New");
    h.get_by_label_contains("You have unsaved changes.");
    click(&mut h, "Cancel");
    assert!(h.state().project.is_some());
    click(&mut h, "New");
    click(&mut h, "Don't save");
    assert!(h.state().project.is_none() && h.state().new.is_some());
    assert_eq!(std::fs::read_to_string(d.join("alpaca.toml")).unwrap(), TOML);
}

#[test]
fn everything_that_is_added_can_be_moved_removed_and_undone() {
    let d = folder("add");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1900.0));
    h.run_steps(3);
    let steps = [
        ("Files", vec!["Add component", "Move component up", "Remove files", "Move component down", "Remove component"]), ("Pictures and icons", vec!["Add icon", "Remove icon"]),
        ("Requirements", vec!["Add library", "Remove requirement", "Add file", "Remove requirement", "Add memory", "Remove requirement", "Add name", "Remove name"]),
        ("Updating", vec!["Add file or drawer", "Remove file or drawer", "Add settings file", "Remove settings file"]), ("Licences", vec!["Add licence", "Remove licence"]),
        ("System", vec!["Add assign", "Remove assign", "Add startup line", "Remove startup line", "Add variable", "Remove variable", "Add text file", "Remove text file", "Add drawer", "Remove drawer", "Add command", "Remove command"]),
        ("Workbench", vec!["Add menu entry", "Add menu entry", "Move menu entry up", "Remove menu entry", "Remove menu entry", "Add AmiDock entry", "Remove AmiDock entry", "Add program for addresses", "Remove program for addresses"]), ("Pages", vec!["Page Settings", "Add question", "Move question up", "Remove question", "Page Finished", "Move page up", "Move page down"]),
    ];
    for (section, buttons) in steps {
        click(&mut h, section);
        for b in buttons {
            let was = toml(&h);
            click(&mut h, b);
            let p = h.state().project.as_ref().unwrap();
            assert!(p.doc.is_some(), "{b}: {:?}", p.error);
            // The new component has no files yet, so there is nothing to remove there.
            assert_eq!(was == toml(&h), b.starts_with("Page ") || b == "Remove files" || b == "Move menu entry up", "{section} {b}: {}", toml(&h));
            assert!(toml(&h).starts_with("# My own remark.") && toml(&h).contains("# stays"), "{b}");
        }
    }
    click(&mut h, "Updating");
    h.get_by_label("Look for an installation made without Alpaca").click();
    h.run_steps(4);
    assert!(toml(&h).contains("[earlier]"));
    click(&mut h, "Pages");
    for kind in ["Text", "Licence", "Questions", "Under the progress bar"] {
        h.get_by_label("Add a page").click();
        h.run_steps(4);
        click(&mut h, kind);
    }
    let p = h.state().project.as_ref().unwrap();
    assert_eq!(p.doc.as_ref().unwrap().count("page"), 7, "{}", p.toml.text());
    assert!(["page.md", "licence.txt", "legal.md"].iter().all(|f| p.texts.contains_key(&d.join(f)) && !d.join(f).exists()), "{:?}", p.texts.keys());
    let p = h.state_mut().project.as_mut().unwrap();
    while p.can_undo() { p.undo() }
    assert_eq!(p.toml.text(), TOML);
    assert!(!p.changed());
}

#[test]
fn undo_goes_back_through_all_files_in_order() {
    let d = folder("undo");
    let mut p = Project::open(&d.join("alpaca.toml")).unwrap();
    p.text("welcome.md").unwrap();
    p.set("package.name", Some("A".into()));
    p.set_text("welcome.md", "# One\n".into());
    p.set("package.name", Some("B".into()));
    p.set("package.name", Some("BC".into()));                    // the same typing
    p.undo();
    assert!(p.toml.text().contains("name = \"A\"") && p.text("welcome.md").unwrap() == "# One\n");
    p.undo();
    assert!(p.text("welcome.md").unwrap().starts_with("# Welcome") && p.toml.text().contains("name = \"A\""));
    p.undo();
    assert!(p.toml.text() == TOML && !p.can_undo());
    for _ in 0..3 { p.redo() }
    assert!(p.toml.text().contains("name = \"BC\"") && !p.can_redo());
    // A mistake keeps the preview, and says what is wrong.
    p.set("package.version", Some("x".into()));
    assert!(p.error.is_some() && !p.preview.steps.is_empty());
    // Changed here and outside.
    std::fs::write(d.join("alpaca.toml"), TOML.replace("Berlin", "Bremen!")).unwrap();
    assert!(p.save(false).is_err());
    assert_eq!(p.look_outside().len(), 1);
    p.take_theirs().unwrap();
    assert!(p.toml.text().contains("Bremen!") && p.error.is_none());
    // Reading it again is one step, also when another file was changed in between.
    let mine = |p: &Project| p.toml.text().contains("version = \"x\"");
    p.undo();
    assert!(mine(&p));
    p.redo();
    assert!(p.toml.text().contains("Bremen!"));
    p.undo();
    p.set_text("welcome.md", "# Two\n".into());
    std::fs::write(d.join("alpaca.toml"), TOML.replace("Berlin", "Hamburg")).unwrap();
    p.take_theirs().unwrap();
    p.undo();
    assert!(mine(&p) && p.text("welcome.md").unwrap() == "# Two\n");
}

#[test]
fn a_new_installer_is_made_from_the_answers() {
    let d = folder("new");
    let mut h = window(None);
    click(&mut h, "New installer...");
    h.state_mut().picked(Want::NewFiles, vec![d.join("files")]);
    h.state_mut().picked(Want::NewFolder, vec![d.join("installer")]);
    h.run_steps(3);
    picture(&mut h, "new");
    click(&mut h, "Create");
    let p = h.state().project.as_ref().expect("it is open");
    assert!(p.error.is_none() && p.toml.text().contains("from = \"../files/**\"") && p.toml.text().contains("org.example.files"), "{:?} {}", p.error, p.toml.text());
}

/// ALPACA_INSTALLERS: a folder with installers that have to be unpacked completely, and beside it broken/ with some that must not.
#[test]
fn installers_of_a_folder_are_unpacked() {
    let Ok(dir) = std::env::var("ALPACA_INSTALLERS") else { return };
    let out = folder("unpacks").join("out");
    let files = |d: &Path| std::fs::read_dir(d).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()).collect::<Vec<_>>();
    for (good, l) in [(true, files(Path::new(&dir))), (false, files(&Path::new(&dir).join("../broken")))] {
        assert!(!l.is_empty());
        for f in l {
            let mut h = window(None);
            h.state_mut().picked(Want::Unpack, vec![f.clone()]);
            wait(&mut h, "it to open", |s| s.busy.is_none());
            if h.state().package.is_some() {
                std::fs::create_dir_all(&out).unwrap();
                h.state_mut().picked(Want::UnpackTo, vec![out.clone()]);
                wait(&mut h, "the files", |s| s.busy.is_none());
            }
            let (wrong, t) = h.state().said.clone().expect("a message");
            println!("{}: {t}", f.display());
            assert_eq!(wrong, !good, "{}: {t}", f.display());
            assert_eq!(out.exists() && std::fs::read_dir(&out).unwrap().next().is_some(), good, "{}", f.display());
            if good { std::fs::remove_dir_all(&out).unwrap() }
        }
    }
}

/// So that every field of every form is drawn.
fn one_of_everything(name: &str) -> PathBuf {
    let d = folder(name);
    let more = r##"
[part_of]
id = "org.example.game"
name = "Game"
file = "Game"
[[component]]
id = "extra"
name = "Extras with a name that is rather long for a list"
files = [{ from = "files/ReadMe", to = "{drawer}/extra" }]
[[convert]]
file = "{drawer}/settings"
names = { speed = "SPEED", old = "" }
[[requires]]
library = "x.library"
later = true
download = { from = "https://example.org/x.lha", sha256 = "0000000000000000000000000000000000000000000000000000000000000000", size = 5, file = "Libs/x.library" }
[[assign]]
name = "MYPROG"
component = "extra"
[[startup]]
line = "Run >NIL: \"{drawer}/Prog\""
[[variable]]
name = "prog/town"
value = "{town}"
[[write]]
file = "{drawer}/settings"
text = """
TOWN={town}
MORE=1
"""
[[drawer]]
path = "{drawer}/levels"
[[run]]
command = "Echo done"
[[menu]]
name = "Prog"
program = "{drawer}/Prog"
[[dock]]
name = "Prog"
program = "{drawer}/Prog.docky"
[[url]]
name = "Prog"
program = "{drawer}/Prog"
protocols = ["http", "https"]
[[language]]
code = "de"
texts = "de.toml"
[scripts]
file = "install.lua"
"##;
    std::fs::write(d.join("alpaca.toml"), format!("{TOML}{more}")).unwrap();
    std::fs::write(d.join("de.toml"), "\"Settings\" = \"Einstellungen\"\n").unwrap();
    std::fs::write(d.join("welcome.de.md"), "# Willkommen\n").unwrap();
    std::fs::write(d.join("install.lua"), "function plan()\n  alpaca.say(\"It is ready.\")\nend\n").unwrap();
    d.join("alpaca.toml")
}

/// Every section of a package can be shown, at three sizes of the window, and showing it changes nothing. react.rs checks that everything has room.
fn sections(n: usize) {
    // ALPACA_PACKAGES: settings files with ; between them.
    let more = std::env::var("ALPACA_PACKAGES").unwrap_or_default();
    let f = if n == 0 { one_of_everything("show") } else if let Some(f) = more.split(';').filter(|f| !f.is_empty()).nth(n - 1) { f.into() } else { return };
    let mut h = window(Some(f.clone()));
    wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
    assert_eq!(h.state().project.as_ref().unwrap().error, None, "{}", f.display());
    for size in [vec2(640.0, 480.0), vec2(1280.0, 800.0), vec2(1400.0, 800.0)] {
        h.set_size(size);
        let small = if size.x < 1400.0 { format!("-{}", size.x) } else { String::new() };
        for (s, name, _) in SECTIONS {
            h.state_mut().section = s;
            h.run_steps(4);
            // What is below, too.
            if n == 0 && small.is_empty() && [Section::System, Section::Workbench, Section::Languages, Section::Program, Section::Needs].contains(&s) {
                h.set_size(vec2(1400.0, 1900.0));
                h.run_steps(4);
                picture(&mut h, &format!("long-{name}"));
                h.set_size(size);
                h.run_steps(4);
            }
            if small.is_empty() || n == 0 { picture(&mut h, &format!("{n}-{name}{small}")) }
        }
    }
    h.state_mut().section = Section::Pages;
    for i in 0..h.state().project.as_ref().unwrap().preview.steps.len() {
        h.state_mut().step = i;
        if let Some(p) = h.state().project.as_ref().unwrap().preview.steps[i].page { h.state_mut().page = p }
        h.run_steps(4);
        picture(&mut h, &format!("{n}-page{i}"));
    }
    assert!(!h.state().project.as_ref().unwrap().changed(), "{}", f.display());
}
#[test]
fn every_section_can_be_shown() { sections(0) }
#[test]
fn every_section_of_the_first_package() { sections(1) }
#[test]
fn every_section_of_the_second_package() { sections(2) }
#[test]
fn every_section_of_the_third_package() { sections(3) }
/// While a question is open, only its own buttons listen to the keys.
#[test]
fn keys_only_reach_the_question() {
    let d = folder("keys");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.state_mut().section = Section::Build;
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    h.run_steps(3);
    click(&mut h, "New");
    assert!(h.state().ask.is_some());
    // L is "Look for missing files" behind it, and that saves first.
    h.key_press(egui::Key::L);
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    h.run_steps(3);
    assert!(h.state().ask.is_some() && h.state().busy.is_none() && h.state().checked.is_none() && h.state().project.as_ref().unwrap().changed());
    h.key_press(egui::Key::C);
    h.run_steps(3);
    assert!(h.state().ask.is_none() && h.state().busy.is_none() && h.state().project.as_ref().unwrap().changed());
    // Without a question the key works.
    h.key_press(egui::Key::L);
    wait(&mut h, "the check", |s| s.checked.is_some());
    assert!(std::fs::read_to_string(d.join("alpaca.toml")).unwrap().contains("Other"));
}

#[test]
fn the_other_views() {
    let mut h = window(None);
    picture(&mut h, "start");
    let mut h = window(Some(folder("asks").join("alpaca.toml")));
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    click(&mut h, "New");
    picture(&mut h, "question");
    click(&mut h, "Cancel");
    click(&mut h, "Build");
    wait(&mut h, "the installer", |s| s.built.is_some());
    picture(&mut h, "built");
    let f = h.state().project.as_ref().unwrap().root.join("Install_MyProgram");
    h.state_mut().picked(Want::Unpack, vec![f]);
    wait(&mut h, "the installer", |s| s.package.is_some());
    picture(&mut h, "unpack");
    // The choice of a chooser, open.
    let mut h = window(Some(folder("chooses").join("alpaca.toml")));
    h.get_by_label("Restart").click();
    h.run_steps(3);
    picture(&mut h, "chooser");
}

fn choose(h: &mut H, name: &str, what: &str) { h.get_by_role_and_label(egui::accesskit::Role::ComboBox, name).click(); h.run_steps(4); click(h, what) }
fn write(h: &mut H, name: &str, t: &str) { h.get_by_role_and_label(egui::accesskit::Role::TextInput, name).focus(); h.run_steps(2); h.get_by_role_and_label(egui::accesskit::Role::TextInput, name).type_text(t); h.run_steps(4) }

/// A known licence takes the place of the file, and there is no installer before it has what it asks for.
#[test]
fn a_known_licence_asks_for_what_it_needs() {
    let d = folder("known");
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Pages");
    h.get_by_label("Add a page").click();
    h.run_steps(4);
    click(&mut h, "Licence");
    choose(&mut h, "Licence", "GNU General Public License 3");
    assert!(!h.state().project.as_ref().unwrap().texts.values().any(|t| t.changed()), "a text that nobody needs");
    let error = |h: &H| h.state().project.as_ref().unwrap().error.clone().unwrap_or_default();
    assert!(toml(&h).contains("known = \"GPL-3.0\"") && error(&h).contains("GPL-3.0-or-later"), "{}", error(&h));
    picture(&mut h, "licence-asks");
    choose(&mut h, "Versions", "This version or any later one");
    assert!(error(&h).contains("copyright"), "{}", error(&h));
    write(&mut h, "Copyright:", "2026 Me");
    assert!(error(&h).contains("source"), "{}", error(&h));
    click(&mut h, "Build");
    wait(&mut h, "the refusal", |s| s.built.is_some());
    assert!(h.state().built.as_ref().unwrap().as_ref().is_err_and(|e| e.contains("source")));
    click(&mut h, "Pages");
    write(&mut h, "Source code:", "https://example.org/a");
    assert_eq!(error(&h), "");
    let p = h.state().project.as_ref().unwrap();
    let step = p.preview.steps.iter().find(|s| s.title == "Licence").unwrap();
    assert_eq!(step.next, "Next");
    picture(&mut h, "licence");
    click(&mut h, "Build");
    wait(&mut h, "the installer", |s| s.built.is_some());
    assert!(h.state().built.as_ref().unwrap().is_ok(), "{:?}", h.state().built);
    // Another one that asks for less: what it doesn't need goes away, and the rest stays.
    click(&mut h, "Pages");
    choose(&mut h, "Licence", "MIT License");
    let t = toml(&h);
    assert!(t.contains("known = \"MIT\"") && t.contains("2026 Me") && !t.contains("example.org/a") && error(&h).is_empty(), "{t}");
    choose(&mut h, "Licence", "A text of your own");
    assert!(!toml(&h).contains("known") && toml(&h).contains("licence.txt"));
    // Somebody else's code
    click(&mut h, "Licences");
    click(&mut h, "Add licence");
    write(&mut h, "What it is for:", "zlib");
    choose(&mut h, "Licence", "zlib License");
    write(&mut h, "Copyright:", "1995-2026 Jean-loup Gailly and Mark Adler");
    picture(&mut h, "licence-others");
    assert!(toml(&h).contains("known = \"Zlib\"") && toml(&h).contains("copy = \"{drawer}/Licences/zlib\""), "{}", toml(&h));
    choose(&mut h, "Licence", "A text of your own");
    assert!(toml(&h).contains("copy = \"{drawer}/Licences/zlib\""), "{}", toml(&h));
    write(&mut h, "What it is for:", " 1.3");             // it is added to what is there
    assert!(toml(&h).contains("copy = \"{drawer}/Licences/zlib 1.3\""), "{}", toml(&h));
}

/// The menus, and the preview in the whole window: every page, forwards and backwards.
#[test]
fn the_preview_from_the_menu() {
    let mut h = window(Some(folder("view").join("alpaca.toml")));
    click(&mut h, "Installer menu");
    picture(&mut h, "menu");
    click(&mut h, "Installer: Preview");
    assert!(h.state().viewing);
    let n = h.state().project.as_ref().unwrap().preview.steps.len();
    let off = |h: &H, name: &str| egui_kittest::kittest::NodeT::accesskit_node(&h.get_by_label(name)).is_disabled();
    assert!(off(&h, "Level above") && !off(&h, "Level below") && off(&h, "Case before"));
    for i in 1..n { click(&mut h, "Level below"); assert_eq!(h.state().step, i) }
    // The last level: every case, and back.
    assert!(off(&h, "Level below"));
    let cases = h.state().project.as_ref().unwrap().preview.levels[n - 1].cases.len();
    assert!(cases > 2);
    for i in 1..cases { click(&mut h, "Next case"); assert_eq!(h.state().case, (n - 1, i)) }
    assert!(off(&h, "Next case"));
    picture(&mut h, "view-stopped");
    click(&mut h, "Case before");
    picture(&mut h, "view-failed");
    click(&mut h, "Level above");
    assert_eq!(h.state().case, (n - 2, 0));
    click(&mut h, "Show Welcome");
    assert_eq!(h.state().step, 0);
    for (w, name) in [(1400.0, "view"), (1280.0, "view-1280"), (640.0, "view-640")] { h.set_size(vec2(w, if w < 700.0 { 480.0 } else { 800.0 })); h.run_steps(4); picture(&mut h, name) }
    h.key_press(egui::Key::F5);
    h.run_steps(3);
    assert!(!h.state().viewing);
    click(&mut h, "Settings menu");
    click(&mut h, "Settings: Updating");
    assert!(h.state().section == Section::Earlier);
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    h.run_steps(2);
    click(&mut h, "Edit menu");
    click(&mut h, "Edit: Undo");
    assert!(!h.state().project.as_ref().unwrap().changed());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run_steps(3);
    assert!(h.state().new.is_some());
}

/// Each kind of software, from the New page to the finished installer.
#[test]
fn a_new_installer_for_each_kind() {
    let d = folder("kinds");
    let mut h = window(None);
    click(&mut h, "New");
    choose(&mut h, "Kind", "A port of a free program");
    choose(&mut h, "Licence", "GNU General Public License 3");
    write(&mut h, "Name:", "Port");
    h.state_mut().new.as_mut().unwrap().1 = Some(d.join("x"));
    click(&mut h, "Create");
    assert!(h.state().said.as_ref().is_some_and(|s| s.0 && s.1.contains("later versions")), "{:?}", h.state().said);
    for (w, high) in [(1400.0, 800.0), (640.0, 480.0)] {
        h.set_size(vec2(w, high));
        h.run_steps(4);
        picture(&mut h, if w > 700.0 { "new-kind" } else { "new-kind-640" });
        assert!(high < 700.0 || h.get_by_label("Create").rect().top() > h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Save it in:").rect().bottom() + 5.0);
    }
    h.set_size(vec2(1400.0, 800.0));
    h.run_steps(4);
    choose(&mut h, "Versions", "Only this version");
    click(&mut h, "Create");
    assert!(h.state().said.as_ref().is_some_and(|s| s.1.contains("your name")));
    write(&mut h, "Copyright:", "2026 Me");
    click(&mut h, "Create");
    assert!(h.state().said.as_ref().is_some_and(|s| s.1.contains("source code")));
    write(&mut h, "Source code:", "{drawer}/Source");
    click(&mut h, "Create");
    assert!(h.state().project.is_some() && toml(&h).contains("GPL-3.0-only"), "{:?}", h.state().said);
    for t in &alpaca::new::TEMPLATES {
        let f = d.join(t.name);
        alpaca::new::new(&f, t.name).unwrap();
        let mut h = window(Some(f.join("alpaca.toml")));
        wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
        let p = h.state().project.as_ref().unwrap();
        assert!(p.error.is_none() && p.missing().is_none() && p.preview.problems.is_empty(), "{}: {:?} {:?} {:?}", t.name, p.error, p.missing(), p.preview.problems);
        for (s, _, _) in SECTIONS { h.state_mut().section = s; h.run_steps(2) }
        assert!(!h.state().project.as_ref().unwrap().changed(), "{}", t.name);
    }
}

/// The first part of the identifier is only typed once, and the box makes Alpaca write the instructions.
#[test]
fn an_identifier_is_remembered() {
    let _ = std::fs::remove_file(own_file().unwrap());
    let d = folder("mine");
    let mut h = window(None);
    click(&mut h, "New");
    write(&mut h, "Name:", "One");
    assert_eq!(h.state().new.as_ref().unwrap().0.id, "org.example.one");
    let id = |h: &mut H, t: &str| { let a = h.state_mut().new.as_mut().unwrap(); a.0.id = t.into(); a.2 = true; h.run_steps(2) };
    id(&mut h, "com.github.me.one");
    h.state_mut().new.as_mut().unwrap().1 = Some(d.join("one"));
    click(&mut h, "Create");
    assert!(toml(&h).contains("com.github.me.one") && toml(&h).contains("instructions = true"), "{}", toml(&h));
    // Also after the program was started again.
    let mut h = window(None);
    click(&mut h, "New");
    write(&mut h, "Name:", "Two");
    assert_eq!(h.state().new.as_ref().unwrap().0.id, "com.github.me.two");
    // The Program form: the box, or a text of one's own.
    let mut h = window(Some(d.join("one/alpaca.toml")));
    picture(&mut h, "instructions");
    let own = "Own instructions:";
    assert!(h.query_by_role_and_label(egui::accesskit::Role::TextInput, own).is_none());
    h.get_by_label("Add manual installation instructions").click();
    h.run_steps(4);
    assert!(!toml(&h).contains("instructions = true") && h.query_by_role_and_label(egui::accesskit::Role::TextInput, own).is_some());
    write(&mut h, own, "manual.txt");
    assert!(h.query_by_label("Add manual installation instructions").is_none());
    let _ = std::fs::remove_file(own_file().unwrap());
}

/// The tree has a box for every case, which tells about itself and leads to its page.
#[test]
fn the_decision_tree() {
    let d = folder("tree");
    alpaca::new::new(&d.join("full"), "full").unwrap();
    let mut h = window(Some(d.join("full/alpaca.toml")));
    h.set_size(vec2(1400.0, 1150.0));
    h.run_steps(3);
    click(&mut h, "Tree");
    assert!(h.state().viewing && h.state().tree);
    // Its button stays down, and closes it again. T does so too.
    let down = |h: &H, name: &str| egui_kittest::kittest::NodeT::accesskit_node(&h.get_by_role_and_label(egui::accesskit::Role::Button, name)).toggled() == Some(egui::accesskit::Toggled::True);
    assert!(down(&h, "Tree") && !down(&h, "Preview") && h.query_by_label("Close tree").is_none());
    h.get_by_label("Can't go on from here");
    click(&mut h, "Preview");
    assert!(down(&h, "Preview") && !down(&h, "Tree"));
    picture(&mut h, "preview-down");
    click(&mut h, "Preview");
    assert!(!h.state().viewing && !down(&h, "Preview"));
    click(&mut h, "Tree");
    click(&mut h, "Tree");
    assert!(!h.state().viewing && !down(&h, "Tree"));
    click(&mut h, "Tree");
    h.key_press(egui::Key::T);
    h.run_steps(3);
    assert!(!h.state().viewing);
    click(&mut h, "Tree");
    let levels = h.state().project.as_ref().unwrap().preview.levels.clone();
    for (n, l) in levels.iter().enumerate() {
        for c in &l.cases {
            assert!(!c.about.is_empty() && c.about.ends_with('.'), "{}", c.name);
            h.get_by_label(&format!("Level {}, {}: {}", n + 1, l.title, c.name));
        }
    }
    picture(&mut h, "tree");
    let n = levels.iter().position(|l| l.title == "Drawer").unwrap();
    let i = levels[n].cases.iter().position(|c| c.name == "A copy was found").unwrap();
    let name = format!("Level {}, Drawer: A copy was found", n + 1);
    h.get_by_label(&name).hover();
    for _ in 0..80 { h.step(); std::thread::sleep(Duration::from_millis(10)) }
    picture(&mut h, "tree-hover");
    // A click chooses it, and a double click shows its page.
    click(&mut h, &name);
    assert!(h.state().viewing && h.state().tree && h.state().case == (n, i));
    let pos = h.get_by_label(&name).rect().center();
    for pressed in [true, false, true, false] { h.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }) }
    h.run_steps(4);
    assert!(h.state().viewing && !h.state().tree && h.state().case == (n, i));
    h.get_by_label("This page is Drawer: A copy was found");
    picture(&mut h, "tree-page");
    h.key_press(egui::Key::F6);
    h.run_steps(3);
    assert!(h.state().tree);
    h.set_size(vec2(640.0, 480.0));
    h.run_steps(4);
    picture(&mut h, "tree-640-left");
    for _ in 0..12 { if h.query_by_label("More at the right").is_some_and(|b| !egui_kittest::kittest::NodeT::accesskit_node(&b).is_disabled()) { click(&mut h, "More at the right") } }
    assert!(h.get_by_label("Level 6, Ready: It can't be installed").rect().right() < 640.0);
    picture(&mut h, "tree-640");
    h.key_press(egui::Key::F6);
    h.run_steps(3);
    assert!(!h.state().viewing);
}

/// Each case of each kind of software can be shown.
#[test]
fn every_case_can_be_shown() {
    let d = folder("cases");
    for t in &alpaca::new::TEMPLATES {
        alpaca::new::new(&d.join(t.name), t.name).unwrap();
        let mut h = window(Some(d.join(t.name).join("alpaca.toml")));
        h.state_mut().viewing = true;
        let p = &h.state().project.as_ref().unwrap().preview;
        let levels = p.levels.clone();
        assert_eq!(levels.len(), p.steps.len());
        for (n, l) in levels.iter().enumerate() {
            assert!(l.question.is_empty() == (l.cases.len() == 1), "{}: {}", t.name, l.title);
            assert!(l.cases[0].shown && l.cases[0].ask.is_none(), "{}: {}", t.name, l.title);
            for (i, c) in l.cases.iter().enumerate() {
                h.state_mut().step = n;
                h.state_mut().case = (n, i);
                h.run_steps(2);
                // The narrowest there is, and beside the settings.
                if t.name == "full" || t.name == "port" {
                    for (size, viewing) in [(vec2(640.0, 480.0), true), (vec2(1280.0, 800.0), false)] {
                        h.set_size(size);
                        h.state_mut().viewing = viewing;
                        h.run_steps(2);
                        if c.name == "It can't be installed" { picture(&mut h, &format!("narrow-{}-{}", t.name, size.x)) }
                    }
                    h.set_size(vec2(1400.0, 800.0));
                    h.state_mut().viewing = true;
                    h.run_steps(2);
                }
                if t.name == "full" && c.ask.is_some() && l.title == "Ready" { picture(&mut h, &format!("case-{i}")) }
            }
        }
    }
}

/// A language from nothing: its texts, a page, and both in the preview before anything is saved.
#[test]
fn a_translation_is_made() {
    let d = folder("words");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1500.0));
    h.run_steps(3);
    click(&mut h, "Languages");
    choose(&mut h, "Add a language", "Deutsch");
    assert!(toml(&h).contains("[[language]]\ncode = \"de\"\ntexts = \"de.toml\""), "{}", toml(&h));
    // "Settings" is one of Alpaca's own words too, so it has a translation.
    h.get_by_label("1 of 2 texts aren't translated. The installer shows them in English.");
    click(&mut h, "Text Your town");
    write(&mut h, "Deutsch:", "Ihr Ort");
    click(&mut h, "Text Settings");
    write(&mut h, "Deutsch:", "Einstellungen");
    h.get_by_label("All 2 texts are translated.");
    click(&mut h, "Begin with the English text");
    let p = h.state_mut().project.as_mut().unwrap();
    assert_eq!(p.texts[&d.join("de.toml")].text(), "# Deutsch\n\"Your town\" = \"Ihr Ort\"\nSettings = \"Einstellungen\"\n");
    p.set_text("welcome.de.md", "# Willkommen\n".into());
    p.code = "de".into();
    p.draw();
    assert_eq!((p.preview.problems.len(), p.preview.steps[1].title.as_str()), (0, "Einstellungen"), "{:?}", p.preview.problems);
    assert!(format!("{:?}", p.preview.steps[0]).contains("Willkommen") && !d.join("de.toml").exists());
    choose(&mut h, "Whose texts", "Alpaca's own words");
    h.get_by_label_contains("texts are translated.");
    picture(&mut h, "words");
    h.state_mut().project.as_mut().unwrap().save(false).unwrap();
    let s = alpaca::settings::read(&d.join("alpaca.toml")).unwrap();
    assert_eq!(alpaca::language::texts(&s, &s.languages[0], &d, &|p| std::fs::read_to_string(p).map_err(|e| e.to_string())).unwrap()["Your town"], "Ihr Ort");
    let p = h.state_mut().project.as_mut().unwrap();
    while p.can_undo() { p.undo() }
    assert_eq!(p.toml.text(), TOML);
}

#[test]
fn a_script_is_added_and_checked() {
    let d = folder("lua");
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Script");
    click(&mut h, "Add a script");
    assert!(toml(&h).contains("[scripts]\nfile = \"install.lua\""));
    choose(&mut h, "Add a function", "start(): first, before the user sees a page");
    let text = |h: &H| h.state().project.as_ref().unwrap().texts[&d.join("install.lua")].text().to_string();
    assert!(text(&h).contains("function plan()\nend\n\n-- Before") && text(&h).contains("function start()"), "{}", text(&h));
    h.get_by_label_contains("Lua can read it.");
    h.state_mut().project.as_mut().unwrap().set_text("install.lua", "function plan()\n  if\nend\n".into());
    h.run_steps(3);
    h.get_by_label_contains("Lua can't read it: line 3");
    picture(&mut h, "script");
}

/// Tables whose values belong together come and go in one step.
#[test]
fn a_download_and_another_programs_drawer() {
    let d = folder("load");
    std::fs::write(d.join("x.lha"), b"abc").unwrap();
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1500.0));
    h.run_steps(3);
    click(&mut h, "Requirements");
    click(&mut h, "Add library");
    write(&mut h, "Library:", "x.library");
    let was = toml(&h);
    h.get_by_label("The installer can download it").click();
    h.run_steps(4);
    assert!(toml(&h).contains("download = { from = \"https://\", sha256 = \"\", size = 0 }"), "{}", toml(&h));
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Read size and checksum...");
    h.state_mut().picked(Want::Sum("requires.0.download".into()), vec![d.join("x.lha")]);
    wait(&mut h, "the checksum", |s| s.busy.is_none());
    h.state_mut().project.as_mut().unwrap().set("requires.0.download.from", Some("https://example.org/x.lha".into()));
    h.run_steps(3);
    assert!(toml(&h).contains("sha256 = \"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\", size = 3 }"), "{}", toml(&h));
    assert_eq!(h.state().project.as_ref().unwrap().error, None);
    h.get_by_label("The installer can download it").click();
    h.run_steps(4);
    assert_eq!(toml(&h), was);
    click(&mut h, "Program");
    h.get_by_label("Install into another program's drawer").click();
    h.run_steps(4);
    assert!(toml(&h).contains("[part_of]\nid = \"\"\nname = \"\"\nfile = \"\""), "{}", toml(&h));
    write(&mut h, "Other program:", "Game");
    h.get_by_label("Install into another program's drawer").click();
    h.run_steps(4);
    assert_eq!(toml(&h), was);
}

/// Answers, a component, and new names for settings.
#[test]
fn changes_to_the_system_are_written() {
    let mut h = window(Some(one_of_everything("changes")));
    h.set_size(vec2(1400.0, 1900.0));
    h.run_steps(3);
    click(&mut h, "System");
    write(&mut h, "Line:", "x");
    h.get_all_by_role_and_label(egui::accesskit::Role::ComboBox, "When").next().unwrap().click();
    h.run_steps(4);
    click(&mut h, "Always");
    assert!(!toml(&h).contains("name = \"MYPROG\"\ncomponent"), "{}", toml(&h));
    click(&mut h, "Updating");
    h.get_by_role_and_label(egui::accesskit::Role::MultilineTextInput, "Names:").focus();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::End);
    h.get_by_role_and_label(egui::accesskit::Role::MultilineTextInput, "Names:").type_text("\na -> b");
    h.run_steps(4);
    assert!(toml(&h).contains("names = { speed = \"SPEED\", old = \"\", a = \"b\" }"), "{}", toml(&h));
    assert_eq!(h.state().project.as_ref().unwrap().error, None);
}

/// Every setting that the settings file can have has a field that is really drawn. A new one needs a field too.
#[test]
fn every_setting_has_a_form() {
    let f = one_of_everything("fields");
    let more = r##"
[[page]]
type = "licence"
file = "welcome.md"
[[page]]
type = "licence"
known = "Apache-2.0"
copyright = "2026 A"
"##;
    let questions = "[[page]]\ntype = \"form\"\n[[page.field]]\nid = \"a\"\nlabel = \"A\"\ntype = \"text\"\n[[page.field]]\nid = \"b\"\nlabel = \"B\"\ntype = \"choice\"\nchoices = [\"1\", \"2\"]\n";
    let icons = "[[icon]]\nfor = \"{drawer}/a\"\npicture = \"a.png\"\ntype = \"project\"\n[[icon]]\nfor = \"{drawer}/b\"\npicture = \"b.info\"\n";
    let rest = "[output]\nmake = [\"file\", \"lha\"]\nbeside = [\"files/ReadMe\"]\n[[requires]]\nmemory = 64\n[[requires]]\nfile = \"FONTS:x.font\"\nlater = true\n[[settings]]\npath = \"{drawer}/s\"\n[[ignore]]\nname = \"x\"\nreason = \"y\"\n[[licence]]\nname = \"L\"\nfile = \"welcome.md\"\n[[licence]]\nname = \"M\"\nknown = \"GPL-3.0-only\"\ncopyright = \"2026 A\"\nsource = \"https://a.b\"\n[[licence]]\nname = \"N\"\nknown = \"Apache-2.0\"\ncopyright = \"2026 A\"\n[[page]]\ntype = \"licence\"\nknown = \"GPL-3.0-only\"\ncopyright = \"2026 A\"\nsource = \"https://a.b\"\n[[autostart]]\nprogram = \"{drawer}/a\"\ncomponent = \"b\"\n[[leftover]]\npath = \"ENVARC:Old\"\n[earlier]\nprogram = \"Old\"\n";
    let t = std::fs::read_to_string(&f).unwrap();
    std::fs::write(&f, format!("{t}{more}{questions}{icons}{rest}")).unwrap();
    let mut h = window(Some(f.clone()));
    assert!(h.state().project.as_ref().unwrap().doc.is_some());
    h.state_mut().project.as_mut().unwrap().set("startup.0.file", Some("Startup-Sequence".into()));
    // Its reason is only there once something is chosen.
    for of in ["component.0.files.0", "assign.0", "startup.0", "variable.0", "write.0", "menu.0", "dock.0", "autostart.0", "url.0"] { h.state_mut().project.as_mut().unwrap().set(&format!("{of}.uninstall"), Some("remove".into())) }
    h.set_size(vec2(1400.0, 2400.0));
    for part_of in [true, false] {
        if !part_of { h.state_mut().project.as_mut().unwrap().remove("part_of") }
        for i in 0..8 {
            h.state_mut().page = i;
            for l in ["component", "component.0.files", "icon", "requires", "licence", "page.6.field", "page.5.field", "page.1.field"] { h.state_mut().at.insert(l.into(), i); }
            for (s, _, _) in SECTIONS { h.state_mut().section = s; h.state_mut().page = i; h.run_steps(2); }
        }
    }
    let drawn = forms::FIELDS.with(|f| f.borrow().clone());
    // The structures of the settings file, and where they are in it.
    let places = [("Package", "package"), ("MenuEntry", "menu"), ("DockEntry", "dock"), ("Autostart", "autostart"), ("UrlEntry", "url"), ("Leftover", "leftover"), ("PartOf", "part_of"), ("Earlier", "earlier"), ("Drawer", "drawer"), ("IconFor", "icon"), ("Output", "output"), ("Look", "look"), ("Page", "page"), ("Field", "page.field"),
        ("Write", "write"), ("Convert", "convert"), ("Own", "settings"), ("Scripts", "scripts"), ("Language", "language"), ("Component", "component"), ("Licence", "licence"), ("Requires", "requires"), ("Download", "requires.download"), ("Assign", "assign"), ("Startup", "startup"), ("Variable", "variable"), ("Run", "run"), ("Files", "component.files"), ("Ignore", "ignore")];
    let lists = ["component.files", "page.field", "requires.download"];
    let (mut at, mut renamed, mut n) = (None, None, 0);
    let mut missing = Vec::new();
    for l in include_str!("../../builder/src/settings.rs").lines().map(str::trim_end) {
        if let Some(name) = l.strip_prefix("pub struct ").and_then(|l| l.strip_suffix(" {")) {
            if name == "Settings" { continue }
            at = Some(places.iter().find(|p| p.0 == name).unwrap_or_else(|| panic!("where is {name}?")).1);
        } else if l == "}" { at = None }
        if let Some(name) = l.split("rename = \"").nth(1) { renamed = Some(name.split('"').next().unwrap().to_string()) }
        if let Some((name, _)) = l.strip_prefix("    pub ").and_then(|l| l.split_once(':')) {
            let name = renamed.take().unwrap_or(name.into());
            let Some(at) = at else { continue };
            n += 1;
            let path = format!("{at}.{name}");
            if !drawn.contains(&path) && !lists.contains(&path.as_str()) { missing.push(path) }
        }
    }
    assert!(n > 85, "{n}");
    assert!(missing.is_empty(), "{missing:?}");
}

/// A text that got another name leaves its translation behind, and then no installer can be made.
#[test]
fn a_translation_without_its_text_is_a_mistake() {
    let d = folder("renamed");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1500.0));
    h.run_steps(3);
    click(&mut h, "Languages");
    choose(&mut h, "Add a language", "Deutsch");
    click(&mut h, "Text Your town");
    write(&mut h, "Deutsch:", "Ihr Ort");
    assert_eq!(h.state().project.as_ref().unwrap().error, None);
    h.state_mut().project.as_mut().unwrap().set("page.1.field.0.label", Some("Your city".into()));
    h.run_steps(3);
    assert!(h.state().project.as_ref().unwrap().error.as_ref().is_some_and(|e| e.contains("nothing in the installer says \"Your town\"")));
    h.get_by_label_contains("1 of these texts aren't in the installer any more.");
    picture(&mut h, "renamed");
    // Both files are new. Without the language nobody needs them, and they aren't written.
    click(&mut h, "Begin with the English text");
    let page = d.join("welcome.de.md");
    let p = h.state_mut().project.as_mut().unwrap();
    assert!(!p.texts[&page].text().is_empty());
    p.undo();
    p.code = "de".into();
    p.draw();
    assert!(format!("{:?}", p.preview.steps[0]).contains("Hello"), "an empty new page isn't a translation");
    p.redo();
    p.remove("language.0");
    p.set("page.1.field.0.label", Some("Your town".into()));
    assert!(p.changed() || p.toml.text() == TOML);
    p.save(false).unwrap();
    assert!(!page.exists() && !d.join("de.toml").exists());
}

/// The last field of this name: a new entry is the last one, when they are filled from the top.
fn fill(h: &mut H, name: &str, t: &str) {
    use egui::accesskit::Role::{MultilineTextInput, TextInput};
    let find = |h: &H| h.get_all(egui_kittest::kittest::By::new().label(name).predicate(|n| [TextInput, MultilineTextInput].contains(&n.role()))).last().unwrap().focus();
    find(h);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run_steps(2);
    h.event(egui::Event::Text(t.into()));
    h.run_steps(4);
}
fn pick_last(h: &mut H, name: &str, what: &str) { h.get_all_by_role_and_label(egui::accesskit::Role::ComboBox, name).last().unwrap().click(); h.run_steps(4); click(h, what) }
fn tick(h: &mut H, name: &str) { h.get_by_label(name).click(); h.run_steps(4) }
#[test]
fn the_usual_place_is_suggested() {
    use egui::accesskit::Role::{Button, ComboBox};
    let d = folder("places");
    std::fs::create_dir_all(d.join("catalogs/german")).unwrap();
    for f in ["files/my.library", "catalogs/german/my.catalog", "files/readme.txt"] { std::fs::write(d.join(f), "x").unwrap() }
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Files");
    let before = toml(&h);
    h.state_mut().picked(Want::Files(0), vec![d.join("files/my.library")]);
    h.run_steps(4);
    // It is only said: the file stays in the program's drawer until somebody wants it otherwise.
    assert!(toml(&h).contains("\"files/my.library\"") && !toml(&h).contains("LIBS:"), "{}", toml(&h));
    picture(&mut h, "places");
    click(&mut h, "Use LIBS:");
    assert!(toml(&h).contains("from = \"files/my.library\"\nto = \"LIBS:\""), "{}", toml(&h));
    assert!(h.query_by_role_and_label(Button, "Use LIBS:").is_none());
    h.get_by_label_contains("SYS:Libs is a special drawer");
    wait(&mut h, "the preview", |s| s.project.as_ref().unwrap().preview.levels.iter().flat_map(|l| &l.cases).any(|c| c.name.starts_with("Files for ")));
    let cases: Vec<_> = h.state().project.as_ref().unwrap().preview.levels.iter().flat_map(|l| &l.cases).filter(|c| c.name.starts_with("Files for ")).collect();
    assert!(cases.len() == 1 && cases[0].name == "Files for special drawers");
    let page = format!("{:?}", cases[0].body);
    assert!(page.contains("my.library") && page.contains("SYS:Libs") && page.contains("to start") && cases[0].next.as_deref() == Some("I agree"), "{page}");
    h.state_mut().picked(Want::Files(0), vec![d.join("catalogs/german/my.catalog")]);
    h.run_steps(4);
    click(&mut h, "Use LOCALE:Catalogs/german");
    h.state_mut().picked(Want::Files(0), vec![d.join("files/readme.txt")]);
    h.run_steps(4);
    assert!(h.query_all(egui_kittest::kittest::By::new().role(Button).label_contains("Use ")).next().is_none());
    // All places are in the window, also in a small one.
    for size in [vec2(1400.0, 800.0), vec2(1000.0, 640.0), vec2(640.0, 480.0)] {
        h.set_size(size);
        h.run_steps(4);
        h.get_all_by_role_and_label(ComboBox, "Places").last().unwrap().scroll_to_me();
        h.run_steps(20);
        h.get_all_by_role_and_label(ComboBox, "Places").last().unwrap().click();
        h.run_steps(4);
        picture(&mut h, &format!("places-{}", size.y));
        for p in &alpaca::places::COMMON {
            let name = format!("{}   {}", p.at, p.what);
            h.get_by_role_and_label(Button, &name).focus();
            h.run_steps(if size.y < 700.0 { 12 } else { 1 });
            let r = h.get_by_role_and_label(Button, &name).rect();
            assert!(r.min.y >= 0.0 && r.max.y <= size.y && r.min.x >= 0.0 && r.max.x <= size.x, "{} {r:?}", p.at);
        }
        h.get_by_role_and_label(Button, "CLASSES:Gadgets   Gadget classes").focus();
        h.run_steps(12);
        click(&mut h, "CLASSES:Gadgets   Gadget classes");
        assert!(toml(&h).contains("to = \"CLASSES:Gadgets\""));
        h.state_mut().project.as_mut().unwrap().undo();
        h.run_steps(4);
    }
    assert_ne!(before, toml(&h));
}
fn made(h: &mut H, d: &Path, name: &str) {
    h.run_steps(3);
    assert_eq!(h.state().project.as_ref().unwrap().error, None, "{}", toml(h));
    click(h, "Check and build");
    click(h, "Build the installer");
    wait(h, "the installer", |s| s.busy.is_none() && s.built.is_some());
    if let Some(Err(e)) = &h.state().built { panic!("{e}\n{}", toml(h)) }
    std::fs::copy(d.join("alpaca.toml"), d.join(format!("{name}.toml"))).unwrap();
    std::fs::rename(d.join("Install_StudioTest"), d.join(name)).unwrap();
}

/// Packages made only with the forms, for tests/studio.py, which installs them on an Amiga.
#[test]
fn packages_for_an_amiga() {
    let d = folder("amiga");
    std::fs::create_dir_all(d.join("more")).unwrap();
    for n in ["Prog", "Prog2", "Prog3"] { std::fs::write(d.join("files").join(n), "Echo \"prog\"\n").unwrap() }
    std::fs::write(d.join("more/Extra"), "extra\n").unwrap();
    for i in 0..300 {
        let f = d.join(format!("vbios/{}/card{i}.rom", ["old", "new", "new/more"][i % 3]));
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, format!("rom {i}\n").repeat(i + 1)).unwrap();
    }
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/pages/art/llama.png"), d.join("art.png")).unwrap();
    // studio.py gives the archive that its server has.
    let lha = std::env::var("ALPACA_LHA").map(PathBuf::from).unwrap_or_else(|_| { std::fs::write(d.join("x.lha"), b"abc").unwrap(); d.join("x.lha") });
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 2400.0));
    h.run_steps(3);
    click(&mut h, "Program");
    fill(&mut h, "Name:", "Studio Test");
    fill(&mut h, "Drawer:", "StudioTest");
    fill(&mut h, "Identifier:", "org.alpaca.studiotest");
    fill(&mut h, "Date of the files:", "2026-01-01");

    click(&mut h, "Files");
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Batch...");
    h.state_mut().picked(Want::Folder(0), vec![d.join("vbios")]);
    h.run_steps(4);
    fill(&mut h, "To:", "{drawer}/vbios");
    assert!(toml(&h).contains("from = \"vbios/**\"\nto = \"{drawer}/vbios\""), "{}", toml(&h));
    wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
    h.run_steps(3);
    picture(&mut h, "batch");
    click(&mut h, "Add component");
    fill(&mut h, "Name:", "Extras");
    fill(&mut h, "Identifier:", "extra");
    tick(&mut h, "Chosen at first");
    h.state_mut().picked(Want::Folder(1), vec![d.join("more")]);
    h.run_steps(4);
    fill(&mut h, "To:", "{drawer}/extra");
    fill(&mut h, "Comment:", "made with the forms");
    pick_last(&mut h, "Restart", "Warm restart");

    click(&mut h, "Pictures and icons");
    click(&mut h, "Add icon");
    fill(&mut h, "Icon for:", "{drawer}/Prog");
    fill(&mut h, "Picture:", "art.png");
    fill(&mut h, "Tooltypes:", "ONE=1\nTWO");
    fill(&mut h, "Stack:", "123456");
    click(&mut h, "Add icon");
    fill(&mut h, "Icon for:", "{drawer}/extra/Extra");
    fill(&mut h, "Picture:", "art.png");
    let was = toml(&h);
    pick_last(&mut h, "Kind", "A document");
    let now = toml(&h);
    let p = h.state_mut().project.as_mut().unwrap();
    p.undo();
    assert_eq!(p.toml.text(), was);
    p.redo();
    assert_eq!(p.toml.text(), now);
    assert!(now.contains("tool = \"SYS:Utilities/MultiView\""), "{now}");
    pick_last(&mut h, "When", "Only with Extras");

    click(&mut h, "Requirements");
    click(&mut h, "Add library");
    fill(&mut h, "Library:", "alpaca-studio/x.library");
    fill(&mut h, "Version:", "2.24");
    tick(&mut h, "The installer can download it");
    h.state_mut().picked(Want::Sum("requires.0.download".into()), vec![lha]);
    wait(&mut h, "the checksum", |s| s.busy.is_none());
    fill(&mut h, "Address:", "http://10.0.2.2:8093/good.lha");
    fill(&mut h, "In the archive:", "Dl/Libs/x.library");

    click(&mut h, "Updating");
    click(&mut h, "Add file or drawer");
    fill(&mut h, "File or drawer:", "{drawer}/prefs");

    click(&mut h, "System");
    click(&mut h, "Add assign");
    fill(&mut h, "Name:", "ALPSTUDIO");
    click(&mut h, "Add assign");
    fill(&mut h, "Name:", "ALPSTUDIOX");
    fill(&mut h, "Place:", "{drawer}/extra");
    pick_last(&mut h, "When", "Only with Extras");
    click(&mut h, "Add startup line");
    fill(&mut h, "Line:", "Echo >NIL: alpaca-studio {town}");
    click(&mut h, "Add variable");
    fill(&mut h, "Name:", "alpacastudio/town");
    fill(&mut h, "Value:", "{town}");
    click(&mut h, "Add text file");
    fill(&mut h, "File:", "{drawer}/settings");
    fill(&mut h, "Text:", "TOWN={town}\nMORE=1\n");
    click(&mut h, "Add drawer");
    fill(&mut h, "Drawer:", "{drawer}/levels");
    click(&mut h, "Add command");
    fill(&mut h, "Command:", "Copy \"{drawer}/Prog\" T:alpaca-studio");
    picture(&mut h, "amiga-system");

    click(&mut h, "Workbench");
    for (name, program, sub, before) in [("Studio sub", "{drawer}/Prog", "Utilities", ""), ("Studio top", "{drawer}/Prog2", "", ""), ("Studio first", "{drawer}/Prog3", "", "Studio top")] {
        click(&mut h, "Add menu entry");
        fill(&mut h, "Name:", name);
        fill(&mut h, "Program:", program);
        if !sub.is_empty() { fill(&mut h, "In the submenu:", sub) }
        if !before.is_empty() { fill(&mut h, "Before:", before) }
    }
    click(&mut h, "Add AmiDock entry");
    fill(&mut h, "Name:", "Studio dock");
    fill(&mut h, "Program:", "{drawer}/Prog");
    click(&mut h, "Add program for addresses");
    fill(&mut h, "Name:", "Studio address");
    fill(&mut h, "Program:", "{drawer}/Prog");
    fill(&mut h, "Kinds:", "alpacastudio");
    fill(&mut h, "Arguments:", "\"{address}\"");
    picture(&mut h, "amiga-workbench");

    click(&mut h, "Script");
    click(&mut h, "Add a script");
    fill(&mut h, "The script", "function plan()\n  alpaca.startup(\"Echo >NIL: alpaca-studio-script\")\n  alpaca.say(\"It is ready.\")\nend\n");
    h.get_by_label_contains("Lua can read it.");

    click(&mut h, "Languages");
    choose(&mut h, "Add a language", "Deutsch");
    for (en, de) in [("Your town", "Ihr Ort"), ("It is ready.", "Es ist fertig.")] { click(&mut h, &format!("Text {en}")); fill(&mut h, "Deutsch:", de) }
    click(&mut h, "Begin with the English text");
    fill(&mut h, "The page in Deutsch", "# Willkommen\n\nDiese Seite ist **deutsch**.\n");
    picture(&mut h, "amiga-languages");
    made(&mut h, &d, "v1");

    // The next version: without two entries, and its settings have new names.
    click(&mut h, "Program");
    fill(&mut h, "Version:", "1.1");
    click(&mut h, "Workbench");
    h.state_mut().at.insert("menu".into(), 0);
    h.run_steps(3);
    click(&mut h, "Remove menu entry");
    click(&mut h, "Remove AmiDock entry");
    click(&mut h, "Updating");
    click(&mut h, "Add settings file");
    fill(&mut h, "File:", "{drawer}/prefs");
    fill(&mut h, "Names:", "speed -> SPEED\nold ->");
    made(&mut h, &d, "v2");
    drop(h);

    // Something that goes into its drawer.
    std::fs::remove_dir_all(d.join("files")).unwrap();
    std::fs::create_dir_all(d.join("files")).unwrap();
    std::fs::write(d.join("files/addon"), "addon\n").unwrap();
    std::fs::write(d.join("alpaca.toml"), TOML).unwrap();
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1500.0));
    h.run_steps(3);
    click(&mut h, "Program");
    fill(&mut h, "Name:", "Studio Addon");
    fill(&mut h, "Drawer:", "StudioTest");
    fill(&mut h, "Identifier:", "org.alpaca.studioaddon");
    tick(&mut h, "Install into another program's drawer");
    fill(&mut h, "Other program:", "Studio Test");
    fill(&mut h, "Its identifier:", "org.alpaca.studiotest");
    fill(&mut h, "A file of it:", "Prog");
    made(&mut h, &d, "addon");
}

/// Pages are moved, added, removed and edited in the tree, and each of these is one step for Undo.
#[test]
fn the_tree_is_changed() {
    let d = folder("tree-edit");
    // A page that is shown somewhere else stands between the two that can be moved.
    std::fs::write(d.join("alpaca.toml"), TOML.replace("[[page]]\ntype = \"form\"", "[[page]]\ntype = \"progress\"\nfile = \"legal.md\"\n\n[[page]]\ntype = \"form\"")).unwrap();
    std::fs::write(d.join("legal.md"), "Legal.\n").unwrap();
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 1150.0));
    h.run_steps(3);
    click(&mut h, "Tree");
    let titles = |h: &H| h.state().project.as_ref().unwrap().preview.levels.iter().map(|l| l.title.clone()).collect::<Vec<_>>();
    let off = |h: &H, name: &str| egui_kittest::kittest::NodeT::accesskit_node(&h.get_by_role_and_label(egui::accesskit::Role::Button, name)).is_disabled();
    let was = titles(&h);
    let first = toml(&h);
    assert_eq!(was, ["Welcome", "Settings", "Drawer", "Uninstalling", "Ready", "Installing", "Finished"]);
    assert!(off(&h, "Move the page up") && !off(&h, "Move the page down") && !off(&h, "Remove page"));
    click(&mut h, "Move the page down");
    assert_eq!(titles(&h)[..2], ["Settings", "Welcome"]);
    // It stays chosen, so it can go on.
    assert!(h.state().case == (1, 0) && !off(&h, "Move the page up") && off(&h, "Move the page down"));
    h.state_mut().project.as_mut().unwrap().undo();
    assert_eq!(toml(&h), first);
    h.run_steps(3);

    // With the mouse, far below the last place it can go to.
    let at = |h: &H, name: &str| h.get_by_label(name).rect().center();
    let from = at(&h, "Level 1, Welcome: As usual");
    let to = at(&h, "Level 3, Drawer: Not there yet");
    h.drag_at(from);
    h.run_steps(2);
    h.hover_at(from + vec2(30.0, 40.0));
    h.run_steps(2);
    h.hover_at(to);
    h.run_steps(2);
    picture(&mut h, "tree-drag");
    h.drop_at(to);
    h.run_steps(4);
    assert_eq!(titles(&h)[..3], ["Settings", "Welcome", "Drawer"]);
    assert!(h.state().tree && h.state().case == (1, 0));
    let moved = toml(&h);
    // One that stays where it is changes nothing, and Alpaca's own boxes can't be dragged.
    for (name, by) in [("Level 2, Welcome: As usual", 10.0), ("Level 3, Drawer: Not there yet", -200.0)] {
        let from = at(&h, name);
        h.drag_at(from);
        h.run_steps(2);
        h.hover_at(from + vec2(0.0, by));
        h.run_steps(2);
        h.drop_at(from + vec2(0.0, by));
        h.run_steps(4);
        assert_eq!(toml(&h), moved, "{name}");
    }

    // A new page comes after the chosen one.
    h.run_steps(30);
    click(&mut h, "Level 1, Settings: As usual");
    choose(&mut h, "Add a page", "Text");
    assert_eq!(titles(&h).len(), 8);
    assert!(h.state().case == (1, 0) && titles(&h)[2] == "Welcome", "{:?}", titles(&h));
    choose(&mut h, "Add a page", "Questions");
    assert!(titles(&h).len() == 9 && h.state().case == (2, 0));
    picture(&mut h, "tree-edit");
    click(&mut h, "Remove page");
    assert_eq!(titles(&h).len(), 8);
    h.state_mut().project.as_mut().unwrap().undo();
    h.state_mut().project.as_mut().unwrap().undo();
    h.run_steps(3);
    assert_eq!(titles(&h).len(), 8, "questions and page are one step");

    // Editing goes to what is behind the box, and Alpaca's own have nothing.
    click(&mut h, "Level 1, Settings: The installer is damaged");
    assert!(off(&h, "Edit what is behind the box"));
    let drawer = titles(&h).iter().position(|t| t == "Drawer").unwrap() + 1;
    click(&mut h, &format!("Level {drawer}, Drawer: A copy was found"));
    assert!(off(&h, "Remove page") && off(&h, "Move the page up") && off(&h, "Move the page down"));
    click(&mut h, "Edit what is behind the box");
    assert!(!h.state().viewing && h.state().section == Section::Earlier);
    click(&mut h, "Tree");
    click(&mut h, "Level 1, Settings: As usual");
    click(&mut h, "Edit what is behind the box");
    assert!(h.state().section == Section::Pages);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Question:");

    // A page whose answer is used can be removed, but then it says what is wrong.
    h.state_mut().project.as_mut().unwrap().add("variable", &[("name", "x".into()), ("value", "{town}".into())]);
    click(&mut h, "Tree");
    click(&mut h, "Remove page");
    let e = h.state().project.as_ref().unwrap().error.clone().expect("an answer is missing");
    h.get_by_label(&e.replace('\n', " "));
    h.set_size(vec2(640.0, 480.0));
    h.run_steps(4);
    picture(&mut h, "tree-edit-640");
    // With a mistake in the settings the tree is the old one, and can't be changed.
    let good = toml(&h);
    for bad in ["x = = 1".to_string(), format!("nonsense = 1\n{good}")] {
        h.state_mut().project.as_mut().unwrap().set_all(bad.clone());
        h.run_steps(3);
        assert!(off(&h, "Remove page") && off(&h, "Edit what is behind the box") && off(&h, "Move the page up") && off(&h, "Move the page down") && h.query_by_label("Add a page").is_none());
        h.get_by_label_contains("The settings have a mistake.");
        let from = at(&h, "Level 1, Welcome: As usual");
        h.drag_at(from);
        h.run_steps(2);
        h.hover_at(from + vec2(0.0, 100.0));
        h.run_steps(2);
        h.drop_at(from + vec2(0.0, 100.0));
        h.run_steps(4);
        assert_eq!(toml(&h), bad);
        h.state_mut().project.as_mut().unwrap().undo();
        h.run_steps(3);
        assert!(!off(&h, "Remove page"));
    }
    // A letter alone never removes anything.
    h.key_press(egui::Key::R);
    h.run_steps(3);
    assert_eq!(toml(&h), good);
}

/// In every section one action is one step for Undo, with the button and the keys, and both go back to where it was made.
#[test]
fn undo_works_in_every_section() {
    let d = folder("undo-all");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.set_size(vec2(1400.0, 2000.0));
    h.run_steps(3);
    let all = |h: &H| { let p = h.state().project.as_ref().unwrap(); (p.toml.text().to_string(), p.texts.iter().filter(|t| t.1.on_disk() || !t.1.text().is_empty()).map(|t| (t.0.clone(), t.1.text().to_string())).collect::<Vec<_>>()) };
    let off = |h: &H, name: &str| egui_kittest::kittest::NodeT::accesskit_node(&h.get_by_role_and_label(egui::accesskit::Role::Button, name)).is_disabled();
    assert!(off(&h, "Undo") && off(&h, "Redo"));
    let ctrl = egui::Modifiers::COMMAND;
    type Do = fn(&mut H);
    let actions: [(&str, Section, Do); 22] = [
        ("Program", Section::Program, |h| fill(h, "Name:", "Another")),
        ("Program", Section::Program, |h| tick(h, "Install into another program's drawer")),
        ("Program", Section::Program, |h| fill(h, "Date of the files:", "2026-01-01")),
        ("Files", Section::Files, |h| click(h, "Add component")),
        ("Files", Section::Files, |h| { let f = h.state().project.as_ref().unwrap().root.join("files"); h.state().send.send(Done::Picked(Want::Folder(0), vec![f.join("data"), f])).unwrap(); h.run_steps(3) }),
        ("Pages", Section::Pages, |h| choose(h, "Add a page", "Text")),
        ("Pages", Section::Pages, |h| choose(h, "Add a page", "Licence")),
        ("Pages", Section::Pages, |h| { h.state_mut().page = 1; h.run_steps(3); choose(h, "Answer", "One of a list") }),
        ("Licences", Section::Licences, |h| click(h, "Add licence")),
        ("Pictures and icons", Section::Look, |h| click(h, "Add icon")),
        ("Requirements", Section::Needs, |h| click(h, "Add library")),
        ("Updating", Section::Earlier, |h| tick(h, "Look for an installation made without Alpaca")),
        ("Updating", Section::Earlier, |h| click(h, "Add settings file")),
        ("System", Section::System, |h| click(h, "Add variable")),
        ("Workbench", Section::Workbench, |h| click(h, "Add menu entry")),
        ("Languages", Section::Languages, |h| choose(h, "Add a language", "Deutsch")),
        ("Script", Section::Script, |h| click(h, "Add a script")),
        ("Check and build", Section::Build, |h| {
            h.state_mut().checked = Some(Ok(vec![Finding::Missing { name: "q.library".into(), by: vec!["Prog".into()], certain: true }]));
            h.run_steps(3);
            click(h, "The user needs q.library");
            assert!(h.query_by_label("The user needs q.library").is_none());
        }),
        ("All settings", Section::Text, |h| { h.get_by_label("The settings file").focus(); h.run_steps(2); h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Home); h.event(egui::Event::Text("# New\n".into())); h.run_steps(3) }),
        ("Tree", Section::Program, |h| click(h, "Move the page down")),
        ("Tree", Section::Program, |h| choose(h, "Add a page", "Text")),
        ("Tree", Section::Program, |h| click(h, "Remove page")),
    ];
    for (i, (name, section, act)) in actions.into_iter().enumerate() {
        let tree = name == "Tree";
        click(&mut h, "Program");
        click(&mut h, name);
        if tree { h.state_mut().step = 0; h.state_mut().case = (0, 0); h.run_steps(2) }
        let was = all(&h);
        act(&mut h);
        let now = all(&h);
        assert_ne!(was, now, "{i} {name}");
        // From somewhere else. The text of all settings shows everything itself, so nothing is opened from there.
        let away = |h: &mut H| if tree { click(h, "Tree") } else { click(h, if name == "Files" { "Program" } else { "Files" }) };
        let here = |h: &H, what: &str| { let s = h.state(); assert!(if tree { s.viewing && s.tree } else { !s.viewing && s.section == section }, "{what} {i} {name}: {:?}", s.section) };
        away(&mut h);
        if i % 2 == 0 { click(&mut h, "Undo") } else { h.key_press_modifiers(ctrl, egui::Key::Z); h.run_steps(3) }
        assert_eq!(all(&h), was, "undo {i} {name}");
        here(&h, "undo");
        assert!(off(&h, "Undo"), "more than one step: {i} {name}");
        if section == Section::Build { h.get_by_label("The user needs q.library"); }
        away(&mut h);
        match i % 3 { 0 => click(&mut h, "Redo"), 1 => { h.key_press_modifiers(ctrl, egui::Key::Y); h.run_steps(3) } _ => { h.key_press_modifiers(ctrl | egui::Modifiers::SHIFT, egui::Key::Z); h.run_steps(3) } }
        assert_eq!(all(&h), now, "redo {i} {name}");
        here(&h, "redo");
        h.key_press_modifiers(ctrl, egui::Key::Z);
        h.run_steps(3);
        assert_eq!(all(&h), was, "undo again {i} {name}");
        if h.state().viewing { click(&mut h, "Tree") }
    }

    // In a text field the keys do the same: letters typed without a pause are one step.
    click(&mut h, "Program");
    fill(&mut h, "Name:", "One");
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name:").type_text("Two");
    h.run_steps(3);
    let one = toml(&h);
    std::thread::sleep(Duration::from_millis(1100));
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name:").type_text("Three");
    h.run_steps(3);
    assert_ne!(toml(&h), one);
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(toml(&h), one, "a pause begins a new step");
    h.key_press_modifiers(ctrl, egui::Key::Z);
    h.run_steps(3);
    assert_eq!(toml(&h), TOML);
    // Another program changed only the ends of the lines: that is no step.
    fill(&mut h, "Name:", "Three");
    h.state_mut().project.as_mut().unwrap().save(false).unwrap();
    let file = d.join("alpaca.toml");
    let t = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, if t.contains("\r\n") { t.replace("\r\n", "\n") } else { t.replace('\n', "\r\n") }).unwrap();
    let was = toml(&h);
    let p = h.state_mut().project.as_mut().unwrap();
    assert!(p.look_outside().is_empty());
    p.undo();
    assert_ne!(p.toml.text(), was, "the step before it");
    p.redo();
    p.save(false).unwrap();
    // Behind a question the keys do nothing, also in a text field.
    h.run_steps(2);
    fill(&mut h, "Name:", "Four");
    let was = toml(&h);
    h.state_mut().ask = Some(After::Close);
    h.run_steps(3);
    for k in [egui::Key::Z, egui::Key::Y] { h.key_press_modifiers(ctrl, k); h.run_steps(3); assert_eq!(toml(&h), was) }
    h.state_mut().ask = None;
    h.run_steps(2);
    h.state_mut().project.as_mut().unwrap().save(false).unwrap();
    // A new installer has nothing to undo yet.
    h.key_press_modifiers(ctrl, egui::Key::Y);
    h.run_steps(3);
    h.state_mut().project.as_mut().unwrap().save(false).unwrap();
    click(&mut h, "New");
    assert!(h.state().new.is_some() && off(&h, "Undo") && off(&h, "Redo"));
}

/// Making a large installer can be stopped, also by closing the window.
#[test]
fn a_build_is_stopped() {
    let d = folder("stopped");
    let mut n = 1u64;
    std::fs::write(d.join("files/large"), (0..24 << 20).map(|_| { n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (n >> 56) as u8 }).collect::<Vec<_>>()).unwrap();
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Build");
    assert_eq!(h.state().busy, Some("Building the installer"));
    std::thread::sleep(Duration::from_millis(300));
    click(&mut h, "Stop");
    let start = Instant::now();
    while h.state().busy.is_some() { assert!(start.elapsed() < Duration::from_secs(8)); std::thread::sleep(Duration::from_millis(20)); h.step() }
    let made = || std::fs::read_dir(&d).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("Install_")).count();
    assert!(h.state().built.is_none() && h.state().said.as_ref().unwrap().1.starts_with("Stopped") && made() == 0, "{:?}", h.state().said);
    picture(&mut h, "stopped");
    // The next one isn't stopped at once, but goes when the window does.
    click(&mut h, "Build");
    std::thread::sleep(Duration::from_millis(300));
    h.run_steps(2);
    assert!(h.state().busy.is_some());
    let stop = h.state().stop.clone();
    drop(h);
    assert!(stop.load(Relaxed));
    let start = Instant::now();
    while std::sync::Arc::strong_count(&stop) > 1 { assert!(start.elapsed() < Duration::from_secs(8)); std::thread::sleep(Duration::from_millis(20)) }
    assert_eq!(made(), 0);
}

/// The About window tells which copy this is, and shows the licence of everything in the program.
#[test]
fn about_shows_the_age_and_every_licence() {
    let file = include_str!("../../LICENCES-STUDIO.txt");
    // Every line that names a part is one in the list.
    let named = file.split(&"=".repeat(100)).skip(1).map(|t| t.trim_start().lines().take_while(|l| !l.is_empty()).count()).sum::<usize>();
    assert_eq!(about::PARTS.len(), named + 1);
    assert!(about::PARTS.iter().all(|p| p.text.len() > 200 && p.version.chars().any(|c| c.is_ascii_digit())));
    // What Cargo.lock has and the program uses was listed in this version.
    let lock = include_str!("../../Cargo.lock").replace('\r', "");
    let own = ["Alpaca Studio", "Rust-standard-library", "Lua", "XZ-Embedded", "curl", "OpenSSL", "zlib", "DejaVu-Sans"];
    for p in about::PARTS.iter().filter(|p| !own.contains(&p.name) && !p.name.starts_with("Rust-std:")) {
        assert!(lock.contains(&format!("name = \"{}\"\nversion = \"{}\"", p.name, p.version)), "run builder/licences.py: {} {}", p.name, p.version);
    }
    for p in ["egui", "eframe", "winit", "wgpu", "rfd", "toml", "liblzma-sys", "epaint_default_fonts"] { assert!(about::PARTS.iter().any(|x| x.name == p), "{p}") }
    // The list for AmigaOS was made from the same Cargo.lock, and has the parts that only it has.
    let amiga = include_str!("../../LICENCES-AMIGA.txt");
    let l = amiga.split(&"=".repeat(100)).skip(1).flat_map(|t| t.trim_start().lines().take_while(|l| !l.is_empty())).map(|l| { let mut w = l.split_whitespace(); (w.next().unwrap(), w.next().unwrap()) }).collect::<Vec<_>>();
    for (n, v) in l.iter().filter(|p| !own.contains(&p.0) && !["amigaos4", "clib4"].contains(&p.0) && !p.0.starts_with("Rust-std:")) { assert!(lock.contains(&format!("name = \"{n}\"\nversion = \"{v}\"")), "run builder/licences.py amiga: {n} {v}") }
    for p in ["amigaos4", "clib4", "egui", "OpenSSL", "Rust-std:gimli"] { assert!(l.iter().any(|x| x.0 == p), "{p}") }
    assert!(!l.iter().any(|p| ["wgpu", "winit"].contains(&p.0)));
    let d = folder("about");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    h.run_steps(3);
    let was = toml(&h);
    click(&mut h, "Project menu");
    click(&mut h, "Project: About...");
    h.get_by_label_contains(about::MADE);
    h.get_by_label_contains(&format!("Version {}", alpaca::VERSION));
    h.get_by_label("Licence of Alpaca Studio");
    picture(&mut h, "about");
    assert_eq!(about::VERSION, alpaca::VERSION);
    let title = h.state().title();
    assert!(title.starts_with(&format!("Alpaca Studio v{} [ ", alpaca::VERSION)), "{title}");
    let (major, minor) = about::VERSION.split_once('.').unwrap();
    assert!(major == "1" && minor.parse::<u32>().unwrap() > 90);
    h.get_by_label("paypal.me/derfsss");
    // Behind it nothing listens.
    for (m, k) in [(egui::Modifiers::COMMAND, egui::Key::Z), (egui::Modifiers::NONE, egui::Key::F5), (egui::Modifiers::COMMAND, egui::Key::S)] { h.key_press_modifiers(m, k); h.run_steps(3) }
    assert!(toml(&h) == was && !h.state().viewing && h.state().project.as_ref().unwrap().changed() && h.state().about.is_some());
    click(&mut h, "accesskit");
    h.get_by_label("Licence of accesskit");
    // The longest line and the smallest window.
    let wide = about::PARTS.iter().enumerate().max_by_key(|p| p.1.text.lines().map(str::len).max()).unwrap().0;
    h.state_mut().about = Some(wide);
    h.set_size(vec2(640.0, 480.0));
    h.run_steps(4);
    picture(&mut h, "about-640");
    h.key_press(egui::Key::C);
    h.run_steps(3);
    assert!(h.state().about.is_none());
    // It is there without a package too.
    let mut h = window(None);
    click(&mut h, "Project menu");
    click(&mut h, "Project: About...");
    assert!(h.state().about.is_some());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().about.is_none());
}

/// The templates lie in a folder beside the program, and the user's own ones can be put there.
#[test]
fn a_template_is_opened() {
    let _ = std::fs::remove_dir_all(own_file().unwrap().parent().unwrap());
    let d = folder("template");
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Project menu");
    click(&mut h, "Project: Open template...");
    let t = templates::program_folder().unwrap().join("Templates");
    let list = |h: &H| h.state().templates.as_ref().unwrap().list.iter().map(|t| (t.name.clone(), t.about.clone(), t.wrong.is_some())).collect::<Vec<_>>();
    assert!(list(&h).len() == alpaca::new::TEMPLATES.len() && list(&h).iter().all(|t| !t.2) && list(&h).iter().any(|t| t.0 == "game" && t.1 == "A game"), "{:?}", list(&h));
    // Own ones: a finished package, a file alone, one with a mistake. Something else isn't one.
    std::fs::create_dir_all(t.join("Mine/files/data")).unwrap();
    for (f, x) in [("alpaca.toml", TOML.as_bytes()), ("welcome.md", b"# Hello\r\nmail@example.org"), ("finish.md", b"# Done"), ("files/Prog", &[0u8, 255, 13, 10, 64]), ("files/data/x", b"@NAME@")] { std::fs::write(t.join("Mine").join(f), x).unwrap() }
    std::fs::write(t.join("Short.toml"), TOML.replace("My Program", "Small")).unwrap();
    std::fs::write(t.join("Wrong.toml"), "[package\n").unwrap();
    std::fs::write(t.join("Notes.txt"), "x").unwrap();
    h.state_mut().templates.as_mut().unwrap().again();
    h.run_steps(3);
    let l = list(&h);
    assert!(l.len() == 14 && l.contains(&("Mine".into(), "My Program".into(), false)) && l.contains(&("Short".into(), "Small".into(), false)) && l.iter().any(|t| t.0 == "Wrong" && t.2), "{l:?}");
    picture(&mut h, "templates");
    // Behind it nothing listens, and one with a mistake can't be used.
    h.key_press(egui::Key::F5);
    h.run_steps(3);
    assert!(!h.state().viewing);
    h.state_mut().templates.as_mut().unwrap().at = l.iter().position(|t| t.0 == "Wrong").unwrap();
    h.run_steps(2);
    click(&mut h, "Use it");
    assert!(h.state().templates.is_some() && h.state().new.is_none());
    // Changes are asked about first.
    h.state_mut().project.as_mut().unwrap().set("package.name", Some("Other".into()));
    h.state_mut().templates.as_mut().unwrap().at = l.iter().position(|t| t.0 == "Mine").unwrap();
    h.run_steps(2);
    click(&mut h, "Use it");
    assert!(h.state().ask.is_some() && h.state().new.is_none());
    click(&mut h, "Don't save");
    assert!(h.state().new.as_ref().unwrap().0.own.as_ref().unwrap().ends_with("Mine/alpaca.toml"));
    fill(&mut h, "Name:", "New One");
    h.state_mut().picked(Want::NewFolder, vec![d.join("made")]);
    h.run_steps(3);
    picture(&mut h, "template-new");
    click(&mut h, "Create");
    let p = h.state().project.as_ref().unwrap_or_else(|| panic!("{:?}", h.state().said));
    let doc = p.doc.as_ref().unwrap();
    assert!(p.error.is_none() && doc.text("package.name").unwrap() == "New One" && doc.text("package.drawer").unwrap() == "New One" && doc.text("package.id").unwrap().ends_with(".newone"), "{:?}\n{}", p.error, p.toml.text());
    let made = |f: &str| std::fs::read(d.join("made").join(f)).unwrap();
    assert!(made("files/Prog") == [0u8, 255, 13, 10, 64] && made("files/data/x") == b"New One" && made("welcome.md") == b"# Hello\nmail@example.org");
    assert_eq!(std::fs::read_to_string(t.join("Mine/alpaca.toml")).unwrap(), TOML, "the template stays as it is");
    // Every one of Alpaca's own gives what "new" gives.
    for x in &alpaca::new::TEMPLATES {
        let a = Answers { name: "Abc Def".into(), version: "1.0".into(), id: "com.github.me.abc".into(), template: x.name.into(), ..Default::default() };
        let (one, two) = (d.join("one").join(x.name), d.join("two").join(x.name));
        alpaca::new::make(&one, &a).unwrap();
        alpaca::new::make(&two, &Answers { own: Some(t.join(x.name).join("alpaca.toml")), ..a }).unwrap();
        let all = |d: &Path| { let mut l = alpaca::files::find(d, "**", &|| false).unwrap().into_iter().map(|(f, n)| (n.join("/"), std::fs::read(f).unwrap())).collect::<Vec<_>>(); l.sort(); l };
        assert!(!all(&one).is_empty() && all(&one) == all(&two), "{}", x.name);
    }
    // The folder is only made once: what the user deletes stays away.
    std::fs::remove_dir_all(t.join("full")).unwrap();
    click(&mut h, "Project menu");
    click(&mut h, "Project: Open template...");
    assert_eq!(list(&h).len(), 13);
    click(&mut h, "Cancel");
    // A folder from an older Studio gets what is new, once.
    std::fs::remove_dir_all(t.join("suite")).unwrap();
    let text = own_text();
    std::fs::write(own_file().unwrap(), text.lines().filter(|l| !l.starts_with("templates")).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    assert_ne!(text, own_text());
    let names = |h: &mut H| { click(h, "Project menu"); click(h, "Project: Open template..."); let l = list(h).into_iter().map(|t| t.0).collect::<Vec<_>>(); click(h, "Cancel"); l };
    let l = names(&mut h);
    assert!(l.contains(&"suite".into()) && !l.contains(&"full".into()) && l.len() == 13, "{l:?}");
    std::fs::remove_dir_all(t.join("suite")).unwrap();
    assert_eq!(names(&mut h).len(), 12);
    assert!(h.state().templates.is_none());
}

/// The last five files are in the menu, also after a new start.
#[test]
fn the_history_has_the_last_files() {
    let _ = std::fs::remove_file(own_file().unwrap());
    let d = folder("history");
    let l: Vec<PathBuf> = (0..6).map(|i| { let f = d.join(format!("p{i}")); std::fs::create_dir_all(f.join("files")).unwrap(); for x in ["alpaca.toml", "welcome.md", "finish.md", "files/ReadMe"] { std::fs::copy(d.join(x), f.join(x)).unwrap(); } f.join("alpaca.toml") }).collect();
    let mut h = window(None);
    for f in &l { h.state_mut().open(f) }
    let newest = |n: &[usize]| n.iter().map(|i| l[*i].clone()).collect::<Vec<_>>();
    assert_eq!(h.state().history, newest(&[5, 4, 3, 2, 1]));
    h.state_mut().open(&l[2]);
    h.state_mut().open(&d.join("nothing.toml"));
    assert_eq!(h.state().history, newest(&[2, 5, 4, 3, 1]));
    h.state_mut().remember("com.github.me.prog");
    // A second window saves a file.
    let mut other = window(Some(l[3].clone()));
    other.state_mut().project.as_mut().unwrap().set("package.name", Some("Saved".into()));
    other.state_mut().save();
    let mut h = window(None);
    assert_eq!((h.state().history.clone(), h.state().mine.as_str()), (newest(&[3, 2, 5, 4, 1]), "com.github.me"));
    let line = |h: &H, i: usize| format!("History: {}", templates::line(i, &h.state().history[i]));
    click(&mut h, "Project menu");
    click(&mut h, "Project: History");
    picture(&mut h, "history");
    let t = line(&h, 3);
    click(&mut h, &t);
    assert!(h.state().project.as_ref().unwrap().toml.path == l[4] && h.state().history == newest(&[4, 3, 2, 5, 1]), "{:?}", h.state().history);
    // One that is gone is taken off.
    std::fs::remove_file(&l[2]).unwrap();
    click(&mut h, "Project menu");
    click(&mut h, "Project: History");
    let t = line(&h, 2);
    click(&mut h, &t);
    assert!(h.state().said.as_ref().unwrap().0 && h.state().history == newest(&[4, 3, 5, 1]));
    // An installer that was unpacked is in it too.
    click(&mut h, "Build");
    wait(&mut h, "the installer", |s| s.built.is_some());
    let f = l[4].with_file_name("Install_MyProgram");
    h.state_mut().picked(Want::Unpack, vec![f.clone()]);
    wait(&mut h, "it to open", |s| s.package.is_some());
    assert_eq!(h.state().history[0], f);
    h.state_mut().open(&l[1]);
    h.run_steps(3);
    click(&mut h, "Project menu");
    click(&mut h, "Project: History");
    let t = line(&h, 1);
    click(&mut h, &t);
    wait(&mut h, "it to open again", |s| s.package.is_some());
    assert_eq!(templates::line(0, Path::new(&"x".repeat(100))).chars().count(), 67);
}

/// The open package becomes a template, with what isn't saved yet, and a new installer can be made from it.
#[test]
fn a_package_is_saved_as_a_template() {
    let _ = std::fs::remove_dir_all(own_file().unwrap().parent().unwrap());
    let d = folder("keep");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("../keep-more")).unwrap();
    for (f, x) in [(".git/x", "x"), ("Install_MyProgram", "x"), ("My-Program-0.9-Install.lha", "x"), ("files/Install_MyProgram", "stays"), ("../keep-more/y", "y")] { std::fs::write(d.join(f), x).unwrap() }
    let mut h = window(Some(d.join("alpaca.toml")));
    click(&mut h, "Files");
    h.state_mut().picked(Want::Files(0), vec![std::path::absolute(d.join("../keep-more/y")).unwrap()]);
    let p = h.state_mut().project.as_mut().unwrap();
    assert!(p.toml.text().contains("\"../keep-more/y\""), "{}", p.toml.text());
    p.text("welcome.md").unwrap();
    p.set_text("welcome.md", "# Not saved\n".into());
    h.run_steps(3);
    let save = |h: &mut H| { click(h, "Project menu"); click(h, "Project: Save as template...") };
    save(&mut h);
    assert_eq!(h.state().saving.as_ref().unwrap().name, "My Program");
    picture(&mut h, "template-save");
    for bad in ["a:b", "nul", "x.", "a?", ""] {
        if bad.is_empty() { h.state_mut().saving.as_mut().unwrap().name.clear(); h.run_steps(2) } else { fill(&mut h, "Name:", bad) }
        click(&mut h, "Save");
        assert!(h.state().saving.is_some() && h.state().busy.is_none(), "{bad}");
    }
    let done = |h: &mut H, name: &str, button: &str| { fill(h, "Name:", name); click(h, button); wait(h, "the template", |s| s.busy.is_none() && s.saving.is_none()); h.state().said.clone().unwrap() };
    let t = templates::program_folder().unwrap().join("Templates");
    let said = done(&mut h, "My own", "Save");
    assert!(!said.0, "{said:?}");
    let all = |d: &Path| { let mut l = alpaca::files::find(d, "**", &|| false).unwrap().into_iter().map(|f| f.1.join("/")).collect::<Vec<_>>(); l.sort(); l };
    assert_eq!(all(&t.join("My own")), ["alpaca.toml", "files/Install_MyProgram", "files/ReadMe", "files/data/a.txt", "finish.md", "welcome.md"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(std::fs::read_to_string(t.join("My own/welcome.md")).unwrap(), "# Not saved\n");
    let more = std::path::absolute(d.join("../keep-more/y")).unwrap().to_string_lossy().replace('\\', "/");
    assert!(std::fs::read_to_string(t.join("My own/alpaca.toml")).unwrap().contains(&format!("\"{more}\"")));
    // The package itself stays as it is, and unsaved.
    let p = h.state_mut().project.as_mut().unwrap();
    assert!(p.changed() && p.toml.path == d.join("alpaca.toml") && std::fs::read_to_string(d.join("alpaca.toml")).unwrap() == TOML);
    // The same name only replaces it if that is wanted.
    p.set_text("welcome.md", "# Again\n".into());
    assert!(alpaca::new::keep(&p.toml.path, p.files(), &t, "My own", false).unwrap_err().contains("already"));
    save(&mut h);
    fill(&mut h, "Name:", "My own");
    assert!(h.query_by_label("Save as template").is_none() || h.query_by_label("Replace it").is_some());
    let said = done(&mut h, "My own", "Replace it");
    assert!(!said.0 && std::fs::read_to_string(t.join("My own/welcome.md")).unwrap() == "# Again\n", "{said:?}");
    assert!(!t.join(".new").exists() && !t.join(".old").exists());
    // It is in the list, and a new installer from it can be built.
    let l = templates::Templates::open().unwrap().list;
    assert!(l.len() == alpaca::new::TEMPLATES.len() + 1 && l.iter().any(|t| t.name == "My own" && t.wrong.is_none()));
    let f = alpaca::new::make(&d.join("made"), &Answers { name: "Two".into(), version: "1.0".into(), id: "com.github.me.two".into(), own: Some(t.join("My own/alpaca.toml")), ..Default::default() }).unwrap();
    alpaca::write(&f, alpaca::RUNTIME, None).unwrap();
    // With a mistake in the settings there is no template.
    h.state_mut().project.as_mut().unwrap().set("package.version", Some("x".into()));
    h.run_steps(2);
    save(&mut h);
    assert!(h.state().saving.is_none() && h.state().said.as_ref().unwrap().0);
}

#[path = "../../amiga/window/src/paint.rs"]
mod paint;
#[path = "../../amiga/window/src/font.rs"]
mod font;
/// AmigaOS's window draws only what has changed. That has to be the same picture as a completely new one.
#[test]
fn the_title_lets_the_window_rest() {
    let ctx = egui::Context::default();
    let mut waits = Vec::new();
    for title in ["a", "a", "a", "a", "b", "b", "b", "b"] {
        let mut o = ctx.run_ui(egui::RawInput::default(), |ui| crate::react::name_window(ui.ctx(), title));
        o.textures_delta.clear();
        waits.push(o.viewport_output[&egui::ViewportId::ROOT].repaint_delay > Duration::from_secs(60));
    }
    // It may draw again for a new title, but not on and on.
    assert!(waits[3] && waits[7], "{waits:?}");
}

#[test]
fn only_changes_are_drawn_on_amigaos() { changes_are_drawn(1.0) }
#[test]
fn with_a_large_font_too() { changes_are_drawn(1.25) }
fn changes_are_drawn(zoom: f32) {
    use egui::{Event as E, Key, Modifiers, PointerButton as B, pos2};
    let d = folder(&format!("painter{zoom}"));
    let ctx = egui::Context::default();
    let mut s = Studio::new(&ctx);
    ctx.all_styles_mut(|s| { s.animation_time = 0.0; s.visuals.text_cursor.blink = false });
    s.open(&d.join("alpaca.toml"));
    let (mut some, mut all) = (paint::Painter::default(), paint::Painter::default());
    let mut time = 0.0;
    let mut small = 0;
    let all_pixels = std::cell::RefCell::new(Vec::new());
    let mut show = |s: &mut Studio, events: Vec<E>, size: (usize, usize)| {
        time += 0.1;
        let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(size.0 as f32, size.1 as f32) / zoom)), time: Some(time), focused: true, events, ..Default::default() };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(zoom);
        let full = ctx.run_ui(raw, |ui| { s.hear(); s.draw(ui) });
        some.size(size.0, size.1);
        all.size(size.0, size.1);
        let n: usize = some.draw(&ctx, full.clone()).iter().map(|p| (p.x1 - p.x0) * (p.y1 - p.y0)).sum();
        all.again();
        all.draw(&ctx, full);
        let wrong = some.pixels.iter().zip(&all.pixels).position(|(a, b)| a != b).map(|i| (i % size.0, i / size.0));
        assert!(wrong.is_none(), "not the same at {wrong:?}");
        if n < size.0 * size.1 / 4 { small += 1 }
        all_pixels.replace(all.pixels.clone());
        if let Ok(d) = std::env::var("STUDIO_PICTURES") {
            let mut out = format!("P6 {} {} 255\n", size.0, size.1).into_bytes();
            for p in &some.pixels { out.extend(&p.to_be_bytes()[1..]) }
            std::fs::write(Path::new(&d).join(format!("painter{zoom}.ppm")), out).unwrap();
        }
        n
    };
    let size = (1400, 800);
    for _ in 0..4 { show(&mut s, vec![], size); }
    assert_eq!(show(&mut s, vec![], size), 0, "nothing has changed");
    // The background goes on where its picture ends, and isn't the last row and column of it again and again.
    let paper = (700..1300).map(|x| all_pixels.borrow()[775 * size.0 + x]).collect::<Vec<_>>();
    assert!(zoom != 1.0 || paper.windows(2).filter(|p| p[0] != p[1]).count() > 200 && paper[..100] == paper[128..228], "the background is smeared");
    for y in [150.0, 167.0, 184.0, 201.0, 218.0, 235.0, 337.0, 354.0, 150.0] {
        let button = |pressed| E::PointerButton { pos: pos2(60.0, y), button: B::Primary, pressed, modifiers: Modifiers::default() };
        for e in [vec![E::PointerMoved(pos2(60.0, y))], vec![button(true)], vec![button(false)], vec![]] { show(&mut s, e, size); }
    }
    let at = pos2(500.0, 200.0);
    let button = |pressed| E::PointerButton { pos: at, button: B::Primary, pressed, modifiers: Modifiers::default() };
    for e in [vec![E::PointerMoved(at)], vec![button(true)], vec![button(false)], vec![E::Text("abc".into())], vec![E::Key { key: Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::default() }], vec![E::PointerMoved(pos2(1000.0, 400.0))]] { show(&mut s, e, size); }
    for x in 0..30 { show(&mut s, vec![E::PointerMoved(pos2(20.0 + 45.0 * x as f32, 30.0 + 25.0 * x as f32))], size); }
    for size in [(900, 600), (1000, 700), (1400, 800)] { for _ in 0..3 { show(&mut s, vec![], size); } }
    // About has the icon, and an empty picture is no reason to fail.
    s.about = Some(0);
    for _ in 0..3 { show(&mut s, vec![], (1400, 800)); }
    assert!(small > 60, "too much is drawn: only {small} small pictures");
    let none = ctx.load_texture("none", egui::ColorImage::new([0, 0], vec![]), Default::default());
    let full = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 200.0))), ..Default::default() }, |ui| egui::Image::new(&none).paint_at(ui, egui::Rect::from_min_size(pos2(9.0, 9.0), vec2(84.0, 84.0))));
    let mut p = paint::Painter::default();
    p.size(300, 200);
    p.draw(&ctx, full);
}

#[test]
fn the_user_s_font_is_found() {
    // As AmigaOS writes it: the size of the file, the engine, the file with the letters.
    let otag = |tags: &[(u32, u32)], text: &[u8]| { let mut b: Vec<u8> = tags.iter().flat_map(|t| [t.0.to_be_bytes(), t.1.to_be_bytes()].concat()).collect(); b.extend([0; 8]); b.extend(text); let n = b.len() as u32; b[4..8].copy_from_slice(&n.to_be_bytes()); b };
    let good = otag(&[(0x8000_1001, 0), (0x8000_9002, 32), (0x8000_a024, 36)], b"ft2\0FONTS:_TrueType/B\xe9.ttf\0more");
    assert_eq!(font::file(&good).as_deref(), Some("FONTS:_TrueType/B\u{e9}.ttf"));
    // Without the file, with a place outside, cut off, and no description at all.
    assert_eq!(font::file(&otag(&[(0x8000_1001, 0), (0x8000_9002, 24)], b"ft2\0")), None);
    assert_eq!(font::file(&otag(&[(0x8000_1001, 0), (0x8000_a024, 9999)], b"x\0")), None);
    for n in 0..good.len() { assert_eq!(font::file(&good[..n]), None) }
    assert_eq!(font::file(b"something else that is long enough"), None);
}
#[test]
fn everything_is_as_large_as_the_user_wants() {
    let (large, least) = (vec2(1900.0, 1000.0), vec2(640.0, 480.0));
    assert_eq!((font::zoom(16, large, least), font::zoom(24, large, least), font::zoom(8, large, least)), (1.0, 1.5, 0.8));
    // The smallest window still fits on the screen.
    assert!(font::zoom(60, large, least) * least.y <= 1000.0 && font::zoom(24, vec2(780.0, 530.0), least) * least.y <= 530.5 && font::zoom(24, vec2(620.0, 400.0), least) == 1.0);
}
#[test]
fn a_font_that_can_t_be_read_is_left_out() {
    let own = include_bytes!("../fonts/DejaVuSans.ttf").to_vec();
    let mut l = vec![vec![], b"%!PS-AdobeFont-1.0".to_vec(), vec![0; 1000], own[..500].to_vec(), own[..5000].to_vec()];
    // Its list of parts is there, and what they should be is not.
    let mut b = own.clone(); b[400..].fill(0xff); l.push(b);
    for data in l { let n = data.len(); assert!(font::insert(data, 800.0, 1.0).is_none(), "{n}") }
    // Damaged in the middle: it may be used or not, but the program goes on and shows texts.
    for from in (1000..own.len()).step_by(own.len() / 40) {
        let mut b = own.clone(); let to = (from + 3000).min(b.len()); b[from..to].fill(0xa5);
        let Some(f) = font::insert(b, 800.0, 1.0) else { continue };
        let ctx = egui::Context::default(); crate::react::style(&ctx); ctx.add_font(f);
        for _ in 0..2 { let mut o = ctx.run_ui(egui::RawInput::default(), |ui| { ui.label("Alpaca Studio \u{e4}\u{20ac} 123"); }); let l = ctx.tessellate(std::mem::take(&mut o.shapes), 1.0); assert!(!l.is_empty()); o.textures_delta.clear(); }
    }
}
#[test]
fn the_user_s_font_is_used_and_as_wide_as_on_amigaos() {
    let ctx = egui::Context::default();
    crate::react::style(&ctx);
    let wide = |ctx: &egui::Context, id: egui::FontId| { let mut w = 0.0; for _ in 0..2 { let mut o = ctx.run_ui(egui::RawInput::default(), |ui| w = ui.painter().layout_no_wrap(font::SAMPLE.into(), id.clone(), egui::Color32::BLACK).size().x); o.textures_delta.clear(); } w };
    let before = wide(&ctx, egui::FontId::proportional(crate::react::SIZE));
    // The same letters, a fifth wider than usual: only a font that is really used can show that.
    ctx.add_font(font::insert(include_bytes!("../fonts/DejaVuSans.ttf").to_vec(), before * 1.2, 1.0).unwrap());
    let after = wide(&ctx, egui::FontId::proportional(crate::react::SIZE));
    assert!((after / before - 1.2).abs() < 0.03, "{before} {after}");
    // The installer's window keeps the usual ones.
    assert!((wide(&ctx, crate::react::usual(crate::react::SIZE)) / before - 1.0).abs() < 0.001);
}

#[test]
fn the_icon_is_there_in_each_size() {
    let i = crate::about::icon();
    assert!((i.width, i.height) == (256, 256));
    // The front of the box is brown, and the corner is empty.
    assert_eq!((&i.rgba[(213 * 256 + 128) * 4..][..4], i.rgba[3]), (&[204, 150, 88, 255][..], 0));
    let i = egui::ColorImage::from_rgba_unmultiplied([256, 256], &i.rgba);
    for n in [84, 96, 256] {
        let s = crate::about::smaller(&i, n);
        let sum = |i: &egui::ColorImage| i.pixels().iter().map(|c| c.a() as f32).sum::<f32>() / i.pixels().len() as f32;
        assert!(s.resolution() == [n, n] && (sum(&s) - sum(&i)).abs() < 1.5 && s.pixels().iter().all(|c| c.r() <= c.a() && c.g() <= c.a() && c.b() <= c.a()));
    }
    assert_eq!(crate::about::smaller(&i, 256).pixels(), i.pixels());
}
/// Files for some Amigas are ticked, and the preview shows what each Amiga gets.
#[test]
fn files_for_some_amigas() {
    let d = folder("amigas");
    std::fs::create_dir_all(d.join("special")).unwrap();
    std::fs::write(d.join("special/tool"), [0; 5000]).unwrap(); std::fs::write(d.join("tool"), [0; 100]).unwrap();
    std::fs::write(d.join("alpaca.toml"), "[package]\nid = \"a.b\"\nname = \"A\"\nversion = \"1.0\"\ndrawer = \"A\"\n[[component]]\nid = \"m\"\nname = \"M\"\nrequired = true\nfiles = [{ from = \"special/tool\" }]\n[[component]]\nid = \"x\"\nname = \"X\"\nonly_on = [\"altivec\", \"x5000\"]\nfiles = [{ from = \"tool\", to = \"{drawer}/x\" }]\n[[component]]\nid = \"y\"\nname = \"Y\"\nfiles = [{ from = \"tool\", to = \"{drawer}/y\" }]\n").unwrap();
    let mut h = window(Some(d.join("alpaca.toml")));
    h.state_mut().section = Section::Files;
    h.run_steps(4);
    pick_last(&mut h, "Amiga of the preview", "X5000");
    let parts = |h: &Harness<Studio>| h.state().project.as_ref().unwrap().preview.steps.iter().find_map(|s| match &s.body { alpaca::preview::Body::Parts(_, l) => Some(l.iter().map(|p| (p.chosen, p.about.clone())).collect::<Vec<_>>()), _ => None }).unwrap();
    assert!(parts(&h)[1].0, "{:?}", parts(&h));
    pick_last(&mut h, "Amiga of the preview", "A1222");
    assert!(!parts(&h)[1].0 && parts(&h)[1].1 == "Only for: AltiVec, X5000", "{:?}", parts(&h));
    // The forms of a component and of a file have the same list, and that of the file is the last.
    let last = |h: &mut H, name: &str| { h.get_all_by_role_and_label(egui::accesskit::Role::CheckBox, name).last().unwrap().click(); h.run_steps(4) };
    last(&mut h, "A1222"); last(&mut h, "X1000");
    picture(&mut h, "amigas");
    assert!(toml(&h).contains("only_on = [\"a1222\", \"x1000\"]"), "{}", toml(&h));
    last(&mut h, "X1000"); assert!(toml(&h).contains("only_on = \"a1222\"")); last(&mut h, "A1222"); assert_eq!(toml(&h).matches("only_on").count(), 1);
    let mut set = |v: Option<&str>| { h.state_mut().project.as_mut().unwrap().set("component.0.files.0.only_on", v.map(|v| v.into())); h.run_steps(3); toml(&h) };
    assert!(set(Some("a1222")).contains("only_on = \"a1222\""));
    assert!(set(Some("a500")).contains("a500") && h.state().project.as_ref().unwrap().error.as_ref().is_some_and(|e| e.contains("isn't known")));
}
