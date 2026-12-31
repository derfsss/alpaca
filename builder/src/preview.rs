//! What the installer's window will show, page by page, for a picture of it on another computer. The pages go through the same
//! conversion as in a real package, and their order is that of make_steps() in runtime/src/window.c. No window code is here.
use crate::os::{At, Show};
use crate::language;
use crate::pages;
use crate::settings::{Backups, FieldKind, PageKind, Settings};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Span { pub text: String, pub bold: bool, pub italic: bool, pub link: Option<String> }
#[derive(Debug, Clone, PartialEq)]
pub enum Line { Title(Vec<Span>), Heading(Vec<Span>), Text(Vec<Span>), Item(Vec<Span>), Number(String, Vec<Span>), Plain(Vec<Span>), Gap, Picture(PathBuf) }
#[derive(Debug, Clone, PartialEq)]
pub struct Question { pub label: String, pub kind: FieldKind, pub value: String, pub choices: Vec<String> }
#[derive(Debug, Clone, PartialEq)]
pub struct Part { pub name: String, pub size: String, pub about: String, pub chosen: bool, pub fixed: bool }
#[derive(Debug, Clone, PartialEq)]
pub enum Row { Label(String), Drawer(String), Choice(String) }
#[derive(Debug, Clone, PartialEq)]
pub enum Body { Text(Vec<Line>), Form(String, Vec<Question>), Parts([String; 3], Vec<Part>), Drawer(Vec<Row>), Work(String, Vec<Line>) }
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub title: String,
    /// The number of its [[page]], if it is one of those.
    pub page: Option<usize>,
    pub body: Body,
    pub next: String,
}
#[derive(Debug, Clone, Default)]
pub struct Preview {
    pub title: String,
    pub banner: Option<PathBuf>,
    pub steps: Vec<Step>,
    /// For each step, everything that can happen there. The first case is the one in steps.
    pub levels: Vec<crate::flow::Level>,
    /// Back, Cancel, Unpack, Licences, Choose
    pub buttons: [String; 5],
    /// What couldn't be shown, and why.
    pub problems: Vec<String>,
}

/// The number of files and their size, for each component.
pub type Sizes = Vec<(usize, u64)>;

/// Fills in the %s and %lu of a text one after the other, as the runtime does.
pub(crate) fn fill(text: &str, values: &[&str]) -> String {
    let (mut out, mut rest, mut v) = (String::new(), text, values.iter());
    while let Some((a, b)) = rest.split_once('%') {
        out += a;
        let n = b.find(|c: char| c.is_ascii_alphabetic() && !"lh".contains(c) || c == '%').unwrap_or(b.len() - 1);
        if b.as_bytes().get(n) == Some(&b'%') { out.push('%') } else { out += v.next().unwrap_or(&"") }
        rest = &b[n + 1..];
    }
    out + rest
}
pub fn size(n: u64, tr: &dyn Fn(&str) -> String) -> String {
    if n < 10240 { fill(&tr("%lu bytes"), &[&n.to_string()]) } else if n < 10240 * 1024 { format!("{} KB", n >> 10) } else { format!("{} MB", n >> 20) }
}

fn spans(b: &[u8]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut now = Span::default();
    let mut text = Vec::new();
    let mut i = 0;
    while i <= b.len() {
        let c = b.get(i).copied().unwrap_or(0);
        if i == b.len() || (1..=5).contains(&c) {
            if !text.is_empty() { out.push(Span { text: String::from_utf8_lossy(&std::mem::take(&mut text)).into_owned(), ..now.clone() }) }
            match c {
                1 => now.bold = !now.bold,
                2 => now.italic = !now.italic,
                3 => { let n = b[i + 1..].iter().position(|c| *c == 4).unwrap_or(0); now.link = Some(String::from_utf8_lossy(&b[i + 1..i + 1 + n]).into_owned()); i += n }
                5 => now.link = None,
                _ => {}
            }
        } else { text.push(c) }
        i += 1;
    }
    out
}
fn lines(b: &[u8], pictures: &[PathBuf]) -> Vec<Line> {
    b.split(|c| *c == b'\n').filter(|l| !l.is_empty()).filter_map(|l| {
        let s = || spans(&l[1..]);
        Some(match l[0] {
            b'h' => Line::Title(s()), b'H' => Line::Heading(s()), b'l' => Line::Item(s()), b'v' => Line::Plain(s()), b'b' => Line::Gap,
            b'n' => { let at = l.iter().position(|c| *c == b' ')?; Line::Number(String::from_utf8_lossy(&l[1..at]).into_owned(), spans(&l[at + 1..])) }
            b'i' => Line::Picture(pictures.get(String::from_utf8_lossy(&l[1..]).parse::<usize>().ok()?)?.clone()),
            _ => Line::Text(s()),
        })
    }).collect()
}
fn text(s: String) -> Vec<Span> { vec![Span { text: s, ..Default::default() }] }

/// read: gives the contents of a file, which may be one that isn't saved yet. code: a language of the package, or "" for English. amiga: what it has, from settings::EXAMPLES.
pub fn preview(s: &Settings, root: &Path, read: &dyn Fn(&Path) -> Result<String, String>, sizes: &Sizes, code: &str, amiga: &[&str]) -> Preview {
    let mut p = Preview { title: format!("{} {}", s.package.name, s.package.version), banner: s.look.banner.as_ref().map(|b| root.at(b)), ..Default::default() };
    let mut words = BTreeMap::new();
    if let Some(l) = s.languages.iter().find(|l| l.code == code) {
        words = language::texts(s, l, root, read).unwrap_or_else(|e| { p.problems.push(e); language::own(code) });
    }
    let tr = |t: &str| words.get(t).cloned().unwrap_or_else(|| t.into());
    let button = |t: &str| tr(t).replace('_', "");
    p.buttons = ["_Back", "_Cancel", "_Unpack...", "Licence_s...", "Choose..."].map(button);
    // A page as its file is, or its translation if there is one.
    let mut problems = Vec::new();
    let mut extra = Vec::new();
    let mut page = |file: &str| -> Vec<Line> {
        let original = root.at(file);
        let end = original.extension().map(|e| format!(".{}", e.show())).unwrap_or_default();
        let other = original.with_extension(format!("{code}{end}"));
        let path = if !code.is_empty() && read(&other).is_ok() { other } else { original };
        let mut pictures = Vec::new();
        let data = read(&path).and_then(|t| {
            let t = t.trim_start_matches('\u{feff}').replace("\r\n", "\n");
            let folder = path.parent().unwrap_or(root);
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) { pages::markdown(&t, &mut |f| { pictures.push(folder.at(f)); Ok(pictures.len() as u32 - 1) }) } else { pages::plain(&t) }
        });
        match data { Ok(b) => lines(&b, &pictures), Err(e) => { let e = format!("{file}: {e}"); problems.push(e.clone()); vec![Line::Text(text(e))] } }
    };
    let title = |i: usize| tr(&s.pages[i].title.clone().unwrap_or_else(|| pages::usual_title(s.pages[i].kind).into()));
    let name = s.package.name.as_str();
    let inside = |p: &String| format!("{p}{}{}", if p.ends_with(':') { "" } else { "/" }, s.package.drawer);
    let place = s.package.place.as_ref().map(inside);
    let drawer = place.clone().or(s.package.suggest.as_ref().map(inside)).unwrap_or_else(|| format!("Work:{}", s.package.drawer));
    let fits = |i: usize| crate::settings::fits(&s.components[i].only_on, amiga);
    let fixed = |i: usize| s.components[i].required || s.components.len() == 1;
    let chosen: Vec<usize> = (0..s.components.len()).filter(|i| fits(*i) && (fixed(*i) || s.components[*i].selected)).collect();
    let part = |i: usize| sizes.get(i).copied().unwrap_or_default();
    let bytes: u64 = chosen.iter().map(|i| part(*i).1).sum();
    let count: usize = chosen.iter().map(|i| part(*i).0).sum();
    let bytes = size(bytes, &tr);
    let mut steps = Vec::new();
    for (i, g) in s.pages.iter().enumerate() {
        let (body, next) = match g.kind {
            PageKind::Text => (Body::Text(page(g.file.as_deref().unwrap_or(""))), "_Next"),
            PageKind::Licence => (Body::Text(match crate::known::of_page(g, s) {
                None => page(g.file.as_deref().unwrap_or("")),
                Some(t) => {
                    let notice = t.notice.map(|n| read(&root.at(n)).map_err(|e| format!("{n}: {e}"))).transpose();
                    match notice.and_then(|n| pages::plain(&t.text(n.as_deref())?)) { Ok(b) => lines(&b, &[]), Err(e) => { extra.push(e.clone()); vec![Line::Text(text(e))] } }
                }
            }), if g.agree { "I _agree" } else { "_Next" }),
            PageKind::Form => (Body::Form(tr(g.intro.as_deref().unwrap_or("")), g.fields.iter().map(|f| Question {
                label: tr(&f.label), kind: f.kind, value: if f.default.is_empty() { f.choices.first().map(|c| tr(c)).unwrap_or_default() } else if f.kind == FieldKind::Choice { tr(&f.default) } else { f.default.clone() }, choices: f.choices.iter().map(|c| tr(c)).collect(),
            }).collect()), "_Next"),
            _ => continue,
        };
        steps.push(Step { title: title(i), page: Some(i), body, next: button(next) });
    }
    let later: Vec<_> = s.requires.iter().filter(|r| r.later && crate::settings::fits(&r.only_on, amiga)).collect();
    let needed = later.iter().any(|r| !r.optional);
    let what = |r: &crate::settings::Requires| r.library.clone().or(r.file.clone()).unwrap_or_default();
    if !later.is_empty() {
        let mut l = vec![Line::Title(text(tr("Missing files"))), Line::Text(text(if needed { fill(&tr("%.200s needs these files, which this Amiga doesn't have:"), &[name]) } else { tr("This Amiga doesn't have these files:") }))];
        for r in &later {
            let mut t = text(match &r.version { Some(v) => fill(&tr("%.200s %.20s or newer"), &[&what(r), v]), None => what(r) });
            if let Some(n) = &r.note { t[0].text += ": "; t.extend(pages::inline(n).map(|b| spans(&b)).unwrap_or_default()) }
            l.push(Line::Item(t));
        }
        l.push(Line::Text(text(fill(&tr(if needed { "You can install %.200s now, but you can't use it before these files are there." } else { "You can install %.200s now. Only what needs these files won't work before they are there." }), &[name]))));
        l.push(Line::Text(text(tr("If you agree, the installation continues anyway, and you install the missing files yourself later."))));
        steps.push(Step { title: tr("Missing files"), page: None, body: Body::Text(l), next: button("I _agree") });
    }
    if (0..s.components.len()).any(|i| !fixed(i) && fits(i)) {
        let list = s.components.iter().enumerate().map(|(i, c)| Part {
            name: tr(&c.name), size: size(part(i).1, &tr), chosen: chosen.contains(&i), fixed: fixed(i) || !fits(i),
            about: if !fits(i) { fill(&tr("Only for: %.150s"), &[&crate::settings::amigas(&c.only_on)]) } else if !c.description.is_empty() { tr(&c.description) } else if c.required { tr("Always installed") } else { String::new() },
        }).collect();
        steps.push(Step { title: tr("Components"), page: None, body: Body::Parts(["Component", "Size", "Description"].map(tr), list), next: button("_Next") });
    }
    let own: Vec<_> = s.components.iter().filter_map(|c| Some((c, c.drawer.as_ref()?))).collect();
    let ask = matches!(&s.package.backups, Backups::Word(_));
    if place.is_none() || !own.is_empty() || ask {
        let mut rows = Vec::new();
        if place.is_none() {
            rows.push(Row::Label(match &s.part_of { Some(h) => fill(&tr("The drawer that %.100s is in:"), &[&h.name]), None => tr("Install it in this drawer:") }));
            rows.push(Row::Drawer(drawer.clone()));
        }
        for (c, d) in &own { rows.push(Row::Label(fill(&tr("Drawer for %.100s:"), &[&tr(&c.name)]))); rows.push(Row::Drawer(d.to_string())) }
        if ask {
            rows.push(Row::Label(tr("Files that are replaced or removed:")));
            rows.push(Row::Choice(tr("Keep them beside the new ones")));
            rows.push(Row::Label(tr("Drawer for them:")));
            rows.push(Row::Drawer(format!("Work:{}", tr("Replaced files"))));
        }
        rows.push(Row::Label(fill(&tr("It needs %s."), &[&bytes])));
        steps.push(Step { title: tr("Drawer"), page: None, body: Body::Drawer(rows), next: button("_Next") });
    }
    if s.only_drawer() {
        let mut l = vec![Line::Title(text(tr("Uninstalling"))), Line::Text(text(fill(&tr("To uninstall %.200s later, delete its drawer:"), &[name]))), Line::Item(text(drawer.clone())),
            Line::Text(text(tr("It has no uninstaller, because everything it installs is in this drawer. Only a small record of the installation stays in SYS:Alpaca. It does no harm.")))];
        if !s.settings.is_empty() {
            l.push(Line::Text(text(tr("Your settings and saved files are in this drawer too. If you want to keep them, first copy these to another place:"))));
            l.extend(s.settings.iter().map(|x| Line::Item(text(x.path.trim_start_matches("{drawer}/").trim_end_matches('/').into()))));
        }
        steps.push(Step { title: tr("Uninstalling"), page: None, body: Body::Text(l), next: button("_Next") });
    }
    let mut l = vec![Line::Title(text(fill(&tr("Ready to install %s %s"), &[name, &s.package.version]))), Line::Text(text(fill(&tr("Drawer: %s"), &[&drawer])))];
    if s.components.len() > 1 { for i in &chosen { let c = &s.components[*i]; l.push(Line::Item(text(match &c.drawer { Some(d) => format!("{}: {d}", tr(&c.name)), None => tr(&c.name) }))) } }
    l.push(Line::Gap);
    l.push(Line::Text(text(fill(&tr("Files: %lu new, %lu replaced, %lu removed. %s will be written."), &[&count.to_string(), "0", "0", &bytes]))));
    l.push(Line::Text(text(tr("Nothing has been changed yet. If something goes wrong or you stop the installation, everything is put back as it was."))));
    steps.push(Step { title: tr("Ready"), page: None, body: Body::Text(l), next: button("_Install") });
    let legal = s.pages.iter().position(|p| p.kind == PageKind::Progress);
    steps.push(Step { title: tr("Installing"), page: legal, body: Body::Work(tr("Installing"), legal.map(|i| page(s.pages[i].file.as_deref().unwrap_or(""))).unwrap_or_default()), next: button("_Next") });
    let last = s.pages.iter().position(|p| p.kind == PageKind::Finish);
    let mut l = last.map(|i| page(s.pages[i].file.as_deref().unwrap_or(""))).unwrap_or_else(|| vec![Line::Title(text(tr("Installation complete")))]);
    // Where it is comes after the first heading, or at the top.
    let head = l.iter().position(|x| matches!(x, Line::Title(_) | Line::Heading(_))).map_or(0, |i| i + 1);
    let where_to = match &s.package.place { Some(p) if p.starts_with("SYS:Documentation") => "%.200s has been installed. The documents are in %.1800s", Some(_) => "%.200s has been installed. Its own drawer is %.1800s", None => "%.200s has been installed in %.1800s" };
    l.insert(head, Line::Text(text(fill(&tr(where_to), &[name, &drawer]))));
    if !later.is_empty() {
        l.push(Line::Heading(text(tr(if needed { "Before you can use it" } else { "Missing files" }))));
        l.push(Line::Text(text(tr("Please install these files, which are still missing:"))));
        l.extend(later.iter().map(|r| Line::Item(text(what(r)))));
    }
    steps.push(Step { title: last.map(title).unwrap_or_else(|| tr("Finished")), page: last, body: Body::Text(l), next: button("C_lose") });
    p.problems.extend(problems);
    p.problems.extend(extra);
    p.levels = crate::flow::levels(s, s.scripts.file.as_ref().and_then(|f| read(&root.at(f)).ok()).as_deref(), &steps, &tr);
    p.steps = steps;
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The texts here are those of the runtime, so the preview can't say something else than the installer.
    #[test]
    fn the_words_are_those_of_the_runtime() {
        let known = language::own("de");
        let here = include_str!("preview.rs").split("#[cfg(test)]").next().unwrap();
        let mut n = 0;
        for t in here.split('"').skip(1).step_by(2).filter(|t| t.len() > 3 && t.starts_with(|c: char| c.is_ascii_uppercase() || c == '_' || c == '%') && !t.contains("{}") && !t.contains("Work:") && !t.starts_with("SYS:")) {
            assert!(known.contains_key(t), "the runtime doesn't say \"{t}\"");
            n += 1;
        }
        assert!(n > 30, "{n}");
        assert_eq!(fill("%.200s: %lu %%, %s.", &["a", "5", "b"]), "a: 5 %, b.");
    }
}
