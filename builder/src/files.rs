//! Finds the files, and gives each its AmigaOS name, protection bits and date.
use crate::os::{At, Show};
use crate::actions::PLACES;
use crate::icon::{self, Icon, Type};
use crate::settings::{Choice, Replace, Restart, Settings, amiga_date};
use globset::GlobBuilder;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug)]
pub struct Entry {
    /// The number of its component.
    pub component: usize,
    pub from: PathBuf,
    pub name: Vec<u8>,
    pub comment: Vec<u8>,
    pub protection: u32,
    pub date: u32,
    pub restart: Restart,
    pub replace: Replace,
    /// What uninstalling does with it, and why.
    pub choice: Option<(Choice, String)>,
    /// The Amigas it is for, or empty.
    pub only_on: Vec<String>,
    pub data: Vec<u8>,
}

/// A text for the user. It stays UTF-8, and the runtime converts it to what the user's Amiga can show.
pub fn shown(s: &str) -> Result<Vec<u8>, String> {
    if let Some(c) = s.chars().find(|c| c.is_control()) { return Err(format!("\"{s}\" contains a control character: {c:?}")) }
    Ok(s.as_bytes().to_vec())
}

/// A name or a line for AmigaOS itself, in ISO 8859-1.
pub fn amiga_text(s: &str) -> Result<Vec<u8>, String> {
    s.chars()
        .map(|c| match c as u32 {
            32..=126 | 160..=255 => Ok(c as u8),
            _ => Err(format!("\"{s}\" contains a character that AmigaOS can't show: {c:?}")),
        })
        .collect()
}

/// One name inside a path.
pub fn check_part(s: &str) -> Result<Vec<u8>, String> {
    let b = amiga_text(s)?;
    if b.is_empty() || s.contains([':', '/', '\\']) {
        return Err(format!("\"{s}\" isn't a valid file or drawer name"));
    }
    if b.len() > 107 {
        return Err(format!("\"{s}\" is longer than 107 characters"));
    }
    Ok(b)
}

pub fn protection(text: &str) -> Result<u32, String> {
    let mut bits = 0x0f; // the rwed bits are set when the action is forbidden
    for c in text.chars().filter(|c| *c != '-') {
        let i = "dewrapsh".find(c).ok_or(format!("protect \"{text}\": use letters from hsparwed"))?;
        if i < 4 { bits &= !(1 << i) } else { bits |= 1 << i }
    }
    Ok(bits)
}

/// Programs can be executed, AmigaDOS scripts get the script bit, the rest is plain data.
pub fn default_protection(name: &[u8], data: &[u8]) -> u32 {
    let start = data[..data.len().min(8)].to_ascii_lowercase();
    if start.starts_with(b"\x7felf") || start.starts_with(&[0, 0, 3, 0xf3]) {
        return 0; // rwed
    }
    let script = start.starts_with(b".key") || start.starts_with(b".bra") || name.to_ascii_lowercase().ends_with(b".script");
    if script { 0x42 } else { 0x02 } // srw-d, rw-d
}

/// AmigaOS ignores capitals in names, in accented letters too.
fn fold(name: &[u8]) -> Vec<u8> {
    name.iter().map(|&b| if b.is_ascii_uppercase() || (0xc0..=0xde).contains(&b) && b != 0xd7 { b + 32 } else { b }).collect()
}

pub fn collect(s: &Settings, root: &Path) -> Result<Vec<Entry>, String> {
    let date = s.package.date.as_ref().map(amiga_date).transpose()?;
    // The versions of a file for different Amigas have the same name, and stay in the order of the settings.
    let mut all: BTreeMap<Vec<u8>, Vec<Entry>> = BTreeMap::new();
    for (component, c) in s.components.iter().enumerate() {
        for f in &c.files {
            let whom = |e: String| format!("component \"{}\": {e}", c.id);
            let mut to = Vec::new();
            let rest = if let Some(rest) = f.to.strip_prefix("{drawer}") {
                if !rest.is_empty() && !rest.starts_with('/') {
                    return Err(whom(format!("to = \"{}\": put a / after {{drawer}}", f.to)));
                }
                rest
            } else if let Some(rest) = f.to.strip_prefix("{component}") {
                if c.drawer.is_none() { return Err(whom("{component} needs a drawer in this [[component]]".into())) }
                if !rest.is_empty() && !rest.starts_with('/') { return Err(whom(format!("to = \"{}\": put a / after {{component}}", f.to))) }
                to.extend(format!("{{{}}}/", c.id).bytes());
                rest
            } else {
                let place = f.to.find(':').map(|i| &f.to[..=i]).and_then(|p| PLACES.iter().find(|q| q.eq_ignore_ascii_case(p)));
                let place = place.ok_or_else(|| whom(format!("to = \"{}\": use {{drawer}} or one of {}", f.to, PLACES.join(" "))))?;
                to.extend(place.bytes());
                &f.to[place.len()..]
            };
            for part in rest.split('/').filter(|p| !p.is_empty()) {
                to.extend(check_part(part).map_err(whom)?);
                to.push(b'/');
            }
            if f.uninstall.is_some() && !to.contains(&b':') { return Err(whom(format!("to = \"{}\": uninstall is only for files outside the program's own drawer. What is in it goes with the program", f.to))) }
            if f.reason.is_some() && f.uninstall.is_none() { return Err(whom("reason needs uninstall = \"ask\", \"keep\" or \"remove\"".into())) }
            let given = f.protect.as_deref().map(protection).transpose().map_err(whom)?;
            let comment = amiga_text(&f.comment).map_err(whom)?;
            if comment.len() > 79 {
                return Err(whom(format!("the comment \"{}\" is longer than 79 characters", f.comment)));
            }
            let mut found = 0;
            for (from, parts) in find(root, &f.from, &|| false).map_err(whom)? {
                let mut name = to.clone();
                for (i, part) in parts.iter().enumerate() {
                    if i > 0 { name.push(b'/') }
                    name.extend(check_part(part).map_err(whom)?);
                }
                if !name.contains(&b':') && (matches!(f.replace, Some(Replace::Older)) || f.replace == Some(Replace::Never) && !f.to.starts_with("{component}")) {
                    return Err(whom("replace: in the program's own drawer it can only be \"always\", and in a component's drawer \"always\" or \"never\". Without it, the installer stops at a file of somebody else".into()));
                }
                if f.restart == Restart::Warm && fold(&name).starts_with(&fold(b"SYS:Kickstart/")) {
                    return Err(whom("restart = \"warm\": only a cold restart loads the files in SYS:Kickstart again".into()));
                }
                let err = |e: std::io::Error| format!("{}: {e}", from.show());
                let data = std::fs::read(&from).map_err(err)?;
                let date = match date {
                    Some(d) => d,
                    None => {
                        let t = from.metadata().and_then(|m| m.modified()).map_err(err)?;
                        t.duration_since(UNIX_EPOCH).ok().and_then(|t| t.as_secs().checked_sub(252_460_800)).and_then(|t| u32::try_from(t).ok()).unwrap_or(0)
                    }
                };
                let protection = given.unwrap_or_else(|| default_protection(&name, &data));
                let key = fold(&name);
                let e = Entry { component, from: from.clone(), name, comment: comment.clone(), protection, date, restart: if f.restart == Restart::Auto && s.package.restart == Restart::None { Restart::None } else { f.restart }, replace: f.replace.unwrap_or(Replace::Older), choice: f.uninstall.map(|c| (c, f.reason.clone().unwrap_or_default())), only_on: f.only_on.clone(), data };
                let same = all.entry(key).or_default();
                for old in same.iter() {
                    let both = format!("{} and {}", old.from.show(), from.show());
                    if old.only_on.is_empty() && e.only_on.is_empty() { return Err(whom(format!("{both} would get the same name on AmigaOS"))) }
                    if let Some(w) = e.only_on.iter().find(|w| old.only_on.contains(w)) { return Err(whom(format!("{both} would get the same name on AmigaOS, and both have only_on = \"{w}\""))) }
                    if old.component != component { return Err(whom(format!("{both} are versions of one file, so they have to be in the same component"))) }
                }
                same.push(e);
                found += 1;
            }
            if found == 0 {
                return Err(whom(format!("no file matches from = \"{}\"", f.from)));
            }
        }
    }
    // A file can't have the name of a drawer that another file needs.
    for (key, e) in &all {
        for (i, _) in key.iter().enumerate().filter(|(_, b)| **b == b'/') {
            if let Some(f) = all.get(&key[..i]) {
                return Err(format!("{} would have the same name as the drawer of {}", f[0].from.show(), e[0].from.show()));
            }
        }
    }
    Ok(all.into_values().flatten().collect())
}

/// The picture of an icon that Alpaca brings.
pub fn builtin(png: &'static [u8]) -> Result<crate::icon::Picture, String> {
    let r = crate::pages::decode(std::io::Cursor::new(png), Path::new("built in"))?;
    let (w, h) = r.picture.unwrap_or_default();
    Ok(crate::icon::Picture(w.into(), h.into(), r.data))
}

/// The icons from the settings, and one that uninstalls.
pub fn add_icons(s: &Settings, root: &Path, files: &mut Vec<Entry>) -> Result<(), String> {
    let date = match &s.package.date { Some(d) => amiga_date(d)?, None => files.iter().map(|f| f.date).max().unwrap_or(0) };
    let mut add = |component: usize, name: Vec<u8>, protection: u32, data: Vec<u8>| -> Result<(), String> {
        if files.iter().any(|f| fold(&f.name) == fold(&name)) {
            return Err(format!("{} is made by an [[icon]] or by Alpaca, so it can't be one of the files", String::from_utf8_lossy(&name)));
        }
        files.push(Entry { component, from: PathBuf::new(), name, comment: Vec::new(), protection, date, restart: Restart::Auto, replace: Replace::Older, choice: None, only_on: Vec::new(), data });
        Ok(())
    };
    for i in &s.icons {
        let whom = |e: String| format!("icon for \"{}\": {e}", i.of);
        let place = PLACES.iter().find(|p| i.of.starts_with(**p));
        let rest = place.and_then(|p| i.of.strip_prefix(p)).or(i.of.strip_prefix("{drawer}")).ok_or_else(|| whom(format!("it has to start with {{drawer}} or one of {}", PLACES.join(" "))))?;
        if rest.is_empty() && place.is_some() { return Err(whom("say which file or drawer".into())) }
        let mut name = place.map(|p| p.as_bytes().to_vec()).unwrap_or_default();
        for part in rest.split('/').skip(place.is_none() as usize) {
            if !name.is_empty() && !name.ends_with(b":") { name.push(b'/') }
            name.extend(check_part(part).map_err(whom)?);
        }
        if rest.is_empty() { name.extend(b"{drawer}") } // its icon lies beside it, not in it
        let kind = i.kind.unwrap_or(if rest.is_empty() { Type::Drawer } else { Type::Tool });
        if kind == Type::Project && i.tool.is_empty() { return Err(whom("a project needs a tool, for example tool = \"SYS:Utilities/MultiView\"".into())) }
        if rest.is_empty() != (kind == Type::Drawer) && rest.is_empty() { return Err(whom("{drawer} is a drawer".into())) }
        name.extend(b".info");
        let component = match &i.component { None => 0xffff, Some(c) => s.components.iter().position(|x| x.id == *c).ok_or_else(|| whom(format!("there is no component \"{c}\"")))? };
        if i.picture.to_ascii_lowercase().ends_with(".info") {   // a finished icon, which stays as it is
            if i.selected.is_some() || i.kind.is_some() || !i.tool.is_empty() || !i.tooltypes.is_empty() || i.stack.is_some() { return Err(whom("a .info file has its own type, tool, tooltypes and stack".into())) }
            let data = std::fs::read(root.at(&i.picture)).map_err(|e| whom(format!("{}: {e}", i.picture)))?;
            if !data.starts_with(&[0xe3, 0x10]) { return Err(whom(format!("{} is not an icon", i.picture))) }
            add(component, name, 2, data)?;
            continue;
        }
        let icon = Icon {
            kind, picture: icon::load(&root.at(&i.picture)).map_err(whom)?, selected: i.selected.as_ref().map(|f| icon::load(&root.at(f))).transpose().map_err(whom)?,
            tool: &i.tool, tooltypes: &i.tooltypes, stack: i.stack.unwrap_or(65536),
        };
        add(component, name, 2, icon::make(&icon).map_err(whom)?)?;
    }
    // A program that is used from Workbench is uninstalled from there too.
    if s.by_alpaca() && s.package.uninstall_icon.unwrap_or(!s.icons.is_empty()) {
        let icon = Icon { kind: Type::Project, picture: builtin(crate::UNINSTALL)?, selected: None, tool: "SYS:Alpaca/Alpaca", tooltypes: &[], stack: 131072 };
        add(0xffff, b"Uninstall".to_vec(), 2, format!("alpaca-uninstall {}\n", s.package.id).into_bytes())?;
        add(0xffff, b"Uninstall.info".to_vec(), 2, icon::make(&icon)?)?;
    }
    Ok(())
}

/// Files that match, each with its path below the last folder named without a pattern.
/// `*` stays in one folder and `**` goes into folders. stop: asked for each file, for a window where the pattern has changed meanwhile.
pub fn find(root: &Path, pattern: &str, stop: &dyn Fn() -> bool) -> Result<Vec<(PathBuf, Vec<String>)>, String> {
    let pattern = pattern.replace('\\', "/");
    let parts: Vec<&str> = pattern.split('/').collect();
    let fixed = parts[..parts.len() - 1].iter().take_while(|p| !p.contains(['*', '?', '[', '{'])).count();
    let base = root.at(parts[..fixed].join("/"));
    let tail = parts[fixed..].join("/");
    let glob = GlobBuilder::new(&tail).literal_separator(true).build().map_err(|e| e.to_string())?.compile_matcher();
    if !base.exists() { return Err(format!("from = \"{pattern}\": there is no {}", base.show())) }
    let mut out = Vec::new();
    for e in walkdir::WalkDir::new(&base).sort_by_file_name() {
        if stop() { return Err("stopped".into()) }
        let e = e.map_err(|e| format!("from = \"{pattern}\": {e}"))?;
        if !e.file_type().is_file() { continue }
        let below = e.path().strip_prefix(&base).unwrap();
        let names: Option<Vec<String>> = below.iter().map(Show::valid).collect();
        let names = names.ok_or(format!("{}: the name isn't valid text", e.path().show()))?;
        if glob.is_match(names.join("/")) { out.push((e.path().to_path_buf(), names)) }
    }
    Ok(out)
}
