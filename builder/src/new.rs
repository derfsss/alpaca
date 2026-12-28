//! alpaca new: a folder to start a package from. It can be built at once, and nothing that exists is ever replaced.
use crate::files::check_part;
use std::path::Path;

macro_rules! file { ($to:literal, $from:literal) => { ($to, include_bytes!(concat!("../", $from)).as_slice()) } }
type Files = &'static [(&'static str, &'static [u8])];

const SIMPLE: Files = &[
    file!("alpaca.toml", "templates/simple/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("licence.txt", "templates/simple/licence.txt"), file!("files/ReadMe", "templates/simple/ReadMe"),
];
const CHOICES: Files = &[
    file!("alpaca.toml", "templates/choices/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("licence.txt", "templates/simple/licence.txt"), file!("files/program/ReadMe", "templates/simple/ReadMe"),
    file!("files/guide/ReadMe", "templates/simple/ReadMe"), file!("files/extras/ReadMe", "templates/simple/ReadMe"),
];
const FULL: Files = &[
    file!("alpaca.toml", "templates/full/alpaca.toml"), file!("welcome.md", "templates/simple/welcome.md"),
    file!("welcome.de.md", "templates/full/welcome.de.md"), file!("texts/de.toml", "templates/full/de.toml"),
    file!("install.lua", "templates/full/install.lua"), file!("licence.txt", "templates/simple/licence.txt"),
    file!("files/program/ReadMe", "templates/simple/ReadMe"), file!("files/guide/ReadMe", "templates/simple/ReadMe"),
    file!("files/extras/ReadMe", "templates/simple/ReadMe"),
    file!("art/installer.png", "art/installer.png"), file!("art/drawer.png", "art/installer.png"),
];
pub const TEMPLATES: [(&str, &str, Files); 3] = [
    ("simple", "one program with a welcome page and a licence", SIMPLE),
    ("choices", "the same, and the user chooses components", CHOICES),
    ("full", "also questions, German texts, icons, an assign, a script and an .lha", FULL),
];

/// Writes the files and returns their names. The program gets the name of the folder.
pub fn new(folder: &Path, template: &str) -> Result<Vec<&'static str>, String> {
    let list = TEMPLATES.iter().find(|t| t.0 == template).map(|t| t.2)
        .ok_or_else(|| format!("there is no template \"{template}\". Use one of {}", TEMPLATES.map(|t| t.0).join(", ")))?;
    let whole = std::path::absolute(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let name = whole.file_name().and_then(|n| n.to_str()).unwrap_or("");
    // The name goes into a settings file, a script and AmigaDOS names, so it has to be a plain one.
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || name.len() > 25 || !name.chars().all(|c| c.is_ascii_alphanumeric() || " -_.".contains(c)) {
        return Err(format!("\"{name}\": the program gets the name of its folder. Use up to 25 letters, digits, spaces, dots and hyphens, starting with a letter"));
    }
    check_part(name)?;
    let id = name.to_ascii_lowercase().replace([' ', '_'], "-");
    let assign: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    if let Some(f) = list.iter().find(|f| folder.join(f.0).exists()) {
        return Err(format!("{} exists already, so nothing was written", folder.join(f.0).display()));
    }
    for (to, data) in list {
        let path = folder.join(to);
        let whom = |e: std::io::Error| format!("{}: {e}", path.display());
        std::fs::create_dir_all(path.parent().unwrap()).map_err(whom)?;
        let text = std::str::from_utf8(data).map(|t| t.replace("\r\n", "\n").replace("@NAME@", name).replace("@ID@", &id).replace("@DRAWER@", name).replace("@ASSIGN@", &assign));
        let bytes = text.map_or_else(|_| data.to_vec(), String::into_bytes);
        std::fs::File::create_new(&path).and_then(|mut f| std::io::Write::write_all(&mut f, &bytes)).map_err(whom)?;
    }
    Ok(list.iter().map(|f| f.0).collect())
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
    pub lha: bool,
}

/// The way from this folder to that one, or the complete one if they are on different drives. Both have to be complete.
pub fn way(from: &Path, to: &Path) -> String {
    use std::path::Component::Prefix;
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let same = |x: &std::path::Component, y: &std::path::Component| x == y || cfg!(windows) && x.as_os_str().eq_ignore_ascii_case(y.as_os_str());
    let n = a.iter().zip(&b).take_while(|(x, y)| same(x, y)).count();
    let far = n == 0 || matches!((a.first(), b.first()), (Some(Prefix(_)), Some(Prefix(_)))) && n < 2;
    let parts: Vec<String> = if far { return to.to_string_lossy().replace('\\', "/") } else {
        std::iter::repeat_n("..".to_string(), a.len() - n).chain(b[n..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned())).collect()
    };
    parts.join("/")
}

/// Makes the folder with a package for this program. Nothing that exists is replaced. Returns the settings file.
pub fn make(folder: &Path, a: &Answers) -> Result<std::path::PathBuf, String> {
    let text = |i: usize| std::str::from_utf8(SIMPLE[i].1).unwrap().replace("\r\n", "\n");
    let name = a.name.trim();
    let drawer: String = name.chars().filter(|c| !":/\\\"".contains(*c)).collect();
    let mut t = text(0).lines().map(|l| if l.contains("change it before the first release") { "id = \"\"                         # never change it after the first release: updating and uninstalling use it" } else { l }).collect::<Vec<_>>().join("\n") + "\n";
    t = t.replace("# The installer of @NAME@.", &format!("# The installer of {name}.")).replace("@NAME@", "x").replace("@DRAWER@", "x");
    let mut set = |path: &str, v: &str| -> Result<(), String> { t = crate::edit::set(&t, path, Some(&v.into()))?; Ok(()) };
    for (path, v) in [("package.id", a.id.trim()), ("package.name", name), ("package.version", a.version.trim()), ("package.drawer", drawer.trim()), ("component.0.name", name)] { set(path, v)? }
    if let Some(f) = &a.files { set("component.0.files.0.from", &format!("{}/**", way(folder, f)))? }
    if let Some(l) = &a.licence { set("page.1.file", &way(folder, l))? }
    if a.lha { t = crate::edit::set(&t, "output.make", Some(&crate::edit::Val::List(vec!["file".into(), "lha".into()])))? }
    crate::settings::parse(&t)?;
    let mut files = vec![("alpaca.toml", t), ("welcome.md", text(1).replace("@NAME@", name))];
    if a.licence.is_none() { files.push(("licence.txt", text(2).replace("@NAME@", name))) }
    if a.files.is_none() { files.push(("files/ReadMe", text(3).replace("@NAME@", name))) }
    if let Some(f) = files.iter().find(|f| folder.join(f.0).exists()) { return Err(format!("{} exists already, so nothing was written", folder.join(f.0).display())) }
    for (to, data) in &files {
        let path = folder.join(to);
        let whom = |e: std::io::Error| format!("{}: {e}", path.display());
        std::fs::create_dir_all(path.parent().unwrap()).map_err(whom)?;
        std::fs::File::create_new(&path).and_then(|mut f| std::io::Write::write_all(&mut f, data.as_bytes())).map_err(whom)?;
    }
    Ok(folder.join("alpaca.toml"))
}
