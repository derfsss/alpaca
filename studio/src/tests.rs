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
    click(&mut h, "Make the installer");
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
    h.get_by_label_contains("Save the changes?");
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
    click(&mut h, "Add");
    assert_eq!(h.state().project.as_ref().unwrap().doc.as_ref().unwrap().count("page.1.field"), 2);
    // The changes are only given up after a question.
    click(&mut h, "New");
    h.get_by_label_contains("Save the changes?");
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
    let steps = [
        ("Files", vec!["Add", "Move component up", "Remove files", "Move component down", "Remove component"]), ("Pictures and icons", vec!["Add", "Remove icon"]),
        ("Requirements", vec!["Add library", "Remove requirement", "Add file", "Remove requirement", "Add memory", "Remove requirement", "Add", "Remove name"]),
        ("Updating", vec!["Add", "Remove file or drawer"]), ("Licences", vec!["Add", "Remove licence"]), ("Pages", vec!["Page Settings", "Add", "Move question up", "Remove question", "Page Finished", "Move page up", "Move page down"]),
    ];
    for (section, buttons) in steps {
        click(&mut h, section);
        for b in buttons {
            let was = toml(&h);
            click(&mut h, b);
            let p = h.state().project.as_ref().unwrap();
            assert!(p.doc.is_some(), "{b}: {:?}", p.error);
            // The new component has no files yet, so there is nothing to remove there.
            assert_eq!(was == toml(&h), b.starts_with("Page ") || b == "Remove files", "{section} {b}: {}", toml(&h));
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
    click(&mut h, "Make it");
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

/// Every section of a package can be shown, at three sizes of the window, and showing it changes nothing. react.rs checks that everything has room.
fn sections(n: usize) {
    // ALPACA_PACKAGES: settings files with ; between them.
    let more = std::env::var("ALPACA_PACKAGES").unwrap_or_default();
    let f = if n == 0 { folder("show").join("alpaca.toml") } else if let Some(f) = more.split(';').filter(|f| !f.is_empty()).nth(n - 1) { f.into() } else { return };
    let mut h = window(Some(f.clone()));
    wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
    assert_eq!(h.state().project.as_ref().unwrap().error, None, "{}", f.display());
    for size in [vec2(640.0, 480.0), vec2(1280.0, 800.0), vec2(1400.0, 800.0)] {
        h.set_size(size);
        let small = if size.x < 1400.0 { format!("-{}", size.x) } else { String::new() };
        for (s, name, _) in SECTIONS {
            h.state_mut().section = s;
            h.run_steps(4);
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
    click(&mut h, "Add");
    write(&mut h, "What it is for:", "zlib");
    choose(&mut h, "Licence", "zlib License");
    write(&mut h, "Copyright:", "1995-2026 Jean-loup Gailly and Mark Adler");
    picture(&mut h, "licence-others");
    assert!(toml(&h).contains("known = \"Zlib\""));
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
    for i in 1..n { click(&mut h, "Page after"); assert_eq!(h.state().step, i) }
    click(&mut h, "Page before");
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
    click(&mut h, "Make it");
    assert!(h.state().said.as_ref().is_some_and(|s| s.0 && s.1.contains("later versions")), "{:?}", h.state().said);
    for (w, high) in [(1400.0, 800.0), (640.0, 480.0)] {
        h.set_size(vec2(w, high));
        h.run_steps(4);
        picture(&mut h, if w > 700.0 { "new-kind" } else { "new-kind-640" });
        assert!(high < 700.0 || h.get_by_label("Make it").rect().top() > h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Save it in:").rect().bottom() + 5.0);
    }
    h.set_size(vec2(1400.0, 800.0));
    h.run_steps(4);
    choose(&mut h, "Versions", "Only this version");
    click(&mut h, "Make it");
    assert!(h.state().said.as_ref().is_some_and(|s| s.1.contains("your name")));
    write(&mut h, "Copyright:", "2026 Me");
    click(&mut h, "Make it");
    assert!(h.state().said.as_ref().is_some_and(|s| s.1.contains("source code")));
    write(&mut h, "Source code:", "{drawer}/Source");
    click(&mut h, "Make it");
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
