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
    const OTHERS: &str = "Other programs can use the files in this drawer. A wrong one can keep them from working.";
    let to = to.trim_end_matches('/');
    if to.eq_ignore_ascii_case("SYS:") { return Some((to.into(), SHARES)) }
    let at = SPECIAL.iter().find(|s| to.get(..s.len()).is_some_and(|t| t.eq_ignore_ascii_case(s)) && (s.ends_with(':') || matches!(to.as_bytes().get(s.len()), None | Some(b'/'))))?;
    let rest = to[at.len()..].trim_start_matches('/');
    let home = if at.ends_with(':') { SPECIAL.iter().find(|s| s.strip_prefix("SYS:") .is_some_and(|s| s.eq_ignore_ascii_case(at.trim_end_matches(':')))).unwrap() } else { at };
    Some((if rest.is_empty() { home.to_string() } else { format!("{home}/{rest}") }, if *home == "SYS:Libs" && !rest.is_empty() { OTHERS } else if home.contains("lasses") || home.contains("SObjs") || home.contains("System") { SHARES } else { STARTS }))
}

/// Why uninstalling may not even offer to remove this file or drawer. None if it may.
pub fn not_a_leftover(path: &str) -> Option<&'static str> {
    const OWN: &str = "it belongs to AmigaOS or is a place that all programs use. Name the program's own file or drawer in it";
    // The drawers of AmigaOS on its volume. COMMON has those deeper inside.
    const SYS: [&str; 32] = ["Alpaca", "C", "Classes", "Devs", "Documentation", "Emulation", "Expansion", "Fonts", "Help", "Internet", "Kickstart", "L", "Libs", "Locale", "MUI", "Prefs", "Prefs/Env-Archive", "Prefs/Presets", "Printers", "Rexx", "Rexxc", "S", "SDK", "SObjs", "Storage", "System", "T", "Tools", "Trashcan", "Utilities", "WBStartup", "Tools/Commodities"];
    let p = path.trim_end_matches('/').to_lowercase();
    let (place, name) = p.split_once(':')?;
    // DEVS:Networks is also SYS:Devs/Networks.
    let whole = if place == "sys" { name.to_string() } else if place == "envarc" { format!("prefs/env-archive/{name}") } else { format!("{place}/{name}") };
    let whole = whole.trim_end_matches('/');
    let is = |at: &str| { let at = at.to_lowercase(); let at = at.strip_prefix("sys:").map_or(at.replace(':', "/"), String::from); at.trim_end_matches('/') == whole || at.starts_with(&format!("{whole}/")) };
    if name.is_empty() || SYS.iter().any(|s| is(s)) || COMMON.iter().any(|c| is(c.at)) { return Some(OWN) }
    if whole.starts_with("kickstart/") || whole == "prefs/env-archive/sys" || whole.starts_with("prefs/env-archive/sys/") { return Some(OWN) }
    if ["s/startup-sequence", "s/user-startup", "s/network-startup"].contains(&whole) { return Some("the Amiga starts with it") }
    None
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
        let others = special("LIBS:Mesa").unwrap().1;
        assert!(others.starts_with("Other programs") && c.contains(others) && special("DEVS:Monitors").unwrap().1.contains("to start"));
        for t in ["{drawer}", "{drawer}/Libs", "SYS:Storage", "SYS:Utilities", "SYS:Prefs", "FONTS:", "LOCALE:Catalogs", "MUI:Libs/mui", "ENVARC:", ""] { assert_eq!(at(t), None, "{t}") }
    }
    #[test]
    fn what_can_be_a_leftover() {
        for p in ["SYS:Prefs", "sys:libs/", "SYS:Devs/Networks", "DEVS:USB", "DEVS:Networks", "ENVARC:Sys", "ENVARC:Sys/x", "SYS:Prefs/Env-Archive/Sys/x", "SYS:Kickstart/x", "S:Startup-Sequence", "SYS:S/User-Startup", "SYS:Alpaca", "MUI:Libs", "SYS:Utilities/Dockies", "LIBS:"] { assert!(not_a_leftover(p).is_some(), "{p}") }
        for p in ["ENVARC:MyProgram", "ENVARC:System", "SYS:Prefs/MyPrefs", "LIBS:my.library", "S:MyScript", "SYS:Utilities/Mine", "LOCALE:Catalogs/german/mine.catalog", "DEVS:Mine"] { assert!(not_a_leftover(p).is_none(), "{p}") }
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
