//! Writes the package. The layout is in docs/FORMAT.md, and runtime/src/package.c reads it.
use crate::actions::Action;
use crate::files::{Entry, amiga_text, shown};
use crate::pages::{Look, Resource};
use crate::settings::Settings;
use liblzma::stream::{Check, Filters, LzmaOptions, Stream};
use sha2::{Digest, Sha256};
use std::sync::{OnceLock, atomic::{AtomicUsize, Ordering::Relaxed}};

pub const BLOCK: usize = 4 << 20;
const PIECE: usize = 128 << 10;

#[derive(Debug, Default)]
pub struct Summary {
    pub files: usize,
    pub unpacked: u64,
    pub packed: u64,
    /// What the developer should know, although nothing is wrong.
    pub note: Option<String>,
}

struct Out(Vec<u8>);
impl Out {
    fn n(&mut self, bytes: usize, v: u64) { self.0.extend(&v.to_be_bytes()[8 - bytes..]) }
    fn str(&mut self, s: &[u8]) {
        self.n(2, s.len() as u64);
        self.0.extend(s);
        self.0.push(0);
    }
    fn sha(&mut self, data: &[u8]) { self.0.extend(Sha256::digest(data)) }
}

fn xz(data: &[u8], program: bool) -> Result<Vec<u8>, String> {
    let err = |e| format!("compression failed: {e}");
    let mut o = LzmaOptions::new_preset(9 | liblzma::stream::PRESET_EXTREME).map_err(err)?;
    o.dict_size(BLOCK as u32);
    let mut f = Filters::new();
    if program { f.powerpc(); }
    f.lzma2(&o);
    let mut s = Stream::new_stream_encoder(&f, Check::None).map_err(err)?;
    let mut out = Vec::with_capacity(data.len() + data.len() / 2 + 4096);
    use liblzma::stream::Action::{Finish, Run};
    // In pieces, so that Ctrl-C on the Amiga doesn't wait for a whole block.
    for end in (PIECE..data.len()).step_by(PIECE) {
        while (s.total_in() as usize) < end {
            if crate::os::stopped() { return Err("stopped".into()) }
            s.process_vec(&data[s.total_in() as usize..end], &mut out, Run).map_err(err)?;
        }
    }
    match s.process_vec(&data[s.total_in() as usize..], &mut out, Finish) {
        Ok(liblzma::stream::Status::StreamEnd) => Ok(out),
        r => Err(format!("compression failed: {r:?}")),
    }
}

/// The smallest of: stored, compressed, and compressed as PowerPC code.
fn pack(data: &[u8]) -> Packed {
    let (a, b) = (xz(data, true)?, xz(data, false)?);
    let best = if a.len() < b.len() { a } else { b };
    Ok(if best.len() < data.len() { (1, best) } else { (0, data.to_vec()) })
}

type Packed = Result<(u8, Vec<u8>), String>;

/// Packs the blocks on half of the processor cores. The order, and so the result, stays the same.
fn pack_all(all: &[u8]) -> Result<Vec<(u8, Vec<u8>)>, String> {
    let blocks: Vec<&[u8]> = all.chunks(BLOCK).collect();
    // AmigaOS uses one core, and only the first thread hears Ctrl-C.
    if cfg!(target_os = "amigaos") { return blocks.into_iter().map(pack).collect() }
    let next = AtomicUsize::new(0);
    let done: Vec<OnceLock<Packed>> = blocks.iter().map(|_| OnceLock::new()).collect();
    let stop = crate::os::listening();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2));
    std::thread::scope(|s| {
        for _ in 0..cores.min(blocks.len()) {
            s.spawn(|| {
                crate::os::listen(stop.clone());
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    let Some(b) = blocks.get(i) else { break };
                    let _ = done[i].set(pack(b));
                }
            });
        }
    });
    done.into_iter().map(|r| r.into_inner().unwrap()).collect()
}

pub fn sha256(data: &[u8]) -> String { Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect() }

/// The name of the installer. Its version is in Workbench's Information window, not in its name.
pub fn installer_name(s: &Settings) -> String {
    format!("Install_{}", s.output.name.as_ref().unwrap_or(&s.package.drawer).replace(' ', "_").chars().take(90).collect::<String>())
}

/// "12.12.2026" from the seconds since 1978 that AmigaOS uses.
fn day(seconds: u32) -> String {
    let z = i64::from(seconds / 86400) + 722_390;
    // The reverse of settings::amiga_date: years begin in March, so the leap day is the last.
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{d}.{m}.{}", yoe + era * 400 + i64::from(m <= 2))
}

/// AmigaOS shows the first "$VER:" in a file, so the package's version goes into the room that runtime/src/_version.c has.
fn with_version(runtime: &[u8], s: &Settings, date: u32) -> Result<Vec<u8>, String> {
    const ROOM: usize = 128;
    const NONE: &[u8] = b"alpaca: the version of the package\0";
    let mut out = runtime.to_vec();
    if let Some(at) = out.windows(ROOM).position(|w| w.starts_with(NONE) && w[NONE.len()..].iter().all(|b| *b == 0)) {
        let mut text = amiga_text(&format!("$VER: {} {} ({})", installer_name(s), s.package.version, day(date)))?;
        text.truncate(ROOM - 1);
        out[at..at + ROOM].fill(0);
        out[at..at + text.len()].copy_from_slice(&text);
    }
    Ok(out)
}

pub fn write(runtime: &[u8], s: &Settings, look: &Look, actions: &[Action], files: Vec<Entry>) -> Result<(Vec<u8>, Summary), String> {
    // Similar files next to each other compress better: programs first, then by the end of the name.
    let mut order: Vec<(usize, Entry)> = files.into_iter().enumerate().collect();
    order.sort_by_cached_key(|(_, f)| {
        let dot = f.name.iter().rposition(|b| *b == b'.').map_or(f.name.len(), |i| i);
        (!f.data.starts_with(b"\x7fELF"), f.data.len() % 4 != 0, f.name[dot..].to_ascii_lowercase(), f.name.clone())
    });
    // What says something about a file has its number, and the versions for some Amigas come in the order of the settings.
    let mut special: Vec<(usize, usize)> = order.iter().enumerate().filter(|(_, (_, f))| !f.only_on.is_empty()).map(|(i, (was, _))| (*was, i)).collect();
    special.sort();
    let files: Vec<Entry> = order.into_iter().map(|(_, f)| f).collect();
    let mut about: Vec<Action> = special.into_iter().map(|(_, i)| crate::actions::only_on('f', i, &files[i].only_on)).collect();
    for (i, f) in files.iter().enumerate().filter(|(_, f)| f.name.contains(&b':')) {
        if let Some(c) = crate::actions::code(&f.data) { about.push(Action { kind: crate::actions::Kind::Code, component: 0xffff, a: format!("f{i}").into(), b: c.to_string().into() }) }
    }
    // PowerPC code is packed much better if it starts at a multiple of 4, so a resource that nothing uses fills the rest.
    let texts: usize = look.resources.iter().map(|r| r.data.len()).sum();
    let mut more = Vec::new();
    if actions.iter().any(|a| a.kind == crate::actions::Kind::Fetch) {
        let mut program = crate::FETCHER.to_vec();
        program.resize(program.len().next_multiple_of(4), 0);
        let notices = crate::notices::downloader();
        let texts = texts + notices.len();
        more = vec![(3, notices), (0, vec![b'\n'; texts.next_multiple_of(4) - texts]), (2, program)];
    } else if texts % 4 != 0 { more.push((0, vec![b'\n'; 4 - texts % 4])) }
    let kinds: Vec<u64> = look.resources.iter().map(|r| r.picture.is_some() as u64).chain(more.iter().map(|m| m.0)).collect();
    let more: Vec<Resource> = more.into_iter().map(|m| Resource { picture: None, data: m.1 }).collect();
    let resources: Vec<&Resource> = look.resources.iter().chain(&more).collect();
    let mut all: Vec<u8> = resources.iter().flat_map(|r| r.data.iter().copied()).collect();
    all.extend(files.iter().flat_map(|f| f.data.iter().copied()));
    let runtime = &with_version(runtime, s, files.iter().map(|f| f.date).max().unwrap_or(0))?[..];
    let mut out = runtime.to_vec();
    let start = out.len() as u64;
    let mut ix = Out(Vec::new());
    ix.n(8, start);
    ix.sha(runtime);
    let p = &s.package;
    for t in [amiga_text(&p.id)?, shown(&p.name)?, amiga_text(&p.version)?, amiga_text(&p.drawer)?, amiga_text(p.place.as_deref().or(p.suggest.as_deref()).unwrap_or(""))?] { ix.str(&t) }
    ix.n(1, match &p.backups { crate::settings::Backups::Fixed(b) => *b as u64, _ => 1 | 4 } | ((p.uninstall == crate::settings::Uninstall::Fixed(false)) as u64) << 1 | (p.suggest.is_some() as u64) << 3 | (s.by_user() as u64) << 4 | (s.only_drawer() as u64) << 5);
    let (id, name, file) = s.part_of.as_ref().map_or(("", "", ""), |h| (&h.id, &h.name, &h.file));
    for t in [amiga_text(id)?, shown(name)?, amiga_text(file)?] { ix.str(&t) }
    ix.n(4, all.chunks(BLOCK).count() as u64);
    for (data, (method, packed)) in all.chunks(BLOCK).zip(pack_all(&all)?) {
        ix.n(8, out.len() as u64);
        ix.n(4, packed.len() as u64);
        ix.n(4, data.len() as u64);
        ix.n(1, method as u64);
        ix.sha(&packed);
        out.extend(packed);
    }
    let summary = Summary { files: files.len(), unpacked: all.len() as u64, packed: out.len() as u64 - start, note: None };
    // With a single component there is nothing to choose.
    let only = s.components.len() == 1;
    ix.n(4, s.components.len() as u64);
    for c in &s.components {
        for t in [&c.id, &c.name, &c.description] { ix.str(&shown(t)?) }
        ix.n(1, (c.required || only) as u64 | (c.selected as u64) << 1);
        ix.str(&amiga_text(c.drawer.as_deref().unwrap_or(""))?);
    }
    ix.n(4, resources.len() as u64);
    for (r, kind) in resources.iter().zip(kinds) {
        let (w, h) = r.picture.unwrap_or_default();
        ix.n(1, kind);
        ix.n(2, w as u64);
        ix.n(2, h as u64);
        ix.n(4, r.data.len() as u64);
    }
    ix.n(4, look.banner.map_or(0, |b| b as u64 + 1));
    ix.n(4, look.pages.len() as u64);
    for p in &look.pages {
        ix.n(1, p.kind as u64);
        ix.str(&p.title);
        let form = p.kind == crate::settings::PageKind::Form;
        ix.n(4, if form { 0 } else { p.text as u64 });
        if !form { continue }
        let g = &s.pages[p.text as usize];
        ix.str(&shown(g.intro.as_deref().unwrap_or(""))?);
        ix.n(1, g.fields.len() as u64);
        for f in &g.fields {
            ix.n(1, f.kind as u64);
            ix.n(1, f.required as u64);
            for t in [&f.id, &f.label, &f.default] { ix.str(&shown(t)?) }
            ix.n(1, f.choices.len() as u64);
            for c in &f.choices { ix.str(&shown(c)?) }
        }
    }
    ix.n(4, look.script.map_or(0, |s| s as u64 + 1));
    ix.n(1, look.languages.len() as u64);
    for l in &look.languages {
        ix.str(&shown(&l.names)?);
        ix.n(4, l.texts.len() as u64);
        for (k, v) in &l.texts { ix.str(k.as_bytes()); ix.str(v.as_bytes()) }
        ix.n(4, l.pages.len() as u64);
        for (a, b) in &l.pages { ix.n(4, *a as u64); ix.n(4, *b as u64) }
    }
    ix.n(4, (actions.len() + about.len()) as u64);
    for a in actions.iter().chain(&about) {
        ix.n(1, a.kind as u64);
        ix.n(2, a.component as u64);
        ix.str(&a.a);
        ix.str(&a.b);
    }
    ix.n(4, files.len() as u64);
    for f in &files {
        ix.str(&f.name);
        ix.str(&f.comment);
        // The version decides whether a shared file replaces the one that is there.
        ix.str(&if f.name.contains(&b':') { crate::actions::version(&f.data, &f.name) } else { Vec::new() });
        ix.n(2, f.component as u64);
        ix.n(8, f.data.len() as u64);
        ix.n(4, f.protection as u64);
        ix.n(4, f.date as u64);
        ix.n(1, f.restart as u64);
        ix.n(1, f.replace as u64);
        ix.sha(&f.data);
    }
    seal(&mut out, start, &ix.0);
    Ok((out, summary))
}

/// Adds the index and the trailer.
pub fn seal(out: &mut Vec<u8>, start: u64, index: &[u8]) {
    let at = out.len() as u64;
    out.extend(index);
    out.extend(b"ALPACA01");
    for v in [start, at, index.len() as u64] { out.extend(v.to_be_bytes()) }
    out.extend(Sha256::digest(index));
    out.extend(b"ALPACEND");
}
