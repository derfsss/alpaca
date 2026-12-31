use alpaca::preview::{Body, Line, Row, preview};
use std::path::Path;

/// The pictures in tests/ of this example on an Amiga in German show the same: pages, titles and texts.
#[test]
fn the_weather_example_looks_as_on_the_amiga() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/weather");
    let s = alpaca::settings::read(&root.join("alpaca.toml")).unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| e.to_string());
    let p = preview(&s, &root, &read, &vec![(5, 13500)], "de", &[]);
    assert_eq!(p.title, "Weather Window 1.1");
    assert_eq!(p.steps.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Willkommen", "Ihr Wetter", "Schublade", "Bereit", "Installation", "Fertig"]);
    assert_eq!(p.buttons, ["Zurück", "Abbrechen", "Entpacken...", "Lizenzen...", "Auswählen..."]);
    let Body::Text(l) = &p.steps[0].body else { panic!() };
    assert!(matches!(&l[0], Line::Title(t) if t[0].text == "Wetterfenster"));
    assert!(matches!(&l[1], Line::Text(t) if t[1].bold && t[1].text == "Wetter von heute"), "{l:?}");
    let Body::Form(intro, q) = &p.steps[1].body else { panic!() };
    assert!(intro == "Sie können dies später in der Datei settings ändern." && q[1].value == "Celsius" && q[2].label == "Mit dem Amiga starten", "{q:?}");
    let Body::Drawer(r) = &p.steps[2].body else { panic!() };
    assert_eq!(r[1..], [Row::Drawer("Work:WeatherWindow".into()), Row::Label("Benötigt werden 13 KB.".into())]);
    let Body::Text(l) = &p.steps[3].body else { panic!() };
    assert!(format!("{l:?}").contains("Dateien: 5 neu, 0 ersetzt, 0 entfernt. Zu schreiben: 13 KB."));
    assert_eq!(p.steps[3].next, "Installieren");
    let p = preview(&s, &root, &read, &vec![], "", &[]);
    assert_eq!((p.steps[2].title.as_str(), p.steps[0].next.as_str()), ("Drawer", "Next"));
}

/// What can happen depends on the package.
#[test]
fn the_cases_are_those_of_the_package() {
    let script = std::cell::RefCell::new(String::from("text"));
    let read = |_: &Path| Ok(script.borrow().clone());
    let cases = |t: &str| {
        let s = alpaca::settings::parse(&format!("[package]\nid = \"org.a\"\nname = \"A\"\nversion = \"1.1\"\ndrawer = \"A\"\n{t}\n[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{{ from = FILE }}]\n").replace("FILE", t.split_once('#').map_or("\"p\"", |x| x.1))).unwrap();
        preview(&s, Path::new("."), &read, &vec![], "", &[]).levels.into_iter().flat_map(|l| l.cases.into_iter().map(move |c| format!("{}/{}", l.title, c.name))).collect::<Vec<_>>()
    };
    let has = |l: &[String], t: &str| l.iter().any(|x| x == t);
    let l = cases("");
    assert!(has(&l, "Drawer/A copy was found") && has(&l, "Ready/Update") && has(&l, "Finished/It failed") && !l.iter().any(|x| x.contains("estart")), "{l:?}");
    assert!(has(&cases("#\"p.library\", to = \"LIBS:\""), "Finished/Restart useful"));
    // As in runtime/src/restart.c: some drawers are only read when the Amiga starts, and others don't matter.
    assert!(has(&cases("#\"p\", to = \"SYS:Kickstart/\""), "Finished/Installed, with a restart"));
    let l = cases("#\"p\", to = \"DEVS:Monitors/\"");
    assert!(has(&l, "Finished/Restart needed") && has(&l, "Finished/Installed"), "{l:?}");
    for t in ["#\"p.library\", to = \"LIBS:\", restart = \"none\"", "#\"p\", to = \"C:\""] { let l = cases(t); assert!(!l.iter().any(|x| x.contains("estart")), "{l:?}") }
    assert!(!cases("restart = \"none\" #\"p\", to = \"SYS:Kickstart/\"").iter().any(|x| x.contains("estart")));
    // Only what the script really has, and not what is in a comment.
    let form = "[scripts]\nfile = \"x.lua\"\n[[page]]\ntype = \"form\"\ntitle = \"F\"\n[[page.field]]\nid = \"q\"\nlabel = \"Q\"\ntype = \"check\"\n";
    let l = cases(form);
    assert!(!l.iter().any(|x| x.contains("script")), "{l:?}");
    *script.borrow_mut() = "function start()\n  alpaca.skip(\"other\")\nend\nfunction check()\n  -- alpaca.stop(\"no\")\nend\n".into();
    let l = cases(form);
    assert!(!l.iter().any(|x| x.contains("script")), "{l:?}");
    *script.borrow_mut() = "function start()\n  if x then alpaca.stop(\"no\") end\n  alpaca.skip(\"q\")\nend\nfunction check()\n  alpaca.stop(\"no\")\nend\nfunction plan()\n  alpaca.restart(\"cold\")\nend\n".into();
    let l = cases(form);
    for t in ["F/The script stops it", "F/The script leaves it out", "F/The script refuses an answer", "Finished/The script wants a restart"] { assert!(has(&l, t), "{t}: {l:?}") }
    let l = cases("restart = \"cold\"");
    assert!(has(&l, "Finished/Installed, with a restart") && !has(&l, "Finished/Installed"), "{l:?}");
    let l = cases("suggest = \"SYS:\"");
    assert!(has(&l, "Drawer/Not there yet") && has(&l, "Drawer/A copy was found"), "{l:?}");
    let l = cases("place = \"SYS:Documentation\"");
    assert!(!l.iter().any(|x| x.starts_with("Drawer")), "{l:?}");
    let l = cases("[part_of]\nid = \"org.g\"\nname = \"Game\"\nfile = \"g\"");
    assert!(has(&l, "Drawer/Game was found") && !has(&l, "Drawer/A copy was found"), "{l:?}");
    let l = cases("[[page]]\ntype = \"licence\"\nfile = \"x\"\n[[page]]\ntype = \"licence\"\nfile = \"x\"\nagree = false\ntitle = \"B\"\n[[requires]]\nlibrary = \"x.library\"\nlater = true");
    assert!(has(&l, "Licence/The user doesn't agree") && has(&l, "B/As usual") && has(&l, "Missing files/Nothing is missing") && !has(&l, "Missing files/They were downloaded"), "{l:?}");
}

/// Only the package's own pages can be moved, also past one that is shown somewhere else.
#[test]
fn pages_change_places_and_cases_know_their_setting() {
    use alpaca::{edit, flow::moved};
    let page = |kind: &str, file: &str| format!("[[page]]\ntype = \"{kind}\"\nfile = \"{file}\" # {file}\n");
    let form = "[[page]]\ntype = \"form\"\ntitle = \"F\"\n[[page.field]]\nid = \"q\"\nlabel = \"Q\"\ntype = \"check\"\n[[page.field]]\nid = \"r\"\nlabel = \"R\"\ntype = \"text\"\nrequired = true\n";
    let t = format!("[package]\nid = \"org.a\"\nname = \"A\"\nversion = \"1.1\"\ndrawer = \"A\"\n[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{{ from = \"p\" }}]\n{}{}{form}{}[[requires]]\nlibrary = \"x.library\"\nlater = true\n", page("text", "one"), page("progress", "legal"), page("finish", "end"));
    let read = |p: &Path| Ok(format!("# {}\n", p.file_name().unwrap().to_string_lossy()));
    let levels = |t: &str| preview(&alpaca::settings::parse(t).unwrap(), Path::new("."), &read, &vec![], "", &[]).levels;
    let l = levels(&t);
    assert_eq!(l.iter().map(|l| (l.page, l.moves)).collect::<Vec<_>>(), [(Some(0), true), (Some(2), true), (None, false), (None, false), (None, false), (None, false), (Some(1), false), (Some(3), false)]);
    assert_eq!((moved(&l, 0, 1), moved(&l, 1, 0), moved(&l, 0, 0), moved(&l, 0, 2), moved(&l, 5, 0), moved(&l, 0, 99)), (Some((0, 2)), Some((2, 0)), None, None, None, None));
    for (a, b) in [(0, 2), (2, 0)] {
        let new = edit::shift(&t, "page", a, b).unwrap();
        let now = levels(&new);
        assert_eq!((now[0].cases[0].name.as_str(), now[0].cases.len() > 4, now[1].moves), ("As usual", true, true), "{new}");
        assert_eq!(now.iter().map(|l| &l.title).collect::<Vec<_>>()[..2], [&l[1].title, &l[0].title]);
        assert!(new.contains("file = \"one\" # one\n") && new.contains("[[page.field]]\nid = \"r\""), "{new}");
    }
    let from = |level: usize, name: &str| l[level].cases.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name}")).from.clone();
    for (level, name, of) in [(0, "As usual", "page.0"), (1, "An answer is missing", "page.2.field.1"), (2, "Files are missing", "requires"), (3, "Not there yet", "package.drawer"), (3, "A copy was found", "earlier"), (4, "Uninstalling", "package.uninstall"), (6, "Installing", "page.1"), (7, "Installed", "page.3")] { assert_eq!(from(level, name).as_deref(), Some(of), "{name}") }
    for (level, name) in [(0, "The installer is damaged"), (5, "Update"), (7, "It failed")] { assert_eq!(from(level, name), None, "{name}") }
}
