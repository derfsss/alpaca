//! alpaca.toml. An unknown setting is an error, so a typing mistake is never ignored.
use crate::files::{amiga_text, check_part};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub package: Package,
    #[serde(default)]
    pub look: Look,
    #[serde(default, rename = "page")]
    pub pages: Vec<Page>,
    #[serde(default, rename = "component")]
    pub components: Vec<Component>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub drawer: String,
    /// Given to every file. Without it each file keeps its own date.
    pub date: Option<toml::value::Datetime>,
}

#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub banner: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    Text = 1,
    Licence = 2,
    /// Shown at the end, when everything is installed.
    Finish = 3,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Page {
    #[serde(rename = "type")]
    pub kind: PageKind,
    pub file: String,
    pub title: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The user can't leave it out.
    #[serde(default)]
    pub required: bool,
    /// Whether an optional component is chosen at first.
    #[serde(default = "yes")]
    pub selected: bool,
    pub files: Vec<Files>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Files {
    pub from: String,
    #[serde(default = "drawer")]
    pub to: String,
    pub protect: Option<String>,
    #[serde(default)]
    pub comment: String,
}

fn yes() -> bool {
    true
}

fn drawer() -> String {
    "{drawer}".into()
}

pub fn read(path: &Path) -> Result<Settings, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn parse(text: &str) -> Result<Settings, String> {
    let s: Settings = toml::from_str(text).map_err(|e| e.to_string())?;
    let p = &s.package;
    if p.id.is_empty() || !p.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b)) {
        return Err(format!("package.id \"{}\": use only a-z, 0-9, dots and hyphens, for example org.example.mygame", p.id));
    }
    // The id is also the name of the record on the Amiga, next to the names Alpaca gives to old files.
    if p.id.len() > 100 || p.id.starts_with("alpaca-old-") {
        return Err(format!("package.id \"{}\": it can't be longer than 100 characters or start with alpaca-old-", p.id));
    }
    if !is_version(&p.version) {
        return Err(format!("package.version \"{}\": AmigaOS versions are major.minor and start at 1.1", p.version));
    }
    if p.name.is_empty() {
        return Err("package.name is empty".into());
    }
    amiga_text(&p.name)?;
    check_part(&p.drawer)?;
    if s.components.is_empty() {
        return Err("there is no [[component]], so nothing would be installed".into());
    }
    if s.pages.iter().filter(|p| p.kind == PageKind::Finish).count() > 1 {
        return Err("there can be only one page of type \"finish\"".into());
    }
    let mut seen = std::collections::HashSet::new();
    for c in &s.components {
        if !seen.insert(&c.id) {
            return Err(format!("two components have the id \"{}\"", c.id));
        }
        if c.id.is_empty() || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || c.id == "all" {
            return Err(format!("component id \"{}\": use only a-z, 0-9 and hyphens, and not \"all\"", c.id));
        }
        amiga_text(&c.name)?;
        amiga_text(&c.description)?;
        if c.files.is_empty() {
            return Err(format!("component \"{}\" has no files", c.id));
        }
    }
    Ok(s)
}

fn is_version(v: &str) -> bool {
    let part = |s: &str| !s.is_empty() && !s.starts_with('0') && s.len() < 6 && s.bytes().all(|b| b.is_ascii_digit());
    v.split_once('.').is_some_and(|(a, b)| part(a) && part(b))
}

/// Seconds since 1 January 1978, as AmigaOS counts them.
pub fn amiga_date(d: &toml::value::Datetime) -> Result<u32, String> {
    let date = d.date.ok_or("package.date needs a day, for example 2026-12-26")?;
    let (y, m, day) = (date.year as i64, date.month as i64, date.day as i64);
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 + (m2 * 306 + 5) / 10 + day - 1 - 722_390;
    let t = d.time.map_or(0, |t| t.hour as i64 * 3600 + t.minute as i64 * 60 + t.second as i64);
    u32::try_from(days * 86400 + t).map_err(|_| "package.date must be between 1978 and 2114".into())
}
