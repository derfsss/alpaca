use alpaca::unpack::Package;
use std::path::{Path, PathBuf};

fn folder(name: &str) -> PathBuf { let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
fn all(p: &mut Package, to: &Path) -> Result<usize, String> { p.unpack(to, None, &mut |_, _| true) }

const SETTINGS: &str = r#"
[package]
id = "org.test.a"
name = "Test"
version = "1.1"
drawer = "System"
[[page]]
type = "form"
[[page.field]]
id = "x"
label = "X"
type = "choice"
choices = ["a", "b"]
[[component]]
id = "main"
name = "Main"
required = true
files = [{ from = "p/**" }, { from = "lib/*", to = "LIBS:", protect = "rwep", comment = "a comment" }]
[[component]]
id = "sdk"
name = "SDK"
drawer = "Work:SDK"
files = [{ from = "sdk/*", to = "{component}" }]
[[icon]]
for = "{drawer}"
picture = "i.png"
[[assign]]
name = "TEST"
[scripts]
file = "s.lua"
"#;

fn made(name: &str) -> (PathBuf, Vec<u8>) {
    let d = folder(name);
    for (f, b) in [("p/prog", &b"\x7fELFprogram"[..]), ("p/con/nul.txt", b"device"), ("p/big", &[7; 9 << 20]), ("lib/x.library", b"lib"), ("sdk/h.h", b"int"), ("s.lua", b"-- hello\n"), ("i.png", alpaca::INSTALLER)] {
        std::fs::create_dir_all(d.join(f).parent().unwrap()).or(Ok::<(), ()>(())).unwrap();
        // CON and NUL can't be made on Windows, so they come in by another name below.
        let f = f.replace("con/nul", "cox/nux");
        std::fs::create_dir_all(d.join(&f).parent().unwrap()).unwrap();
        std::fs::write(d.join(f), b).unwrap();
    }
    std::fs::write(d.join("alpaca.toml"), SETTINGS).unwrap();
    let (s, data, _) = alpaca::build(&d.join("alpaca.toml"), alpaca::RUNTIME).unwrap();
    std::fs::write(d.join("Install"), &data).unwrap();
    std::fs::write(d.join("Install.lha"), alpaca::archive(&s, &d, "Install", &data).unwrap()).unwrap();
    (d, data)
}

/// Changes the index in place, as a bad package could, with a correct checksum.
fn with(data: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let n = |i: usize| u64::from_be_bytes(data[data.len() - 72 + i..][..8].try_into().unwrap()) as usize;
    let (start, at, len) = (n(8), n(16), n(24));
    let mut ix = data[at..at + len].to_vec();
    let i = ix.windows(from.len()).position(|w| w == from).unwrap();
    ix.splice(i..i + from.len(), to.iter().copied());
    let mut out = data[..at].to_vec();
    alpaca::format::seal(&mut out, start as u64, &ix);
    out
}

/// Files can lie beside the installer in the .lha, and it is still found there.
#[test]
fn files_beside_the_installer() {
    let (d, data) = made("unpack-beside");
    let with = |l: &str| { std::fs::write(d.join("b.toml"), format!("{SETTINGS}\n[output]\nmake = [\"lha\"]\nbeside = [{l}]\n")).unwrap(); alpaca::write(&d.join("b.toml"), alpaca::RUNTIME, Some(&d.join("b.lha"))) };
    std::fs::write(d.join("Read me"), b"first").unwrap();
    with("\"Read me\", \"lib/x.library\"").unwrap();
    let a = std::fs::read(d.join("b.lha")).unwrap();
    for t in [&b"Read me"[..], b"first", b"x.library"] { assert!(a.windows(t.len()).any(|w| w == t)) }
    assert!(!a.windows(4).any(|w| w == b"lib/"));
    let mut p = Package::open(&d.join("b.lha")).unwrap();
    all(&mut p, &d.join("beside")).unwrap();
    assert!(std::fs::read(d.join("beside/Program/prog")).unwrap() == std::fs::read(d.join("p/prog")).unwrap() && !data.is_empty());
    assert!(with("\"none\"").unwrap_err().contains("output.beside: "));
    assert!(with("\"lib/x.library\", \"X.library\"").unwrap_err().contains("already has a file"));
}

#[test]
fn everything_comes_out_as_it_went_in() {
    let (d, _) = made("unpack-all");
    for (file, to) in [("Install", "out"), ("Install.lha", "out2")] {
        let mut p = Package::open(&d.join(file)).unwrap();
        let o = d.join(to);
        all(&mut p, &o).unwrap();
        for (a, b) in [("p/prog", "Program/prog"), ("p/big", "Program/big"), ("p/cox/nux.txt", "Program/cox/nux.txt"), ("lib/x.library", "System/LIBS/x.library"), ("sdk/h.h", "Components/sdk/h.h"), ("s.lua", "Script.lua")] {
            assert!(std::fs::read(d.join(a)).unwrap() == std::fs::read(o.join(b)).unwrap(), "{b}");
        }
        let time = |p: PathBuf| p.metadata().unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(time(d.join("p/prog")), time(o.join("Program/prog")));
        assert!(o.join("Program.info").exists() && !o.join("Program/Uninstall").exists());
        let t = std::fs::read_to_string(o.join("Manual installation.txt")).unwrap();
        assert!(t.contains("Program + .info  ->  any place") && t.contains("System/LIBS  ->  LIBS:") && t.contains("TEST: {drawer}"), "{t}");
        let t = std::fs::read_to_string(o.join("File details.txt")).unwrap();
        assert!(t.contains("--p-rwe-  System/LIBS/x.library   comment: a comment\n") && t.contains("----rwed  Program/prog\n"), "{t}");
        assert!(all(&mut p, &o).unwrap_err().contains("empty folder"));
        let i = p.files.iter().position(|f| f.name == "p/prog" || f.name == "prog").unwrap();
        p.unpack(&d, Some(&[i]), &mut |_, _| true).unwrap();
        assert!(p.unpack(&d, Some(&[i]), &mut |_, _| true).unwrap_err().contains("never replaces"));
        std::fs::remove_file(d.join("prog")).unwrap();
    }
    // Stopping leaves nothing.
    let mut p = Package::open(&d.join("Install")).unwrap();
    assert!(p.unpack(&d.join("new/deep"), None, &mut |n, _| n < 5 << 20).is_err());
    assert!(!d.join("new").exists());
}

#[test]
fn bad_files_can_not_do_harm() {
    let (d, data) = made("unpack-bad");
    let try_it = |b: &[u8]| { std::fs::write(d.join("bad"), b).unwrap(); let o = d.join("bad-out"); let _ = std::fs::remove_dir_all(&o); Package::open(&d.join("bad")).and_then(|mut p| all(&mut p, &o)).map(|_| ()) };
    try_it(&data).unwrap();
    // Names that lead out of the folder, or are devices of Windows.
    try_it(&with(&data, b"cox/nux.txt", b"../../x.txt")).unwrap();
    assert!(d.join("bad-out/Program/._/._/x.txt").exists() && !d.join("x.txt").exists());
    try_it(&with(&data, b"cox/nux.txt", b"con/nul.txt")).unwrap();
    assert!(d.join("bad-out/Program/_con/_nul.txt").exists());
    try_it(&with(&data, b"cox/nux.txt", b"C\\/\x01a*?.txt")).unwrap();
    try_it(&with(&data, b"cox/nux.txt", b"/////nux.tx")).unwrap_err();
    // Any damage is found, and nothing is left.
    let mut n = 0;
    for at in (0..72).map(|i| data.len() - 1 - i).chain((0..400).map(|i| data.len() - 80 - i * 7)).chain([alpaca::RUNTIME.len() + 5]) {
        let mut b = data.clone();
        if at >= b.len() { continue }
        b[at] ^= 0x41;
        if try_it(&b).is_err() { n += 1; assert!(!d.join("bad-out").exists()) }
        else { panic!("damage at {at} of {} wasn't found", data.len()) }
    }
    assert!(n > 400);
    for cut in [0, 10, 71, 72, 1000, data.len() / 2, data.len() - 1] { try_it(&data[..cut]).unwrap_err(); }
    // A wrong index with a right checksum gives an error, never a panic or endless memory.
    let at = |i: usize| u64::from_be_bytes(data[data.len() - 72 + i..][..8].try_into().unwrap()) as usize;
    for i in 0..at(24) {
        let mut ix = data[at(16)..at(16) + at(24)].to_vec();
        ix[i] = ix[i].wrapping_add(200);
        let mut b = data[..at(16)].to_vec();
        alpaca::format::seal(&mut b, at(8) as u64, &ix);
        std::fs::write(d.join("bad"), &b).unwrap();
        let _ = Package::open(&d.join("bad"));
    }
}

/// The finished installers on this PC, which older versions made. Reads them only.
#[test]
fn the_users_installers_can_be_read() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Installers");
    let mut n = 0;
    for e in walkdir::WalkDir::new(root).max_depth(7).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file() && e.path().components().any(|c| c.as_os_str() == "finished")) {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.starts_with("Install_") && !name.ends_with("-Install.lha") { continue }
        let mut p = Package::open(e.path()).unwrap_or_else(|x| panic!("{x}"));
        let small = (0..p.files.len()).min_by_key(|i| p.files[*i].size).unwrap();
        p.contents(small).unwrap();
        println!("{name}: {} {}, {} files", p.name, p.version, p.files.len());
        n += 1;
    }
    println!("{n} installers");
}
