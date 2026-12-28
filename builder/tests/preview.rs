use alpaca::preview::{Body, Line, Row, preview};
use std::path::Path;

/// The pictures in tests/ of this example on an Amiga in German show the same: pages, titles and texts.
#[test]
fn the_weather_example_looks_as_on_the_amiga() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/weather");
    let s = alpaca::settings::read(&root.join("alpaca.toml")).unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| e.to_string());
    let p = preview(&s, &root, &read, &vec![(5, 13500)], "de");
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
    let p = preview(&s, &root, &read, &vec![], "");
    assert_eq!((p.steps[2].title.as_str(), p.steps[0].next.as_str()), ("Drawer", "Next"));
}

/// What can happen depends on the package.
#[test]
fn the_cases_are_those_of_the_package() {
    let read = |_: &Path| Ok(String::from("text"));
    let cases = |t: &str| {
        let s = alpaca::settings::parse(&format!("[package]\nid = \"org.a\"\nname = \"A\"\nversion = \"1.1\"\ndrawer = \"A\"\n{t}\n[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{{ from = \"p\"TO }}]\n").replace("TO", if t.contains("#libs") { ", to = \"LIBS:\"" } else { "" })).unwrap();
        preview(&s, Path::new("."), &read, &vec![], "").levels.into_iter().flat_map(|l| l.cases.into_iter().map(move |c| format!("{}/{}", l.title, c.name))).collect::<Vec<_>>()
    };
    let has = |l: &[String], t: &str| l.iter().any(|x| x == t);
    let l = cases("");
    assert!(has(&l, "Drawer/A copy was found") && has(&l, "Ready/Update") && has(&l, "Finished/It failed") && !l.iter().any(|x| x.contains("estart")), "{l:?}");
    assert!(has(&cases("#libs"), "Finished/Restart useful"));
    let l = cases("restart = \"none\" #libs");
    assert!(!l.iter().any(|x| x.contains("estart")), "{l:?}");
    let l = cases("restart = \"cold\"");
    assert!(has(&l, "Finished/Installed, with a restart") && !has(&l, "Finished/Installed"), "{l:?}");
    let l = cases("place = \"SYS:Documentation\"");
    assert!(!l.iter().any(|x| x.starts_with("Drawer")), "{l:?}");
    let l = cases("[part_of]\nid = \"org.g\"\nname = \"Game\"\nfile = \"g\"");
    assert!(has(&l, "Drawer/Game was found") && !has(&l, "Drawer/A copy was found"), "{l:?}");
    let l = cases("[[page]]\ntype = \"licence\"\nfile = \"x\"\n[[page]]\ntype = \"licence\"\nfile = \"x\"\nagree = false\ntitle = \"B\"\n[[requires]]\nlibrary = \"x.library\"\nlater = true");
    assert!(has(&l, "Licence/The user doesn't agree") && has(&l, "B/As usual") && has(&l, "Missing files/Nothing is missing") && !has(&l, "Missing files/They were downloaded"), "{l:?}");
}
