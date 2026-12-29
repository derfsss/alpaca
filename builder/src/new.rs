//! alpaca new: a folder to start a package from. It can be built at once, and nothing that exists is ever replaced.
use crate::os::{At, Show};
use crate::files::check_part;
use std::path::Path;

macro_rules! file { ($to:literal, $from:literal) => { ($to, include_bytes!(concat!("../", $from)).as_slice()) } }
type Files = &'static [(&'static str, &'static [u8])];

const WELCOME: (&str, &[u8]) = file!("welcome.md", "templates/simple/welcome.md");
const LICENCE: (&str, &[u8]) = file!("licence.txt", "templates/simple/licence.txt");
const SIMPLE: Files = &[
    file!("alpaca.toml", "templates/simple/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("licence.txt", "templates/simple/licence.txt"), file!("files/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const CHOICES: Files = &[
    file!("alpaca.toml", "templates/choices/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("licence.txt", "templates/simple/licence.txt"), file!("files/program/ReadMe", "templates/simple/ReadMe"),
    file!("files/guide/ReadMe", "templates/simple/ReadMe"), file!("files/extras/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const FULL: Files = &[
    file!("alpaca.toml", "templates/full/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("welcome.de.md", "templates/full/welcome.de.md"), file!("texts/de.toml", "templates/full/de.toml"),
    file!("install.lua", "templates/full/install.lua"), file!("licence.txt", "templates/simple/licence.txt"),
    file!("files/program/ReadMe", "templates/simple/ReadMe"), file!("files/guide/ReadMe", "templates/simple/ReadMe"),
    file!("files/extras/ReadMe", "templates/simple/ReadMe"),
    file!("art/installer.png", "art/installer.png"), file!("art/drawer.png", "art/installer.png"),
];
const WORKBENCH: Files = &[
    file!("alpaca.toml", "templates/workbench/alpaca.toml"), WELCOME, LICENCE, file!("files/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const GAME: Files = &[
    file!("alpaca.toml", "templates/game/alpaca.toml"), WELCOME, LICENCE, file!("files/game/ReadMe", "templates/simple/ReadMe"), file!("files/music/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const COMMAND: Files = &[
    file!("alpaca.toml", "templates/command/alpaca.toml"), WELCOME, LICENCE, file!("files/command/@DRAWER@.readme", "templates/simple/ReadMe"), file!("files/guide/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const LIBRARY: Files = &[
    file!("alpaca.toml", "templates/library/alpaca.toml"), WELCOME, LICENCE, file!("files/libs/@DRAWER@.readme", "templates/simple/ReadMe"), file!("files/guide/ReadMe", "templates/simple/ReadMe"), file!("files/sdk/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const PORT: Files = &[
    file!("alpaca.toml", "templates/port/alpaca.toml"), WELCOME, file!("files/program/ReadMe", "templates/simple/ReadMe"), file!("files/source/ReadMe", "templates/simple/ReadMe"), file!("art/drawer.png", "art/installer.png"),
];
const ADDON: Files = &[
    file!("alpaca.toml", "templates/addon/alpaca.toml"), WELCOME, LICENCE, file!("files/ReadMe", "templates/simple/ReadMe"),
];
const DOCUMENTS: Files = &[
    file!("alpaca.toml", "templates/documents/alpaca.toml"), WELCOME, LICENCE, file!("files/ReadMe", "templates/simple/ReadMe"), file!("finish.md", "templates/documents/finish.md"), file!("art/drawer.png", "art/installer.png"),
];
const SUITE: Files = &[
    file!("alpaca.toml", "templates/suite/alpaca.toml"), WELCOME, LICENCE, file!("finish.md", "templates/suite/finish.md"), file!("files/program/ReadMe", "templates/simple/ReadMe"),
    file!("files/commands/@DRAWER@.readme", "templates/simple/ReadMe"), file!("files/examples/ReadMe", "templates/simple/ReadMe"), file!("art/installer.png", "art/installer.png"),
];
pub struct Template { pub name: &'static str, pub title: &'static str, pub about: &'static str, pub files: Files }
/// The first three show what Alpaca can do, and the others are for a kind of software.
pub static TEMPLATES: [Template; 11] = [
    Template { name: "simple", title: "A single program", about: "one program, with a welcome page and a licence", files: SIMPLE },
    Template { name: "choices", title: "A program with optional parts", about: "a program with parts that the user can choose", files: CHOICES },
    Template { name: "full", title: "An example with most features", about: "an example with questions, German texts, icons, an assign, a script and an .lha", files: FULL },
    Template { name: "workbench", title: "A program for Workbench", about: "a program for Workbench", files: WORKBENCH },
    Template { name: "game", title: "A game", about: "a game with saved games and extra data", files: GAME },
    Template { name: "command", title: "A command for the Shell", about: "a command for the Shell", files: COMMAND },
    Template { name: "library", title: "A shared library", about: "a shared library with files for programmers", files: LIBRARY },
    Template { name: "port", title: "A port of a free program", about: "a free program by somebody else, for AmigaOS 4", files: PORT },
    Template { name: "addon", title: "An add-on for another program", about: "something for a program that is there already", files: ADDON },
    Template { name: "documents", title: "Documents", about: "documents, without a program", files: DOCUMENTS },
    Template { name: "suite", title: "A program with Shell commands", about: "a program for Workbench and the Shell commands that belong to it", files: SUITE },
];
fn template(name: &str) -> Result<&'static Template, String> {
    TEMPLATES.iter().find(|t| t.name == name).ok_or_else(|| format!("there is no template \"{name}\". Use one of {}", TEMPLATES.iter().map(|t| t.name).collect::<Vec<_>>().join(", ")))
}

/// Writes the files and returns their names. The program gets the name of the folder.
pub fn new(folder: &Path, template: &str) -> Result<Vec<String>, String> {
    let list = self::template(template)?.files;
    let whole = std::path::absolute(folder).map_err(|e| format!("{}: {e}", folder.show()))?;
    let name = &whole.file_name().and_then(Show::valid).unwrap_or_default();
    // The name goes into a settings file, a script and AmigaDOS names, so it has to be a plain one.
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || name.len() > 25 || !name.chars().all(|c| c.is_ascii_alphanumeric() || " -_.".contains(c)) {
        return Err(format!("\"{name}\": the program gets the name of its folder. Use up to 25 letters, digits, spaces, dots and hyphens, starting with a letter"));
    }
    check_part(name)?;
    let id = name.to_ascii_lowercase().replace([' ', '_'], "-");
    let assign: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    let id = &id;
    let fill = |t: &str| t.replace("@NAME@", name).replace("@ID@", id).replace("@DRAWER@", name).replace("@ASSIGN@", &assign);
    write(folder, list.iter().map(|(to, data)| (fill(to), filled(data, &fill))).collect())
}
fn filled(data: &[u8], fill: &dyn Fn(&str) -> String) -> Vec<u8> { std::str::from_utf8(data).map_or_else(|_| data.to_vec(), |t| fill(&t.replace("\r\n", "\n")).into_bytes()) }
/// Writes all of them, or none if one is there already.
fn write(folder: &Path, files: Vec<(String, Vec<u8>)>) -> Result<Vec<String>, String> {
    if let Some(f) = files.iter().find(|f| folder.at(&f.0).exists()) { return Err(format!("{} exists already, so nothing was written", folder.at(&f.0).show())) }
    for (to, data) in &files {
        let path = folder.at(to);
        let whom = |e: std::io::Error| format!("{}: {e}", path.show());
        std::fs::create_dir_all(path.parent().unwrap()).map_err(whom)?;
        std::fs::File::create_new(&path).and_then(|mut f| std::io::Write::write_all(&mut f, data)).map_err(whom)?;
    }
    Ok(files.into_iter().map(|f| f.0).collect())
}

/// A template in a folder: its settings file, and what it is for or what is wrong with it.
pub struct Found { pub file: std::path::PathBuf, pub name: String, pub about: String, pub wrong: Option<String> }
/// Puts Alpaca's own templates there, each in a folder of its own. Their @NAME@ and the like are filled in when one is used.
pub fn standard(folder: &Path) -> Result<(), String> {
    // Under another name first, so that there is never half of them.
    let part = folder.with_extension("part");
    let _ = std::fs::remove_dir_all(&part);
    let all = TEMPLATES.iter().try_for_each(|t| write(&part.at(t.name), t.files.iter().map(|(to, data)| (to.to_string(), data.to_vec())).collect()).map(|_| ()));
    let r = all.and_then(|_| std::fs::rename(&part, folder).map_err(|e| format!("{}: {e}", folder.show())));
    if r.is_err() { let _ = std::fs::remove_dir_all(&part); }
    r
}
/// Puts Alpaca's templates there that are newer than the folder. known: the names of those that were there once. One that the user
/// has deleted stays away, and nothing is replaced. Gives the names that are known now.
pub fn newer(folder: &Path, known: &[String]) -> Result<Vec<String>, String> {
    for t in TEMPLATES.iter().filter(|t| !known.iter().any(|k| k == t.name) && !folder.at(t.name).exists()) {
        write(&folder.at(t.name), t.files.iter().map(|(to, data)| (to.to_string(), data.to_vec())).collect())?;
    }
    Ok(TEMPLATES.iter().map(|t| t.name.to_string()).collect())
}
/// The templates in this folder: folders with an alpaca.toml, and .toml files alone.
pub fn found(folder: &Path) -> Result<Vec<Found>, String> {
    let whom = |e: std::io::Error| format!("{}: {e}", folder.show());
    let mut l = Vec::new();
    for e in std::fs::read_dir(folder).map_err(whom)? {
        let p = e.map_err(whom)?.path();
        let (file, name) = if p.is_dir() { (p.join("alpaca.toml"), p.file_name()) } else { (p.clone(), p.file_stem()) };
        if !file.is_file() || file.extension().is_none_or(|e| !e.eq_ignore_ascii_case("toml")) { continue }
        let name = name.unwrap_or_default().show();
        let doc = std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|t| crate::edit::Doc::new(&t));
        let own = doc.as_ref().ok().and_then(|d| d.text("package.name")).filter(|n| !n.contains('@')).unwrap_or_default();
        let about = TEMPLATES.iter().find(|t| t.name == name && own.is_empty()).map_or(own, |t| t.title.into());
        l.push(Found { file, name, about, wrong: doc.err().map(|e| e.lines().next().unwrap_or_default().to_string()) });
    }
    l.sort_by_key(|t| t.name.to_lowercase());
    Ok(l)
}
/// The files of such a template, its settings first.
fn files_of(toml: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut l = vec![("alpaca.toml".to_string(), read(toml)?)];
    if toml.file_name().is_some_and(|n| n == "alpaca.toml") { l.extend(below(toml.parent().unwrap(), &|p| p == toml)?) }
    Ok(l)
}
fn read(p: &Path) -> Result<Vec<u8>, String> { std::fs::read(p).map_err(|e| format!("{}: {e}", p.show())) }
/// Everything in this folder, without what is left out.
fn below(root: &Path, without: &dyn Fn(&Path) -> bool) -> Result<Vec<(String, Vec<u8>)>, String> {
    const MOST: u64 = 256 << 20;
    let mut l = Vec::new();
    let mut all = 0;
    for e in walkdir::WalkDir::new(root).sort_by_file_name().into_iter().filter_entry(|e| !without(e.path())) {
        let e = e.map_err(|e| e.to_string())?;
        if !e.file_type().is_file() { continue }
        all += e.metadata().map_err(|e| e.to_string())?.len();
        if all > MOST { return Err(format!("{} is too large for a template: more than {} MB", root.show(), MOST >> 20)) }
        let to = e.path().strip_prefix(root).unwrap().components().map(|c| c.as_os_str().show()).collect::<Vec<_>>().join("/");
        l.push((to, read(e.path())?));
    }
    Ok(l)
}
/// Why a template can't have this name.
pub fn template_name(name: &str) -> Result<(), String> {
    check_part(name)?;
    let odd = name.trim() != name || name.starts_with('.') || name.ends_with('.') || name.chars().any(|c| "<>\"|?*".contains(c) || c.is_control());
    // Windows has no files with these names.
    let first = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&first.as_str()) || first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit());
    if odd || device || name.chars().count() > 60 { return Err(format!("\"{name}\" can't be the name of a folder")) }
    Ok(())
}
/// Copies the package of this settings file into the folder of templates. edited: files as they are in the window, in place of those
/// on the disk. Finished installers stay out, and so do files outside the package's folder: the copy names their complete places.
/// Another template with this name is only replaced if that is wanted, and stays if something goes wrong.
pub fn keep(toml: &Path, edited: Vec<(std::path::PathBuf, Vec<u8>)>, folder: &Path, name: &str, replace: bool) -> Result<std::path::PathBuf, String> {
    template_name(name)?;
    let root = toml.parent().ok_or("the package has no folder")?;
    let settings = edited.iter().find(|e| e.0 == toml).map_or_else(|| read(toml), |e| Ok(e.1.clone()))?;
    let text = String::from_utf8(settings).map_err(|_| "alpaca.toml isn't UTF-8")?;
    let s = crate::settings::parse(&text)?;
    // What alpaca build writes, also for an earlier version.
    let installer = crate::format::installer_name(&s);
    let made = |p: &Path| p.parent() == Some(root) && p.is_file() && p.file_name().is_some_and(|n| n == installer.as_str() || n.show().ends_with("-Install.lha"));
    let hidden = |p: &Path| p != root && p.file_name().is_some_and(|n| n.show().starts_with(".git"));
    let mut files = below(root, &|p| p == toml || p == folder || hidden(p) || made(p))?;
    for (p, data) in edited {
        if p == toml { continue }
        let Ok(to) = p.strip_prefix(root) else { continue };
        let to = to.components().map(|c| c.as_os_str().show()).collect::<Vec<_>>().join("/");
        match files.iter_mut().find(|f| f.0 == to) { Some(f) => f.1 = data, None => files.push((to, data)) }
    }
    files.retain(|f| f.0 != "alpaca.toml");
    files.insert(0, ("alpaca.toml".into(), whole_ways(&text, root).into_bytes()));
    let (to, part, old) = (folder.at(name), folder.join(".new"), folder.join(".old"));
    let whom = |p: &Path, e: std::io::Error| format!("{}: {e}", p.show());
    if (to.exists() || folder.at(format!("{name}.toml")).exists()) && !replace { return Err(format!("there is a template \"{name}\" already")) }
    for p in [&part, &old] { if p.exists() { std::fs::remove_dir_all(p).map_err(|e| whom(p, e))? } }
    let r = write(&part, files).and_then(|_| {
        if to.exists() { std::fs::rename(&to, &old).map_err(|e| whom(&to, e))? }
        std::fs::rename(&part, &to).map_err(|e| { let _ = std::fs::rename(&old, &to); whom(&to, e) })
    });
    for p in [&part, &old] { let _ = std::fs::remove_dir_all(p); }
    r.map(|_| to.join("alpaca.toml"))
}
/// "../x" in the settings becomes the complete way, so that it is still right in another folder.
fn whole_ways(t: &str, root: &Path) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some((i, q)) = [("\"../", '"'), ("'../", '\'')].iter().filter_map(|(s, q)| rest.find(s).map(|i| (i, *q))).min() {
        out.push_str(&rest[..=i]);
        rest = &rest[i + 1..];
        let end = rest.find([q, '\n']).unwrap_or(rest.len());
        let (mut p, mut l) = (root.to_path_buf(), rest[..end].split('/').peekable());
        while l.next_if_eq(&"..").is_some() { p.pop(); }
        out.push_str(p.show().replace('\\', "/").trim_end_matches('/'));
        for x in l { out.push('/'); out.push_str(x) }
        rest = &rest[end..];
    }
    out + rest
}

/// What a window asks for a new package.
#[derive(Default, Clone)]
pub struct Answers {
    pub name: String,
    pub version: String,
    pub id: String,
    /// The folder with the program's files. They stay where they are.
    pub files: Option<std::path::PathBuf>,
    pub licence: Option<std::path::PathBuf>,
    /// Or one that Alpaca knows, and what it asks for.
    pub known: String,
    pub copyright: String,
    pub source: String,
    /// The name of a template, or "" for the simple one.
    pub template: String,
    /// Or the settings file of one that was found in a folder.
    pub own: Option<std::path::PathBuf>,
    pub lha: bool,
    /// Alpaca writes the text about installing and removing it by hand.
    pub instructions: bool,
}

/// The way from this folder to that one, or the complete one if they are on different drives. Both have to be complete.
pub fn way(from: &Path, to: &Path) -> String {
    use std::path::Component::Prefix;
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let same = |x: &std::path::Component, y: &std::path::Component| x == y || cfg!(any(windows, target_os = "amigaos")) && x.as_os_str().eq_ignore_ascii_case(y.as_os_str());
    let n = a.iter().zip(&b).take_while(|(x, y)| same(x, y)).count();
    let far = n == 0 || matches!((a.first(), b.first()), (Some(Prefix(_)), Some(Prefix(_)))) && n < 2;
    let parts: Vec<String> = if far { return to.show().replace('\\', "/") } else {
        std::iter::repeat_n("..".to_string(), a.len() - n).chain(b[n..].iter().map(|c| c.as_os_str().show())).collect()
    };
    parts.join("/")
}

/// Makes the folder with a package for this program. Nothing that exists is replaced. Returns the settings file.
pub fn make(folder: &Path, a: &Answers) -> Result<std::path::PathBuf, String> {
    use crate::edit::{self, Val};
    let list = match &a.own {
        Some(t) => files_of(t)?,
        None => template(if a.template.is_empty() { "simple" } else { &a.template })?.files.iter().map(|(to, data)| (to.to_string(), data.to_vec())).collect(),
    };
    let name = a.name.trim();
    let drawer: String = name.chars().filter(|c| !":/\\\"".contains(*c)).collect();
    let drawer = drawer.trim();
    let assign: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    let plain = |t: &str| t.replace("@NAME@", name).replace("@DRAWER@", drawer).replace("@ASSIGN@", &assign);
    // In the settings the name stands between quotation marks.
    let quoted = |t: &str| t.replace('\\', "\\\\").replace('"', "\\\"");
    let fill = |t: &str| t.replace("@NAME@", &quoted(name)).replace("@DRAWER@", &quoted(drawer)).replace("@ASSIGN@", &assign).replace("@ID@", "x");
    let lua = |t: &str| fill(&t.replace("@NAME@", &name.replace('\'', "@Q@"))).replace("@Q@", "\\'");
    let mut files: Vec<(String, Vec<u8>)> = list.iter().map(|(to, data)| (plain(to), if a.own.is_some() && to != "alpaca.toml" && !data.contains(&b'@') { return (plain(to), data.clone()) } else { filled(data, if to.ends_with(".toml") { &fill } else if to.ends_with(".lua") { &lua } else { &plain }) })).collect();
    let mut t = String::from_utf8(files.remove(0).1).map_err(|_| "the template's alpaca.toml isn't UTF-8")?;
    t = t.lines().map(|l| if l.contains("before the first release") { "id = \"\"                         # never change it after the first release: updating and uninstalling use it" } else { l }).collect::<Vec<_>>().join("\n") + "\n";
    let set = |t: &mut String, path: &str, v: Option<Val>| -> Result<(), String> { *t = edit::set(t, path, v.as_ref())?; Ok(()) };
    // A template of the user's own may have a name in place of @NAME@.
    if a.own.is_some() { set(&mut t, "package.name", Some(name.into()))?; set(&mut t, "package.drawer", Some(drawer.into()))? }
    set(&mut t, "package.id", Some(a.id.trim().into()))?;
    set(&mut t, "package.version", Some(a.version.trim().into()))?;
    // The program's files take the place of the examples in the first component.
    if let Some(f) = &a.files {
        let doc = edit::Doc::new(&t)?;
        let old = doc.text("component.0.files.0.from").unwrap_or_default();
        let start = old.trim_end_matches('*');
        files.retain(|f| start.is_empty() || !(f.0 == old || start != old && f.0.starts_with(start)));
        // A page can't open an example that isn't there any more.
        for f in files.iter_mut().filter(|f| f.0.ends_with(".md")) {
            let text = String::from_utf8_lossy(&f.1).lines().filter(|l| !l.contains("]({drawer}/")).collect::<Vec<_>>().join("\n");
            f.1 = (text.trim_end().to_string() + "\n").into_bytes();
        }
        set(&mut t, "component.0.files.0.from", Some(format!("{}/{}", way(folder, f), if old.ends_with("**") { "**" } else { "*" }).as_str().into()))?;
    }
    if a.instructions { set(&mut t, "package.instructions", Some(true.into()))? }
    let doc = edit::Doc::new(&t)?;
    let page = (0..doc.count("page")).find(|i| doc.text(&format!("page.{i}.type")).as_deref() == Some("licence")).map(|i| format!("page.{i}"));
    if let Some(p) = page && (!a.known.is_empty() || a.licence.is_some()) {
        files.retain(|f| f.0 != "licence.txt");
        let text = |s: &str| (!s.trim().is_empty()).then(|| Val::from(s.trim()));
        for k in ["file", "known", "copyright", "source", "copy", "agree"] { set(&mut t, &format!("{p}.{k}"), None)? }
        if let Some(l) = &a.licence { set(&mut t, &format!("{p}.file"), Some(way(folder, l).as_str().into()))? } else {
            set(&mut t, &format!("{p}.known"), text(&a.known))?;
            set(&mut t, &format!("{p}.copyright"), text(&a.copyright))?;
            set(&mut t, &format!("{p}.source"), text(&a.source))?;
            set(&mut t, &format!("{p}.copy"), Some("{drawer}/LICENCE".into()))?;
            set(&mut t, &format!("{p}.agree"), Some(false.into()))?;
        }
    }
    let kinds = if a.lha { vec!["file".into(), "lha".into()] } else { vec!["file".into()] };
    if a.lha || edit::Doc::new(&t)?.has("output.make") { set(&mut t, "output.make", Some(Val::List(kinds)))? }
    crate::settings::parse(&t)?;
    files.insert(0, ("alpaca.toml".into(), t.into_bytes()));
    write(folder, files)?;
    Ok(folder.join("alpaca.toml"))
}
