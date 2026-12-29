//! Turns page texts and pictures into the simple form that the runtime draws (docs/FORMAT.md, "Page text").
use crate::os::{At, Show};
use crate::files::shown;
use crate::language::{self, Language};
use crate::settings::{PageKind, Settings};
use std::path::Path;

/// What the runtime loads by number: a page text or a picture.
#[derive(Debug, PartialEq)]
pub struct Resource {
    pub picture: Option<(u16, u16)>,
    pub data: Vec<u8>,
}

#[derive(Debug)]
pub struct Page {
    pub kind: PageKind,
    pub title: Vec<u8>,
    /// Its text, or for a form its number in the settings.
    pub text: u32,
}

#[derive(Debug, Default)]
pub struct Look {
    pub banner: Option<u32>,
    pub pages: Vec<Page>,
    pub resources: Vec<Resource>,
    pub script: Option<u32>,
    pub languages: Vec<Language>,
    /// What the last page links to.
    pub documents: Vec<String>,
}

impl Look {
    fn picture(&mut self, file: &Path) -> Result<u32, String> {
        let r = picture(file)?;
        self.add(r)
    }
    fn text(&mut self, path: &Path, root: &Path) -> Result<u32, String> {
        let whom = |e: String| format!("page {}: {e}", path.show());
        let text = read(path).map_err(|e| whom(e.to_string()))?;
        let markdown = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
        let folder = path.parent().unwrap_or(root).to_path_buf();
        let data = if markdown { self::markdown(&text, &mut |f| self.picture(&folder.at(f))) } else { plain(&text) }.map_err(whom)?;
        self.add(Resource { picture: None, data })
    }
    /// A licence that Alpaca knows.
    fn known(&mut self, t: &crate::known::Terms, root: &Path) -> Result<u32, String> {
        let notice = t.notice.map(|n| std::fs::read_to_string(root.at(n)).map_err(|e| format!("{n}: {e}"))).transpose()?;
        self.add(Resource { picture: None, data: plain(&t.text(notice.as_deref())?)? })
    }
    fn add(&mut self, r: Resource) -> Result<u32, String> {
        let i = self.resources.iter().position(|o| *o == r).unwrap_or_else(|| { self.resources.push(r); self.resources.len() - 1 });
        Ok(i as u32)
    }
}

/// Licences are often old text files.
pub fn read(path: &Path) -> std::io::Result<String> {
    let text = String::from_utf8(std::fs::read(path)?).unwrap_or_else(|e| e.into_bytes().iter().map(|b| *b as char).collect());
    Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

/// What the installer shows in place of a licence that is installed as a file.
const IN_FILE: &str = "The complete text is in this file, which is installed with the program: %s";

pub fn collect(s: &Settings, root: &Path, files: &[crate::files::Entry]) -> Result<Look, String> {
    let mut look = Look::default();
    if let Some(b) = &s.look.banner { look.banner = Some(look.picture(&root.at(b))?) }
    for l in &s.languages {
        look.languages.push(Language { names: language::names(&l.code)?.into(), texts: language::texts(s, l, root, &|p| std::fs::read_to_string(p).map_err(|e| e.to_string()))?, pages: Vec::new() });
    }
    for (number, p) in s.pages.iter().enumerate() {
        let mut text = number as u32;
        if let Some(file) = &p.file {
            text = look.text(&root.at(file), root)?;
            for (i, l) in s.languages.iter().enumerate() {
                let path = root.at(file);
                let end = path.extension().map(|e| format!(".{}", e.show())).unwrap_or_default();
                let other = path.with_extension(format!("{}{end}", l.code));
                if other.exists() {
                    let n = look.text(&other, root)?;
                    look.languages[i].pages.push((text, n));
                }
            }
        }
        if let Some(t) = crate::known::of_page(p, s) { text = look.known(&t, root)? }
        let title = p.title.clone().unwrap_or_else(|| usual_title(p.kind).into());
        // One that nobody has to agree to is a page like others.
        look.pages.push(Page { kind: if p.agree { p.kind } else { PageKind::Text }, title: shown(&title)?, text });
    }
    // It is still a licence of the package, so "Licences" shows it.
    for (i, _) in s.pages.iter().enumerate().filter(|(_, p)| !p.agree) {
        let text = look.pages[i].text;
        look.pages.push(Page { kind: PageKind::Notice, title: shown(&s.package.name)?, text });
    }
    // Before the installation the documents aren't there yet.
    let last = |n: u32| look.pages.iter().any(|p| p.kind == PageKind::Finish && p.text == n) || look.languages.iter().any(|l| l.pages.iter().any(|(from, to)| *to == n && look.pages.iter().any(|p| p.kind == PageKind::Finish && p.text == *from)));
    let mut found = Vec::new();
    for (n, r) in look.resources.iter().enumerate().filter(|(_, r)| r.picture.is_none()) {
        for d in documents(&r.data) {
            if !last(n as u32) { return Err(format!("the link \"{d}\": only the page of type \"finish\" can open a document")) }
            found.push(d);
        }
    }
    look.documents = found;
    for l in &s.licences {
        if let Some(name) = crate::known::installed(s, root, files, l) {
            let say = |t: &str| Ok::<_, String>(Resource { picture: None, data: [b"p", &shown(&t.replace("%s", &name))?[..], b"\n"].concat() });
            let text = look.add(say(IN_FILE)?)?;
            for i in 0..look.languages.len() {
                let Some(t) = look.languages[i].texts.get(IN_FILE).cloned() else { continue };
                let n = look.add(say(&t)?)?;
                if !look.languages[i].pages.contains(&(text, n)) { look.languages[i].pages.push((text, n)) }
            }
            look.pages.push(Page { kind: PageKind::Notice, title: shown(&l.name)?, text });
            continue;
        }
        let text = match (&l.file, crate::known::of_licence(l)) {
            (_, Some(t)) => look.known(&t, root)?,
            (Some(f), _) => look.text(&root.at(f), root)?,
            _ => return Err(format!("[[licence]] {} needs a file", l.name)),
        };
        look.pages.push(Page { kind: PageKind::Notice, title: shown(&l.name)?, text });
    }
    if let Some(f) = &s.scripts.file {
        let path = root.at(f);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.show()))?.replace("\r\n", "\n");
        crate::script::check(&text).map_err(|e| format!("{}: {e}", path.show()))?;
        look.script = Some(look.add(Resource { picture: None, data: text.into_bytes() })?);
    }
    Ok(look)
}

/// For a page without a title of its own.
pub fn usual_title(kind: PageKind) -> &'static str {
    match kind { PageKind::Text => "Welcome", PageKind::Licence => "Licence", PageKind::Finish => "Finished", PageKind::Progress => "Copyright and trademarks", PageKind::Form | PageKind::Notice => "Settings" }
}

/// The same signs in the form that every AmigaOS font has.
fn simple(s: &str) -> Result<Vec<u8>, String> {
    let mut t = String::new();
    for c in s.chars() {
        match c {
            '\u{2018}' | '\u{2019}' => t.push('\''),
            '\u{201c}' | '\u{201d}' | '\u{201e}' => t.push('"'),
            '\u{2010}'..='\u{2015}' => t.push('-'),
            '\u{2026}' => t.push_str("..."),
            '\u{2022}' => t.push('\u{b7}'),
            '\t' => t.push_str("    "),
            '\u{c}' => {}
            _ => t.push(c),
        }
    }
    shown(&t)
}

/// The same for a text with several lines.
pub fn simple_lines(s: &str) -> Result<Vec<u8>, String> { Ok(s.lines().map(simple).collect::<Result<Vec<_>, _>>()?.join(&b'\n')) }

/// A line of only "====" or "----", drawn between two parts.
fn ruler(l: &str) -> bool { let l = l.trim(); l.len() > 9 && l.starts_with(['=', '-', '_', '*', '#', '~']) && l.bytes().all(|b| b == l.as_bytes()[0]) }

/// A text without Markdown keeps its lines.
/// Most licences have line ends at 70 or 80 characters. The window wraps lines itself, so those would leave ragged ones.
/// A line goes on in the next one if the next word had no room in it.
fn unwrapped(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.trim_end().lines().map(str::trim_end).collect();
    let length = |l: &str| l.chars().count();
    let table = |l: &str| l.trim_start().contains("   ") || l.contains('\t');
    let item = |l: &str| {
        let word = l.split_whitespace().next().unwrap_or_default();
        ["-", "*", "+"].contains(&word) || word.starts_with('(') && word.ends_with(')') || word.strip_suffix(['.', ')']).is_some_and(|w| w.len() < 3 && !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut out: Vec<String> = Vec::new();
    for paragraph in lines.split_inclusive(|l| l.is_empty()) {
        let widest = paragraph.iter().filter(|l| !ruler(l)).map(|l| length(l)).max().unwrap_or_default();
        for (i, line) in paragraph.iter().enumerate() {
            let before = i.checked_sub(1).map(|i| paragraph[i]).unwrap_or_default();
            let word = line.split_whitespace().next().map_or(0, length);
            if widest >= 60 && word > 0 && !before.is_empty() && !ruler(before) && !ruler(line) && length(before) + 1 + word > widest && !item(line) && !table(line) && !table(before) {
                let all = out.last_mut().expect("there is a line before");
                all.push(' ');
                all.push_str(line.trim_start());
            } else {
                out.push(line.to_string());
            }
        }
    }
    out
}

pub fn plain(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for line in unwrapped(text) {
        let line = simple(&line)?;
        out.push(if line.is_empty() { b'b' } else { b'v' });
        out.extend(line);
        out.push(b'\n');
    }
    Ok(out)
}

pub fn markdown(text: &str, picture: &mut dyn FnMut(&str) -> Result<u32, String>) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut open: Option<(u8, String)> = None; // the paragraph or list item that may go on in the next line
    let close = |open: &mut Option<(u8, String)>, out: &mut Vec<u8>| -> Result<(), String> {
        if let Some((kind, s)) = open.take() {
            out.push(kind);
            out.extend(inline(&s)?);
            out.push(b'\n');
        }
        Ok(())
    };
    for line in text.lines() {
        let t = line.trim();
        let start = if t.is_empty() {
            close(&mut open, &mut out)?;
            continue;
        } else if let Some(f) = t.strip_prefix("![").and_then(|r| r.split_once("](")).and_then(|(_, r)| r.strip_suffix(')')) {
            close(&mut open, &mut out)?;
            out.extend(format!("i{}\n", picture(f)?).bytes());
            continue;
        } else if let Some(r) = t.strip_prefix("# ") { Some((b'h', r)) }
        else if let Some(r) = t.trim_start_matches('#').strip_prefix(' ').filter(|_| t.starts_with("##")) { Some((b'H', r)) }
        else if number(t, &open) { Some((b'n', t)) }
        else { t.strip_prefix("- ").or(t.strip_prefix("* ")).map(|r| (b'l', r)) };
        match start {
            Some((kind, r)) => {
                close(&mut open, &mut out)?;
                open = Some((kind, r.trim_end_matches([' ', '#']).into()));
                if kind != b'l' && kind != b'n' { close(&mut open, &mut out)? }
            }
            None => match &mut open {
                Some((_, s)) => { s.push(' '); s.push_str(t) }
                None => open = Some((b'p', t.into())),
            },
        }
    }
    close(&mut open, &mut out)?;
    Ok(out)
}

/// Is this line an item of a numbered list? In the middle of a paragraph only "1." is, because a sentence can end with a number.
fn number(t: &str, open: &Option<(u8, String)>) -> bool {
    t.split_once(". ").is_some_and(|(n, _)| (1..4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()) && (n == "1" || !matches!(open, Some((b'p', _)))))
}

fn is_address(link: &str) -> bool { ["https://", "http://", "mailto:"].iter().any(|p| link.starts_with(p)) }
/// The links of a finished text that are documents.
pub fn documents(text: &[u8]) -> Vec<String> {
    text.split(|b| *b == 3).skip(1).filter_map(|l| Some(String::from_utf8_lossy(l.split(|b| *b == 4).next()?).into_owned())).filter(|l| !is_address(l)).collect()
}

/// 1 switches bold, 2 switches italic, and a link is 3, address, 4, text, 5.
pub fn inline(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let (mut bold, mut italic) = (false, false);
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if let Some(r) = rest.strip_prefix('\\').filter(|r| r.starts_with(|c: char| c.is_ascii_punctuation())) {
            out.extend(simple(&r[..1])?);
            rest = &r[1..];
        } else if let Some((code, r)) = rest.strip_prefix('`').and_then(|r| r.split_once('`')) {
            out.extend(simple(code)?); // as it is, without the signs around it
            rest = r;
        } else if let Some(r) = rest.strip_prefix("**").filter(|r| bold || r.contains("**")) {
            bold = !bold;
            out.push(1);
            rest = r;
        } else if let Some(r) = rest.strip_prefix("**") {
            out.extend(b"**");
            rest = r;
        } else if let Some(r) = rest.strip_prefix('*').filter(|r| italic || r.contains('*') && !r.starts_with(' ')) {
            italic = !italic;
            out.push(2);
            rest = r;
        } else if let Some((text, (url, r))) = rest.strip_prefix('[').and_then(|r| r.split_once("](")).and_then(|(t, r)| Some((t, r.split_once(')')?))) {
            let document = url.starts_with("{drawer}/") || crate::actions::PLACES.iter().any(|p| url.starts_with(p));
            if !(is_address(url) && !url.contains(' ') || document) || !url.bytes().all(|b| (32..127).contains(&b)) {
                return Err(format!("the link \"{url}\" has to start with https://, http:// or mailto:, without spaces, or be a document of the package, like {{drawer}}/ReadMe"));
            }
            out.push(3);
            out.extend(url.bytes());
            out.push(4);
            out.extend(simple(text)?);
            out.push(5);
            rest = r;
        } else {
            out.extend(simple(&rest[..c.len_utf8()])?);
            rest = &rest[c.len_utf8()..];
        }
    }
    if bold { out.push(1) }
    if italic { out.push(2) }
    Ok(out)
}

/// A PNG as rows of alpha, red, green and blue.
pub fn picture(file: &Path) -> Result<Resource, String> {
    decode(std::fs::File::open(file).map(std::io::BufReader::new).map_err(|e| format!("picture {}: {e}", file.show()))?, file)
}

pub fn decode(f: impl std::io::BufRead + std::io::Seek, file: &Path) -> Result<Resource, String> {
    let err = |e: &dyn std::fmt::Display| format!("picture {}: {e}", file.show());
    let mut d = png::Decoder::new(f);
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().map_err(|e| err(&e))?;
    let (w, h) = r.info().size();
    if w > 1200 || h > 1200 { return Err(err(&"it can't be larger than 1200 x 1200")) }
    let mut buf = vec![0; r.output_buffer_size().ok_or_else(|| err(&"it is too large"))?];
    let info = r.next_frame(&mut buf).map_err(|e| err(&e))?;
    let data = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].chunks(4).flat_map(|p| [p[3], p[0], p[1], p[2]]).collect(),
        png::ColorType::GrayscaleAlpha => buf[..info.buffer_size()].chunks(2).flat_map(|p| [p[1], p[0], p[0], p[0]]).collect(),
        c => return Err(err(&format!("its kind of colours can't be used: {c:?}"))),
    };
    Ok(Resource { picture: Some((w as u16, h as u16)), data })
}
