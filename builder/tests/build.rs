use alpaca::{actions, files, pages, settings};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const HEAD: &str = "[package]\nid = \"org.test.a\"\nname = \"Test\"\nversion = \"1.1\"\ndrawer = \"Test\"\ndate = 2026-12-26\n";

/// A folder of its own for each test.
fn folder(name: &str, list: &[(&str, &[u8])]) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    for (n, data) in list {
        let f = d.join(n);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, data).unwrap();
    }
    d
}

fn make(dir: &Path, body: &str) -> Result<Vec<u8>, String> {
    std::fs::write(dir.join("alpaca.toml"), format!("{HEAD}{body}")).unwrap();
    alpaca::build(&dir.join("alpaca.toml"), alpaca::RUNTIME).map(|r| r.1)
}

fn one(files: &str) -> String {
    format!("[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{files}]\n")
}

fn error(dir: &Path, body: &str, part: &str) {
    let e = make(dir, body).unwrap_err();
    assert!(e.contains(part), "expected \"{part}\" in: {e}");
}

#[test]
fn a_package_can_translate_our_words_into_any_language() {
    let d = folder("ours", &[("p", b"x"), ("s.lua", b"")]);
    let body = format!("[scripts]\nfile = \"s.lua\"\n[[language]]\ncode = \"pl\"\ntexts = \"pl.toml\"\n{}", one("{ from = \"p\" }"));
    std::fs::write(d.join("pl.toml"), "\"_Next\" = \"_Dalej\"\n\"%.200s has been installed in %.1800s\" = \"Zainstalowano %.200s w %.1800s\"").unwrap();
    make(&d, &body).unwrap();
    make(&d, &body.replace("[scripts]\nfile = \"s.lua\"\n", "")).unwrap();
    std::fs::write(d.join("pl.toml"), "\"%.200s has been installed in %.1800s\" = \"Zainstalowano %s %s %s\"").unwrap();
    error(&d, &body, "% signs");
}

#[test]
fn works_inside_the_folder_of_the_package() {
    let d = folder("inside", &[("prog", b"hello")]);
    make(&d, &one("{ from = \"prog\" }")).unwrap();
    for words in [&["build"][..], &["build", "alpaca.toml"], &["build", "-o", "out"], &["check"]] {
        let r = std::process::Command::new(env!("CARGO_BIN_EXE_alpaca")).args(words).current_dir(&d).output().unwrap();
        assert!(r.status.success(), "{words:?}: {}", String::from_utf8_lossy(&r.stderr));
    }
    assert!(d.join("out").exists());
}

#[test]
fn same_input_gives_the_same_file() {
    let d = folder("same", &[("b/x", b"hello"), ("b/sub/y.txt", &[7; 5000])]);
    let body = one("{ from = \"b/**\" }");
    assert!(make(&d, &body).unwrap() == make(&d, &body).unwrap());
}

#[test]
fn the_length_of_a_text_does_not_change_how_programs_are_packed() {
    let size = |text: &str| {
        let d = folder(&format!("fill{}", text.len()), &[("p", alpaca::RUNTIME), ("t.txt", text.as_bytes())]);
        make(&d, &format!("[[page]]\ntype = \"text\"\nfile = \"t.txt\"\n{}", one("{ from = \"p\" }"))).unwrap().len()
    };
    let sizes = ["1", "12", "123", "1234"].map(size);
    let (min, max) = (sizes.iter().min().unwrap(), sizes.iter().max().unwrap());
    assert!(max - min < 2000, "{sizes:?}");
}

#[test]
fn packages_that_belong_together() {
    let d = folder("parts", &[("p", b"x"), ("i.info", b"\xe3\x10icon"), ("bad.info", b"PNG")]);
    let with = |more: &str| format!("{more}\n{}", one("{ from = \"p\" }"));
    let part = |id: &str, file: &str| with(&format!("[part_of]\nid = \"{id}\"\nname = \"Game\"\nfile = \"{file}\""));
    let out = make(&d, &part("org.test.game", "game")).unwrap();
    assert!(out.windows(21).any(|w| w == b"org.test.game\0\0\x04Game\0"));
    error(&d, &part("org.test.a", "game"), "another package");
    error(&d, &part("org.test.game", "a:b"), ":");
    let out = make(&d, &with("[output]\nname = \"Game Pack\"\n[[drawer]]\npath = \"{drawer}/roms/\"")).unwrap();
    assert!(out.windows(27).any(|w| w == b"$VER: Install_Game_Pack 1.1"));
    assert!(out.windows(7).any(|w| w == b"\0\x04roms\0"));
    error(&d, &with("[[drawer]]\npath = \"LIBS:x\""), "has to start with");
    let icon = |f: &str, more: &str| with(&format!("[[icon]]\nfor = \"{{drawer}}/p\"\npicture = \"{f}\"\n{more}"));
    assert!(make(&d, &icon("i.info", "")).unwrap().len() > 100);
    error(&d, &icon("i.info", "stack = 5000"), "its own type");
    error(&d, &icon("bad.info", ""), "is not an icon");
    let at = |of: &str| icon("i.info", "").replace("{drawer}/p", of);
    assert!(make(&d, &at("SYS:Prefs/P")).unwrap().windows(18).any(|w| w == b"\0\x10SYS:Prefs/P.info"));
    for of in ["SYS:", "Work:P", "P"] { assert!(make(&d, &at(of)).is_err(), "{of}") }
}

#[test]
fn files_for_later_and_the_text_under_the_progress_bar() {
    let d = folder("later", &[("p", b"x"), ("legal.md", b"X is a trademark of `Y`.")]);
    let with = |more: &str| format!("{more}\n{}", one("{ from = \"p\" }"));
    let out = make(&d, &with("[[requires]]\nlibrary = \"a.library\"\nversion = \"2.5\"\nlater = true\nnote = \"[here](https://x.org/a)\"")).unwrap();
    assert!(out.windows(40).any(|w| w == b"\0\x09a.library\0\0\x1a2.5 \x03https://x.org/a\x04" || w.starts_with(b"\0\x09a.library\0")));
    make(&d, &with("[[requires]]\nfile = \"FONTS:x.font\"\nlater = true")).unwrap();
    error(&d, &with("[[requires]]\nfile = \"x.font\"\nlater = true"), "complete name");
    error(&d, &with("[[requires]]\nfile = \"FONTS:x.font\""), "later = true");
    error(&d, &with("[[requires]]\nmemory = 5\nlater = true"), "either library or file");
    let page = "[[page]]\ntype = \"progress\"\nfile = \"legal.md\"\n";
    make(&d, &with(page)).unwrap();
    error(&d, &with(&format!("{page}{page}")), "only one");
}

#[test]
fn downloads() {
    let d = folder("download", &[("p", b"x")]);
    let sha = "0123456789abcdef".repeat(4);
    let with = |what: &str, d: &str| format!("[[requires]]\n{what}\nlater = true\ndownload = {{ {d} }}\n{}", one("{ from = \"p\" }"));
    let good = format!("from = \"https://x.org/a.lha\", sha256 = \"{sha}\", size = 5");
    let lib = "library = \"a.library\"";
    let has = |out: &[u8], text: &str| out.windows(text.len()).any(|w| w == text.as_bytes());
    let out = make(&d, &with(lib, &format!("{good}, file = \"a/Libs/a.library\""))).unwrap();
    assert!(has(&out, &format!("https://x.org/a.lha\n{sha}\n5\na/Libs/a.library\nLIBS:a.library\0")));
    let small = make(&d, &one("{ from = \"p\" }")).unwrap();
    assert!(out.len() > small.len() + 1_000_000, "the downloader is only in a package that needs it");
    assert!(has(&make(&d, &with("file = \"FONTS:x.font\"", &good)).unwrap(), &format!("5\n\nFONTS:x.font\0")));
    make(&d, &with(&format!("{lib}\noptional = true"), &good)).unwrap();
    error(&d, &format!("[[requires]]\n{lib}\noptional = true\n{}", one("{ from = \"p\" }")), "need later = true");
    error(&d, &with(lib, &good.replace("https", "ftp")), "https://");
    error(&d, &with(lib, &good.replace("a.lha", "a b.lha")), "%20");
    error(&d, &with(lib, &good.replace("a.lha", "a`x`.lha")), "address can't be used");
    error(&d, &with(lib, &good.replace("0123", "01")), "64 hexadecimal");
    error(&d, &with(lib, &good.replace("= 5", "= 0")), "size");
    error(&d, &with(lib, &format!("{good}, to = \"LIBS:b.library\"")), "another name");
    error(&d, &with(lib, &format!("{good}, to = \"Work:a.library\"")), "download to");
    error(&d, &with(lib, &good).replace("later = true\n", ""), "later = true");
}

#[test]
fn restarts() {
    let d = folder("restart", &[("m/Kickstart/x.kmod", b"x")]);
    let kick = |r: &str| one(&format!("{{ from = \"m/**\", to = \"SYS:\", restart = \"{r}\" }}"));
    let level = |out: Vec<u8>| out[out.len() - 72 - 34]; // before the last file's rule for others' files and its checksum, at the end of the index
    assert_eq!(level(make(&d, &one("{ from = \"m/**\" }")).unwrap()), 0);
    assert_eq!(level(make(&d, &kick("none")).unwrap()), 1);
    assert_eq!(level(make(&d, &kick("cold")).unwrap()), 3);
    // For the whole package: every file without a setting of its own.
    assert_eq!(level(make(&d, &format!("restart = \"none\"\n{}", one("{ from = \"m/**\" }"))).unwrap()), 1);
    assert_eq!(level(make(&d, &format!("restart = \"none\"\n{}", kick("cold"))).unwrap()), 3);
    error(&d, &kick("warm"), "only a cold restart");
    error(&d, &kick("hot"), "unknown variant");
}

#[test]
fn drawers_of_components_and_the_choice_for_backups() {
    let d = folder("own_drawers", &[("p", b"x"), ("sdk/a.h", b"y")]);
    let with = |drawer: &str, to: &str| format!("{}\n[[component]]\nid = \"sdk\"\nname = \"SDK\"\n{drawer}\nfiles = [{{ from = \"sdk/**\", to = \"{to}\" }}]", one("{ from = \"p\" }"));
    let out = make(&d, &with("drawer = \"Work:SDK\"", "{component}/include")).unwrap();
    assert!(out.windows(17).any(|w| w == b"{sdk}/include/a.h"));
    assert!(out.windows(8).any(|w| w == b"Work:SDK"));
    error(&d, &with("", "{component}"), "needs a drawer");
    error(&d, &with("drawer = \"SDK\"", "{component}"), "complete name");
    error(&d, &with("drawer = \"Work:SDK\"", "{component}x"), "put a /");
    let backups = |b: &str| format!("backups = {b}\n{}", one("{ from = \"p\" }")); // still in [package]
    for b in ["true", "false", "\"ask\""] { make(&d, &backups(b)).unwrap(); }
    error(&d, &backups("\"no\""), "ask");
}

#[test]
fn new_names_for_settings() {
    let d = folder("names", &[("p", b"x")]);
    let with = |more: &str| format!("[[convert]]\nfile = \"{{drawer}}/a.cfg\"\n{more}\n{}", one("{ from = \"p\" }"));
    let out = make(&d, &with("names = { speed = \"SPEED\", old = \"\" }")).unwrap();
    assert!(out.windows(23).any(|w| w == b"=old\t\nspeed\tSPEED\n\0\0\0\0" || w.starts_with(b"=old\t\nspeed\tSPEED\n")));
    make(&d, &with("separator = \" \"\nnames = { speed = \"SPEED\" }")).unwrap();
    error(&d, &with("names = {}"), "empty");
    error(&d, &with("names = { a = \"b\", b = \"c\" }"), "an old name and a new one");
    error(&d, &with("names = { \"a=b\" = \"c\" }"), "can't be a name");
    error(&d, &with("separator = \"ab\"\nnames = { a = \"b\" }"), "single character");
}

/// Reads the package again without the writer's code.
#[test]
fn everything_is_where_the_format_says() {
    let noise: Vec<u8> = (0u32..(5 << 18)).flat_map(|i| Sha256::digest(i.to_be_bytes())[..4].to_vec()).collect();
    let d = folder("format", &[("b/x", b"\x7fELFprogram"), ("b/noise", &noise), ("b/empty", b"")]);
    let out = make(&d, &one("{ from = \"b/*\" }")).unwrap();
    // The first version in the file is that of the package, with the date of its newest file. The rest is the runtime.
    let first = out.windows(5).position(|w| w == b"$VER:").unwrap();
    assert!(out[first..].starts_with(b"$VER: Install_Test 1.1 ("), "{}", String::from_utf8_lossy(&out[first..first + 60]));
    let r = alpaca::RUNTIME;
    assert!(out[..first] == r[..first] && out[first + 128..r.len()] == r[first + 128..]);
    assert!(r[first..].starts_with(b"alpaca: the version of the package\0"));
    let n = |at: usize, len: usize| out[at..at + len].iter().fold(0u64, |v, b| v << 8 | *b as u64) as usize;
    let t = out.len() - 72;
    assert_eq!((&out[t..t + 8], &out[t + 64..]), (&b"ALPACA01"[..], &b"ALPACEND"[..]));
    let (start, at, len) = (n(t + 8, 8), n(t + 16, 8), n(t + 24, 8));
    assert_eq!((start, at + len), (alpaca::RUNTIME.len(), t));
    assert_eq!(out[t + 32..t + 64], Sha256::digest(&out[at..t])[..]);
    let mut p = at + 40;
    for _ in 0..5 { p += n(p, 2) + 3 }
    assert_eq!(out[p], 16 | 32); // backups and uninstall: everything is in the drawer, so the user deletes it
    p += 1;
    for _ in 0..3 { p += n(p, 2) + 3 } // for [part_of]
    let blocks = n(p, 4);
    p += 4;
    assert_eq!(blocks, 2);
    let mut all = Vec::new();
    for _ in 0..blocks {
        let (o, packed, size, method) = (n(p, 8), n(p + 8, 4), n(p + 12, 4), n(p + 16, 1));
        let data = &out[o..o + packed];
        assert_eq!(out[p + 17..p + 49], Sha256::digest(data)[..]);
        let mut un = Vec::new();
        match method {
            0 => un.extend(data),
            _ => { std::io::Read::read_to_end(&mut liblzma::read::XzDecoder::new(data), &mut un).unwrap(); }
        }
        assert_eq!(un.len(), size);
        all.extend(un);
        p += 49;
    }
    assert_eq!(n(p, 4), 1);
    p += 4;
    for _ in 0..3 { p += n(p, 2) + 3 }
    assert_eq!((out[p], n(p + 1, 2)), (3, 0)); // the only component is required and chosen, and has no drawer of its own
    p += 3;
    assert_eq!((n(p + 1, 4), n(p + 5, 4), n(p + 9, 4), n(p + 13, 5), n(p + 18, 4)), (0, 0, 0, 0, 0)); // no texts or pictures, banner, pages, script and languages, actions
    p += 22;
    assert_eq!(n(p, 4), 3);
    assert_eq!(all.len(), noise.len() + 11);
    assert!(all.starts_with(b"\x7fELFprogram"));
}

#[test]
fn page_texts() {
    let mut asked = Vec::new();
    let mut md = |t: &str| {
        let r = pages::markdown(t, &mut |f| { asked.push(f.to_string()); Ok(7) });
        r.map(|b| String::from_utf8(b).unwrap())
    };
    let link = "a [link](https://x.org/a) b";
    assert_eq!(md("# Title\nline *one*\nline **two**\n\n- item\n  goes on\n- next\n").unwrap(),
        "hTitle\npline \x02one\x02 line \x01two\x01\nlitem goes on\nlnext\n");
    assert_eq!(md("1. One\n   more\n2. Two\n\nIn\n26. of\n1. New").unwrap(), "n1. One more\nn2. Two\npIn 26. of\nn1. New\n");
    assert_eq!(md("`a*b*` c ` d").unwrap(), "pa*b* c ` d\n");
    assert_eq!(md(link).unwrap(), "pa \x03https://x.org/a\x04link\x05 b\n");
    assert_eq!(md("## Part ##\n![x](a.png)\n2 * 3 \\*no\\*").unwrap(), "HPart\ni7\np2 * 3 *no*\n");
    assert_eq!(md("\u{201c}caf\u{e9}\u{201d} \u{2013} **open").unwrap(), "p\"caf\u{e9}\" - **open\n");
    assert!(md("[x](file:RAM:)").unwrap_err().contains("https://"));
    assert_eq!(md("\u{4e2d}").unwrap(), "p\u{4e2d}\n"); // the Amiga decides what it can show
    assert!(md("a\u{1}b").is_err());
    assert_eq!(asked, ["a.png"]);
    assert_eq!(pages::plain("  one\n\ntwo\n\n").unwrap(), b"v  one\nb\nvtwo\n");
    // Line ends that are only there because the line was full.
    let long = "1. Altered source versions must be plainly marked as such, and must not be\n   misrepresented as being the original.\n2. This stays.\n\nShort\nlines\n";
    let want = "v1. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original.\nv2. This stays.\nb\nvShort\nvlines\n";
    assert_eq!(pages::plain(long).unwrap(), want.as_bytes());
    let parts = format!("{}\nzstd 0.9.1\n\nPermission is hereby granted, free of charge, to any person obtaining\na copy.\n{}\n", "=".repeat(78), "-".repeat(12));
    let want = format!("v{}\nvzstd 0.9.1\nb\nvPermission is hereby granted, free of charge, to any person obtaining a copy.\nv{}\n", "=".repeat(78), "-".repeat(12));
    assert_eq!(pages::plain(&parts).unwrap(), want.as_bytes());
}

#[test]
fn versions() {
    let v = |t: &[u8]| String::from_utf8(actions::version(t, b"LIBS:x/my.library")).unwrap();
    assert_eq!(v(b"xx$VER: my.library 53.12 (1.2.2026)\0"), "53.12");
    assert_eq!(v(b"$VER: \0 then $VER: tool 1.2.3 4.5\n"), "4.5");
    assert_eq!(v(b"no version 1.2"), "");
    assert_eq!(v(b"needs my.library 2 my.library 2.4\0My.library 2.5 (23.10.2026)\0"), "2.5");   // as exec has it
    assert_eq!(v(b"my.library 2.5 (1.1.2026)\0$VER: my.library 3.0 (1.1.2026)\0"), "3.0");
    assert_eq!(v(b"your.library 2.5 (1.1.2026)\0my.library 2.5 ("), "");
}

#[test]
fn protection_bits() {
    let bits = |t| files::protection(t).unwrap();
    assert_eq!((bits("rwed"), bits("----rwed"), bits("rw-d"), bits("srw-d"), bits("r"), bits("")), (0, 0, 2, 0x42, 7, 15));
    assert_eq!(bits("hsparwed"), 0xf0);
    assert!(files::protection("rwx").is_err());
    assert_eq!(files::default_protection(b"x", b"\x7fELF\x01"), 0);
    assert_eq!(files::default_protection(b"start", b".KEY a"), 0x42);
    assert_eq!(files::default_protection(b"readme.txt", b"hi"), 2);
}

#[test]
fn dates_count_from_1978() {
    let d = |t: &str| settings::amiga_date(&t.parse().unwrap());
    assert_eq!(d("1978-01-01"), Ok(0));
    assert_eq!(d("1980-03-01"), Ok(790 * 86400));
    assert_eq!(d("2026-12-26T01:02:03"), Ok(1_545_786_123));
    assert!(d("1977-12-31").is_err());
}

#[test]
fn mistakes_are_reported() {
    let d = folder("mistakes", &[("b/x", b"1"), ("c/X", b"2"), ("e/x/y", b"3"), ("u/\u{4e2d}", b"4")]);
    error(&d, "", "no [[component]]");
    error(&d, &one("{ from = \"b/*\", tto = \"x\" }"), "unknown field");
    error(&d, &one("{ from = \"nothing/*\" }"), "nothing");
    error(&d, &one("{ from = \"b/*.txt\" }"), "no file matches");
    error(&d, &one("{ from = \"b/*\" }, { from = \"c/*\" }"), "same name on AmigaOS");
    error(&d, &one("{ from = \"b/*\" }, { from = \"e/**\" }"), "drawer of");
    error(&d, &one("{ from = \"u/*\" }"), "can't show");
    error(&d, &one("{ from = \"b/*\", to = \"RAM:\" }"), "or one of");
    error(&d, &one("{ from = \"b/*\", to = \"{drawer}/a:b\" }"), "valid file or drawer name");
    error(&d, &one("{ from = \"b/*\", protect = \"rwx\" }"), "hsparwed");
    let files = one("{ from = \"b/*\" }");
    error(&d, &format!("[[page]]\ntype = \"text\"\nfile = \"none.md\"\n{files}"), "none.md");
    error(&d, &format!("[[page]]\ntype = \"other\"\nfile = \"b/x\"\n{files}"), "unknown variant");
    error(&d, &format!("[look]\nbanner = \"b/x\"\n{files}"), "picture");
    error(&d, &files.replace("\"a\"", "\"all\""), "component id");
    let after = |t: &str| format!("{files}{t}\n");
    error(&d, &after("[[assign]]\nname = \"a b\""), "use only letters");
    error(&d, &after("[[assign]]\nname = \"A\"\npath = \"{home}\""), "there is no {home}");
    error(&d, &after("[[startup]]\nline = \"Run x\"\ncomponent = \"b\""), "no component");
    error(&d, &after("[[requires]]\nlibrary = \"x.library\"\nversion = \"5\""), "53.12");
    let form = "[[page]]\ntype = \"form\"\n";
    let field = |t: &str| after(&format!("{form}[[page.field]]\nid = \"a\"\nlabel = \"A\"\n{t}"));
    error(&d, &after(form), "needs [[page.field]]");
    error(&d, &field("type = \"choice\"\nchoices = [\"x\"]"), "2 to 30 choices");
    error(&d, &field("type = \"check\"\ndefault = \"maybe\""), "\"yes\" or \"no\"");
    error(&d, &field("type = \"text\"\n[[write]]\nfile = \"{drawer}/x\"\ntext = \"{b}\""), "there is no {b}");
    error(&d, &after("[[write]]\nfile = \"RAM:x\"\ntext = \"\""), "start with {drawer}/");
    error(&d, &after("[[language]]\ncode = \"xx\""), "not known");
    std::fs::write(d.join("bad.lua"), "function plan()\n  if\nend\n").unwrap();
    error(&d, &after("[scripts]\nfile = \"bad.lua\""), "line:3:");
    std::fs::write(d.join("de.toml"), "\"Hello\" = \"Hallo\"\n").unwrap();
    error(&d, &after("[[language]]\ncode = \"de\"\ntexts = \"de.toml\""), "nothing in the installer says \"Hello\"");
    error(&d, &after("[[requires]]\nversion = \"5.1\""), "either library");
    for id in ["alpaca-old-1".into(), "a".repeat(101)] {
        let t = format!("{HEAD}{}", one("{ from = \"b/*\" }")).replace("org.test.a", &id);
        assert!(settings::parse(&t).unwrap_err().contains("longer than 100"), "{id}");
    }
    for v in ["1", "0.0", "01.1", "1.01", "1.1.1.1", "v1.1", ".1", "1."] {
        let t = format!("{HEAD}{}", one("{ from = \"b/*\" }")).replace("\"1.1\"", &format!("\"{v}\""));
        assert!(settings::parse(&t).unwrap_err().contains("major.minor"), "{v}");
    }
    for v in ["0.159", "1.0", "53.12"] {
        let t = format!("{HEAD}{}", one("{ from = \"b/*\" }")).replace("\"1.1\"", &format!("\"{v}\""));
        assert!(settings::parse(&t).is_ok(), "{v}");
    }
}

#[test]
fn accents_and_stars() {
    let d = folder("names", &[("b/caf\u{e9}", b"1"), ("b/s/z", b"2")]);
    let list = |from: &str| {
        let s = settings::parse(&format!("{HEAD}{}", one(&format!("{{ from = \"{from}\" }}")))).unwrap();
        files::collect(&s, &d).unwrap().into_iter().map(|e| e.name).collect::<Vec<_>>()
    };
    assert_eq!(list("b/*"), [b"caf\xe9".to_vec()]);
    assert_eq!(list("b/**").len(), 2);
}

/// Every text in the runtime's sources that goes through a translating function, against the German list.
#[test]
fn translations_are_complete() {
    let mut source = String::new();
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../runtime/src")).unwrap() {
        let f = f.unwrap().path();
        if f.extension().is_some_and(|e| e == "c") && f.file_name().unwrap() != "notices.c" { source += &std::fs::read_to_string(f).unwrap() }
    }
    let mut said = std::collections::BTreeSet::new();
    let skip = ["", "%s", "yes", "no", "A test made this step fail.", "p-\\n", "p?\\n", "drawer", "file", "shared", " (", ")", "there is no such field", "%s %s", "alpaca-uninstall ", "VER: Alpaca runtime ", "Manual installation.txt"];
    let starts = ["tr(", "fail(", "tell(", "translate(", "say(", "button(", "ask(", "window_message(", "return ", "err = ", "progress(", "next_text = ", "NO_MEMORY[] = ", "STOPPED[] = ", "[] = ", "|| ask("];
    let lines = source.replace("\\\n", "");
    let bytes = lines.as_bytes();
    let string = |at: usize| { let mut e = at + 1; while bytes[e] != b'"' { e += if bytes[e] == b'\\' { 2 } else { 1 } } (lines[at + 1..e].to_string(), e + 1) };
    for s in starts {
        for (i, _) in lines.match_indices(s) {
            // The rest of this call, up to its first string that isn't an argument of something else, and both sides of a ?:
            let end = i + lines[i..].find([';', '\n']).unwrap();
            let mut at = i + s.len();
            let direct = bytes[at] == b'"';
            let choice = lines[at..end].find('?').filter(|q| !lines[at..at + q].contains('"')).map(|q| at + q);
            if !direct && choice.is_none() { continue }
            if let Some(q) = choice.filter(|_| !direct) { at = q }
            while let Some(q) = lines[at..end.max(at)].find('"') {
                let (t, next) = string(at + q);
                said.insert(t);
                let rest = lines[next..].trim_start();
                if direct || !(rest.starts_with(':')) { break }
                at = next;
            }
        }
    }
    // Lua's own messages for developers stay English.
    let german = alpaca::language::own("de");
    let plain = |s: &str| s.replace("\\n", "\n").replace("\\\"", "\"");
    let missing: Vec<_> = said.iter().filter(|t| !skip.contains(&t.as_str()) && !t.starts_with('$') && t.contains(' ') || t.starts_with('_')).map(|t| plain(t)).filter(|t| !german.contains_key(t)).collect();
    assert!(missing.is_empty(), "not in builder/texts/de.toml: {missing:#?}");
    let source = plain(&lines) + include_str!("../src/pages.rs"); // the usual titles of pages
    let unused: Vec<_> = german.keys().filter(|k| !source.contains(&format!("\"{k}\""))).collect();
    assert!(unused.is_empty(), "nothing says these any more: {unused:#?}");
    assert!(german.len() <= 500, "words[] in runtime/src/language.c is too small");
    for (k, v) in &german { assert_eq!(alpaca::language::formats(k), alpaca::language::formats(v), "{k}") }
}

#[test]
fn runtime_has_the_same_texts() {
    let path = format!("{}/../runtime/src/texts.c", env!("CARGO_MANIFEST_DIR"));
    let want = alpaca::language::runtime_texts();
    if std::env::var_os("ALPACA_WRITE").is_some() { std::fs::write(&path, &want).unwrap() }
    assert!(std::fs::read_to_string(&path).is_ok_and(|t| t.replace("\r\n", "\n") == want), "run it once with ALPACA_WRITE=1, then build the runtime again");
}

#[test]
fn translators_have_all_texts() {
    let path = format!("{}/../catalogs/Alpaca.cd", env!("CARGO_MANIFEST_DIR"));
    let want = alpaca::language::catalog_description();
    if std::env::var_os("ALPACA_WRITE").is_some() { std::fs::write(&path, &want).unwrap() }
    assert!(std::fs::read_to_string(&path).is_ok_and(|t| t.replace("\r\n", "\n") == want), "run it once with ALPACA_WRITE=1");
}

#[test]
fn runtime_has_the_licences() {
    let path = format!("{}/../runtime/src/notices.c", env!("CARGO_MANIFEST_DIR"));
    let want = alpaca::notices::source();
    for part in ["HAlpaca", "HLua", "HXZ Embedded", "Lua.org, PUC-Rio", "WITHOUT WARRANTY", "Permission is hereby granted"] { assert!(want.contains(part), "{part}") }
    if std::env::var_os("ALPACA_WRITE").is_some() { std::fs::write(&path, &want).unwrap() }
    assert!(std::fs::read_to_string(&path).is_ok_and(|t| t.replace("\r\n", "\n") == want), "run it once with ALPACA_WRITE=1, then build the runtime again");
}

/// Licences of other people's code are in the package, but aren't a page.
#[test]
fn licences_of_the_package() {
    let d = folder("licences", &[("p", b"\x7fELF"), ("zlib.txt", b"zlib says\n")]);
    let files = one("{ from = \"p\" }");
    make(&d, &format!("{files}[[licence]]\nname = \"zlib\"\nfile = \"zlib.txt\"\n")).unwrap();
    let s = settings::read(&d.join("alpaca.toml")).unwrap();
    let shows = |toml: &str| {
        make(&d, toml).unwrap();
        let s = settings::read(&d.join("alpaca.toml")).unwrap();
        let look = pages::collect(&s, &d, &alpaca::files::collect(&s, &d).unwrap()).unwrap();
        let p = look.pages.iter().find(|p| p.kind == settings::PageKind::Notice).unwrap();
        let german = look.languages.iter().flat_map(|l| &l.pages).find(|n| n.0 == p.text).map(|n| String::from_utf8(look.resources[n.1 as usize].data.clone()).unwrap());
        (String::from_utf8(look.resources[p.text as usize].data.clone()).unwrap(), german.unwrap_or_default())
    };
    let zlib = "[[licence]]\nname = \"zlib\"\nfile = \"zlib.txt\"\n";
    let advice = || alpaca::check::report(&alpaca::check(&d.join("alpaca.toml"), None).unwrap()).0.contains("shows its whole text");
    // The whole text, unless it is installed: then only where it is.
    assert_eq!(shows(&format!("{files}{zlib}")).0, "vzlib says\n");
    assert!(advice());
    let docs = one("{ from = \"p\" }, { from = \"zlib.txt\", to = \"{drawer}/Docs\" }");
    assert_eq!(shows(&format!("{docs}{zlib}")).0, "vzlib says\n");         // the user can leave this component out
    let there = shows(&format!("{}{zlib}[[language]]\ncode = \"de\"\n", docs.replacen("[[component]]\n", "[[component]]\nrequired = true\n", 1)));
    assert!(there.0.starts_with("pThe complete text") && there.0.ends_with(": Docs/zlib.txt\n") && there.1.starts_with("pDer vollst") && there.1.ends_with(": Docs/zlib.txt\n"), "{there:?}");
    assert!(!advice());
    assert!(shows(&format!("{files}{zlib}copy = \"{{drawer}}/Licences/zlib\"\n")).0.ends_with(": Licences/zlib\n"));
    let mut installed = alpaca::files::collect(&s, &d).unwrap();
    alpaca::known::add_files(&settings::read(&d.join("alpaca.toml")).unwrap(), &d, &mut installed).unwrap();
    assert!(installed.iter().any(|f| f.name == b"Licences/zlib" && f.data == b"zlib says"));
    error(&d, &format!("{files}{zlib}copy = \"C:zlib\"\n"), "copy");
    error(&d, &format!("{files}{zlib}copy = \"{{drawer}}/p\"\n"), "already has a file");
    make(&d, &format!("{files}{zlib}")).unwrap();
    let look = pages::collect(&s, &d, &[]).unwrap();
    assert!(look.pages.iter().any(|p| p.kind == settings::PageKind::Notice && p.title == b"zlib"));
    error(&d, &format!("{files}[[licence]]\nname = \"\"\nfile = \"zlib.txt\"\n"), "[[licence]]");
    error(&d, &format!("{files}[[licence]]\nname = \"z\"\nfile = \"none.txt\"\n"), "none.txt");
    error(&d, &format!("[[page]]\ntype = \"notice\"\nfile = \"zlib.txt\"\n{files}"), "notice");
}

/// Every template can be built as it is, and nothing is ever replaced.
#[test]
fn templates_can_be_built() {
    for alpaca::new::Template { name, files: list, .. } in &alpaca::new::TEMPLATES {
        let d = folder(&format!("new-{name}"), &[]).join("My Program_2.0");
        assert_eq!(alpaca::new::new(&d, name).unwrap().len(), list.len());
        let text = std::fs::read_to_string(d.join("alpaca.toml")).unwrap();
        assert!(text.contains("id = \"org.example.my-program-2.0\"") && !text.contains('@') && !text.to_lowercase().contains("gift"), "{text}");
        alpaca::build(&d.join("alpaca.toml"), alpaca::RUNTIME).unwrap();
        assert_eq!(alpaca::check::report(&alpaca::check(&d.join("alpaca.toml"), None).unwrap()).1, 0);
        std::fs::remove_file(d.join("welcome.md")).unwrap();
        std::fs::write(d.join("licence.txt"), "mine").unwrap();
        assert!(alpaca::new::new(&d, name).unwrap_err().contains("exists already"));
        assert!(!d.join("welcome.md").exists() && std::fs::read(d.join("licence.txt")).unwrap() == b"mine");
    }
    let d = folder("new-bad", &[]);
    for bad in ["1st", "a\"b", "käse", "a name that is much too long for it"] { assert!(alpaca::new::new(&d.join(bad), "simple").is_err(), "{bad}") }
    assert!(alpaca::new::new(&d.join("x"), "none").unwrap_err().contains("simple, choices, full"));
}

#[test]
fn compares_a_test_run() {
    let d = folder("trace", &[("p", &elf(&[], b"")), ("data/a", b"a"), ("own.library", b"x")]);
    std::fs::write(d.join("alpaca.toml"), format!("{HEAD}{}", one("{ from = \"p\" }, { from = \"own.library\" }, { from = \"data/*\", to = \"{drawer}/data\" }"))).unwrap();
    let run = |lines: &[&str], tail: &str| {
        std::fs::write(d.join("seen"), format!("ALPACA-TRACE 1\nstarted\tWork:Test/p\nsystem\tAmigaOS:\nlost\t0\n{}\n{tail}", lines.join("\n"))).unwrap();
        alpaca::check(&d.join("alpaca.toml"), Some(&d.join("seen")))
    };
    let all = run(&[
        "write\tok\tCONSOLE:\t\t", "library\tok\tdos.library\t\t", "library\tok\town.library\t\t", "library\tok\tFancy.library\t\t", "library\tno\tlost.library\t\t",
        "library\tno\tPROGDIR:early.library\t\t", "library\tok\tearly.library\t\t",
        "lock\tok\t\tWork:Test\t", "file\tok\tPROGDIR:data/a\tWork:Test/data/a\t", "lock\tok\tdata\tWork:Test/data\t", "file\tok\tPROGDIR:Forgotten\tWork:Test/Forgotten\t",
        "lock\tno\tPROGDIR:made\t\t", "write\tok\tPROGDIR:made\tWork:Test/made\t", "file\tok\tPROGDIR:made\tWork:Test/made\t",
        "file\tok\tS:Startup-Sequence\tAmigaOS:S/Startup-Sequence\t", "file\tok\tDH1:my/notes\tHome:my/notes\t", "file\tok\tRAM:x\tRAM Disk:x\t",
        "lock\tno\tENVARC:ELF.debug\t\t", "file\tno\tELF.debug\t\t", "lock\tno\tPROGDIR:catalogs/german/p.catalog\t\t", "file\tno\tPROGDIR:theme\t\t", "lock\tno\tPROGDIR:p.info\t\t",
        "library\tok\tOther.library\t\tMCPd Client", "file\tok\tRAM:a\tWork:Test/Forgotten\tC:Type", "library\tok\tlost.library\t\tC:Type",
    ], "end\n").unwrap();
    use alpaca::check::Finding::{Opened, Sought};
    let names = |sought: bool| all.iter().filter_map(|f| match f { Opened(n) if !sought => Some(n.as_str()), Sought(n) if sought => Some(n.as_str()), _ => None }).collect::<Vec<_>>();
    assert_eq!(names(false), ["early.library", "Fancy.library", "Home:my/notes", "lost.library   by C:Type, which your program didn't start itself", "Other.library   by MCPd Client, which your program didn't start itself", "Work:Test/Forgotten"]);
    assert_eq!(names(true), ["lost.library", "PROGDIR:theme"]);
    assert!(run(&[""], "").unwrap_err().contains("complete"));
    std::fs::write(d.join("seen"), "ALPACA-TRACE 1\nstarted\tC:List\nsystem\tAmigaOS:\nlost\t0\nend\n").unwrap();
    assert!(alpaca::check(&d.join("alpaca.toml"), Some(&d.join("seen"))).unwrap_err().contains("isn't a file of this package"));
}

#[test]
fn icons_and_archive() {
    let png = |n: &str| std::fs::read(format!("{}/art/{n}.png", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let d = folder("icons", &[("p", b"\x7fELF"), ("a.png", &png("installer"))]);
    let body = |t: &str| format!("[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{{ from = \"p\" }}]\n[[icon]]\nfor = \"{{drawer}}/p\"\npicture = \"a.png\"\n{t}");
    let out = make(&d, &body("[[icon]]\nfor = \"{drawer}\"\npicture = \"a.png\"\n")).unwrap();
    for name in ["p.info", "{drawer}.info"] {
        assert!(out.windows(name.len() + 1).any(|w| w[..name.len()] == *name.as_bytes() && w[name.len()] == 0), "{name}");
    }
    // Uninstall and its icon are only there if something is outside the drawer.
    let files = |t: &str| { make(&d, &body(t)).unwrap(); alpaca::build(&d.join("alpaca.toml"), alpaca::RUNTIME).unwrap().2.files };
    assert_eq!((files(""), files("[[variable]]\nname = \"X\"\nvalue = \"\"\n")), (2, 4));
    error(&d, &body("type = \"project\""), "needs a tool");
    error(&d, &body("[[icon]]\nfor = \"{drawer}/p\"\npicture = \"a.png\""), "made by an [[icon]]");
    error(&d, &body("[[icon]]\nfor = \"Work:p\"\npicture = \"a.png\""), "start with {drawer}");
    make(&d, &body("")).unwrap();
    let s = alpaca::settings::read(&d.join("alpaca.toml")).unwrap();
    let a = alpaca::archive(&s, &d, "Install_Test", b"123456789").unwrap();
    assert_eq!(a[2..7], *b"-lh0-");
    assert_eq!((a[19], a[20], a[21]), (0, 1, 12));                 // rwed, level 1, length of the name
    assert_eq!(a[34..37], [0x3d, 0xbb, b'A']);                     // the well-known checksum of "123456789" is BB3D
    assert_eq!(a[..a[0] as usize + 2][2..].iter().fold(0u8, |s, b| s.wrapping_add(*b)), a[1]);
}

/// A small ELF file with these needed objects.
fn elf(needed: &[&str], text: &[u8]) -> Vec<u8> {
    let mut strings = b"\0.dynamic\0".to_vec();
    let mut dynamic = Vec::new();
    for n in needed {
        dynamic.extend([1u32.to_be_bytes(), (strings.len() as u32).to_be_bytes()].concat());
        strings.extend(n.bytes());
        strings.push(0);
    }
    dynamic.extend([0; 8]);
    let mut b = b"\x7fELF\x01\x02\x01".to_vec();
    b.resize(52, 0);
    let (s, d) = (52, 52 + strings.len());
    b.extend(&strings);
    b.extend(&dynamic);
    b.extend(text);
    let at = b.len() as u32;
    for h in [[0u32; 10], [1, 3, 0, 0, s, strings.len() as u32, 0, 0, 1, 0], [1, 6, 2, 0, d as u32, dynamic.len() as u32, 1, 0, 4, 8]] {
        for v in h { b.extend(v.to_be_bytes()) }
    }
    b[32..36].copy_from_slice(&at.to_be_bytes());
    b[46..52].copy_from_slice(&[0, 40, 0, 3, 0, 1]);
    b
}

#[test]
fn the_users_own_files() {
    let d = folder("own", &[("p", b"x")]);
    let with = |p: &str| format!("{}\n[[settings]]\npath = \"{p}\"\n", one("{ from = \"p\" }"));
    for (p, name) in [("{drawer}/saves", "saves"), ("{drawer}/a/b.cfg", "a/b.cfg"), ("{drawer}/saves/", "saves"), ("envarc:My Game", "ENVARC:My Game")] {
        let out = make(&d, &with(p)).unwrap();
        let want = [&[8, 0xff, 0xff, 0, name.len() as u8], name.as_bytes(), &[0, 0, 0, 0]].concat();
        assert!(out.windows(want.len()).any(|w| w == want), "{p}");
    }
    for p in ["{drawer}", "{drawer}/", "saves", "SYS:Prefs", "{drawer}/a//b", "{drawer}/LIBS:x", "ENVARC:", "/x"] { assert!(make(&d, &with(p)).is_err(), "{p}") }
    error(&d, &with("ENVARC:sys/x.prefs"), "belongs to AmigaOS");
}

#[test]
fn earlier_installations_and_the_manual() {
    let d = folder("earlier", &[("p", b"$VER: p 2.5 (1.1.2026)\0"), ("m.txt", b"Copy p \xc3\xa4nywhere.\r\n"), ("bad.txt", "\u{4e00}".as_bytes()), ("empty.txt", b" \n")]);
    let with = |head: &str, more: &str| format!("{head}\n{}\n[earlier]\n{more}", one("{ from = \"p\", to = \"{drawer}/bin\" }"));
    let out = make(&d, &with("manual = \"m.txt\"", "program = \"BIN/P\"\nfiles = [\"a/b\"]\nremove = [\"old\"]\nstartup = [\"My Game\"]")).unwrap();
    for (kind, a, b) in [(18, &b"BIN/P"[..], &b"2.5"[..]), (18, b"a/b", b""), (19, b"old", b""), (20, b"My Game", b""), (21, b"", b"Copy p \xe4nywhere.\n")] {
        let want = [&[kind, 0xff, 0xff, 0, a.len() as u8], a, &[0, 0, b.len() as u8], b, &[0]].concat();
        assert!(out.windows(want.len()).any(|w| w == want), "{kind}");
    }
    error(&d, &with("", "program = \"LIBS:p\""), "inside the program's drawer");
    error(&d, &with("", "program = \"p\"\nremove = [\"bin\"]"), "it is in this package");
    error(&d, &with("", "program = \"p\"\nremove = [\"Bin/p\"]"), "it is in this package");
    error(&d, &with("", "program = \"p\"\nstartup = [\"\"]"), "after ;BEGIN");
    error(&d, &with("place = \"SYS:Documentation\"", "program = \"p\""), "their drawer is known");
    for (f, e) in [("bad.txt", "can't show"), ("empty.txt", "it is empty"), ("none.txt", "none.txt")] { error(&d, &with(&format!("manual = \"{f}\""), "program = \"p\""), e) }
}

#[test]
fn finds_missing_files() {
    let program = elf(&["libmine.so", "libother.so.3", "libc.so"], b"\0$VER: p 1.1\0asl.library\0LIBS:Fancy.library\0see x.library here\0needed.library\0");
    let d = folder("check", &[("p", &program), ("libmine.so", &elf(&["libdeep.so"], b""))]);
    let files = one("{ from = \"p\" }, { from = \"libmine.so\" }");
    let look = |t: &str| {
        std::fs::write(d.join("alpaca.toml"), format!("{HEAD}{files}{t}")).unwrap();
        alpaca::check::report(&alpaca::check(&d.join("alpaca.toml"), None).unwrap())
    };
    let (t, n) = look("[[requires]]\nlibrary = \"needed.library\"\n");
    assert_eq!(n, 2);
    let names: Vec<_> = t.lines().filter(|l| l.contains(" for ")).filter_map(|l| l.split_whitespace().next()).collect();
    assert_eq!(names, ["libdeep.so", "libother.so.3", "Fancy.library"], "{t}");
    error(&d, &files, "libother.so.3");
    let ignore = |n: &str| format!("[[ignore]]\nname = \"{n}\"\nreason = \"test\"\n");
    let all = ["libdeep.so", "libother.so.3", "fancy.library", "needed.library", "nothing.so"].map(ignore).concat();
    let (t, n) = look(&all);
    assert!(n == 0 && !t.contains(" for ") && t.contains("nothing.so has no effect") && t.contains("licence"), "{t}");
    make(&d, &format!("{files}{all}")).unwrap();
}

#[test]
fn a_suggested_place() {
    let d = folder("suggest", &[("p", b"x")]);
    let with = |more: &str| format!("{more}\n{}", one("{ from = \"p\" }"));
    // The place and flag 8. Everything else stays as it was, so older versions of Alpaca can read it too.
    let out = make(&d, &with("suggest = \"Work:Games\"")).unwrap();
    assert!(out.windows(14).any(|w| w == b"\0\x0aWork:Games\0\x38"));
    let f = d.join("installer");
    std::fs::write(&f, alpaca::build(&d.join("alpaca.toml"), alpaca::RUNTIME).unwrap().1).unwrap();
    alpaca::unpack::Package::open(&f).unwrap().unpack(&d.join("out"), None, &mut |_, _| true).unwrap();
    let notes = std::fs::read_dir(d.join("out")).unwrap().filter_map(|e| std::fs::read_to_string(e.unwrap().path()).ok()).collect::<String>();
    assert!(notes.contains("any place you like, for example Work:Games"), "{notes}");
    for bad in ["Games", ":x", "SYS:a//b", "SYS:x/", "SYS:a:b", ""] { error(&d, &with(&format!("suggest = \"{bad}\"")), "use a volume or an assign") }
    error(&d, &with("suggest = \"SYS:\"\nplace = \"SYS:Documentation\""), "can't be used together");
    error(&d, &with("suggest = \"SYS:\"\n[part_of]\nid = \"org.g\"\nname = \"G\"\nfile = \"g\""), "can't be used together");
}

#[test]
fn files_of_others() {
    let d = folder("others", &[("p", b"x")]);
    let with = |more: &str, file: &str| format!("{more}\n{}", one(file));
    let to = |r: &str| with("place = \"SYS:Documentation\"\nbackups = true\nuninstall = false", &format!("{{ from = \"p\", to = \"SDK:x\", replace = \"{r}\" }}"));
    let out = make(&d, &to("always")).unwrap();
    assert!(out.windows(21).any(|w| w == b"\0\x11SYS:Documentation\0\x03"));
    // Its restart, its rule, and the checksum of "x".
    for (rule, n) in [("older", 0), ("always", 1), ("never", 2)] {
        let want = [&[0, n][..], &Sha256::digest(b"x")].concat();
        assert!(make(&d, &to(rule)).unwrap().windows(34).any(|w| w == want), "{rule}");
    }
    error(&d, &to("sometimes"), "unknown variant");
    make(&d, &with("", "{ from = \"p\", replace = \"always\" }")).unwrap();
    error(&d, &with("", "{ from = \"p\", replace = \"never\" }"), "only be \"always\"");
    error(&d, &with("place = \"Work:\"", "{ from = \"p\" }"), "system place");
    error(&d, &with("place = \"SYS:a//b\"", "{ from = \"p\" }"), "valid file");
    error(&d, &with("uninstall = false\nuninstall_icon = true", "{ from = \"p\" }"), "uninstall_icon");
    error(&d, &with("uninstall = \"user\"\nuninstall_icon = true", "{ from = \"p\" }"), "uninstall_icon");
    error(&d, &with("uninstall = \"never\"", "{ from = \"p\" }"), "package.uninstall can be");
}

/// Buttons that can be seen at the same time need different keys.
#[test]
fn button_keys_are_different() {
    let german = alpaca::language::own("de");
    let key = |s: &str| s.split_once('_').unwrap().1.chars().next().unwrap().to_ascii_lowercase();
    for group in [vec!["_Back", "_Next", "_Cancel", "C_hoose...", "Licence_s..."], vec!["_Back", "I _agree", "_Cancel", "Licence_s..."], vec!["_Back", "_Install", "_Cancel", "Licence_s..."], vec!["_Back", "C_lose", "_Cancel", "Licence_s..."], vec!["_Uninstall...", "_Check", "Licence_s...", "C_lose"]] {
        for texts in [group.clone(), group.iter().map(|t| german[*t].as_str()).collect()] {
            let keys: std::collections::BTreeSet<_> = texts.iter().map(|t| key(t)).collect();
            assert!(keys.len() == texts.len() && keys.iter().all(char::is_ascii_alphanumeric), "{texts:?}");
        }
    }
}

#[test]
fn the_last_page_links_to_documents_of_the_package() {
    let d = folder("open", &[("p", b"x"), ("r.guide", b"@database")]);
    let body = format!("[[page]]\ntype = \"finish\"\nfile = \"f.md\"\n{}", one("{ from = \"p\" }, { from = \"r.guide\" }"));
    let page = |link: &str| std::fs::write(d.join("f.md"), format!("See [the guide]({link}) and [web](https://x.org).")).unwrap();
    page("{drawer}/R.guide");
    make(&d, &body).unwrap();
    error(&d, &body.replace("finish", "text"), "only the page of type");
    page("{drawer}/missing");
    error(&d, &body, "isn't a file of this package");
    page("RAM:x");
    error(&d, &body, "has to start with");
}

#[test]
fn entries_for_the_menu_and_the_dock_name_programs_of_the_package() {
    let d = folder("entries", &[("p", b"x"), ("q.docky", b"y")]);
    let body = format!("{}[[menu]]\nname = \"Pea\"\nprogram = \"{{drawer}}/P\"\nsubmenu = \"Utilities\"\n[[dock]]\nname = \"Queue\"\nprogram = \"SYS:Utilities/q.docky\"\ncomponent = \"a\"\n", one("{ from = \"p\" }, { from = \"q.docky\", to = \"SYS:Utilities\" }"));
    make(&d, &body).unwrap();
    error(&d, &body.replace("{drawer}/P", "{drawer}/missing"), "isn't a file of this package");
    error(&d, &body.replace("SYS:Utilities/q.docky", "{drawer}/p"), "needs an icon");
    error(&d, &body.replace("SYS:Utilities/q.docky", "Work:q"), "has to start with");
    error(&d, &format!("{body}[[menu]]\nname = \"Again\"\nprogram = \"{{drawer}}/p\"\n"), "menu \"Again\": its program has the entry \"Pea\" already");
    error(&d, &format!("{body}[[dock]]\nname = \"Again\"\nprogram = \"SYS:Utilities/q.docky\"\n"), "dock \"Again\": its program has the entry \"Queue\" already");
    let url = format!("{}[[url]]\nname = \"My Browser\"\nprogram = \"{{drawer}}/p\"\narguments = 'URL=\"{{url}}\" *'\nprotocols = [\"http\", \"www\", \"mailto\", \"file\", \"Gemini\"]\n", one("{ from = \"p\" }"));
    let again = |protocol: &str| format!("{url}[[url]]\nname = \"Again\"\nprogram = \"{{drawer}}/p\"\nprotocols = [\"{protocol}\"]\n");
    error(&d, &again("HTTP"), "url \"Again\": \"My Browser\" has the same name or program for the same protocol");
    make(&d, &again("ftp")).unwrap();
    let made = make(&d, &url).unwrap();
    for line in ["HTTP\nURL=*\"http://%s*\" **\n{drawer}/p", "WWW\nURL=*\"http://www.%s*\"", "MAILTO\nURL=*\"mailto:%s*\"", "FILE\nURL=*\"file:///%s*\"", "GEMINI\nURL=*\"gemini://%s*\""] {
        let line = format!("APPDIR:p\n{line}");
        assert!(made.windows(line.len()).any(|w| w == line.as_bytes()), "not there: {line}");
    }
    error(&d, &url.replace("{drawer}/p", "{drawer}/missing"), "isn't a file of this package");
    error(&d, &url.replace("My Browser", "My \\\"Browser"), "its name can't have");
    error(&d, &url.replace("{drawer}/p", "{drawer}/my p"), "the name of its program");
    error(&d, &url.replace("{url}", "%s"), "arguments needs");
    error(&d, &url.replace("{url}", "{url}{address}"), "arguments needs");
    error(&d, &url.replace("\"www\"", "\"HTTP\""), "each one once");
    error(&d, &url.replace("\"www\"", "\"../x\""), "only letters and digits");
    error(&d, &body.replace("Pea", "Pea, green"), "without , < >");
    error(&d, &body.replace("Queue", ""), "needs a name");
    error(&d, &body.replace("component = \"a\"", "component = \"b\""), "no component");
}

/// A licence that Alpaca knows: its text is a page, or shown with the licences, and a file.
#[test]
fn known_licences() {
    let d = folder("known", &[("p", b"x"), ("src/a.c", b"int a;"), ("NOTICE", b"Made by Them\n")]);
    let files = one("{ from = \"p\" }, { from = \"src/*\", to = \"{drawer}/Source\" }");
    let page = |more: &str| format!("[[page]]\ntype = \"licence\"\n{more}\n{files}");
    let look = |body: &str| { make(&d, body).unwrap(); pages::collect(&settings::read(&d.join("alpaca.toml")).unwrap(), &d, &[]).unwrap() };
    let has = |l: &pages::Look, i: u32, t: &str| String::from_utf8_lossy(&l.resources[i as usize].data).contains(t);
    let gpl = "known = \"GPL-3.0-or-later\"\ncopyright = \"2026 Me\"\nsource = \"{drawer}/Source\"\ncopy = \"{drawer}/Docs/LICENCE\"\n";
    let l = look(&page(gpl));
    assert!(l.pages.len() == 1 && l.pages[0].kind == settings::PageKind::Licence);
    for t in ["Test is free software", "Copyright (C) 2026 Me", "any later version", "It goes into the program's drawer, as \"Source\".", "END OF TERMS AND CONDITIONS"] { assert!(has(&l, l.pages[0].text, t), "{t}") }
    // Shown without a question, it is a page like others, and still one of the licences.
    let l = look(&page(&format!("{gpl}agree = false")));
    assert_eq!(l.pages.iter().map(|p| p.kind).collect::<Vec<_>>(), [settings::PageKind::Text, settings::PageKind::Notice]);
    assert_eq!(l.pages[0].text, l.pages[1].text);
    // The same with other pages around it.
    let l = look(&format!("[[page]]\ntype = \"text\"\nfile = \"NOTICE\"\n[[page]]\ntype = \"form\"\ntitle = \"Q\"\n[[page.field]]\nid = \"q\"\nlabel = \"Q\"\ntype = \"text\"\n{}[[page]]\ntype = \"finish\"\nfile = \"NOTICE\"\n[[licence]]\nname = \"zlib\"\nknown = \"Zlib\"\ncopyright = \"1995 They\"\n", page(&format!("{gpl}agree = false"))));
    let notices: Vec<_> = l.pages.iter().filter(|p| p.kind == settings::PageKind::Notice).collect();
    assert!(notices.len() == 2 && notices[0].title == b"Test" && has(&l, notices[0].text, "END OF TERMS AND CONDITIONS") && has(&l, notices[1].text, "1995 They"));
    let l = look(&page("known = \"Apache-2.0\"\ncopyright = \"2026 Me\"\nnotice = \"NOTICE\""));
    assert!(has(&l, l.pages[0].text, "Made by Them"));
    let l = look(&format!("[[licence]]\nname = \"zlib\"\nknown = \"Zlib\"\ncopyright = \"1995-2026 Jean-loup Gailly and Mark Adler\"\n{files}"));
    assert!(l.pages[0].kind == settings::PageKind::Notice && has(&l, l.pages[0].text, "Copyright (C) 1995-2026 Jean-loup Gailly"));
    // The file is in the installer.
    std::fs::write(d.join("i"), make(&d, &page(gpl)).unwrap()).unwrap();
    let out = d.join("out");
    alpaca::unpack::Package::open(&d.join("i")).unwrap().unpack(&out, None, &mut |_, _| true).unwrap();
    let mut found = files::find(&out, "**", &|| false).unwrap().into_iter().filter(|f| f.1.last().unwrap() == "LICENCE");
    let text = std::fs::read_to_string(found.next().expect("the file").0).unwrap();
    assert!(text.contains("END OF TERMS AND CONDITIONS") && text.lines().all(|l| l.len() < 100) && found.next().is_none());
    for (more, wrong) in [
        ("known = \"GPL-3.0\"", "GPL-3.0-or-later"), ("known = \"Mine\"", "no such licence"), ("known = \"MIT\"", "needs copyright"), ("known = \"MIT\"\ncopyright = \"Me\"", "a year and a name"),
        ("known = \"GPL-3.0-only\"\ncopyright = \"2026 Me\"", "needs source"), ("known = \"MPL-2.0\"\nsource = \"ask me\"", "use a web address"), ("known = \"MPL-2.0\"\nsource = \"{drawer}/Sour\"", "nothing there"),
        ("known = \"MIT\"\ncopyright = \"2026 Me\"\nnotice = \"NOTICE\"", "only the Apache"), ("known = \"MIT\"\ncopyright = \"2026 Me\"\ncopy = \"{drawer}/P\"", "already has a file"),
        ("known = \"MIT\"\ncopyright = \"2026 Me\"\nfile = \"p\"", "both"), ("file = \"p\"\ncopyright = \"2026 Me\"", "only for a licence with known"), ("", "needs a file"),
    ] { error(&d, &page(more), wrong) }
}

/// The New page of the window: every kind of software, with the user's own files and a known licence, can be built at once.
#[test]
fn every_kind_of_software_is_made_from_answers() {
    let d = folder("answers", &[("mine/Prog", b"hello"), ("mine/data/x", b"y")]);
    for t in &alpaca::new::TEMPLATES {
        for (known, source) in [("", ""), ("MIT", ""), ("GPL-3.0-only", "https://example.org/a")] {
            let to = d.join(format!("{}{known}", t.name));
            let a = alpaca::new::Answers { name: "Tom's \"T\" & Co".into(), version: "1.0".into(), id: "org.test.tom".into(), files: Some(d.join("mine")), known: known.into(), copyright: if known.is_empty() { "".into() } else { "2026 Me".into() }, source: source.into(), template: t.name.into(), lha: true, instructions: true, ..Default::default() };
            let f = alpaca::new::make(&to, &a).unwrap_or_else(|e| panic!("{} {known}: {e}", t.name));
            let (s, _, _) = alpaca::build(&f, alpaca::RUNTIME).unwrap_or_else(|e| panic!("{} {known}: {e}", t.name));
            assert_eq!(s.package.name, a.name);
            assert_eq!(s.pages.iter().find(|p| p.kind == settings::PageKind::Licence).unwrap().known.as_deref().unwrap_or(""), if known.is_empty() && t.name == "port" { "GPL-3.0-or-later" } else { known });
            assert!(!std::fs::read_to_string(&f).unwrap().contains("@NAME@"));
        }
    }
}

/// "instructions = true": the text says everything that the installer does, and how to undo it.
#[test]
fn instructions_for_doing_it_by_hand() {
    let d = folder("byhand", &[("p", b"$VER: p 2.5 (1.1.2026)\0"), ("x.library", b"$VER: x.library 3.4 (1.1.2026)\0"), ("m", b"y"), ("s.lua", b"")]);
    let all = r##"instructions = true
restart = "cold"
[[component]]
id = "a"
name = "Main"
required = true
files = [{ from = "p" }, { from = "x.library", to = "LIBS:" }]
[[component]]
id = "m"
name = "Music"
files = [{ from = "m", to = "{drawer}/music" }]
[[component]]
id = "sdk"
name = "SDK"
drawer = "Work:SDK"
files = [{ from = "m", to = "{component}" }]
[[page]]
type = "form"
title = "Q"
[[page.field]]
id = "who"
label = "Your _name"
type = "text"
[[requires]]
library = "mui.library"
version = "20.1"
later = true
[[assign]]
name = "PROG"
[[startup]]
line = "Run {drawer}/p {who}"
component = "m"
[[variable]]
name = "Prog/Mode"
value = "fast"
[[drawer]]
path = "{drawer}/saves"
[[settings]]
path = "ENVARC:Prog.prefs"
[[write]]
file = "S:x"
text = "one\ntwo"
[[menu]]
name = "Prog"
program = "{drawer}/p"
[[run]]
command = "Echo hi"
"##.replace("file = \"S:x\"", "file = \"ENVARC:x\"");
    let out = make(&d, &all).unwrap();
    std::fs::write(d.join("i"), &out).unwrap();
    let t = alpaca::instructions(&d.join("alpaca.toml")).unwrap();
    assert!(out.windows(t.len()).any(|w| w == t.as_bytes()), "it is in the installer");
    let (install, remove) = t.split_once("REMOVING").unwrap();
    for w in ["mui.library 20.1 or newer", "\"Test\" to\n    a place that you like", "LIBS:x.library", "x.library 3.4", "\"Music\" is optional", "{drawer}/music/m", "Components/sdk", "Work:SDK", "Assign PROG: \"{drawer}\"", "Run {drawer}/p {who}   (only for \"Music\")", "Prog/Mode = fast", "{drawer}/saves", "one\n", "Prog: {drawer}/p", "Echo hi", "Switch the Amiga off"] { assert!(install.contains(w), "{w}\n{t}") }
    for w in ["Assign PROG", "Run {drawer}/p", "ENV:Prog/Mode", "ENVARC:Prog/Mode", "LIBS:x.library", "ENVARC:x", "ENVARC:Prog.prefs", "context menu", "delete the drawer", "{who}  Your name", "the program Alpaca in the drawer SYS:Alpaca"] { assert!(remove.contains(w), "{w}\n{t}") }
    assert!(t.lines().all(|l| l.chars().count() < 100), "{t}");
    // Who unpacks it gets it.
    let to = d.join("out");
    alpaca::unpack::Package::open(&d.join("i")).unwrap().unpack(&to, None, &mut |_, _| true).unwrap();
    let f = files::find(&to, "**", &|| false).unwrap().into_iter().find(|f| f.1.last().unwrap() == "Manual installation.txt").unwrap();
    assert_eq!(std::fs::read_to_string(f.0).unwrap().replace("\r\n", "\n"), t);
    // What the Amiga may need to start isn't to be deleted.
    make(&d, &format!("instructions = true\nuninstall = false\n[scripts]\nfile = \"s.lua\"\n{}", one("{ from = \"x.library\", to = \"LIBS:\" }"))).unwrap();
    let t = alpaca::instructions(&d.join("alpaca.toml")).unwrap();
    assert!(t.contains("isn't made to be removed") && !t.contains("Quit the program") && t.contains("has a script") && !t.contains("{drawer}"), "{t}");
    // A pack leaves the other program alone.
    make(&d, &format!("instructions = true\n[part_of]\nid = \"org.g\"\nname = \"Game\"\nfile = \"g\"\n{}", one("{ from = \"m\", to = \"{drawer}/levels\" }"))).unwrap();
    let t = alpaca::instructions(&d.join("alpaca.toml")).unwrap();
    assert!(t.contains("belongs to Game") && t.contains("{drawer}/levels/m") && !t.contains("delete the drawer"), "{t}");
    std::fs::write(d.join("m.txt"), "x").unwrap();
    error(&d, &format!("instructions = true\nmanual = \"m.txt\"\n{}", one("{ from = \"p\" }")), "only one of them");
}

/// Workbench's start list: only with a component that can be left out, and the check asks for DONOTWAIT.
#[test]
fn starts_with_workbench() {
    let d = folder("autostart", &[("p", b"x")]);
    let with = |more: &str, second: &str| format!("{}\n[[component]]\nid = \"auto\"\nname = \"Auto\"\n{second}\nfiles = []\n{more}", one("{ from = \"p\" }"));
    let auto = "[[autostart]]\nprogram = \"{drawer}/p\"\ncomponent = \"auto\"\n";
    let out = make(&d, &with(auto, "selected = false")).unwrap();
    assert!(out.windows(17).any(|w| w == b"\x16\0\x01\0\x01p\0\0\x0a{drawer}"), "the action");
    error(&d, &with(auto, "required = true"), "can leave out");
    error(&d, &with(&auto.replace("\"auto\"", "\"other\""), ""), "has no files");
    error(&d, &with(&auto.repeat(2), ""), "twice");
    error(&d, &with(&auto.replace("/p", "/q"), ""), "isn't a file");
    let notes = |icon: &str| {
        std::fs::write(d.join("alpaca.toml"), format!("[package]\nid = \"org.x\"\nname = \"X\"\nversion = \"1.1\"\ndrawer = \"X\"\n{}{icon}", with(auto, ""))).unwrap();
        format!("{:?}", alpaca::check(&d.join("alpaca.toml"), None).unwrap())
    };
    assert!(notes("").contains("DONOTWAIT"));
    assert!(!notes("[[icon]]\nfor = \"{drawer}/p\"\npicture = \"i.png\"\ntooltypes = [\"donotwait\"]\n").contains("DONOTWAIT"));
}

/// Without anything outside the drawer there is no uninstaller, and the installer says so.
#[test]
fn only_in_the_drawer() {
    let read = |package: &str, files: &str, more: &str| settings::parse(&format!("[package]\nid = \"org.x\"\nname = \"X\"\nversion = \"1.1\"\ndrawer = \"X\"\n{package}\n[[component]]\nid = \"a\"\nname = \"A\"\nfiles = [{files}]\n{more}")).unwrap();
    let is = |package: &str, files: &str, more: &str| { let s = read(package, files, more); assert!(!(s.by_alpaca() && s.by_user())); (s.only_drawer(), s.by_alpaca()) };
    let p = "{ from = \"p\", to = \"{drawer}/bin\" }";
    for more in ["", "[[settings]]\npath = \"{drawer}/save\"", "[[write]]\nfile = \"{drawer}/x\"\ntext = \"\"", "[[icon]]\nfor = \"{drawer}\"\npicture = \"p\"", "[[drawer]]\npath = \"{drawer}/x\""] { assert_eq!(is("", p, more), (true, false), "{more}") }
    for more in ["[[settings]]\npath = \"ENVARC:X\"", "[[write]]\nfile = \"ENVARC:X\"\ntext = \"\"", "[[startup]]\nline = \"x\"", "[[variable]]\nname = \"X\"\nvalue = \"\"", "[[assign]]\nname = \"X\"\npath = \"{drawer}\"",
        "[[menu]]\nname = \"X\"\nprogram = \"{drawer}/p\"", "[[dock]]\nname = \"X\"\nprogram = \"{drawer}/p\"", "[[url]]\nname = \"X\"\nprogram = \"{drawer}/p\"", "[[run]]\ncommand = \"x\"", "[scripts]\nfile = \"x.lua\"", "[[leftover]]\npath = \"ENVARC:X\"",
        "[part_of]\nid = \"org.y\"\nname = \"Y\"\nfile = \"y\"", "[[component]]\nid = \"b\"\nname = \"B\"\nselected = false\nfiles = [{ from = \"x\", to = \"LIBS:\" }]", "[[component]]\nid = \"b\"\nname = \"B\"\ndrawer = \"SDK:x\"\nfiles = [{ from = \"x\" }]"] { assert_eq!(is("", p, more), (false, true), "{more}") }
    assert_eq!((is("uninstall = false", p, ""), is("uninstall = \"user\"", p, ""), is("uninstall = \"user\"", "{ from = \"p\", to = \"C:\" }", "")), ((false, false), (true, false), (false, false)));
}

/// AmiUpdate runs AutoInstall in the archive. If the user has to agree to something, there is none.
#[test]
fn an_archive_for_amiupdate() {
    let d = folder("amiupdate", &[("p", b"x"), ("AutoInstall", b"mine")]);
    let has = |out: &[u8], t: &[u8]| out.windows(t.len()).any(|w| w == t);
    let build = |body: &str| {
        std::fs::write(d.join("alpaca.toml"), format!("{HEAD}{body}")).unwrap();
        alpaca::write(&d.join("alpaca.toml"), alpaca::RUNTIME, None).map(|(sum, l)| (std::fs::read(&l[0].0).unwrap(), sum.note))
    };
    let out = "[output]\nmake = [\"lha\"]\namiupdate = true\n";
    let plain = one("{ from = \"p\" }");
    let (lha, note) = build(&format!("{out}{plain}")).unwrap();
    assert!(has(&lha, b"AutoInstall") && note.is_none());
    let t = std::fs::read_to_string(d.join("alpaca.toml")).unwrap();
    let s = settings::parse(&t).unwrap();
    let auto = String::from_utf8(alpaca::auto_install(&s, "Install_Test").unwrap().unwrap()).unwrap();
    assert!(auto.starts_with(".KEY platform\n.BRA {\n.KET }\n") && auto.ends_with("\nFailAt 10\n\"Install_Test\" UPDATE QUIET\n") && !auto.contains("AGREE"), "{auto}");
    assert!(!has(&build(&format!("[output]\nmake = [\"lha\"]\n{plain}")).unwrap().0, b"AutoInstall"));
    for (body, why) in [(one("{ from = \"p\", to = \"LIBS:\" }"), "files in"), (format!("{plain}[[assign]]\nname = \"X\"\n"), "assigns"), (format!("{plain}[[startup]]\nline = \"x\"\nfile = \"Network-Startup\"\n"), "lines in S:Network-Startup"), (format!("{plain}[[write]]\nfile = \"S:x\"\ntext = \"\"\n"), "files in")] {
        let (lha, note) = build(&format!("{out}{body}")).unwrap();
        assert!(!has(&lha, b"AutoInstall") && note.as_ref().is_some_and(|n| n.contains(why)), "{body}\n{note:?}");
    }
    assert!(build(&format!("[output]\namiupdate = true\n{plain}")).unwrap().1.unwrap().contains("without an .lha"));
    assert!(build(&format!("{out}beside = [\"AutoInstall\"]\n{plain}")).unwrap_err().contains("Alpaca makes one"));
}

/// Lines for S:Network-Startup and S:Startup-Sequence.
#[test]
fn lines_for_files_that_start_the_amiga() {
    let d = folder("startfiles", &[("p", b"x")]);
    let with = |more: &str| format!("instructions = true\n{}\n[[startup]]\nline = \"Run x\"\n{more}\n", one("{ from = \"p\" }"));
    let has = |out: &[u8], t: &[u8]| out.windows(t.len()).any(|w| w == t);
    let seq = "file = \"Startup-Sequence\"\n";
    for (more, t) in [("", &b"\x02\xff\xff\0\0\0\0\x05Run x"[..]), ("file = \"User-Startup\"", b"\x02\xff\xff\0\0\0\0\x05Run x"), ("file = \"Network-Startup\"", b"n-\0"), ("file = \"Network-Startup\"\nneeded = true", b"n!\0"),
        (&format!("{seq}before = \" LoadWB \""), b"s-bLoadWB\0"), (&format!("{seq}after = \"IPrefs\"\nneeded = true"), b"s!aIPrefs\0")] {
        let out = make(&d, &with(more)).unwrap_or_else(|e| panic!("{more}: {e}"));
        assert!(has(&out, t), "{more}");
    }
    for (more, why) in [(seq.into(), "either before or after"), (format!("{seq}before = \"a\"\nafter = \"b\""), "either before or after"), (format!("{seq}before = \"\""), "beginning of a line"), (format!("{seq}after = \"C:EndCLI >NIL:\""), "nothing runs after"),
        ("before = \"LoadWB\"".into(), "only for file"), ("needed = true".into(), "needed is only for"), ("file = \"Shell-Startup\"".into(), "unknown variant")] { error(&d, &with(&more), why) }
    make(&d, &with(&format!("{seq}before = \"LoadWB\"\nuninstall = \"ask\""))).unwrap();
    let t = alpaca::instructions(&d.join("alpaca.toml")).unwrap();
    assert!(t.contains("in S:Startup-Sequence, before the line LoadWB") && t.contains("Keep a copy") && !t.contains("end of S:User-Startup") && t.contains("Delete these from the files") && t.contains("Restart the Amiga"), "{t}");
    let note = |at: &str| { std::fs::write(d.join("alpaca.toml"), format!("{HEAD}{}", with(&format!("{seq}before = \"{at}\"")))).unwrap(); alpaca::check::report(&alpaca::check(&d.join("alpaca.toml"), None).unwrap()).0 };
    assert!(!note("LoadWB").contains("exactly once") && !note("C:IPrefs").contains("exactly once") && note("Assign").contains("exactly once"));
}

/// What uninstalling does with single things outside the drawer.
#[test]
fn choices_for_uninstalling() {
    let d = folder("choices", &[("p", b"x"), ("l/a.library", b"a"), ("l/b.library", b"b")]);
    let file = |more: &str| format!("{{ from = \"p\" }}, {{ from = \"l/*\", to = \"LIBS:\", {more} }}");
    let with = |head: &str, files: &str, more: &str| format!("{head}\n{}\n{more}", one(files));
    let plain = "{ from = \"p\" }";
    let has = |out: &[u8], t: &[u8]| out.windows(t.len()).any(|w| w == t);
    let out = make(&d, &with("", &file("uninstall = \"ask\", reason = \"Game two needs it\""), "[[variable]]\nname = \"A/b\"\nvalue = \"1\"\nuninstall = \"remove\"\n[[assign]]\nname = \"MY:\"\npath = \"SYS:Prefs\"\nuninstall = \"keep\"\n[[leftover]]\npath = \"ENVARC:Old\"\n")).unwrap();
    for t in [&b"Game two needs it\0\0\x0faLIBS:a.library\0"[..], b"aLIBS:b.library", b"rENVARC:A/b", b"kline Assign >NIL: MY: \"SYS:Prefs\"", b"xENVARC:Old"] { assert!(has(&out, t), "{}", String::from_utf8_lossy(t)) }
    // Without a choice nothing is in the package, and "remove" is what happens to an entry anyway.
    let menu = "[[menu]]\nname = \"P\"\nprogram = \"{drawer}/p\"\n";
    let count = |out: &[u8]| out.windows(3).filter(|w| *w == b"\x17\xff\xff" || *w == b"\x17\0\0").count();
    assert_eq!(count(&make(&d, &with("", plain, menu)).unwrap()), count(&make(&d, &with("", plain, &format!("{menu}uninstall = \"remove\"\n"))).unwrap()));
    error(&d, &with("", plain, &format!("{menu}uninstall = \"ask\"\n")), "needs the program's drawer");
    error(&d, &with("", plain, "[[startup]]\nline = \"Run {drawer}/p\"\nuninstall = \"keep\"\n"), "needs the program's drawer");
    error(&d, &with("", plain, &format!("{menu}reason = \"x\"\n")), "reason needs uninstall");
    error(&d, &with("", "{ from = \"p\", uninstall = \"ask\" }", ""), "outside the program's own drawer");
    error(&d, &with("", plain, "[[write]]\nfile = \"{drawer}/x\"\ntext = \"\"\nuninstall = \"keep\"\n"), "outside the program's own drawer");
    error(&d, &with("uninstall = false", &file("uninstall = \"ask\""), ""), "can't be uninstalled");
    make(&d, &with("uninstall = \"user\"", &file("uninstall = \"ask\""), "")).unwrap();
    error(&d, &with("", &file(&format!("uninstall = \"ask\", reason = \"{}\"", "x".repeat(201))), ""), "200 characters");
    error(&d, &with("", plain, "[[variable]]\nname = \"A/b\"\nvalue = \"1\"\nuninstall = \"ask\"\n[[settings]]\npath = \"ENVARC:A\"\n"), "ask about it once");
    let left = |p: &str| format!("[[leftover]]\npath = \"{p}\"\n");
    for (p, why) in [("ENVARC:Sys", "belongs to AmigaOS"), ("SYS:Libs", "belongs to AmigaOS"), ("{drawer}/x", "[[settings]]"), ("Work:x", "has to start with"), ("LIBS:a.library", "already"), ("S:User-Startup", "starts with it")] { error(&d, &with("", &file("uninstall = \"ask\""), &left(p)), why) }
    error(&d, &with("", plain, &(left("ENVARC:Old") + &left("ENVARC:old/x"))), "twice");
    // The text for installing by hand says the same.
    std::fs::write(d.join("alpaca.toml"), format!("[package]\nid = \"org.x\"\nname = \"X\"\nversion = \"1.1\"\ndrawer = \"X\"\n{}", with("", &file("uninstall = \"ask\", reason = \"Game two needs it\""), &left("ENVARC:Old")))).unwrap();
    let t = alpaca::instructions(&d.join("alpaca.toml")).unwrap();
    assert!(t.contains("Think about these") && t.contains("Game two needs it") && t.contains("older version may have made these") && t.contains("ENVARC:Old"), "{t}");
}
