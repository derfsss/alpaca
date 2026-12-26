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
