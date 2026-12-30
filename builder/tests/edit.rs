use alpaca::edit::{self, Doc, TextFile, Val};
use std::path::{Path, PathBuf};

const FILE: &str = "# The installer\n[package]\nid = \"a.b\"              # never change it\nname = \"A\"\n\n[output]\nmake = [\"file\", \"lha\"]\n\n[[page]]                # hello\ntype = \"text\"\nfile = \"a.md\"\n\n[[page]]\ntype = \"form\"\n\n[[page.field]]\nid = \"one\"\n\n[[page.field]]\nid = \"two\"\n\n# About other people's code:\n# [[licence]]\n\n# the last page\n[[page]]\ntype = \"finish\"\nfile = \"c.md\"\n\n[[component]]\nid = \"x\"\nfiles = [                       # replace: takes over\n  { from = \"a\", protect = \"rwed\" }, # the program\n  # its texts\n  { from = \"b\" },\n  { from = \"c\" }                # no comma\n]\n\n[[unknown]]\nthing = 1 # stays\n";

fn all() -> Vec<PathBuf> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut l: Vec<PathBuf> = ["templates/simple", "templates/choices", "templates/full", "../examples/weather", "../examples/pages"].iter().map(|d| here.join(d).join("alpaca.toml")).collect();
    // The user's own packages, where they are.
    let more = here.join("../../Installers");
    l.extend(walkdir::WalkDir::new(more).max_depth(6).into_iter().filter_map(Result::ok).filter(|e| e.file_name() == "alpaca.toml").map(|e| e.into_path()));
    l
}
/// The lines that are only in one of them.
fn differ(a: &str, b: &str) -> (Vec<String>, Vec<String>) {
    let only = |x: &str, y: &str| { let mut y: Vec<&str> = y.lines().collect(); x.lines().filter(|l| match y.iter().position(|m| m == l) { Some(i) => { y.remove(i); false } None => true }).map(String::from).collect() };
    (only(a, b), only(b, a))
}

#[test]
fn one_change_touches_one_line_in_every_real_package() {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("edit-real");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for from in all() {
        let to = d.join("alpaca.toml");
        std::fs::copy(&from, &to).unwrap();
        let was = std::fs::read(&to).unwrap();
        let mut f = TextFile::open(&to).unwrap();
        assert!(!f.changed() && f.bytes() == was);
        for (path, new) in [("package.name", "Another name"), ("package.version", "7.8"), ("component.0.files.0.from", "elsewhere/**"), ("page.0.file", "x.md")] {
            let t = edit::set(f.text(), path, Some(&new.into())).unwrap_or_else(|e| panic!("{}: {path}: {e}", from.display()));
            let (gone, come) = differ(f.text(), &t);
            assert!(gone.len() == 1 && come.len() == 1, "{}: {path}: {gone:?} {come:?}", from.display());
            assert_eq!(Doc::new(&t).unwrap().text(path).as_deref(), Some(new));
        }
        let t = edit::set(f.text(), "package.name", Some(&"Another name".into())).unwrap();
        f.change("", t);
        f.save(false).unwrap();
        let now = std::fs::read(&to).unwrap();
        let ends = |b: &[u8]| b.windows(2).filter(|w| w == b"\r\n").count();
        assert_eq!(ends(&was), ends(&now), "{}", from.display());
        f.undo();
        f.save(false).unwrap();
        assert!(std::fs::read(&to).unwrap() == was, "{}: undone and saved, it isn't the same", from.display());
    }
}

#[test]
fn every_list_of_a_real_package_can_be_changed() {
    for from in all() {
        let text = std::fs::read_to_string(&from).unwrap().replace("\r\n", "\n");
        let d = Doc::new(&text).unwrap();
        for list in ["page", "component", "icon", "licence", "requires", "component.0.files", "settings", "ignore"] {
            let n = d.count(list);
            let whom = || format!("{}: {list}", from.display());
            let comments = |t: &str| t.matches('#').count();
            for i in 0..n.saturating_sub(1) {
                let there = edit::swap(&text, list, i).unwrap();
                assert_eq!(comments(&there), comments(&text), "{}", whom());
                let back = edit::swap(&there, list, i).unwrap();
                if list != "component.0.files" { assert_eq!(back, text, "{}", whom()) }
                assert_eq!(toml::from_str::<toml::Table>(&back).unwrap(), toml::from_str::<toml::Table>(&text).unwrap(), "{}", whom());
            }
            let more = edit::add(&text, list, &[("name", "new".into())]).unwrap();
            assert_eq!(Doc::new(&more).unwrap().text(&format!("{list}.{n}.name")).as_deref(), Some("new"), "{}", whom());
            let back = edit::remove(&more, &format!("{list}.{n}")).unwrap();
            assert_eq!(toml::from_str::<toml::Table>(&back).unwrap(), toml::from_str::<toml::Table>(&text).unwrap(), "{}", whom());
            for i in 0..n { let less = edit::remove(&text, &format!("{list}.{i}")).unwrap(); assert_eq!(Doc::new(&less).unwrap().count(list), n - 1, "{}", whom()) }
        }
    }
}

#[test]
fn comments_stay_where_they_belong() {
    let t = edit::set(FILE, "package.id", Some(&"a.bcd".into())).unwrap();
    assert!(t.contains("id = \"a.bcd\"            # never change it\n"), "{t}");
    // Only what is about the removed page goes with it.
    let t = edit::remove(FILE, "page.2").unwrap();
    assert!(t.contains("# About other people's code:\n# [[licence]]\n") && !t.contains("# the last page") && t.contains("thing = 1 # stays"), "{t}");
    // A page takes its questions along.
    let t = edit::swap(FILE, "page", 1).unwrap();
    assert!(t.find("\"finish\"") < t.find("\"form\"") && t.find("\"form\"") < t.find("\"one\"") && t.find("\"two\"") < t.find("[[component]]"), "{t}");
    let t = edit::swap(FILE, "component.0.files", 0).unwrap();
    assert!(t.contains("# replace: takes over\n  # its texts\n  { from = \"b\" },\n  { from = \"a\", protect = \"rwed\" }, # the program\n"), "{t}");
    let t = edit::remove(FILE, "component.0.files.0").unwrap();
    assert!(t.contains("# replace: takes over\n  # its texts\n  { from = \"b\" },\n") && !t.contains("the program"), "{t}");
    let t = edit::add(FILE, "component.0.files", &[("from", "d".into()), ("to", "LIBS:".into())]).unwrap();
    assert!(t.contains("  { from = \"d\", to = \"LIBS:\" },\n]\n") && t.contains("# no comma\n"), "{t}");
}

#[test]
fn new_tables_go_where_people_look_for_them() {
    let t = edit::set(FILE, "look.banner", Some(&"b.png".into())).unwrap();
    assert!(t.contains("\"lha\"]\n\n[look]\nbanner = \"b.png\"\n\n[[page]]"), "{t}");
    let t = edit::add(FILE, "icon", &[("for", "{drawer}".into())]).unwrap();
    assert!(t.contains("]\n\n[[icon]]\nfor = \"{drawer}\"\n"), "{t}");
    let t = edit::add(FILE, "page.1.field", &[("id", "three".into())]).unwrap();
    assert!(t.contains("id = \"two\"\n\n[[page.field]]\nid = \"three\"\n"), "{t}");
    let t = edit::set(&t, "component.0.files.0.protect", None).unwrap();
    assert!(t.contains("{ from = \"a\" }, # the program"), "{t}");
    let t = edit::set(FILE, "output.make", Some(&Val::List(vec!["lha".into()]))).unwrap();
    assert!(t.contains("make = [\"lha\"]\n"), "{t}");
}

#[test]
fn a_file_changed_outside_is_not_replaced() {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("edit-outside");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("a.txt");
    std::fs::write(&p, b"\xfcber\n").unwrap();                    // ISO 8859-1 stays that
    let mut f = TextFile::open(&p).unwrap();
    for t in ["\u{fc}bera\n", "\u{fc}berall\n"] { f.change("text", t.into()) }
    std::fs::write(&p, b"other").unwrap();
    assert!(f.save(false).unwrap_err().contains("another program"));
    f.save(true).unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"\xfcberall\n");
    f.undo();
    assert_eq!(f.text(), "\u{fc}ber\n");                         // what was typed is one step
    f.redo();
    assert!(!f.changed());
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
}

#[test]
fn a_new_package_from_answers_can_be_built_at_once() {
    use alpaca::new::{Answers, make, way};
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("edit-new");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("My Program/data")).unwrap();
    std::fs::write(d.join("My Program/prog"), b"x").unwrap();
    std::fs::write(d.join("My Program/data/a.txt"), b"y").unwrap();
    std::fs::write(d.join("My Program/COPYING"), b"free").unwrap();
    let a = Answers { name: "Über \"Game\" 2".into(), version: "1.0".into(), id: "org.me.game".into(), files: Some(d.join("My Program")), licence: Some(d.join("My Program/COPYING")), lha: true, ..Default::default() };
    let toml = make(&d.join("installer/deep"), &a).unwrap();
    let t = std::fs::read_to_string(&toml).unwrap();
    assert!(t.contains("from = \"../../My Program/**\"") && !t.contains('@') && t.contains("# major.minor"), "{t}");
    let (sum, written) = alpaca::write(&toml, alpaca::RUNTIME, None).unwrap();
    // Three of its own and the icon of the drawer. Nothing is outside the drawer, so there is no Uninstall.
    assert_eq!((sum.files, written.len()), (3 + 1, 2), "{written:?}");
    assert!(make(&d.join("installer/deep"), &a).unwrap_err().contains("exists already"));
    let bad = Answers { version: "1".into(), ..a.clone() };
    assert!(make(&d.join("other"), &bad).is_err() && !d.join("other").exists());
    make(&d.join("third"), &Answers { files: None, licence: None, ..a }).and_then(|t| alpaca::write(&t, alpaca::RUNTIME, None)).unwrap();
    if cfg!(windows) {
        assert_eq!(way(Path::new("C:\\a\\b"), Path::new("c:\\A\\x y")), "../x y");
        assert_eq!(way(Path::new("C:\\a"), Path::new("D:\\x")), "D:/x");
        assert_eq!(way(Path::new("C:\\a"), Path::new("C:\\a\\b")), "b");
    }
}

#[test]
fn whole_tables_and_free_names() {
    let set = |t: &str, p: &str, v: Val| edit::set(t, p, Some(&v)).unwrap();
    // A download has three values that belong together, and they come at once.
    let t = edit::add(FILE, "requires", &[("library", "x.library".into())]).unwrap();
    let new = set(&t, "requires.0.download", Val::Table(vec![("from".into(), "".into()), ("size".into(), Val::Number(0))]));
    assert_eq!(differ(&t, &new), (vec![], vec!["download = { from = \"\", size = 0 }".to_string()]));
    let new = set(&new, "requires.0.download.from", "https://a.b/c.lha".into());
    assert!(new.contains("download = { from = \"https://a.b/c.lha\", size = 0 }"), "{new}");
    assert_eq!(edit::set(&new, "requires.0.download", None).unwrap(), t);
    // The same for one that is written as a table.
    let table = "[[requires]]\nlibrary = \"x\"\n[requires.download]\nfrom = \"a\"\n";
    assert!(set(table, "requires.0.download.from", "b".into()).contains("[requires.download]\nfrom = \"b\""));
    assert!(!edit::set(table, "requires.0.download", None).unwrap().contains("download"));
    let d = Doc::new("[[convert]]\nnames = { speed = \"SPEED\", \"a b\" = \"\" }\n[x]\n").unwrap();
    assert_eq!(d.pairs("convert.0.names"), [("speed".into(), "SPEED".into()), ("a b".into(), String::new())]);
    // Names with dots, as in translations.
    assert_eq!(edit::set_key("# Deutsch\n", "One. Two", Some("1")).unwrap(), "# Deutsch\n\"One. Two\" = \"1\"\n");
    let words = "# mine\n\"One. Two\" = \"Eins. Zwei\"  # stays\n";
    let new = edit::set_key(words, "One. Two", Some("1. 2")).unwrap();
    assert!(new.starts_with("# mine\n\"One. Two\" = \"1. 2\"") && new.contains("# stays"), "{new}");
    let new = edit::set_key(&new, "Three.\n\"4\"", Some("Drei\nvier")).unwrap();
    assert_eq!(Doc::new(&new).unwrap().pairs(""), [("One. Two".into(), "1. 2".into()), ("Three.\n\"4\"".to_string(), "Drei\nvier".to_string())]);
    assert!(!edit::set_key(&new, "One. Two", None).unwrap().contains("One"));
    assert_eq!([alpaca::language::page("a.b/welcome.md", "de"), alpaca::language::page("a.b/ReadMe", "de"), alpaca::language::title("pt-br")], ["a.b/welcome.de.md", "a.b/ReadMe.de", "Portuguese-brazil"]);
    assert_eq!(alpaca::language::of_script("alpaca.say(\"One.\")\n-- alpaca.say(\"No\")\nif x then alpaca.stop('T\"wo') end\nalpaca.say(\"a\" .. b)"), ["One.", "T\"wo"]);
}
