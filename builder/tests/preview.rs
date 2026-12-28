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
