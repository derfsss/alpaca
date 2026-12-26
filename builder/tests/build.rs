use alpaca::{files, pages, settings};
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
fn same_input_gives_the_same_file() {
    let d = folder("same", &[("b/x", b"hello"), ("b/sub/y.txt", &[7; 5000])]);
    let body = one("{ from = \"b/**\" }");
    assert!(make(&d, &body).unwrap() == make(&d, &body).unwrap());
}

/// Reads the package again without the writer's code.
#[test]
fn everything_is_where_the_format_says() {
    let noise: Vec<u8> = (0u32..(5 << 18)).flat_map(|i| Sha256::digest(i.to_be_bytes())[..4].to_vec()).collect();
    let d = folder("format", &[("b/x", b"\x7fELFprogram"), ("b/noise", &noise), ("b/empty", b"")]);
    let out = make(&d, &one("{ from = \"b/*\" }")).unwrap();
    assert!(out.starts_with(alpaca::RUNTIME));
    let n = |at: usize, len: usize| out[at..at + len].iter().fold(0u64, |v, b| v << 8 | *b as u64) as usize;
    let t = out.len() - 72;
    assert_eq!((&out[t..t + 8], &out[t + 64..]), (&b"ALPACA01"[..], &b"ALPACEND"[..]));
    let (start, at, len) = (n(t + 8, 8), n(t + 16, 8), n(t + 24, 8));
    assert_eq!((start, at + len), (alpaca::RUNTIME.len(), t));
    assert_eq!(out[t + 32..t + 64], Sha256::digest(&out[at..t])[..]);
    let mut p = at + 40;
    for _ in 0..4 { p += n(p, 2) + 3 }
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
    assert_eq!(out[p], 3); // the only component is required, and chosen
    assert_eq!((n(p + 1, 4), n(p + 5, 4), n(p + 9, 4)), (0, 0, 0)); // no texts or pictures, no banner, no pages
    p += 13;
    assert_eq!(n(p, 4), 3);
    assert_eq!(all.len(), noise.len() + 11);
    assert!(all.starts_with(b"\x7fELFprogram"));
}

#[test]
fn page_texts() {
    let mut asked = Vec::new();
    let mut md = |t: &str| {
        let r = pages::markdown(t, &mut |f| { asked.push(f.to_string()); Ok(7) });
        r.map(|b| b.iter().map(|b| *b as char).collect::<String>())
    };
    let link = "a [link](https://x.org/a) b";
    assert_eq!(md("# Title\nline *one*\nline **two**\n\n- item\n  goes on\n- next\n").unwrap(),
        "hTitle\npline \x02one\x02 line \x01two\x01\nlitem goes on\nlnext\n");
    assert_eq!(md(link).unwrap(), "pa \x03https://x.org/a\x04link\x05 b\n");
    assert_eq!(md("## Part ##\n![x](a.png)\n2 * 3 \\*no\\*").unwrap(), "HPart\ni7\np2 * 3 *no*\n");
    assert_eq!(md("\u{201c}caf\u{e9}\u{201d} \u{2013} **open").unwrap(), "p\"caf\u{e9}\" - **open\n");
    assert!(md("[x](file:RAM:)").unwrap_err().contains("https://"));
    assert!(md("\u{4e2d}").is_err());
    assert_eq!(asked, ["a.png"]);
    assert_eq!(pages::plain("  one\n\ntwo\n\n").unwrap(), b"v  one\nb\nvtwo\n");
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
    error(&d, &one("{ from = \"b/*\", to = \"LIBS:\" }"), "inside {drawer}");
    error(&d, &one("{ from = \"b/*\", to = \"{drawer}/a:b\" }"), "valid file or drawer name");
    error(&d, &one("{ from = \"b/*\", protect = \"rwx\" }"), "hsparwed");
    let files = one("{ from = \"b/*\" }");
    error(&d, &format!("[[page]]\ntype = \"text\"\nfile = \"none.md\"\n{files}"), "none.md");
    error(&d, &format!("[[page]]\ntype = \"other\"\nfile = \"b/x\"\n{files}"), "unknown variant");
    error(&d, &format!("[look]\nbanner = \"b/x\"\n{files}"), "picture");
    error(&d, &files.replace("\"a\"", "\"all\""), "component id");
    for id in ["alpaca-old-1".into(), "a".repeat(101)] {
        let t = format!("{HEAD}{}", one("{ from = \"b/*\" }")).replace("org.test.a", &id);
        assert!(settings::parse(&t).unwrap_err().contains("longer than 100"), "{id}");
    }
    for v in ["1", "0.1", "1.0", "1.01", "1.1.1", "v1.1"] {
        let t = format!("{HEAD}{}", one("{ from = \"b/*\" }")).replace("\"1.1\"", &format!("\"{v}\""));
        assert!(settings::parse(&t).unwrap_err().contains("major.minor"), "{v}");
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
