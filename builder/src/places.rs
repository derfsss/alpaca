//! Where AmigaOS 4 keeps files of each kind. Taken from the SYS: of AmigaOS 4.1 Final Edition Update 3. These are only
//! suggestions: without `to`, a file goes to the program's own drawer.

pub struct Place {
    /// As it is written in `to`.
    pub at: &'static str,
    pub what: &'static str,
    /// The end of the names that belong only here. Empty if the name doesn't tell it.
    pub ending: &'static str,
}
const fn at(at: &'static str, what: &'static str, ending: &'static str) -> Place { Place { at, what, ending } }

pub const COMMON: [Place; 31] = [
    at("C:", "Shell commands", ""),
    at("LIBS:", "Libraries", ".library"),
    at("SOBJS:", "Shared objects (.so)", ".so"),
    at("CLASSES:", "Classes for windows (.class)", ""),
    at("CLASSES:Gadgets", "Gadget classes", ".gadget"),
    at("CLASSES:Images", "Image classes (.image)", ""),
    at("CLASSES:DataTypes", "Datatypes", ".datatype"),
    at("DEVS:", "Devices", ".device"),
    at("DEVS:Networks", "Devices for network cards", ""),
    at("DEVS:AHI", "Sound drivers for AHI", ".audio"),
    at("DEVS:AudioModes", "The sound modes of those drivers", ""),
    at("DEVS:DataTypes", "What a datatype recognises", ""),
    at("DEVS:DOSDrivers", "Drives that are mounted at the start", ""),
    at("DEVS:KeyMaps", "Keyboard layouts", ""),
    at("DEVS:Monitors", "Monitor files of graphics cards", ""),
    at("DEVS:Printers", "Printer drivers", ""),
    at("DEVS:USB/fdclasses", "USB class drivers", ".fdclass"),
    at("L:", "Handlers and file systems", "-handler"),
    at("FONTS:", "Fonts (.font)", ".font"),
    at("FONTS:_TrueType", "TrueType files of fonts", ""),
    at("LOCALE:Catalogs", "Translations: a drawer for each language", ".catalog"),
    at("LOCALE:Help", "Help: a drawer for each language", ""),
    at("REXX:", "ARexx scripts", ""),
    at("ENVARC:", "Settings", ""),
    at("SYS:Prefs", "Programs for settings", ""),
    at("SYS:Utilities/Commodities", "Commodities", ""),
    at("SYS:Utilities/Dockies", "Dockies for AmiDock", ".docky"),
    at("SYS:Utilities/Blankers", "Screen blankers", ".blanker"),
    at("SYS:Storage/DOSDrivers", "Drives that the user mounts", ""),
    at("SYS:Kickstart", "Kickstart modules", ".kmod"),
    at("SYS:", "Other places on the system volume", ""),
];

/// Where AmigaOS looks for the files that `from` names, and what they are. None if the name doesn't tell it.
pub fn usual(from: &str) -> Option<(String, &'static Place)> {
    let (folder, name) = from.rsplit_once('/').unwrap_or(("", from));
    let lower = name.to_ascii_lowercase();
    let p = COMMON.iter().find(|p| !p.ending.is_empty() && lower.len() > p.ending.len() && lower.ends_with(p.ending))?;
    if p.ending != ".catalog" { return Some((p.at.into(), p)) }
    // catalogs/**/*.catalog keeps its drawers. A single one has to be in a drawer with the name of its language.
    if folder.split('/').any(|f| f == "**") { return Some((p.at.into(), p)) }
    let language = folder.rsplit('/').next().unwrap();
    crate::language::is_name(language).then(|| (format!("{}/{language}", p.at), p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_place_can_be_used() {
        for (i, p) in COMMON.iter().enumerate() {
            assert!(crate::actions::PLACES.iter().any(|q| p.at.starts_with(q)), "{}", p.at);
            assert!(!p.at.ends_with('/') && !COMMON[..i].iter().any(|q| q.at == p.at), "{}", p.at);
        }
    }
    #[test]
    fn the_name_tells_the_place() {
        let at = |f| usual(f).map(|u| u.0);
        for (from, to) in [
            ("files/x.library", "LIBS:"), ("X.Library", "LIBS:"), ("libs/*.library", "LIBS:"), ("a/libz.so", "SOBJS:"), ("my-handler", "L:"),
            ("x.datatype", "CLASSES:DataTypes"), ("catalogs/german/x.catalog", "LOCALE:Catalogs/german"), ("catalogs/**/*.catalog", "LOCALE:Catalogs"),
        ] { assert_eq!(at(from).as_deref(), Some(to), "{from}") }
        // Without a language nobody would find it, and a whole folder can hold anything.
        for from in ["x.catalog", "catalogs/x.catalog", "catalogs/*/x.catalog", "files/x.catalog", "libs/**", "MyProgram", ".library", "x.library.info", "readme.txt"] { assert_eq!(at(from), None, "{from}") }
    }
}
