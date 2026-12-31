//! What an installer changes outside its drawer. Everything is checked here, so the runtime can stay simple.
use crate::os::At;
use crate::files::amiga_text;
use crate::settings::{Choice, Download, Requires, Restart, Settings, StartFile, Startup};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Assign = 1,
    Startup = 2,
    Variable = 3,
    Run = 4,
    Library = 5,
    Memory = 6,
    File = 7,
    Settings = 8,
    Restart = 9,
    Drawer = 10,
    Later = 11,
    Menu = 12,
    Dock = 13,
    Names = 14,
    Fetch = 15,
    Optional = 16,
    Url = 17,
    Earlier = 18,
    OldFile = 19,
    OldStartup = 20,
    Manual = 21,
    Autostart = 22,
    /// What uninstalling does with one thing outside the drawer.
    Choice = 23,
    /// A line for S:Network-Startup or S:Startup-Sequence.
    Line = 24,
    /// The Amigas that a file, component, action or the whole package is for.
    OnlyOn = 25,
    /// The kind of instructions in a file for a system place.
    Code = 26,
}

#[derive(Debug)]
pub struct Action {
    pub kind: Kind,
    /// The number of its component, or 0xffff if it is always done.
    pub component: u16,
    pub a: Vec<u8>,
    pub b: Vec<u8>,
}

/// f: a file, c: a component, a: an action, p: the package.
pub fn only_on(what: char, n: usize, words: &[String]) -> Action { Action { kind: Kind::OnlyOn, component: 0xffff, a: format!("{what}{n}").into(), b: words.join(" ").into() } }

/// 's' for a program or library with the SPE instructions of the A1222, 'f' for one with the usual ones for numbers with a fraction.
/// Three builds of clib4 for the A1222 have more than 5000 of these, and two others none. Only instructions are counted
/// that AltiVec doesn't have, which shares their beginning. A program with a few SPE routines that it only uses on an A1222 isn't meant. fit.c does the same.
pub fn code(d: &[u8]) -> Option<char> {
    let n = |i: usize, bytes: usize| Some(d.get(i..i + bytes)?.iter().fold(0usize, |n, b| n << 8 | *b as usize));
    if !d.starts_with(b"\x7fELF\x01\x02") || n(42, 2)? != 32 { return None }
    let (mut spe, mut usual) = (0, 0);
    for i in 0..n(44, 2)?.min(64) {
        let at = n(28, 4)? + i * 32;
        if n(at, 4)? != 1 || n(at + 24, 4)? & 1 == 0 { continue }   // loaded, and can be executed
        let from = n(at + 4, 4)?;
        for w in d.get(from..from + (n(at + 16, 4)? & !3))?.chunks_exact(4) {
            let w = u32::from_be_bytes(w.try_into().unwrap());
            match (w >> 26, w & 0x7ff) {
                (4, x) => spe += (x == 0x301 || x & !9 == 0x2c0) as u32,
                (48..=55 | 59 | 63, _) => usual += 1,
                _ => (),
            }
        }
    }
    if spe >= 8 && spe > usual / 4 { Some('s') } else { (usual > 0).then_some('f') }
}

/// Places outside the drawer where files may go. Other programs can use what is there.
pub const PLACES: [&str; 17] = ["C:", "CLASSES:", "DEVS:", "ENVARC:", "FONTS:", "HELP:", "KEYMAPS:", "L:", "LIBS:", "LOCALE:", "MUI:", "PRINTERS:", "REXX:", "S:", "SDK:", "SOBJS:", "SYS:"];

/// {drawer} and the names of form fields are filled in on the Amiga.
pub fn template(s: &str, fields: &[&str]) -> Result<Vec<u8>, String> {
    let mut rest = s;
    while let Some((_, r)) = rest.split_once('{') {
        let Some((name, r)) = r.split_once('}') else { return Err(format!("\"{s}\": a }} is missing")) };
        if name != "drawer" && !fields.contains(&name) {
            return Err(format!("\"{s}\": there is no {{{name}}}. Use {{drawer}} or the id of a form field"));
        }
        rest = r;
    }
    Ok(s.replace("\r\n", "\n").split('\n').map(amiga_text).collect::<Result<Vec<_>, _>>()?.join(&b'\n'))
}

fn start_key(f: StartFile) -> &'static [u8] { match f { StartFile::User => b"line ", StartFile::Network => b"nets ", StartFile::Sequence => b"seqs " } }
/// Where a startup line goes, as docs/FORMAT.md has it.
fn start_place(x: &Startup) -> Result<(Kind, Vec<u8>), String> {
    let wrong = |e: &str| Err(format!("startup line \"{}\": {e}", x.line));
    if x.line.starts_with(';') && x.file != StartFile::User { return wrong("a comment does nothing there") }
    if x.file != StartFile::Sequence && (x.before.is_some() || x.after.is_some()) { return wrong("before and after are only for file = \"Startup-Sequence\"") }
    let need = if x.needed { "!" } else { "-" };
    match x.file {
        StartFile::User if x.needed => wrong("needed is only for Network-Startup and Startup-Sequence. S:User-Startup is part of the question about S:, and without a yes nothing is installed"),
        StartFile::User => Ok((Kind::Startup, Vec::new())),
        StartFile::Network => Ok((Kind::Line, format!("n{need}").into_bytes())),
        StartFile::Sequence => {
            let (side, at) = match (&x.before, &x.after) { (Some(b), None) => ('b', b), (None, Some(a)) => ('a', a), _ => return wrong("Startup-Sequence needs either before or after, with the line that it goes before or after, such as before = \"LoadWB\". At the end it would never run") };
            let at = at.trim();
            if at.is_empty() || at.len() > 200 || at.contains('\n') || at.starts_with(';') { return wrong("before and after need the beginning of a line, such as \"LoadWB\"") }
            let word = at.split_whitespace().next().unwrap().to_ascii_lowercase();
            if side == 'a' && ["endcli", "endshell", "quit"].contains(&word.trim_start_matches("c:")) { return wrong(&format!("nothing runs after {at}")) }
            Ok((Kind::Line, [format!("s{need}{side}").as_bytes(), &amiga_text(at)?].concat()))
        }
    }
}

fn name(what: &str, s: &str) -> Result<Vec<u8>, String> {
    if s.is_empty() || s.len() > 60 || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)) || s.starts_with('/') || s.contains("//") || s.ends_with('/') {
        return Err(format!("{what} \"{s}\": use only letters, digits, dots, hyphens and underscores"));
    }
    amiga_text(s)
}

/// "{drawer}/a/b" as "a/b", or a name in a system place.
pub fn inside(file: &str, what: &str) -> Result<String, String> {
    let to = file.strip_prefix("{drawer}/").map(String::from).or_else(|| {
        let place = PLACES.iter().find(|p| file.len() > p.len() && file.is_char_boundary(p.len()) && file[..p.len()].eq_ignore_ascii_case(p))?;
        Some(format!("{place}{}", &file[place.len()..]))
    }).ok_or_else(|| format!("{what} \"{file}\": it has to start with {{drawer}}/ or one of {}", PLACES.join(" ")))?;
    for part in to.split_once(':').map_or(to.as_str(), |t| t.1).split('/') { crate::files::check_part(part)?; }
    Ok(to)
}

/// An entry goes into a file of another program, so nothing in it may have a meaning there.
fn entry(what: &str, texts: &[&str]) -> Result<(), String> {
    for t in texts {
        if t.len() > 60 || t.contains([',', '<', '>', '&', '{', '}']) || t.chars().any(char::is_control) { return Err(format!("{what} \"{t}\": use up to 60 letters, without , < > & {{ and }}")) }
    }
    if texts[0].trim().is_empty() { return Err(format!("a {what} needs a name")) }
    Ok(())
}

/// Lines with the address, the checksum, the size, the name in the archive or nothing, and where the file goes.
fn download(d: &Download, r: &Requires) -> Result<Vec<u8>, String> {
    let wrong = |e: &str| format!("download \"{}\": {e}", d.from);
    let host = d.from.strip_prefix("https://").or_else(|| d.from.strip_prefix("http://")).ok_or_else(|| wrong("it has to start with https:// or http://"))?;
    if host.split(['/', '?', '#']).next().unwrap().is_empty() || d.from.len() > 500 || !d.from.bytes().all(|c| c.is_ascii_graphic() && !b"\"*'`$;<>|\\".contains(&c)) {
        return Err(wrong("this address can't be used. Write a space as %20"));
    }
    if d.sha256.len() != 64 || !d.sha256.bytes().all(|c| c.is_ascii_hexdigit()) { return Err(wrong("sha256 needs 64 hexadecimal digits. \"alpaca sum <file>\" shows them")) }
    if d.size == 0 || d.size > 1 << 30 { return Err(wrong("size has to be the size of the download in bytes")) }
    let inner = d.file.as_deref().unwrap_or("");
    if inner.len() > 250 || inner.contains(|c: char| c.is_control() || c == ':') || inner.starts_with('/') { return Err(wrong("file has to be a name in the archive, for example Libs/x.library")) }
    let to = match (&d.to, &r.library, &r.file) {
        (Some(t), _, _) => t.clone(),
        (None, Some(l), _) => format!("LIBS:{l}"),
        (None, None, f) => f.clone().unwrap_or_default(),
    };
    let to = inside(&to, "download to")?;
    if !to.contains(':') { return Err(wrong("to has to be a system place, for example LIBS:x.library")) }
    let last = |n: &str| n.rsplit(['/', ':']).next().unwrap().to_ascii_lowercase();
    if last(&to) != last(r.library.as_ref().or(r.file.as_ref()).unwrap()) { return Err(wrong("to has another name than the file that is needed")) }
    Ok([&amiga_text(&d.from)?[..], d.sha256.to_ascii_lowercase().as_bytes(), d.size.to_string().as_bytes(), &amiga_text(inner)?, &amiga_text(&to)?].join(&b'\n'))
}

pub fn collect(s: &Settings) -> Result<Vec<Action>, String> {
    let fields: Vec<&str> = s.pages.iter().flat_map(|p| p.fields.iter().map(|f| f.id.as_str())).collect();
    let part = |c: &Option<String>| match c {
        None => Ok(0xffff),
        Some(id) => s.components.iter().position(|c| c.id == *id).map(|i| i as u16).ok_or(format!("there is no component \"{id}\"")),
    };
    let mut out: Vec<Action> = Vec::new();
    let mut only: Vec<(usize, usize, &Vec<String>)> = Vec::new();   // from, to, and the Amigas
    for (i, r) in s.requires.iter().enumerate() {
        // The runtime compares by name, so two with the same one need different Amigas.
        let same = |x: &Requires| x.library == r.library && x.file == r.file && x.memory.is_some() == r.memory.is_some();
        if let Some(x) = s.requires[..i].iter().find(|x| same(x) && !(x.only_on.is_empty() && r.only_on.is_empty()) && (x.only_on.is_empty() || r.only_on.is_empty() || x.only_on.iter().any(|w| r.only_on.contains(w)))) {
            return Err(format!("[[requires]] has \"{}\" twice for the same Amiga. With only_on, each needs its own", x.library.as_ref().or(x.file.as_ref()).map_or("memory", |n| n)))
        }
        let from = out.len();
        only.push((from, usize::MAX, &r.only_on));
        if r.later {
            let what = match (&r.library, &r.file, r.memory) {
                (Some(l), None, None) => name("library", l)?,
                (None, Some(f), None) => {
                    if !f.split_once(':').is_some_and(|(d, n)| !d.is_empty() && !n.is_empty()) || f.len() > 200 { return Err(format!("requires \"{f}\": it has to be a complete name, for example FONTS:x.font")) }
                    amiga_text(f)?
                }
                _ => return Err("[[requires]] with later needs either library or file".into()),
            };
            let v = r.version.as_deref().unwrap_or("0.0");
            if v.split('.').count() != 2 || !v.split('.').all(|p| !p.is_empty() && p.len() < 6 && p.bytes().all(|c| c.is_ascii_digit())) { return Err(format!("requires: version \"{v}\" has to be like 53.12")) }
            let mut b = v.as_bytes().to_vec();
            if let Some(n) = &r.note { b.push(b' '); b.extend(crate::pages::inline(n)?) }
            if let Some(d) = crate::pages::documents(&b).first() { return Err(format!("the link \"{d}\": only the page of type \"finish\" can open a document")) }
            if let Some(d) = &r.download { out.push(Action { kind: Kind::Fetch, component: 0xffff, a: what.clone(), b: download(d, r)? }) }
            if r.optional { out.push(Action { kind: Kind::Optional, component: 0xffff, a: what.clone(), b: Vec::new() }) }
            out.push(Action { kind: Kind::Later, component: 0xffff, a: what, b });
            continue;
        }
        if r.file.is_some() || r.optional || r.note.is_some() || r.download.is_some() { return Err("[[requires]]: file, optional, note and download need later = true".into()) }
        let (kind, a, b) = match (&r.library, &r.version, r.memory) {
            (Some(l), v, None) => {
                let v = v.as_deref().unwrap_or("0.0");
                if !v.split_once('.').is_some_and(|(a, b)| [a, b].iter().all(|p| !p.is_empty() && p.len() < 6 && p.bytes().all(|c| c.is_ascii_digit()))) {
                    return Err(format!("requires {l}: version \"{v}\" has to be like 53.12"));
                }
                (Kind::Library, name("library", l)?, v.into())
            }
            (None, None, Some(m)) => (Kind::Memory, Vec::new(), m.to_string().into_bytes()),
            _ => return Err("[[requires]] needs either library (and version), or memory in MB".into()),
        };
        out.push(Action { kind, component: 0xffff, a, b });
    }
    for i in 0..only.len() { only[i].1 = only.get(i + 1).map_or(out.len(), |n| n.0) }
    for (from, to, words) in only { if !words.is_empty() { for n in from..to { out.push(only_on('a', n, words)) } } }
    if !s.package.only_on.is_empty() { out.push(only_on('p', 0, &s.package.only_on)) }
    for (i, c) in s.components.iter().enumerate() { if !c.only_on.is_empty() { out.push(only_on('c', i, &c.only_on)) } }
    for x in &s.assigns {
        let n = name("assign", x.name.trim_end_matches(':'))?;
        if n.contains(&b'/') { return Err(format!("assign \"{}\" can't contain /", x.name)) }
        out.push(Action { kind: Kind::Assign, component: part(&x.component)?, a: n, b: template(&x.path, &fields)? });
    }
    for x in &s.startup {
        if x.line.contains('\n') || x.line.trim().is_empty() || x.line.starts_with(";BEGIN") || x.line.starts_with(";END") { return Err(format!("startup line \"{}\" can't be used", x.line)) }
        let (kind, a) = start_place(x)?;
        out.push(Action { kind, component: part(&x.component)?, a, b: template(&x.line, &fields)? });
    }
    for x in &s.variables {
        out.push(Action { kind: Kind::Variable, component: part(&x.component)?, a: name("variable", &x.name)?, b: template(&x.value, &fields)? });
    }
    for x in &s.write {
        let to = inside(&x.file, "write file")?;
        out.push(Action { kind: Kind::File, component: part(&x.component)?, a: amiga_text(&to)?, b: template(&x.text, &fields)? });
    }
    let mut converted = std::collections::HashSet::new();
    for x in &s.convert {
        let wrong = |e: &str| format!("convert file \"{}\": {e}", x.file);
        let to = inside(&x.file, "convert file")?;
        if !converted.insert(to.to_lowercase()) { return Err(wrong("it is there twice. One [[convert]] can have all names")) }
        let mut c = x.separator.chars();
        let between = c.next().filter(|b| c.next().is_none() && b.is_ascii() && !b.is_ascii_alphanumeric() && (*b == ' ' || !b.is_ascii_whitespace() && !b.is_ascii_control()));
        let between = between.ok_or_else(|| wrong("separator has to be a single character such as =, or a space"))?;
        if x.names.is_empty() { return Err(wrong("names is empty")) }
        let mut list = vec![between as u8];
        for (old, new) in &x.names {
            for n in [old, new] {
                if n.trim() != n || n.contains(between) || n.chars().any(char::is_control) { return Err(wrong(&format!("\"{n}\" can't be a name"))) }
            }
            if old.is_empty() { return Err(wrong("an old name is empty")) }
            if x.names.contains_key(new) { return Err(wrong(&format!("\"{new}\" is an old name and a new one. A second installation couldn't tell them apart"))) }
            list.extend(amiga_text(old)?); list.push(b'\t'); list.extend(amiga_text(new)?); list.push(b'\n');
        }
        out.push(Action { kind: Kind::Names, component: part(&x.component)?, a: amiga_text(&to)?, b: list });
    }
    for x in &s.drawers {
        let to = x.path.strip_prefix("{drawer}/").map(|p| p.trim_end_matches('/')).ok_or_else(|| format!("drawer path \"{}\": it has to start with {{drawer}}/", x.path))?;
        for part in to.split('/') { crate::files::check_part(part)?; }
        out.push(Action { kind: Kind::Drawer, component: part(&x.component)?, a: amiga_text(to)?, b: Vec::new() });
    }
    for x in &s.settings {
        let wrong = |why: &str| Err(format!("settings path \"{}\": {why}", x.path));
        let path = x.path.trim_end_matches('/');
        let to = if let Some(p) = path.strip_prefix("{drawer}/") { p.to_string() }
            else if path.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("ENVARC:")) { format!("ENVARC:{}", &path[7..]) }
            else { return wrong("it has to start with {drawer}/ or ENVARC:") };
        let inner = to.strip_prefix("ENVARC:").unwrap_or(&to);
        for part in inner.split('/') { crate::files::check_part(part)?; }
        // Removing these would remove the settings of AmigaOS itself.
        if to.starts_with("ENVARC:") && inner.split('/').next().is_some_and(|p| p.eq_ignore_ascii_case("Sys")) { return wrong("ENVARC:Sys belongs to AmigaOS") }
        out.push(Action { kind: Kind::Settings, component: 0xffff, a: amiga_text(&to)?, b: Vec::new() });
    }
    // The runtime adds nothing for a program that has an entry already, so a second one would never appear.
    for (what, l) in [("menu", s.menus.iter().map(|x| (&x.name, &x.program, &x.component)).collect::<Vec<_>>()), ("dock", s.docks.iter().map(|x| (&x.name, &x.program, &x.component)).collect())] {
        for (i, x) in l.iter().enumerate() {
            if let Some(y) = l[..i].iter().find(|y| y.1.eq_ignore_ascii_case(x.1) && (x.2 == y.2 || x.2.is_none() || y.2.is_none())) {
                return Err(format!("{what} \"{}\": its program has the entry \"{}\" already, and it can have only one", x.0, y.0));
            }
        }
    }
    for x in &s.menus {
        entry("menu", &[&x.name, &x.submenu, &x.before])?;
        out.push(Action { kind: Kind::Menu, component: part(&x.component)?, a: amiga_text(&x.name)?, b: template(&format!("{}\n{}\n{}", x.program, x.submenu, x.before), &[])? });
    }
    for x in &s.docks {
        entry("dock", &[&x.name])?;
        out.push(Action { kind: Kind::Dock, component: part(&x.component)?, a: amiga_text(&x.name)?, b: template(&x.program, &[])? });
    }
    for (i, x) in s.autostarts.iter().enumerate() {
        let wrong = |why: &str| Err(format!("autostart \"{}\": {why}", x.program));
        if s.components.iter().any(|c| c.id == x.component && c.required) || s.components.len() == 1 { return wrong("its component has to be one that the user can leave out, so without required = true") }
        if s.autostarts[..i].iter().any(|y| y.program.eq_ignore_ascii_case(&x.program)) { return wrong("it is there twice") }
        out.push(Action { kind: Kind::Autostart, component: part(&Some(x.component.clone()))?, a: amiga_text(x.program.rsplit(['/', ':']).next().unwrap())?, b: template(&x.program, &[])? });
    }
    for (i, x) in s.urls.iter().enumerate() {
        let file = |p: &str| p.rsplit(['/', ':']).next().unwrap().to_ascii_lowercase();
        if let Some(y) = s.urls[..i].iter().find(|y| (y.name.eq_ignore_ascii_case(&x.name) || file(&y.program) == file(&x.program)) && (x.component == y.component || x.component.is_none() || y.component.is_none())
            && x.protocols.iter().any(|p| y.protocols.iter().any(|q| q.eq_ignore_ascii_case(p)))) {
            return Err(format!("url \"{}\": \"{}\" has the same name or program for the same protocol, and only one of them can be added", x.name, y.name));
        }
        entry("url", &[&x.name])?;
        let wrong = |why: &str| Err(format!("url \"{}\": {why}", x.name));
        if x.name.contains(['"', '*', '%', ';']) { return wrong("its name can't have \" * % or ;") }
        // launch-handler doesn't quote the program's name, and AmigaOS finds the program by it.
        let file = x.program.rsplit(['/', ':']).next().unwrap();
        if file.is_empty() || file.len() > 60 || !file.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b)) { return wrong("the name of its program can only have letters, digits and . _ - +") }
        let a = &x.arguments;
        if a.len() > 200 || a.contains('%') || a.chars().any(char::is_control) || a.matches(['{', '}']).count() != 2 || a.matches("{url}").count() + a.matches("{address}").count() != 1 {
            return wrong("arguments needs {url} or {address} once, and can't have % or other { }");
        }
        if x.protocols.is_empty() { return wrong("it needs protocols, for example [\"http\", \"https\"]") }
        let mut seen = Vec::new();
        for p in &x.protocols {
            let up = p.to_ascii_uppercase();
            if p.is_empty() || p.len() > 20 || !p.bytes().all(|b| b.is_ascii_alphanumeric()) || seen.contains(&up) { return wrong(&format!("protocol \"{p}\": use each one once, with only letters and digits, such as \"http\"")) }
            let whole = match up.as_str() { "WWW" => "http://www.%s".into(), "FILE" => "file:///%s".into(), "MAILTO" => "mailto:%s".into(), _ => format!("{}://%s", p.to_ascii_lowercase()) };
            let format = a.replace('*', "**").replace('"', "*\"").replace("{url}", &whole).replace("{address}", "%s");
            out.push(Action { kind: Kind::Url, component: part(&x.component)?, a: amiga_text(&x.name)?, b: template(&format!("APPDIR:{file}\n{up}\n{format}\n{}", x.program), &[])? });
            seen.push(up);
        }
    }
    if let Some(e) = &s.earlier {
        let mut add = |kind, name: &str| -> Result<(), String> { out.push(Action { kind, component: 0xffff, a: amiga_text(name)?, b: Vec::new() }); Ok(()) };
        for n in [&e.program].into_iter().chain(&e.files) { add(Kind::Earlier, n)?; }
        for n in &e.remove { add(Kind::OldFile, n)?; }
        for n in &e.startup { add(Kind::OldStartup, n)?; }
    }
    for x in &s.run {
        out.push(Action { kind: Kind::Run, component: part(&x.component)?, a: Vec::new(), b: template(&x.command, &fields)? });
    }
    if let Some(b) = match s.package.restart { Restart::Warm => Some("warm"), Restart::Cold => Some("cold"), _ => None } {
        out.push(Action { kind: Kind::Restart, component: 0xffff, a: Vec::new(), b: b.into() });
    }
    Ok(out)
}

/// What uninstalling does with single things: the reason, and a letter with the name that the thing has in the record.
pub fn choices(s: &Settings, files: &[crate::files::Entry]) -> Result<Vec<Action>, String> {
    type Said<'a> = (&'a Option<Choice>, &'a Option<String>, &'a Option<String>);
    let fields: Vec<&str> = s.pages.iter().flat_map(|p| p.fields.iter().map(|f| f.id.as_str())).collect();
    let mut out: Vec<Action> = Vec::new();
    let mut add = |what: &str, letter: u8, reason: &str, component: u16, key: Vec<u8>| -> Result<(), String> {
        if s.package.uninstall == crate::settings::Uninstall::Fixed(false) { return Err(format!("{what}: this package can't be uninstalled (package.uninstall = false), so nothing can be decided for it")) }
        if reason.chars().count() > 200 { return Err(format!("{what}: its reason can have 200 characters")) }
        let b = [&[letter][..], &key].concat();
        if !out.iter().any(|a| a.component == component && a.b == b) { out.push(Action { kind: Kind::Choice, component, a: crate::files::shown(reason)?, b }) }
        Ok(())
    };
    let letter = |c: Choice| match c { Choice::Remove => b'r', Choice::Ask => b'a', Choice::Keep => b'k' };
    let part = |c: &Option<String>| c.as_ref().and_then(|id| s.components.iter().position(|c| c.id == *id)).map_or(0xffff, |i| i as u16);
    for f in files {
        if let Some((c, reason)) = &f.choice { add(&String::from_utf8_lossy(&f.name), letter(*c), reason, f.component as u16, f.name.clone())? }
    }
    // leads: a text that names the thing's program or place. What leads into the drawer is of no use without it.
    let mut one = |what: String, said: Said, leads: &str, removed: bool, key: Vec<u8>| -> Result<(), String> {
        let Some(c) = *said.0 else { return if said.1.is_some() { Err(format!("{what}: reason needs uninstall = \"ask\", \"keep\" or \"remove\"")) } else { Ok(()) } };
        if c != Choice::Remove && leads.contains("{drawer}") { return Err(format!("{what}: it needs the program's drawer, which is gone after uninstalling. So it can't stay, and uninstall can only be \"remove\"")) }
        if c == Choice::Remove && removed { return Ok(()) }      // as without the setting
        add(&what, letter(c), said.1.as_deref().unwrap_or(""), part(said.2), key)
    };
    for x in &s.assigns {
        let n = x.name.trim_end_matches(':');
        one(format!("assign \"{n}\""), (&x.uninstall, &x.reason, &x.component), &x.path, true, [format!("line Assign >NIL: {n}: \"").as_bytes(), &template(&x.path, &fields)?, b"\""].concat())?;
    }
    for x in &s.startup { one(format!("startup line \"{}\"", x.line), (&x.uninstall, &x.reason, &x.component), &x.line, true, [start_key(x.file), &template(&x.line, &fields)?].concat())? }
    let mut written = Vec::new();
    for x in &s.variables {
        one(format!("variable \"{}\"", x.name), (&x.uninstall, &x.reason, &x.component), "", false, amiga_text(&format!("ENVARC:{}", x.name))?)?;
        written.push((format!("ENVARC:{}", x.name), x.uninstall.is_some()));
    }
    for x in &s.write {
        let to = inside(&x.file, "write file")?;
        if x.uninstall.is_some() && !to.contains(':') { return Err(format!("write file \"{}\": uninstall is only for files outside the program's own drawer. What is in it goes with the program", x.file)) }
        one(format!("write file \"{}\"", x.file), (&x.uninstall, &x.reason, &x.component), "", false, amiga_text(&to)?)?;
        written.push((to, x.uninstall.is_some()));
    }
    for (kind, what, name, program, said) in s.menus.iter().map(|x| ("menu", "menu", &x.name, &x.program, (&x.uninstall, &x.reason, &x.component)))
        .chain(s.docks.iter().map(|x| ("dock", "dock", &x.name, &x.program, (&x.uninstall, &x.reason, &x.component)))) {
        one(format!("{what} \"{name}\""), said, program, true, [&amiga_text(kind)?[..], b" ", &template(program, &[])?, b"\t", &amiga_text(name)?].concat())?;
    }
    for x in &s.autostarts {
        let name = x.program.rsplit(['/', ':']).next().unwrap();
        one(format!("autostart \"{}\"", x.program), (&x.uninstall, &x.reason, &Some(x.component.clone())), &x.program, true, [&b"auto "[..], &template(&x.program, &[])?, b"\t", &amiga_text(name)?].concat())?;
    }
    for x in &s.urls {
        let file = x.program.rsplit(['/', ':']).next().unwrap();
        one(format!("url \"{}\"", x.name), (&x.uninstall, &x.reason, &x.component), &x.program, true, amiga_text(&format!("link APPDIR:{file}")).map(|a| [&a[..], b"\t"].concat())?.into_iter().chain(amiga_text(&x.name)?).collect())?;
    }
    // Is a the same as b, or a drawer around it?
    let around = |a: &str, b: &str| { let (a, b) = (a.to_lowercase(), b.to_lowercase()); b.strip_prefix(&a).is_some_and(|r| r.is_empty() || r.starts_with('/')) };
    let settings: Vec<String> = s.settings.iter().map(|x| x.path.trim_end_matches('/').to_string()).collect();
    for (name, _) in written.iter().filter(|w| w.1) {
        if settings.iter().any(|x| around(x, name)) { return Err(format!("\"{name}\": [[settings]] has it too, and uninstalling can only ask about it once. Take one of them out")) }
    }
    let mut seen: Vec<String> = Vec::new();
    for x in &s.leftovers {
        let wrong = |why: &str| Err(format!("leftover \"{}\": {why}", x.path));
        if x.path.starts_with("{drawer}") { return wrong("this list is for what is outside the program's drawer. For files in it that belong to the user, use [[settings]]") }
        let to = inside(x.path.trim_end_matches('/'), "leftover")?;
        if let Some(why) = crate::places::not_a_leftover(&to) { return wrong(why) }
        let mine = files.iter().map(|f| f.name.iter().map(|b| *b as char).collect::<String>()).chain(written.iter().map(|w| w.0.clone())).chain(settings.iter().cloned());
        if let Some(m) = mine.into_iter().find(|m| around(&to, m) || around(m, &to)) { return wrong(&format!("the package has \"{m}\" already. This list is only for what the installer doesn't make")) }
        if seen.iter().any(|y| around(y, &to) || around(&to, y)) { return wrong("it is there twice, or in a drawer that is there too") }
        add(&format!("leftover \"{}\"", x.path), b'x', x.reason.as_deref().unwrap_or(""), 0xffff, amiga_text(&to)?)?;
        seen.push(to);
    }
    Ok(out)
}

/// What needs the files of the package: the version of the program that [earlier] looks for, and what can't be removed.
pub fn earlier(actions: &mut [Action], files: &[crate::files::Entry]) -> Result<(), String> {
    let mut first = true;
    for a in actions {
        let same = |f: &&crate::files::Entry| f.name.eq_ignore_ascii_case(&a.a);
        if a.kind == Kind::Earlier && std::mem::take(&mut first) { a.b = files.iter().find(same).map(|f| version(&f.data, &f.name)).unwrap_or_default(); }
        let inside = |f: &&crate::files::Entry| f.name.len() > a.a.len() && f.name[a.a.len()] == b'/' && f.name[..a.a.len()].eq_ignore_ascii_case(&a.a);
        if a.kind == Kind::OldFile && files.iter().any(|f| same(&f) || inside(&f)) { return Err(format!("[earlier] remove \"{}\": it is in this package", String::from_utf8_lossy(&a.a))) }
    }
    Ok(())
}

/// The text for installing by hand, for AmigaOS's own programs.
pub fn manual(s: &Settings, root: &std::path::Path, files: &[crate::files::Entry]) -> Result<Option<Action>, String> {
    if s.package.instructions {
        // A name in another alphabet can be in a page, but not in this text.
        let mut b: Vec<u8> = crate::pages::simple_lines(&crate::instructions::text(s, files)).map(|t| String::from_utf8(t).unwrap())?.chars().map(|c| match c as u32 { 10 | 32..=126 | 160..=255 => c as u8, _ => b'?' }).collect();
        b.push(b'\n');
        if b.len() > 60_000 { return Err("package.instructions: the text would be longer than 60 KB. Write a shorter one yourself, and use package.manual".into()) }
        return Ok(Some(Action { kind: Kind::Manual, component: 0xffff, a: Vec::new(), b }));
    }
    let Some(file) = &s.package.manual else { return Ok(None) };
    let wrong = |e: String| format!("package.manual {file}: {e}");
    let text = std::fs::read_to_string(root.at(file)).map_err(|e| wrong(e.to_string()))?.replace("\r\n", "\n").replace('\t', "    ");
    if text.trim().is_empty() { return Err(wrong("it is empty".into())) }
    let b = text.trim_start_matches('\u{feff}').split('\n').map(amiga_text).collect::<Result<Vec<_>, _>>().map_err(wrong)?.join(&b'\n');
    if b.len() > 60_000 { return Err(wrong("it can't be longer than 60 KB".into())) }
    Ok(Some(Action { kind: Kind::Manual, component: 0xffff, a: Vec::new(), b }))
}

/// "53.12" from "$VER: some.library 53.12 (1.2.2026)", or without "$VER:" from the text that a library has for exec, which
/// starts with its name. Or nothing. The runtime's file_version() does the same.
pub fn version(data: &[u8], path: &[u8]) -> Vec<u8> {
    let mut from = 0;
    while let Some(i) = data[from..].windows(5).position(|w| w == b"$VER:") {
        let text = &data[from + i + 5..];
        let line = &text[..text.iter().take(200).position(|b| *b < 32).unwrap_or(text.len().min(200))];
        for word in line.split(|b| *b == b' ') {
            let mut p = word.split(|b| *b == b'.');
            let digits = |x: Option<&[u8]>| x.is_some_and(|x| (1..6).contains(&x.len()) && x.iter().all(u8::is_ascii_digit));
            if digits(p.next()) && digits(p.next()) && p.next().is_none() { return word.to_vec() }
        }
        from += i + 5;
    }
    let name = path.rsplit(|b| matches!(b, b'/' | b':')).next().unwrap_or(path);
    let digits = |s: &[u8]| Some(s.iter().take_while(|b| b.is_ascii_digit()).count()).filter(|n| (1..6).contains(n));
    let at = |s: &[u8]| {                                        // "2.5" from "x.library 2.5 (1.1.2026)"
        if !s[..name.len()].eq_ignore_ascii_case(name) { return None }
        let s = s[name.len()..].strip_prefix(b" ")?;
        let a = digits(s)?;
        let b = digits(s[a..].strip_prefix(b".")?)?;
        s[a + 1 + b..].strip_prefix(b" (")?.first()?.is_ascii_digit().then(|| s[..a + 1 + b].to_vec())
    };
    if name.is_empty() { return Vec::new() }
    data.windows(name.len()).enumerate().find_map(|(i, _)| at(&data[i..])).unwrap_or_default()
}
