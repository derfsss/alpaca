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

pub const COMMON: [Place; 33] = [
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
    at("MUI:Libs/mui", "MUI classes", ".mcc"),
    at("S:", "Shell scripts", ""),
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

/// Drawers that AmigaOS and all programs use, with everything in them. The installer asks the user about each of them before it
/// puts files there. runtime/src/special.c decides on the Amiga, where the names may lead elsewhere.
pub const SPECIAL: [&str; 16] = ["SYS:S", "S:", "SYS:Kickstart", "SYS:Devs", "DEVS:", "SYS:L", "L:", "SYS:Libs", "LIBS:", "SYS:C", "C:", "SYS:Classes", "CLASSES:", "SYS:SObjs", "SOBJS:", "SYS:System"];
/// The drawer of `to` as the user sees it, and why it is special. None if it isn't.
pub fn special(to: &str) -> Option<(String, &'static str)> {
    const STARTS: &str = "AmigaOS needs the files in this drawer to start. A wrong one can keep your Amiga from starting.";
    const SHARES: &str = "AmigaOS and all programs use the files in this drawer. A wrong one can keep them from working.";
    let to = to.trim_end_matches('/');
    if to.eq_ignore_ascii_case("SYS:") { return Some((to.into(), SHARES)) }
    let at = SPECIAL.iter().find(|s| to.get(..s.len()).is_some_and(|t| t.eq_ignore_ascii_case(s)) && (s.ends_with(':') || matches!(to.as_bytes().get(s.len()), None | Some(b'/'))))?;
    let rest = to[at.len()..].trim_start_matches('/');
    let home = if at.ends_with(':') { SPECIAL.iter().find(|s| s.strip_prefix("SYS:") .is_some_and(|s| s.eq_ignore_ascii_case(at.trim_end_matches(':')))).unwrap() } else { at };
    Some((if rest.is_empty() { home.to_string() } else { format!("{home}/{rest}") }, if home.contains("lasses") || home.contains("SObjs") || home.contains("System") { SHARES } else { STARTS }))
}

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
    fn the_runtime_allows_the_same_places() {
        let c = include_str!("../../runtime/src/package.c");
        let l = c.split("places[] = {").nth(1).unwrap().split('}').next().unwrap();
        assert_eq!(l.split(", ").map(|p| p.trim_matches('"')).collect::<Vec<_>>(), crate::actions::PLACES);
    }
    #[test]
    fn special_drawers_are_those_of_the_runtime() {
        let c = include_str!("../../runtime/src/special.c");
        let table = c.split("special[] = {").nth(1).unwrap().split("};").next().unwrap();
        let there: Vec<(&str, bool)> = table.split("{\"").skip(1).map(|l| { let (at, rest) = l.split_once("\", ").unwrap(); (at, rest.starts_with("STARTS")) }).collect();
        assert_eq!(there.iter().map(|t| t.0).collect::<Vec<_>>(), SPECIAL);
        for (at, starts) in there {
            let (shown, why) = special(at).unwrap();
            assert!(shown.starts_with("SYS:") && c.contains(why) && why.contains("to start") == starts, "{at} {shown}");
        }
        let at = |t| special(t).map(|s| s.0);
        assert_eq!(at("libs:Warp3D/").as_deref(), Some("SYS:Libs/Warp3D"));
        assert_eq!(at("SYS:").as_deref(), Some("SYS:"));
        for t in ["{drawer}", "{drawer}/Libs", "SYS:Storage", "SYS:Utilities", "SYS:Prefs", "FONTS:", "LOCALE:Catalogs", "MUI:Libs/mui", "ENVARC:", ""] { assert_eq!(at(t), None, "{t}") }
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
