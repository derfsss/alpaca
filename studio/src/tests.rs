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
fn click(h: &mut H, name: &str) { h.get_by_label(name).click(); h.run_steps(4) }
fn toml(h: &H) -> String { h.state().project.as_ref().unwrap().toml.text().into() }
/// Pictures go here if it is set.
fn picture(h: &mut H, name: &str) {
    if let Ok(d) = std::env::var("STUDIO_PICTURES") { std::fs::create_dir_all(&d).unwrap(); h.render().unwrap().save(Path::new(&d).join(format!("{name}.png"))).unwrap() }
}

#[test]
fn a_name_is_changed_saved_and_undone() {
    let d = folder("name");
    let mut h = window(Some(d.join("alpaca.toml")));
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name").focus();
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name").type_text(" 2");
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
    h.get_by_label_contains("2 files");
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
    h.get_by_label("Save the changes?");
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
    click(&mut h, "Add a question");
    assert_eq!(h.state().project.as_ref().unwrap().doc.as_ref().unwrap().count("page.1.field"), 2);
    // The changes are only given up after a question.
    click(&mut h, "Start page");
    h.get_by_label("Save the changes?");
    click(&mut h, "Cancel");
    assert!(h.state().project.is_some());
    click(&mut h, "Start page");
    click(&mut h, "Don't save");
    assert!(h.state().project.is_none());
    assert_eq!(std::fs::read_to_string(d.join("alpaca.toml")).unwrap(), TOML);
}

#[test]
fn everything_that_is_added_can_be_moved_removed_and_undone() {
    let d = folder("add");
    let mut h = window(Some(d.join("alpaca.toml")));
    let steps = [
        ("Files", vec!["Add a component", "Move this component up"]), ("Pictures and icons", vec!["Add an icon", "Remove this icon"]),
        ("Requirements", vec!["Add a library", "Remove this requirement", "Add a file", "Remove this requirement", "Add memory", "Remove this requirement"]),
        ("Updating", vec!["Add one", "Remove this one", "Look for an installation made without Alpaca"]), ("Pages", vec!["Add a licence", "Remove this licence", "Page Settings", "Add a question", "Page Finished"]),
    ];
    for (section, buttons) in steps {
        click(&mut h, section);
        for b in buttons {
            let was = toml(&h);
            // The last of several: the one that was added.
            h.get_all_by_label(b).last().unwrap().click();
            h.run_steps(4);
            let p = h.state().project.as_ref().unwrap();
            assert!(p.doc.is_some(), "{b}: {:?}", p.error);
            assert_eq!(was == toml(&h), b.starts_with("Page "), "{b}: {}", toml(&h));
            assert!(toml(&h).starts_with("# My own remark.") && toml(&h).contains("# stays"));
        }
    }
    for kind in ["Text", "Licence", "Questions", "Under the progress bar"] {
        click(&mut h, "Add a page");
        h.get_all_by_label(kind).last().unwrap().click();
        h.run_steps(4);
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

/// Every section of these packages can be shown, and showing it changes nothing. ALPACA_PACKAGES: settings files with ; between them.
#[test]
fn every_section_can_be_shown_without_changing_anything() {
    let mut l = vec![folder("show").join("alpaca.toml")];
    l.extend(std::env::var("ALPACA_PACKAGES").iter().flat_map(|v| v.split(';').map(PathBuf::from)));
    for (n, f) in l.into_iter().enumerate() {
        let mut h = window(Some(f.clone()));
        wait(&mut h, "the files", |s| s.project.as_ref().unwrap().unknown().is_empty());
        assert_eq!(h.state().project.as_ref().unwrap().error, None, "{}", f.display());
        for (s, name, _) in SECTIONS {
            h.state_mut().section = s;
            h.run_steps(4);
            picture(&mut h, &format!("{n}-{name}"));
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
    let mut h = window(None);
    picture(&mut h, "start");
}
