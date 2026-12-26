//! Finds the files, and gives each its AmigaOS name, protection bits and date.
use crate::settings::{Settings, amiga_date};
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
    pub data: Vec<u8>,
}

/// AmigaOS uses one byte for each letter (ISO 8859-1).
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
    let mut all: BTreeMap<Vec<u8>, Entry> = BTreeMap::new();
    for (component, c) in s.components.iter().enumerate() {
        for f in &c.files {
            let whom = |e: String| format!("component \"{}\": {e}", c.id);
            let rest = f.to.strip_prefix("{drawer}").ok_or_else(|| whom(format!("to = \"{}\": only places inside {{drawer}} work so far", f.to)))?;
            if !rest.is_empty() && !rest.starts_with('/') {
                return Err(whom(format!("to = \"{}\": put a / after {{drawer}}", f.to)));
            }
            let mut to = Vec::new();
            for part in rest.split('/').skip(1).filter(|p| !p.is_empty()) {
                to.extend(check_part(part).map_err(whom)?);
                to.push(b'/');
            }
            let given = f.protect.as_deref().map(protection).transpose().map_err(whom)?;
            let comment = amiga_text(&f.comment).map_err(whom)?;
            if comment.len() > 79 {
                return Err(whom(format!("the comment \"{}\" is longer than 79 characters", f.comment)));
            }
            let mut found = 0;
            for (from, parts) in find(root, &f.from).map_err(whom)? {
                let mut name = to.clone();
                for (i, part) in parts.iter().enumerate() {
                    if i > 0 { name.push(b'/') }
                    name.extend(check_part(part).map_err(whom)?);
                }
                let err = |e: std::io::Error| format!("{}: {e}", from.display());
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
                let e = Entry { component, from: from.clone(), name, comment: comment.clone(), protection, date, data };
                if let Some(old) = all.insert(key, e) {
                    return Err(whom(format!("{} and {} would get the same name on AmigaOS", old.from.display(), from.display())));
                }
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
                return Err(format!("{} would have the same name as the drawer of {}", f.from.display(), e.from.display()));
            }
        }
    }
    Ok(all.into_values().collect())
}

/// Files that match, each with its path below the last folder named without a pattern.
/// `*` stays in one folder and `**` goes into folders.
fn find(root: &Path, pattern: &str) -> Result<Vec<(PathBuf, Vec<String>)>, String> {
    let pattern = pattern.replace('\\', "/");
    let parts: Vec<&str> = pattern.split('/').collect();
    let fixed = parts[..parts.len() - 1].iter().take_while(|p| !p.contains(['*', '?', '[', '{'])).count();
    let base = root.join(parts[..fixed].join("/"));
    let tail = parts[fixed..].join("/");
    let glob = GlobBuilder::new(&tail).literal_separator(true).build().map_err(|e| e.to_string())?.compile_matcher();
    let mut out = Vec::new();
    for e in walkdir::WalkDir::new(&base).sort_by_file_name() {
        let e = e.map_err(|e| format!("from = \"{pattern}\": {e}"))?;
        if !e.file_type().is_file() { continue }
        let below = e.path().strip_prefix(&base).unwrap();
        let names: Option<Vec<String>> = below.iter().map(|p| p.to_str().map(String::from)).collect();
        let names = names.ok_or(format!("{}: the name isn't valid text", e.path().display()))?;
        if glob.is_match(names.join("/")) { out.push((e.path().to_path_buf(), names)) }
    }
    Ok(out)
}
