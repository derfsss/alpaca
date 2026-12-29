// When this program was made and from what, for its About window, and what Windows shows of the file: its icon and version.
include!("../builder/version.rs");
use std::time::{SystemTime, UNIX_EPOCH};
fn main() {
    for f in ["build.rs", "src", "fonts", "art", "Cargo.toml", "../builder/src", "../builder/version.rs", "../builder/licences", "../builder/build.rs", "../builder/templates", "../build/runtime", "../Cargo.lock", "../LICENCES-STUDIO.txt", "../LICENCES-AMIGA.txt", "../.git/logs/HEAD"] {
        if std::path::Path::new(f).exists() { println!("cargo:rerun-if-changed={f}") }
    }
    if std::env::var_os("ALPACA_VERSION").is_none() { println!("cargo:rerun-if-changed=../amiga") }
    let s = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (mut year, mut day) = (1970, s / 86400);
    let leap = |y: u64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    while day >= 365 + leap(year) as u64 { day -= 365 + leap(year) as u64; year += 1 }
    let mut month = 0;
    let long = [31, 28 + leap(year) as u64, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while day >= long[month] { day -= long[month]; month += 1 }
    let names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let from = git(&["rev-parse", "--short", "HEAD"]).map_or(String::new(), |h| format!(", {h}{}", if changes() { " with changes" } else { "" }));
    println!("cargo:rustc-env=STUDIO_MADE={} {} {year}, {:02}:{:02} UTC{from}", day + 1, names[month], s / 3600 % 24, s / 60 % 60);
    let v = version();
    println!("cargo:rustc-env=STUDIO_VERSION={v}");
    println!("cargo:rustc-env=STUDIO_DATE={}", date());
    if std::env::var("TARGET").is_ok_and(|t| t.ends_with("windows-msvc")) {
        let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("studio.res");
        std::fs::write(&to, resources(&std::fs::read("art/studio.ico").unwrap(), &v)).unwrap();
        println!("cargo:rustc-link-arg-bins={}", to.display());
    }
}
/// A .res file, which the linker takes as it is, so no resource compiler is needed.
fn resources(ico: &[u8], version: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut add = |kind: u16, id: u16, data: &[u8]| {
        for n in [data.len() as u32, 32] { out.extend(n.to_le_bytes()) }
        for n in [0xffff, kind, 0xffff, id, 0, 0, if kind == 0 { 0 } else { 0x1030 }, if kind == 0 { 0 } else { 0x0809 }, 0, 0, 0, 0] { out.extend(n.to_le_bytes()) }
        out.extend(data);
        while out.len() % 4 != 0 { out.push(0) }
    };
    add(0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for (i, e) in ico[6..].chunks(16).take(u16::from_le_bytes([ico[4], ico[5]]) as usize).enumerate() {
        let at = |k: usize| u32::from_le_bytes(e[k..k + 4].try_into().unwrap()) as usize;
        add(3, i as u16 + 1, &ico[at(12)..at(12) + at(8)]);
        group.extend(&e[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    add(14, 1, &group);
    // The version: blocks with a length, the length of their value, whether it is text, a name, the value, and more blocks
    fn block(name: &str, value: &[u8], text: bool, inside: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0; 6];
        for c in name.encode_utf16().chain([0]) { b.extend(c.to_le_bytes()) }
        let pad = |b: &mut Vec<u8>| while b.len() % 4 != 0 { b.push(0) };
        pad(&mut b);
        b.extend(value);
        for i in inside { pad(&mut b); b.extend(i) }
        let l = [b.len() as u16, (value.len() / if text { 2 } else { 1 }) as u16, text as u16];
        for (i, n) in l.iter().enumerate() { b[i * 2..i * 2 + 2].copy_from_slice(&n.to_le_bytes()) }
        b
    }
    let (major, minor) = version.split_once('.').unwrap();
    let number = major.parse::<u32>().unwrap() << 16 | minor.parse::<u32>().unwrap();
    let fixed: Vec<u8> = [0xfeef04bd, 0x10000, number, 0, number, 0, 0x3f, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|n: &u32| n.to_le_bytes()).collect();
    let texts: Vec<Vec<u8>> = [("CompanyName", "Richard Gibbs"), ("FileDescription", "Alpaca Studio"), ("FileVersion", version), ("InternalName", "AlpacaStudio"), ("LegalCopyright", "Copyright (c) 2026 Richard Gibbs. MIT licence"), ("OriginalFilename", "AlpacaStudio.exe"), ("ProductName", "Alpaca Studio"), ("ProductVersion", version)]
        .iter().map(|(k, v)| block(k, &v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<_>>(), true, &[])).collect();
    add(16, 1, &block("VS_VERSION_INFO", &fixed, false, &[
        block("StringFileInfo", &[], true, &[block("080904b0", &[], true, &texts)]),
        block("VarFileInfo", &[], true, &[block("Translation", &0x04b0_0809u32.to_le_bytes(), false, &[])])]));
    out
}
