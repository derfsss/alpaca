//! alpaca check: which files does the package still need, and what else looks wrong?
use crate::files::Entry;
use crate::os::Show;
use crate::settings::{PageKind, Settings};
use std::collections::{BTreeMap, BTreeSet};

/// Names that are on both AmigaOS 4.1 Final Edition CDs we compared (AmigaOne and X5000), in small letters.
const SYSTEM: &str = include_str!("system.txt");

#[derive(Debug, PartialEq)]
pub enum Finding {
    /// A file, what needs it, and whether that is certain. Names in a program's text are only a hint.
    Missing { name: String, by: Vec<String>, certain: bool },
    Note(String),
    /// What a test run opened that isn't in the package, and what it looked for in vain.
    Opened(String),
    Sought(String),
}

/// The output of AlpacaTrace: what was opened, whether that worked, the name the program gave, the full name, and which
/// other program did it. That is empty for the traced one and what it started, and those come first.
pub struct Trace { started: String, system: String, lost: u32, lines: Vec<(String, bool, String, String, String)> }

pub fn read_trace(b: &[u8]) -> Result<Trace, String> {
    let text: String = b.iter().map(|c| *c as char).collect();
    let mut lines = text.lines();
    if lines.next() != Some("ALPACA-TRACE 1") { return Err("this isn't a file that AlpacaTrace has written".into()) }
    if !text.ends_with("\nend\n") { return Err("this file isn't complete".into()) }
    let mut head = |name: &str| lines.next().and_then(|l| l.strip_prefix(name)?.strip_prefix('\t')).map(str::to_string).ok_or(format!("its line \"{name}\" is missing"));
    let (started, system, lost) = (head("started")?, head("system")?, head("lost")?.parse().unwrap_or(1));
    let lines = lines.filter_map(|l| { let mut p = l.split('\t').map(str::to_string); Some((p.next()?, p.next()? == "ok", p.next()?, p.next()?, p.next()?)) }).collect::<Vec<_>>();
    let mut lines = lines;
    lines.sort_by_key(|l| !l.4.is_empty());
    Ok(Trace { started, system, lost, lines })
}

fn last(name: &str) -> &str { name.rsplit(['/', ':']).next().unwrap() }
fn is_module(name: &str) -> bool { ENDS.iter().any(|e| name.ends_with(e)) || name.ends_with(".so") || name.contains(".so.") }

/// Compares a test run with the package. have: names of modules that are there anyway, in small letters.
fn compare(t: &Trace, s: &Settings, files: &[Entry], have: &BTreeSet<String>) -> Result<Vec<Finding>, String> {
    let mut ours: BTreeSet<String> = files.iter().map(|f| f.name.iter().map(|b| *b as char).collect::<String>().to_lowercase()).collect();
    let started = t.started.to_lowercase();
    let end = |n: &&String| started.strip_suffix(n.as_str()).is_some_and(|r| r.ends_with(['/', ':']));
    let Some(program) = ours.iter().filter(|n| !n.contains(':')).filter(end).max_by_key(|n| n.len()) else {
        return Err(format!("it is about \"{}\", which isn't a file of this package. Install the package and trace its program there", t.started));
    };
    let drawer = started[..started.len() - program.len()].to_string();
    ours.extend(s.write.iter().filter_map(|w| w.file.strip_prefix("{drawer}/")).map(str::to_lowercase));
    let system = t.system.to_lowercase();
    let mut made = BTreeSet::new(); // by the program itself
    let mut found = BTreeSet::new();
    let mut variables = BTreeSet::new();
    for (what, ok, name, full, _) in t.lines.iter().filter(|l| l.4.is_empty()) {
        let name = name.to_lowercase();
        if what == "write" { made.insert(name.clone()); if !full.is_empty() { made.insert(full.to_lowercase()); } }
        else if *ok { found.insert(last(&name).to_string()); }
        if name.starts_with("env:") || name.starts_with("envarc:") { variables.insert(last(&name).to_string()); }
    }
    let (mut opened, mut sought) = (BTreeMap::new(), BTreeMap::new());
    for (what, ok, name, full, who) in &t.lines {
        let by = if who.is_empty() { String::new() } else { format!("   by {who}, which your program didn't start itself") };
        let (small, whole) = (name.to_lowercase(), full.to_lowercase());
        let base = last(&small);
        if what == "write" || base.is_empty() || base.ends_with(".info") || made.contains(&small) || made.contains(&whole) { continue }
        let module = is_module(base) || ["library", "device", "class", "object"].contains(&what.as_str());
        if *ok && module {
            if !have.contains(base) { opened.entry(base.to_string()).or_insert(last(name).to_string() + &by); }
        } else if *ok {
            let known = |rest: &str| rest.is_empty() || ours.contains(rest) || ours.range(format!("{rest}/")..).next().is_some_and(|n| n.starts_with(&format!("{rest}/")));
            let fine = match whole.strip_prefix(&drawer) {
                Some(rest) => known(rest),
                None => drawer.starts_with(&whole) || whole.starts_with(&system) || !whole.contains(':') || ["ram disk:", "ram:", "env:", "nil:", "con:", "console:"].iter().any(|v| whole.starts_with(v)),
            };
            if !fine { opened.entry(whole).or_insert(full.clone() + &by); }
        } else {
            // What failed in one place and then worked in another isn't missing. Nor are variables and translations.
            let noise = found.contains(base) || variables.contains(base) || base.ends_with(".catalog") || small.contains("catalogs");
            let there = small.strip_prefix("progdir:").is_some_and(|r| ours.contains(r)) || (module && have.contains(base) && !SYSTEM.lines().any(|l| l == base));
            if !noise && !there { sought.entry(if module { base.to_string() } else { small.clone() }).or_insert(if module { last(name) } else if full.is_empty() { name.as_str() } else { full.as_str() }.to_string() + &by); }
        }
    }
    let ignored = |n: &str| s.ignore.iter().any(|i| i.name.to_lowercase() == last(n) || i.name.to_lowercase() == n);
    let mut out: Vec<Finding> = opened.into_iter().filter(|(k, _)| !ignored(k)).map(|(_, n)| Finding::Opened(n)).collect();
    out.extend(sought.into_iter().filter(|(k, _)| !ignored(k)).map(|(_, n)| Finding::Sought(n)));
    if t.lost > 0 { out.push(Finding::Note(format!("the test run did more than AlpacaTrace could write down: {} lines are missing", t.lost))) }
    Ok(out)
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

const ENDS: [&str; 7] = [".library", ".device", ".class", ".gadget", ".datatype", ".image", ".resource"];

/// Names like asl.library that stand alone in the program's text.
pub fn names(b: &[u8]) -> BTreeSet<String> {
    b.split(|c| *c == 0).filter(|s| (8..60).contains(&s.len())).filter_map(|s| {
        let s = std::str::from_utf8(s).ok()?;
        let name = s.rsplit(['/', ':']).next()?;
        let stem = &name[..name.len() - ENDS.iter().find(|e| name.to_ascii_lowercase().ends_with(*e))?.len()];
        (!stem.is_empty() && !stem.contains('.') && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-+".contains(&c))).then(|| name.to_string())
    }).collect()
}

/// A file with SPE instructions that other Amigas would get too.
pub fn for_the_a1222(s: &Settings, f: &Entry) -> Option<String> {
    let around = s.components.get(f.component).map_or(&s.package.only_on, |c| if c.only_on.is_empty() { &s.package.only_on } else { &c.only_on });
    let words = if f.only_on.is_empty() { around } else { &f.only_on };
    if !words.is_empty() && words.iter().all(|w| w == "a1222" || w == "spe") || crate::actions::code(&f.data) != Some('s') { return None }
    Some(format!("{} ({}) has instructions that only the processor of an A1222 has. Give it only_on = \"spe\", or other Amigas crash with it", f.name.iter().map(|b| *b as char).collect::<String>(), f.from.show()))
}

pub fn check(s: &Settings, files: &[Entry], trace: Option<&Trace>) -> Result<Vec<Finding>, String> {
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
        if e.soname.is_none() && crate::actions::version(&f.data, &f.name).is_empty() { notes.push(Finding::Note(format!("{who} has no $VER text, so AmigaOS's Version command can't tell its version"))) }
    }
    for f in files {
        let who = f.name.iter().map(|b| *b as char).collect::<String>();
        notes.extend(for_the_a1222(s, f).map(Finding::Note));
        if !f.only_on.is_empty() && files.iter().find(|x| x.name.eq_ignore_ascii_case(&f.name)).is_some_and(|x| std::ptr::eq(x, f)) && !files.iter().any(|x| x.only_on.is_empty() && x.name.eq_ignore_ascii_case(&f.name)) {
            let all: Vec<String> = files.iter().filter(|x| x.name.eq_ignore_ascii_case(&f.name)).flat_map(|x| x.only_on.clone()).collect();
            notes.push(Finding::Note(format!("{who} is only for {}, and other Amigas are installed without it. If they need it too, add a version without only_on", crate::settings::amigas(&all))));
        }
    }
    for a in &s.autostarts {
        let of = |n: &str| a.program.eq_ignore_ascii_case(n);
        let name = a.program.strip_prefix("{drawer}/").unwrap_or(&a.program).to_string() + ".info";
        let word = b"DONOTWAIT";
        let ready = s.icons.iter().any(|i| of(&i.of) && i.tooltypes.iter().any(|t| t.trim().eq_ignore_ascii_case("DONOTWAIT")))
            || files.iter().any(|f| f.name.eq_ignore_ascii_case(name.as_bytes()) && f.data.windows(word.len()).any(|w| w.eq_ignore_ascii_case(word)));
        if !ready { notes.push(Finding::Note(format!("{} starts with Workbench, and has no icon with the tool type DONOTWAIT. Without it, Workbench waits until the program ends, and the Amiga's start stops with a message", a.program))) }
    }
    for l in s.startup.iter().filter(|l| l.file == crate::settings::StartFile::Sequence) {
        let at = l.before.as_ref().or(l.after.as_ref()).map_or("", |a| a.trim());
        // Those that AmigaOS 4.1 Final Edition Update 3 has once, and not between If and EndIf.
        const ONCE: [&str; 13] = ["setpatch", "failat", "version", "makedir", "loadmondrvs", "adddatatypes", "iprefs", "mount", "path ram:", "conclip", "sys:system/rexxmast", "loadwb", "endcli"];
        let low = at.to_ascii_lowercase();
        let low = low.strip_prefix("c:").unwrap_or(&low);
        if !ONCE.iter().any(|o| low.strip_prefix(o).is_some_and(|r| r.is_empty() || r.starts_with(' '))) { notes.push(Finding::Note(format!("startup line \"{}\": \"{at}\" isn't known as a line that S:Startup-Sequence has exactly once. Where it is missing, there more than once or between If and EndIf, the file isn't changed, and the user is told to add the line", l.line))) }
        let run = l.line.trim_start().to_ascii_lowercase();
        if ["endcli", "endshell", "quit", "if", "endif", "else", "skip", "lab", "failat"].contains(&run.split_whitespace().next().unwrap_or("")) { notes.push(Finding::Note(format!("startup line \"{}\" changes how the rest of S:Startup-Sequence runs", l.line))) }
    }
    if let Some(why) = crate::no_auto_install(s) { notes.push(Finding::Note(why)) }
    if s.output.amiupdate && s.earlier.is_none() { notes.push(Finding::Note("AmiUpdate only updates the program where Alpaca has installed it. With [earlier] it also finds installations that were made without Alpaca".into())) }
    if s.only_drawer() && s.package.uninstall_icon == Some(true) { notes.push(Finding::Note("package.uninstall_icon has no effect: everything is in the program's drawer, so there is no uninstaller. The installer says that the user can delete the drawer".into())) }
    if !s.pages.iter().any(|p| p.kind == PageKind::Licence) { notes.push(Finding::Note("there is no licence page".into())) }
    if s.package.manual.is_none() && !s.package.instructions { notes.push(Finding::Note("there is no text about installing by hand (package.manual), so EXTRACT writes a short one. With package.instructions = true Alpaca writes a complete one, also about removing it".into())) }
    for i in &s.ignore {
        if !found.contains(&i.name.to_ascii_lowercase()) { notes.push(Finding::Note(format!("[[ignore]] {} has no effect, unless a test run opens it", i.name))) }
    }
    if s.licences.is_empty() && files.iter().any(|f| is_module(last(&String::from_utf8_lossy(&f.name).to_lowercase()))) {
        notes.push(Finding::Note("the package has libraries or shared objects. If some are other people's, add their licences with [[licence]]".into()));
    }
    let mut out: Vec<Finding> = missing.into_iter().map(|((hint, name), by)| Finding::Missing { name, by, certain: !hint }).collect();
    if let Some(t) = trace { out.extend(compare(t, s, files, &have)?) }
    out.extend(notes);
    Ok(out)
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
    let mut list = |title: &str, f: fn(&Finding) -> Option<&String>| {
        let names: Vec<_> = all.iter().filter_map(f).map(|n| format!("  {n}\n")).collect();
        if !names.is_empty() { t += &format!("{}{title}{}", if t.is_empty() { "" } else { "\n" }, names.concat()) }
    };
    list("The test run opened these, and they aren't in the package:\n", |f| if let Finding::Opened(n) = f { Some(n) } else { None });
    list("The test run looked for these in vain. It may work without them:\n", |f| if let Finding::Sought(n) = f { Some(n) } else { None });
    let notes: Vec<_> = all.iter().filter_map(|f| if let Finding::Note(n) = f { Some(format!("  {n}\n")) } else { None }).collect();
    if !notes.is_empty() { t += &format!("{}Also:\n{}", if t.is_empty() { "" } else { "\n" }, notes.concat()) }
    if t.is_empty() { t = "Nothing is missing.\n".into() }
    (t, n)
}
