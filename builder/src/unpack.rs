//! Reads a finished installer and gets its files out, on any computer. The layout of the drawers is the same as when the installer
//! unpacks itself on the Amiga (runtime/src/extract.c). Nothing in the file is trusted: every size, checksum and name is checked.
use crate::os::{At, Show};
use crate::actions::Kind;
use liblzma::stream::{Action, Status, Stream};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

pub struct Component { pub id: String, pub name: String, pub about: String, pub required: bool, pub drawer: String }
pub struct Packed {
    /// As in the package: "a/b" in the program's drawer, or "LIBS:x.library".
    pub name: String,
    /// Where it goes when unpacked.
    pub to: String,
    pub component: Option<usize>,
    pub size: u64,
    pub protection: u32,
    pub date: u32,
    pub comment: String,
    /// The Uninstall icon, which only works after an installation.
    pub ours: bool,
    /// The Amigas it is for, as "A1222, AltiVec", or empty.
    pub only_for: String,
    sha: [u8; 32],
    at: u64,
}
struct Block { at: u64, packed: usize, size: usize, method: u8, sha: [u8; 32] }
struct Done { kind: u8, a: String, b: String, raw: Vec<u8>, only_for: String }
pub struct Package {
    file: File,
    pub id: String,
    pub name: String,
    pub version: String,
    pub drawer: String,
    place: String,
    /// The user can choose another place.
    suggested: bool,
    home: String,
    pub components: Vec<Component>,
    pub files: Vec<Packed>,
    blocks: Vec<Block>,
    actions: Vec<Done>,
    script: Option<(u64, u64)>,
    held: Option<(usize, Vec<u8>)>,
}

const WRONG: &str = "this isn't an installer that Alpaca made, or it is damaged";
const OTHER: &str = "this installer was made by another version of Alpaca, which wrote it in a different way. Unpack it on an Amiga: start it, and press Unpack";

struct In<'a>(&'a [u8]);
impl In<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> { if n > self.0.len() { return Err(OTHER.into()) } let (a, b) = self.0.split_at(n); self.0 = b; Ok(a) }
    fn n(&mut self, bytes: usize) -> Result<u64, String> { Ok(self.take(bytes)?.iter().fold(0, |n, b| n << 8 | *b as u64)) }
    fn raw(&mut self) -> Result<Vec<u8>, String> { let n = self.n(2)? as usize; let s = self.take(n)?.to_vec(); if self.n(1)? != 0 { return Err(OTHER.into()) } Ok(s) }
    fn latin(&mut self) -> Result<String, String> { Ok(latin(&self.raw()?)) }
    fn text(&mut self) -> Result<String, String> { String::from_utf8(self.raw()?).map_err(|_| OTHER.into()) }
    fn sha(&mut self) -> Result<[u8; 32], String> { Ok(self.take(32)?.try_into().unwrap()) }
    /// A number of things that each need some bytes, so a damaged one can't ask for too much memory.
    fn count(&mut self, bytes: usize, least: usize) -> Result<usize, String> { let n = self.n(bytes)? as usize; if n > self.0.len() / least { return Err(OTHER.into()) } Ok(n) }
}
fn latin(b: &[u8]) -> String { b.iter().map(|c| *c as char).collect() }
fn to_latin(s: &str) -> Vec<u8> { s.chars().map(|c| if (c as u32) < 256 { c as u32 as u8 } else { b'?' }).collect() }

/// Where the installer is in an .lha: Alpaca stores it there without packing it.
fn in_archive(f: &mut File, size: u64) -> Result<(u64, u64), String> {
    let (mut at, mut packed) = (0, false);
    while at + 22 < size {
        let mut h = [0; 22];
        f.seek(SeekFrom::Start(at)).and_then(|_| f.read_exact(&mut h)).map_err(|e| e.to_string())?;
        if h[0] == 0 { break }
        if !h.starts_with(&[h[0], h[1], b'-', b'l']) { return Err(WRONG.into()) }
        let mut data = u32::from_le_bytes(h[7..11].try_into().unwrap()) as u64;
        let mut start = at + if h[20] == 2 { u16::from_le_bytes([h[0], h[1]]) as u64 } else { h[0] as u64 + 2 };
        for _ in 0..if h[20] == 1 { 100 } else { 0 } {           // more headers, which count as data
            let mut n = [0; 2];
            f.seek(SeekFrom::Start(start - 2)).and_then(|_| f.read_exact(&mut n)).map_err(|e| e.to_string())?;
            let n = u16::from_le_bytes(n) as u64;
            if n == 0 { break }
            start += n;
            data = data.checked_sub(n).ok_or(WRONG)?;
        }
        if start + data > size { return Err(WRONG.into()) }
        if &h[2..7] == b"-lh0-" && is_installer(f, start, data) { return Ok((start, data)) }
        packed |= data > 100_000 && &h[2..7] != b"-lh0-";
        at = start + data;
    }
    Err(if packed { "no installer can be read in this .lha. If there is one, unpack the .lha first, and then choose the installer" } else { "there is no installer made with Alpaca in this .lha" }.into())
}
fn is_installer(f: &mut File, start: u64, size: u64) -> bool {
    let mut end = [0; 72];
    size > 72 && f.seek(SeekFrom::Start(start + size - 72)).is_ok() && f.read_exact(&mut end).is_ok() && end.starts_with(b"ALPACA01") && end.ends_with(b"ALPACEND")
}

impl Package {
    pub fn open(path: &Path) -> Result<Package, String> { Self::read(path).map_err(|e| format!("{}: {e}", path.show())) }
    fn read(path: &Path) -> Result<Package, String> {
        let io = |e: std::io::Error| e.to_string();
        let mut file = File::open(path).map_err(io)?;
        let whole = file.metadata().map_err(io)?.len();
        let (base, size) = if is_installer(&mut file, 0, whole) { (0, whole) } else {
            let mut h = [0; 7];
            let archive = whole > 100 && file.seek(SeekFrom::Start(0)).and_then(|_| file.read_exact(&mut h)).is_ok() && &h[2..4] == b"-l" && h[6] == b'-';
            if !archive { return Err(WRONG.into()) }
            in_archive(&mut file, whole)?
        };
        let mut t = [0; 72];
        file.seek(SeekFrom::Start(base + size - 72)).and_then(|_| file.read_exact(&mut t)).map_err(io)?;
        let n = |i: usize| u64::from_be_bytes(t[i..i + 8].try_into().unwrap());
        let (start, index, length) = (n(8), n(16), n(24));
        if start > index || index.checked_add(length) != Some(size - 72) || length > 256 << 20 { return Err(WRONG.into()) }
        let mut b = vec![0; length as usize];
        file.seek(SeekFrom::Start(base + index)).and_then(|_| file.read_exact(&mut b)).map_err(io)?;
        if Sha256::digest(&b)[..] != t[32..64] { return Err("it is damaged: its list of files has changed".into()) }
        let mut i = In(&b);
        if i.n(8)? != start { return Err(WRONG.into()) }
        i.sha()?;                                                // of the runtime, which isn't started here
        let (id, name, version, drawer, place) = (i.latin()?, i.text()?, i.latin()?, i.latin()?, i.latin()?);
        let suggested = i.n(1)? & 8 != 0;
        let (_, home, _) = (i.latin()?, i.text()?, i.latin()?);
        let mut blocks = Vec::new();
        let mut end = start;
        for _ in 0..i.count(4, 49)? {
            let b = Block { at: i.n(8)?, packed: i.n(4)? as usize, size: i.n(4)? as usize, method: i.n(1)? as u8, sha: i.sha()? };
            if b.at != end || b.size == 0 || b.size > 16 << 20 || b.packed > 17 << 20 || b.method > 1 || b.method == 0 && b.size != b.packed { return Err(OTHER.into()) }
            end += b.packed as u64;
            blocks.push(Block { at: b.at + base, ..b });
        }
        if end != index { return Err(OTHER.into()) }
        let mut components = Vec::new();
        for _ in 0..i.count(4, 13)? {
            let (id, name, about) = (i.latin()?, i.text()?, i.text()?);
            components.push(Component { id, name, about, required: i.n(1)? & 1 == 1, drawer: i.latin()? });
        }
        let mut resources = Vec::new();
        let mut at = 0u64;
        for _ in 0..i.count(4, 9)? {
            i.take(5)?;
            let n = i.n(4)?;
            resources.push((at, n));
            at += n;
        }
        i.n(4)?;
        for _ in 0..i.count(4, 8)? {
            let kind = i.n(1)?;
            i.raw()?;
            i.n(4)?;
            if kind != 4 { continue }
            i.raw()?;
            for _ in 0..i.n(1)? {
                i.n(2)?;
                for _ in 0..3 { i.raw()?; }
                for _ in 0..i.n(1)? { i.raw()?; }
            }
        }
        let script = match i.n(4)? as usize { 0 => None, n => Some(*resources.get(n - 1).ok_or(OTHER)?) };
        for _ in 0..i.n(1)? {
            i.raw()?;
            for _ in 0..i.count(4, 6)? { i.raw()?; i.raw()?; }
            for _ in 0..i.count(4, 8)? { i.n(8)?; }
        }
        let mut actions = Vec::new();
        for _ in 0..i.count(4, 9)? {
            let kind = i.n(1)? as u8;
            i.n(2)?;
            let (a, raw) = (i.latin()?, i.raw()?);
            actions.push(Done { kind, a, b: String::from_utf8(raw.clone()).unwrap_or_else(|_| latin(&raw)), raw, only_for: String::new() });
        }
        let mut files = Vec::new();
        for _ in 0..i.count(4, 61)? {
            let (name, comment, _, component, size) = (i.latin()?, i.latin()?, i.raw()?, i.n(2)? as usize, i.n(8)?);
            let (protection, date) = (i.n(4)? as u32, i.n(4)? as u32);
            i.n(2)?;
            if component != 0xffff && component >= components.len() { return Err(OTHER.into()) }
            let ours = component == 0xffff && (name == "Uninstall" || name == "Uninstall.info");
            files.push(Packed { to: String::new(), component: (component != 0xffff).then_some(component), size, protection, date, comment, ours, only_for: String::new(), sha: i.sha()?, at, name });
            at = at.checked_add(size).ok_or(OTHER)?;
        }
        if !i.0.is_empty() || at != blocks.iter().map(|b| b.size as u64).sum::<u64>() { return Err(OTHER.into()) }
        let mut p = Package { file, id, name, version, drawer, place, suggested, home, components, files, blocks, actions, script, held: None };
        let only: Vec<(String, String)> = p.actions.iter().filter(|a| a.kind == Kind::OnlyOn as u8).map(|a| (a.a.clone(), crate::settings::amigas(&a.b.split(' ').map(String::from).collect::<Vec<_>>()))).collect();
        for (of, words) in only {
            let n = of.get(1..).and_then(|n| n.parse::<usize>().ok()).ok_or(OTHER)?;
            match of.as_bytes()[0] { b'f' => p.files.get_mut(n).ok_or(OTHER)?.only_for = words, b'a' => p.actions.get_mut(n).ok_or(OTHER)?.only_for = words, _ => () }
        }
        p.name_all()?;
        Ok(p)
    }

    /// The program's drawer has its own name, unless that is one of ours.
    fn top(&self) -> &str { if ["system", "components"].contains(&self.drawer.to_lowercase().as_str()) { "Program" } else { &self.drawer } }
    fn name_all(&mut self) -> Result<(), String> {
        let top = self.top().to_string();
        let mut seen = HashSet::new();
        let mut names = Vec::new();
        for f in &self.files {
            let to = if f.name == "{drawer}.info" { format!("{top}.info") }
                else if let Some((place, rest)) = f.name.split_once(':') { format!("System/{place}/{rest}") }
                else if let Some((id, rest)) = f.name.strip_prefix('{').and_then(|r| r.split_once("}/")).filter(|_| f.component.is_some_and(|c| !self.components[c].drawer.is_empty())) { format!("Components/{id}/{rest}") }
                else { format!("{top}/{}", f.name) };
            let to = if f.only_for.is_empty() { to } else { format!("Only for {}/{to}", f.only_for) };
            // Every part becomes a name that Windows, Linux and macOS can have, and that stays in the folder.
            let to = to.split('/').map(safe).collect::<Result<Vec<_>, _>>()?.join("/");
            let mut one = to.clone();
            for n in 2.. { if seen.insert(one.to_lowercase()) { break } one = format!("{to} ({n})") }
            names.push(one);
        }
        for (f, n) in self.files.iter_mut().zip(names) { f.to = n }
        Ok(())
    }

    fn block(&mut self, n: usize) -> Result<&[u8], String> {
        if self.held.as_ref().is_none_or(|h| h.0 != n) {
            let b = &self.blocks[n];
            let mut packed = vec![0; b.packed];
            self.file.seek(SeekFrom::Start(b.at)).and_then(|_| self.file.read_exact(&mut packed)).map_err(|e| e.to_string())?;
            if Sha256::digest(&packed)[..] != b.sha { return Err("the installer is damaged".into()) }
            let data = if b.method == 0 { packed } else {
                let bad = |_| "the installer is damaged".to_string();
                let mut s = Stream::new_stream_decoder(64 << 20, 0).map_err(bad)?;
                let mut out = Vec::with_capacity(b.size + 1);
                if s.process_vec(&packed, &mut out, Action::Finish).map_err(bad)? != Status::StreamEnd || out.len() != b.size { return Err("the installer is damaged".into()) }
                out
            };
            self.held = Some((n, data));
        }
        Ok(&self.held.as_ref().unwrap().1)
    }
    /// Gives a part of all the data, block by block.
    fn each(&mut self, at: u64, size: u64, to: &mut dyn FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
        let end = at.checked_add(size).ok_or(OTHER)?;
        let mut first = 0u64;
        for n in 0..self.blocks.len() {
            let last = first + self.blocks[n].size as u64;
            if last > at && first < end {
                let (a, b) = ((at.max(first) - first) as usize, (end.min(last) - first) as usize);
                to(&self.block(n)?[a..b])?;
            }
            first = last;
        }
        if end > first { return Err(OTHER.into()) }
        Ok(())
    }
    pub fn contents(&mut self, n: usize) -> Result<Vec<u8>, String> {
        let (at, size) = (self.files[n].at, self.files[n].size);
        let mut out = Vec::new();
        self.each(at, size, &mut |b| { out.extend(b); Ok(()) })?;
        if Sha256::digest(&out)[..] != self.files[n].sha { return Err(format!("{} is damaged", self.files[n].name)) }
        Ok(out)
    }

    /// Gets these files out, or all of them (None), which needs a new or empty folder. Nothing that is there is ever replaced, and
    /// after an error or when progress returns false, everything it wrote is removed again.
    pub fn unpack(&mut self, folder: &Path, chosen: Option<&[usize]>, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<usize, String> {
        let whom = |e: std::io::Error| format!("{}: {e}", folder.show());
        if chosen.is_none() && folder.exists() && std::fs::read_dir(folder).map_err(whom)?.next().is_some() { return Err(format!("{}: everything together needs a new or empty folder, and this has something in it", folder.show())) }
        let list: Vec<usize> = match chosen { Some(c) => c.to_vec(), None => (0..self.files.len()).filter(|i| !self.files[*i].ours).collect() };
        if list.iter().any(|i| *i >= self.files.len()) { return Err("there is no such file".into()) }
        let mut made = Vec::new();
        let r = self.write_all(folder, &list, chosen.is_none(), &mut made, progress);
        if r.is_err() { for (p, is_folder) in made.iter().rev() { let _ = if *is_folder { std::fs::remove_dir(p) } else { std::fs::remove_file(p) }; } }
        r.map(|_| list.len())
    }
    fn write_all(&mut self, folder: &Path, list: &[usize], all: bool, made: &mut Vec<(PathBuf, bool)>, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<(), String> {
        let total = list.iter().map(|i| self.files[*i].size).sum();
        let mut done = 0;
        make_folders(folder, made)?;
        for &i in list {
            let (at, size, sha, to) = (self.files[i].at, self.files[i].size, self.files[i].sha, self.files[i].to.clone());
            // A single file goes straight into the folder.
            let path = folder.at(if !all && list.len() == 1 { to.rsplit('/').next().unwrap() } else { &to });
            let mut f = new_file(&path, made)?;
            let mut sum = Sha256::new();
            self.each(at, size, &mut |b| {
                sum.update(b);
                f.write_all(b).map_err(|e| format!("{}: {e}", path.show()))?;
                done += b.len() as u64;
                if progress(done, total) { Ok(()) } else { Err("stopped".into()) }
            })?;
            if sum.finalize()[..] != sha { return Err(format!("{} is damaged", self.files[i].name)) }
            let _ = f.set_modified(UNIX_EPOCH + Duration::from_secs(252_460_800 + self.files[i].date as u64));
        }
        if !all { return Ok(()) }
        let manual = self.actions.iter().find(|a| a.kind == Kind::Manual as u8).map(|a| a.raw.clone());
        let mut more = vec![("Manual installation.txt", manual.clone().unwrap_or_else(|| to_latin(&self.notes()))), ("File details.txt", to_latin(&self.details()))];
        if let Some((at, size)) = self.script.filter(|_| manual.is_none()) {
            let mut lua = Vec::new();
            self.each(at, size, &mut |b| { lua.extend(b); Ok(()) })?;
            more.push(("Script.lua", lua));
        }
        for (name, data) in more { let p = folder.at(name); new_file(&p, made)?.write_all(&data).map_err(|e| format!("{}: {e}", p.show()))? }
        Ok(())
    }

    /// What Windows can't keep.
    fn details(&self) -> String {
        let mut t = String::from("These are properties of the files that only an Amiga can keep: the protection bits, and comments.\nThe installer sets them. If you copy the files yourself, set them with Protect and Filenote.\n\n");
        for f in self.files.iter().filter(|f| !f.ours) {
            let bits: String = "hsparwed".chars().enumerate().map(|(i, c)| if (f.protection >> (7 - i) & 1 == 1) != (i >= 4) { c } else { '-' }).collect();
            t += &format!("{bits}  {}", f.to);
            let last = |s: &str| s.rsplit(['/', ':']).next().unwrap_or(s).to_string();
            if last(&f.to) != last(&f.name) && f.name != "{drawer}.info" { t += &format!("   on the Amiga: {}", f.name) }
            if !f.comment.is_empty() { t += &format!("   comment: {}", f.comment) }
            t.push('\n');
        }
        t
    }
    /// The same as extract.c writes on the Amiga.
    fn notes(&self) -> String {
        let top = self.top();
        let mut t = format!("{} {}\n\nThese are the files of the installer. They were only unpacked, not installed.\n\nWhere they belong:\n", self.name, self.version);
        let icon = self.files.iter().any(|f| f.name == "{drawer}.info");
        let place = if self.suggested { format!("any place you like, for example {}", self.place) } else if !self.place.is_empty() { self.place.clone() } else if !self.home.is_empty() { format!("the drawer of {}", self.home) } else { "any place you like, for example Work:".into() };
        if icon || self.files.iter().any(|f| !f.name.contains(['{', ':'])) { t += &format!("  {top}{}  ->  {place}\n", if icon { " + .info" } else { "" }) }
        for c in self.components.iter().filter(|c| !c.drawer.is_empty()) { t += &format!("  Components/{}  ->  {}\n", c.id, c.drawer) }
        let mut places: Vec<&str> = Vec::new();
        for (p, _) in self.files.iter().filter_map(|f| f.name.split_once(':')) { if !places.contains(&p) { places.push(p) } }
        for p in &places { t += &format!("  System/{p}  ->  {p}:\n") }
        if !places.is_empty() { t += "\nDon't replace a newer library or program in a system drawer by an older one.\n" }
        if self.files.iter().any(|f| !f.only_for.is_empty()) { t += "\nA drawer whose name begins with \"Only for\" has files for some Amigas. If yours is one of them, copy these over the others.\n" }
        for (i, c) in self.components.iter().enumerate().filter(|(_, c)| !c.required) {
            let list: String = self.files.iter().filter(|f| f.component == Some(i)).map(|f| format!("  {}\n", f.to)).collect();
            if !list.is_empty() { t += &format!("\nOnly for \"{}\", which is optional:\n{list}", c.name) }
        }
        let before = t.len();
        let mut section = |kind: Kind, title: &str, line: &dyn Fn(&Done) -> String| -> bool {
            let l: String = self.actions.iter().filter(|a| a.kind == kind as u8).map(|a| format!("  {}\n{}", line(a), if a.only_for.is_empty() { String::new() } else { format!("    Only for: {}\n", a.only_for) })).collect();
            if !l.is_empty() { t += &format!("\n{title}\n{l}") }
            !l.is_empty()
        };
        let line = |s: &str, n: usize| s.lines().nth(n).unwrap_or("").to_string();
        section(Kind::Library, "It needs these libraries:", &|a| format!("{} {}", a.a, if a.b == "0.0" { "" } else { &a.b }));
        section(Kind::Later, "It needs these files, which are not in the installer:", &|a| { let v = a.b.split(' ').next().unwrap_or(""); format!("{} {}", a.a, if v == "0.0" { "" } else { v }) });
        section(Kind::Memory, "It needs this much memory:", &|a| format!("{} MB", a.b));
        let mut work = section(Kind::Drawer, "The installer makes these drawers:", &|a| format!("{top}/{}", a.a));
        work |= section(Kind::File, "It writes these text files:", &|a| format!("{}{}{}", if a.a.contains(':') { "" } else { "{drawer}/" }, a.a, a.b.lines().map(|l| format!("\n    {l}")).collect::<String>()));
        work |= section(Kind::Assign, "It makes these assigns, in S:User-Startup:", &|a| format!("{}: {}", a.a, a.b));
        work |= section(Kind::Startup, "It adds these lines to S:User-Startup:", &|a| a.b.clone());
        work |= section(Kind::Line, "It adds these lines to other files that start the Amiga:", &|a| format!("{}: {}", if a.a.starts_with('n') { "S:Network-Startup" } else { "S:Startup-Sequence" }, a.b));
        work |= section(Kind::Variable, "It sets these variables, in ENV: and ENVARC:", &|a| format!("{} = {}", a.a, a.b));
        work |= section(Kind::Menu, "It adds this to the context menu:", &|a| format!("{}: {}", a.a, line(&a.b, 0)));
        work |= section(Kind::Dock, "It adds this to AmiDock:", &|a| format!("{}: {}", a.a, line(&a.b, 0)));
        work |= section(Kind::Url, "It adds this to the URL settings:", &|a| format!("{}: {}", a.a, line(&a.b, 1)));
        work |= section(Kind::Run, "It runs these commands at the end:", &|a| a.b.clone());
        if work { t += "\n{drawer} stands for the program's drawer, and any other word in { } for an answer to a question of the installer.\n" }
        if self.script.is_some() { t += "\nThe installer also has a script, which decides more while installing. It is in Script.lua.\n" }
        if t.len() == before { t += "\nThe installer does nothing else, so copying the files is enough.\n" }
        t
    }
}

/// A name that every system can have. It can't lead out of the folder: "..", drives and separators are changed too.
fn safe(part: &str) -> Result<String, String> {
    if part.is_empty() { return Err(OTHER.into()) }
    let mut s: String = part.chars().map(|c| if (c as u32) < 32 || (127..160).contains(&(c as u32)) || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    if s.ends_with(['.', ' ']) { s.pop(); s.push('_') }
    let stem = s.split('.').next().unwrap().trim_end().to_ascii_uppercase();
    let numbered = |p: &str| stem.strip_prefix(p).is_some_and(|n| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_digit() || "\u{b9}\u{b2}\u{b3}".contains(c)));
    if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT") { s.insert(0, '_') }
    Ok(s)
}
fn make_folders(folder: &Path, made: &mut Vec<(PathBuf, bool)>) -> Result<(), String> {
    let mut missing: Vec<&Path> = folder.ancestors().take_while(|p| !p.as_os_str().is_empty() && !p.exists()).collect();
    missing.reverse();
    for p in missing { std::fs::create_dir(p).map_err(|e| format!("{}: {e}", p.show()))?; made.push((p.into(), true)) }
    Ok(())
}
fn new_file(path: &Path, made: &mut Vec<(PathBuf, bool)>) -> Result<File, String> {
    make_folders(path.parent().unwrap(), made)?;
    let f = File::create_new(path).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { format!("{} exists already, and unpacking never replaces anything", path.show()) } else { format!("{}: {e}", path.show()) })?;
    made.push((path.into(), false));
    Ok(f)
}

/// For a list: all the files below each drawer.
pub fn by_drawer(p: &Package) -> BTreeMap<String, usize> { p.files.iter().enumerate().filter(|(_, f)| !f.ours).map(|(i, f)| (f.to.clone(), i)).collect() }
