//! Well-known licences: their official texts, and what each of them asks for. builder/known.py gets the texts from their publishers.
use crate::os::At;
use crate::files::{Entry, amiga_text, check_part};
use crate::settings::{Licence, Page, Replace, Restart, Settings, amiga_date};
use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;

/// A line of licences/index.toml.
#[derive(Deserialize, Debug)]
pub struct Known {
    pub id: String,
    pub name: String,
    pub version: String,
    pub by: String,
    /// The date in the licence itself, or nothing.
    pub published: String,
    pub url: String,
    #[serde(default)]
    pub page: bool,
    /// Where this copy is from, while the publisher's site can't be reached.
    #[serde(default)]
    pub via: String,
    pub sha256: String,
    /// When the text was read there.
    pub read: String,
    pub changed: String,
    #[serde(skip)]
    pub text: &'static str,
}

macro_rules! texts { ($($id:literal)*) => { [$(($id, include_str!(concat!("../licences/", $id, ".txt")))),*] } }
static TEXTS: [(&str, &str); 17] = texts!("GPL-2.0" "LGPL-2.1" "GPL-3.0" "LGPL-3.0" "AGPL-3.0" "MPL-2.0" "Apache-2.0" "MIT" "BSD-2-Clause" "BSD-3-Clause" "ISC" "Zlib" "BSL-1.0" "Unlicense" "CC0-1.0" "CC-BY-4.0" "CC-BY-SA-4.0");

/// All of them, in the order of the index.
pub fn all() -> &'static [Known] {
    #[derive(Deserialize)]
    struct Index { licence: Vec<Known> }
    static ALL: OnceLock<Vec<Known>> = OnceLock::new();
    ALL.get_or_init(|| {
        let i: Index = toml::from_str(include_str!("../licences/index.toml")).expect("licences/index.toml");
        i.licence.into_iter().filter_map(|mut k| { k.text = TEXTS.iter().find(|t| t.0 == k.id)?.1; Some(k) }).collect()
    })
}

impl Known {
    fn gnu(&self) -> bool { self.by == "Free Software Foundation" }
    /// "GNU General Public License 3"
    pub fn title(&self) -> String { format!("{} {}", self.name, self.version).trim_end().into() }
    /// Its text is so short that the year and the holder stand in it.
    fn short(&self) -> bool { self.text.contains("@COPYRIGHT@") }
    /// It has to say whether later versions of the licence are allowed too.
    pub fn asks_later(&self) -> bool { self.gnu() }
    pub fn asks_copyright(&self) -> bool { !["CC0-1.0", "Unlicense", "BSL-1.0", "MPL-2.0"].contains(&self.id.as_str()) }
    /// Who gets the program has to be told where its source code is.
    pub fn asks_source(&self) -> bool { self.gnu() || self.id == "MPL-2.0" }
    /// It can have a NOTICE file, which goes with it.
    pub fn has_notice(&self) -> bool { self.id == "Apache-2.0" }
    /// Where the text is from, in one line.
    pub fn origin(&self) -> String {
        let site = self.url.split('/').nth(2).unwrap_or_default();
        let copy = self.via.split('/').nth(4).map(|p| format!("Copy from {p} on GitHub, taken on {}. Not yet compared with {}", self.read, site.trim_start_matches("www.")));
        if let Some(c) = copy { return format!("{}. {c}", self.published) }
        format!("{}{}Text from {}, read on {}", self.published, if self.published.is_empty() { "" } else { ". " }, site.strip_prefix("www.").unwrap_or(site), self.read)
    }
}

/// The licence with this name, and whether later versions are allowed too. The names are those of SPDX, such as GPL-3.0-or-later.
pub fn find(name: &str) -> Result<(&'static Known, bool), String> {
    let (id, later) = name.strip_suffix("-or-later").map(|n| (n, Some(true))).or(name.strip_suffix("-only").map(|n| (n, Some(false)))).unwrap_or((name, None));
    let k = all().iter().find(|k| k.id.eq_ignore_ascii_case(id)).ok_or_else(|| format!("known = \"{name}\": there is no such licence. \"alpaca licences\" lists them. For another one, use file"))?;
    if k.asks_later() && later.is_none() { return Err(format!("known = \"{name}\": say {id}-or-later, or {id}-only if later versions of the licence aren't allowed")) }
    if !k.asks_later() && later.is_some() { return Err(format!("known = \"{name}\": it is only called {id}")) }
    Ok((k, later == Some(true)))
}

/// What the settings say about a licence, of a page or of somebody else's code.
#[derive(Clone, Copy)]
pub struct Terms<'a> {
    pub known: &'a str,
    /// The program or the code that it is for.
    pub of: &'a str,
    pub copyright: Option<&'a str>,
    pub source: Option<&'a str>,
    pub notice: Option<&'a str>,
    pub copy: Option<&'a str>,
}
pub fn of_page<'a>(p: &'a Page, s: &'a Settings) -> Option<Terms<'a>> {
    Some(Terms { known: p.known.as_deref()?, of: &s.package.name, copyright: p.copyright.as_deref(), source: p.source.as_deref(), notice: p.notice.as_deref(), copy: p.copy.as_deref() })
}
pub fn of_licence(l: &Licence) -> Option<Terms<'_>> {
    Some(Terms { known: l.known.as_deref()?, of: &l.name, copyright: l.copyright.as_deref(), source: l.source.as_deref(), notice: l.notice.as_deref(), copy: l.copy.as_deref() })
}
pub fn terms(s: &Settings) -> impl Iterator<Item = Terms<'_>> { s.pages.iter().filter_map(|p| of_page(p, s)).chain(s.licences.iter().filter_map(of_licence)) }

fn full(t: Option<&str>) -> Option<&str> { t.map(str::trim).filter(|t| !t.is_empty()) }

impl Terms<'_> {
    /// What the licence asks for and the settings don't say: the setting, and why.
    pub fn missing(&self) -> Result<Vec<(&'static str, String)>, String> {
        let (k, _) = find(self.known)?;
        let mut l = Vec::new();
        let year = |c: &str| c.split(|c: char| !c.is_ascii_digit()).any(|n| n.len() == 4) && c.chars().any(char::is_alphabetic);
        match full(self.copyright) {
            Some(c) if !year(c) => l.push(("copyright", format!("copyright \"{c}\": it needs a year and a name, for example 2026 Your Name"))),
            None if k.asks_copyright() => l.push(("copyright", format!("{} needs copyright, for example copyright = \"2026 Your Name\"", self.known))),
            _ => {}
        }
        match full(self.source) {
            Some(s) if !(s.starts_with("https://") || s.starts_with("http://") || s.starts_with("{drawer}/")) || !s.starts_with('{') && s.contains(' ') =>
                l.push(("source", format!("source \"{s}\": use a web address, or a place in the package that starts with {{drawer}}/"))),
            None if k.asks_source() => l.push(("source", format!("{} needs source: where people get the source code. A web address, or a place in the package, such as {{drawer}}/Source", self.known))),
            _ => {}
        }
        Ok(l)
    }
    pub fn check(&self) -> Result<(), String> {
        let (k, _) = find(self.known)?;
        if let Some((_, why)) = self.missing()?.into_iter().next() { return Err(format!("the licence of {}: {why}", self.of)) }
        if self.notice.is_some() && !k.has_notice() { return Err(format!("the licence of {}: only the Apache License has a notice", self.of)) }
        for t in [self.copyright, self.source].into_iter().flatten() { crate::files::shown(t)?; }
        if let Some(c) = self.copy { place(c)?; }
        Ok(())
    }

    /// The complete text: what belongs to this program, and then the licence, word for word. notice: what is in its NOTICE file.
    pub fn text(&self, notice: Option<&str>) -> Result<String, String> {
        let (k, later) = find(self.known)?;
        let c = full(self.copyright);
        if k.short() {
            let title = if k.text.starts_with(&k.name) { String::new() } else { format!("{}\n\n", k.name) };
            return Ok(title + &k.text.replace("@COPYRIGHT@", c.unwrap_or_default()));
        }
        let of = self.of;
        let mut t = String::new();
        if let Some(c) = c { t += &format!("{of}\nCopyright (C) {c}\n\n") }
        match k.id.as_str() {
            _ if k.gnu() => {
                let version = if later { format!("either version {} of the License, or (at your option) any later version", k.version) } else { format!("version {} of the License", k.version) };
                t += &format!("{of} is free software: you can redistribute it and/or modify it under the terms of the {} as published by the Free Software Foundation, {version}.\n\n", k.name);
                t += &format!("{of} is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the {} for more details.\n\n", k.name);
            }
            "MPL-2.0" => t += &format!("{of} is subject to the terms of the Mozilla Public License, v. 2.0.\n\n"),
            "Apache-2.0" => t += &format!("Licensed under the Apache License, Version 2.0 (the \"License\"); you may not use {of} except in compliance with the License. You may obtain a copy of the License at\n\nhttp://www.apache.org/licenses/LICENSE-2.0\n\nUnless required by applicable law or agreed to in writing, software distributed under the License is distributed on an \"AS IS\" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.\n\n"),
            "CC-BY-4.0" | "CC-BY-SA-4.0" => t += &format!("{of} is licensed under {}: {}\n\n", k.title(), k.url.trim_end_matches("legalcode.txt")),
            _ => {}
        }
        if let Some(s) = full(self.source) {
            // Nobody who reads it knows what {drawer} is.
            t += &match s.strip_prefix("{drawer}/") { Some(p) => format!("The source code is in this package. It goes into the program's drawer, as \"{}\".\n\n", p.trim_end_matches('/')), None => format!("The source code: {s}\n\n") }
        }
        if let Some(n) = notice { t += n.trim(); t += "\n\n" }
        t += k.text.trim_start_matches('\n');
        // It is made of additions to the GPL, and says that both have to be there.
        if k.id == "LGPL-3.0" { t += "\n\n"; t += find("GPL-3.0-only")?.0.text.trim_start_matches('\n') }
        Ok(t)
    }
}

/// "{drawer}/Docs/LICENCE" as it is in the package.
pub(crate) fn place(copy: &str) -> Result<Vec<u8>, String> {
    let rest = copy.strip_prefix("{drawer}/").ok_or_else(|| format!("copy \"{copy}\": it has to start with {{drawer}}/"))?;
    Ok(rest.split('/').map(check_part).collect::<Result<Vec<_>, _>>()?.join(&b'/'))
}
/// No line longer than 78 characters.
fn wrapped(t: &str) -> String {
    let mut out = String::new();
    for l in t.lines() {
        let mut n = 0;
        if l.chars().count() <= 78 { out += l } else {
            for w in l.split(' ') {
                let w_len = w.chars().count();
                if n > 0 && n + 1 + w_len > 78 { out.push('\n'); n = 0 } else if n > 0 { out.push(' '); n += 1 }
                out += w;
                n += w_len;
            }
        }
        out.push('\n');
    }
    out
}

/// The licences that are installed as files too, and a look whether the source code is where the settings say.
pub fn add_files(s: &Settings, root: &Path, files: &mut Vec<Entry>) -> Result<(), String> {
    let date = match &s.package.date { Some(d) => amiga_date(d)?, None => files.iter().map(|f| f.date).max().unwrap_or(0) };
    let same = |a: &[u8], b: &[u8]| a.eq_ignore_ascii_case(b);
    for t in terms(s) {
        if let Some(p) = full(t.source).and_then(|p| p.strip_prefix("{drawer}/")) {
            let p = p.trim_end_matches('/').as_bytes();
            if !files.iter().any(|f| f.name.len() >= p.len() && same(&f.name[..p.len()], p) && f.name.get(p.len()).is_none_or(|c| *c == b'/')) {
                return Err(format!("the licence of {}: source is {{drawer}}/{}, but the package has nothing there", t.of, String::from_utf8_lossy(p)));
            }
        }
        let Some(copy) = t.copy else { continue };
        let name = place(copy)?;
        if files.iter().any(|f| same(&f.name, &name)) { return Err(format!("copy \"{copy}\": the package already has a file with this name")) }
        let notice = t.notice.map(|n| std::fs::read_to_string(root.at(n)).map_err(|e| format!("{n}: {e}"))).transpose()?;
        files.push(entry(name, date, &wrapped(&t.text(notice.as_deref())?))?);
    }
    for (file, copy) in s.licences.iter().filter_map(|l| Some((l.file.as_deref()?, l.copy.as_deref()?))) {
        let name = place(copy)?;
        if files.iter().any(|f| same(&f.name, &name)) { return Err(format!("copy \"{copy}\": the package already has a file with this name")) }
        let text = crate::pages::read(&root.at(file)).map_err(|e| format!("{file}: {e}"))?;
        files.push(entry(name, date, &(text.trim_end().to_string() + "\n")).map_err(|e| format!("{file}: {e}"))?);
    }
    Ok(())
}
fn entry(name: Vec<u8>, date: u32, text: &str) -> Result<Entry, String> {
    let text = String::from_utf8(crate::pages::simple_lines(text)?).unwrap();
    let data = text.lines().map(amiga_text).collect::<Result<Vec<_>, _>>()?.join(&b'\n');
    Ok(Entry { component: 0xffff, from: Default::default(), name, comment: Vec::new(), protection: 2, date, restart: Restart::Auto, replace: Replace::Older, choice: None, only_on: Vec::new(), data })
}

/// The installed file with the text of somebody else's licence. The installer then only says where it is, because
/// such texts can be very long and nobody has to agree to them. None if it isn't installed, or not always.
pub fn installed(s: &Settings, root: &Path, files: &[Entry], l: &Licence) -> Option<String> {
    if let Some(c) = &l.copy { return c.strip_prefix("{drawer}/").map(String::from) }
    let same = |p: &Path| std::fs::canonicalize(p).ok();
    let file = same(&root.at(l.file.as_deref()?))?;
    let f = files.iter().find(|f| s.components.get(f.component).is_some_and(|c| c.required) && f.from.file_name() == root.at(l.file.as_deref().unwrap()).file_name() && same(&f.from).as_ref() == Some(&file))?;
    let name = String::from_utf8_lossy(&f.name).into_owned();
    Some(match name.split_once("}/") { Some((_, rest)) => rest.into(), None => name })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn terms(known: &str) -> Terms<'_> { Terms { known, of: "Prog", copyright: Some("2026 Me"), source: Some("https://example.org/src"), notice: None, copy: None } }
    fn name(k: &Known) -> String { if k.asks_later() { format!("{}-or-later", k.id) } else { k.id.clone() } }

    #[test]
    fn the_texts_are_those_of_the_index() {
        assert_eq!(all().len(), TEXTS.len());
        assert_eq!(include_str!("../licences/index.toml").matches("[[licence]]").count(), TEXTS.len());
        for k in all() {
            assert_eq!(crate::format::sha256(k.text.as_bytes()), k.sha256, "{}: run builder/known.py", k.id);
            assert!(k.read.len() == 10 && k.url.starts_with("https://"), "{}", k.id);
            assert_eq!(k.short(), k.page, "{}", k.id);
        }
    }
    /// The page in the installer has every word of the licence, in the same order, and so has the file.
    #[test]
    fn no_word_is_lost() {
        let words = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        for k in all() {
            let n = name(k);
            let text = terms(&n).text(None).unwrap();
            let original = String::from_utf8(crate::pages::simple_lines(k.text).unwrap()).unwrap().replace("@COPYRIGHT@", "2026 Me");
            // Nothing in it is written in another way, apart from quotation marks that an Amiga doesn't have, page breaks for printers, and spaces at the end of a line.
            let same = |t: &str| t.lines().map(|l| l.trim_end().to_string()).collect::<Vec<_>>();
            for (a, b) in same(&original).iter().zip(same(&k.text.replace("@COPYRIGHT@", "2026 Me").replace(['“', '”'], "\"").replace(['‘', '’'], "'").replace('\u{c}', ""))) { assert_eq!(*a, b, "{}", k.id) }
            let page = crate::pages::plain(&text).unwrap();
            let page: String = page.split(|c| *c == b'\n').filter(|l| !l.is_empty()).map(|l| String::from_utf8_lossy(&l[1..]).into_owned() + "\n").collect();
            let file = String::from_utf8(crate::pages::simple_lines(&wrapped(&text)).unwrap()).unwrap();
            for t in [&page, &file] {
                let (all, o) = (words(t), words(&original));
                assert!(all.windows(o.len()).any(|w| w == o), "{}", k.id);
            }
            assert!(file.lines().all(|l| l.chars().count() <= 100 && amiga_text(l).is_ok()), "{}: {:?}", k.id, file.lines().find(|l| amiga_text(l).is_err()));
            assert!(!page.contains("@COPYRIGHT@"));
        }
    }
    #[test]
    fn what_is_asked_for() {
        let ask = |t: Terms| t.missing().unwrap().iter().map(|m| m.0).collect::<Vec<_>>();
        let none = |known| Terms { copyright: None, source: None, ..terms(known) };
        assert_eq!(ask(none("GPL-3.0-only")), ["copyright", "source"]);
        assert_eq!(ask(none("MPL-2.0")), ["source"]);
        assert_eq!(ask(none("MIT")), ["copyright"]);
        assert!(ask(none("CC0-1.0")).is_empty() && ask(terms("GPL-3.0-or-later")).is_empty());
        assert_eq!(ask(Terms { copyright: Some("Me"), source: Some("somewhere"), ..terms("GPL-3.0-only") }), ["copyright", "source"]);
        for wrong in ["GPL-3.0", "MIT-only", "GPL", ""] { assert!(find(wrong).is_err(), "{wrong}") }
        let t = terms("LGPL-3.0-or-later").text(None).unwrap();
        assert!(t.contains("any later version") && t.contains("GNU LESSER") && t.contains("TERMS AND CONDITIONS"));
        assert!(!terms("GPL-3.0-only").text(None).unwrap().split("GNU GENERAL PUBLIC LICENSE").next().unwrap().contains("later"));
        let t = terms("GPL-2.0-only").text(None).unwrap();
        assert!(t.contains(", version 2 of the License.") && t.contains("Version 2, June 1991") && !t.contains("Version 3"));
        assert!(terms("LGPL-2.1-or-later").text(None).unwrap().contains("either version 2.1 of the License"));
        assert!(terms("Apache-2.0").text(Some("Made by Them")).unwrap().contains("Made by Them"));
    }
}
