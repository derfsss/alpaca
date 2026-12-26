//! alpaca check: which files does the package still need, and what else looks wrong?
use crate::files::Entry;
use crate::settings::{PageKind, Settings};
use std::collections::{BTreeMap, BTreeSet};

/// Names that are on both AmigaOS 4.1 Final Edition CDs we compared (AmigaOne and X5000), in small letters.
const SYSTEM: &str = include_str!("system.txt");

#[derive(Debug, PartialEq)]
pub enum Finding {
    /// A file, what needs it, and whether that is certain. Names in a program's text are only a hint.
    Missing { name: String, by: Vec<String>, certain: bool },
    Note(String),
}

fn n32(b: &[u8], at: usize) -> Option<usize> { Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize) }
fn n16(b: &[u8], at: usize) -> Option<usize> { Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize) }
fn text(b: &[u8], at: usize) -> Option<String> {
    let rest = b.get(at..)?;
    Some(String::from_utf8_lossy(&rest[..rest.iter().position(|c| *c == 0)?]).into_owned())
}

#[derive(Debug, Default)]
pub struct Elf { pub needed: Vec<String>, pub soname: Option<String>, pub debug: bool }

/// The parts we need of a 32-bit big-endian ELF file. None if it isn't one, or is cut off.
pub fn elf(b: &[u8]) -> Option<Elf> {
    if !b.starts_with(b"\x7fELF\x01\x02") { return None }
    let (at, size, count, names) = (n32(b, 32)?, n16(b, 46)?, n16(b, 48)?, n16(b, 50)?);
    let section = |i: usize| -> Option<[usize; 10]> {
        let mut s = [0; 10];
        for (k, v) in s.iter_mut().enumerate() { *v = n32(b, at + i * size + k * 4)? }
        Some(s)
    };
    let mut e = Elf::default();
    let strings = if names < count { section(names)?[4] } else { return Some(e) };
    for i in 0..count {
        let s = section(i)?;
        if text(b, strings + s[0])?.starts_with(".debug_info") { e.debug = true }
        if s[1] != 6 { continue } // SHT_DYNAMIC, whose link is its string table
        let table = section(s[6])?[4];
        for k in 0..s[5] / 8 {
            let (tag, v) = (n32(b, s[4] + k * 8)?, n32(b, s[4] + k * 8 + 4)?);
            match tag {
                0 => break,
                1 => e.needed.push(text(b, table + v)?),
                14 => e.soname = Some(text(b, table + v)?),
                _ => {}
            }
        }
    }
    Some(e)
}

/// Names like asl.library that stand alone in the program's text.
pub fn names(b: &[u8]) -> BTreeSet<String> {
    const ENDS: [&str; 7] = [".library", ".device", ".class", ".gadget", ".datatype", ".image", ".resource"];
    b.split(|c| *c == 0).filter(|s| (8..60).contains(&s.len())).filter_map(|s| {
        let s = std::str::from_utf8(s).ok()?;
        let name = s.rsplit(['/', ':']).next()?;
        let stem = &name[..name.len() - ENDS.iter().find(|e| name.to_ascii_lowercase().ends_with(*e))?.len()];
        (!stem.is_empty() && !stem.contains('.') && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-+".contains(&c))).then(|| name.to_string())
    }).collect()
}

pub fn check(s: &Settings, files: &[Entry]) -> Vec<Finding> {
    let mut have: BTreeSet<String> = SYSTEM.lines().map(String::from).collect();
    have.extend(files.iter().map(|f| String::from_utf8_lossy(&f.name).rsplit(['/', ':']).next().unwrap().to_ascii_lowercase()));
    have.extend(s.requires.iter().filter_map(|r| r.library.as_ref()).map(|l| l.rsplit('/').next().unwrap().to_ascii_lowercase()));
    let ignored: BTreeSet<String> = s.ignore.iter().map(|i| i.name.to_ascii_lowercase()).collect();
    let mut missing: BTreeMap<(bool, String), Vec<String>> = BTreeMap::new();
    let mut notes = Vec::new();
    let mut found = BTreeSet::new();
    for f in files {
        let who = f.name.iter().map(|b| *b as char).collect::<String>();
        let Some(e) = elf(&f.data) else {
            if f.data.starts_with(b"\x7fELF") { notes.push(Finding::Note(format!("{who} isn't a complete program for AmigaOS 4"))) }
            continue;
        };
        let mut look = |name: String, certain: bool| {
            let small = name.to_ascii_lowercase();
            found.insert(small.clone());
            if !have.contains(&small) && !ignored.contains(&small) { missing.entry((!certain, name)).or_default().push(who.clone()) }
        };
        for n in e.needed { look(n, true) }
        for n in names(&f.data) { if Some(&n) != e.soname.as_ref() { look(n, false) } }
        if e.debug { notes.push(Finding::Note(format!("{who} contains debug information. ppc-amigaos-strip makes it smaller"))) }
        if e.soname.is_none() && crate::actions::version(&f.data).is_empty() { notes.push(Finding::Note(format!("{who} has no $VER text, so AmigaOS's Version command can't tell its version"))) }
    }
    if !s.pages.iter().any(|p| p.kind == PageKind::Licence) { notes.push(Finding::Note("there is no licence page".into())) }
    for i in &s.ignore {
        if !found.contains(&i.name.to_ascii_lowercase()) { notes.push(Finding::Note(format!("[[ignore]] {} has no effect: nothing needs it", i.name))) }
    }
    let mut out: Vec<Finding> = missing.into_iter().map(|((hint, name), by)| Finding::Missing { name, by, certain: !hint }).collect();
    out.extend(notes);
    out
}

/// What the developer reads, and how many files are certainly missing.
pub fn report(all: &[Finding]) -> (String, usize) {
    let mut t = String::new();
    let mut section = |title: &str, hint: bool| {
        let list: Vec<_> = all.iter().filter_map(|f| match f { Finding::Missing { name, by, certain } if *certain != hint => Some((name, by)), _ => None }).collect();
        if list.is_empty() { return 0 }
        t += title;
        for (name, by) in &list {
            let more = if by.len() > 3 { format!(" and {} more", by.len() - 3) } else { String::new() };
            t += &format!("  {name:<28} for {}{more}\n", by[..by.len().min(3)].join(", "));
        }
        list.len()
    };
    let n = section("Missing. These programs can't start without them:\n", false);
    let hints = section("Perhaps missing. Their names are in a program's text, but it may work without them:\n", true);
    if n + hints > 0 {
        t += "\nFor each one: add the file to the package, or write in alpaca.toml\n  [[requires]]  library = \"name\"                    the user has to have it\n  [[ignore]]    name = \"name\", reason = \"...\"      it isn't needed\n";
    }
    let notes: Vec<_> = all.iter().filter_map(|f| if let Finding::Note(n) = f { Some(format!("  {n}\n")) } else { None }).collect();
    if !notes.is_empty() { t += &format!("{}Also:\n{}", if t.is_empty() { "" } else { "\n" }, notes.concat()) }
    if t.is_empty() { t = "Nothing is missing.\n".into() }
    (t, n)
}
