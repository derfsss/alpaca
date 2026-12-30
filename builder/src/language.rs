//! Translations: Alpaca's own texts, the developer's table, and pages beside the original ones.
use crate::os::{At, Show};
use crate::settings::Settings;
use std::{collections::BTreeMap, path::Path};

/// The code in the settings, and the names AmigaOS may use for the language.
const NAMES: [(&str, &str); 42] = [
    ("cs", "czech|cestina|\u{10d}e\u{161}tina"), ("da", "dansk|danish"), ("de", "deutsch|german"), ("el", "greek|ellinika"), ("es", "espa\u{f1}ol|espanol|spanish"),
    ("fi", "suomi|finnish"), ("fr", "fran\u{e7}ais|francais|french"), ("hu", "magyar|hungarian"), ("it", "italiano|italian"), ("nl", "nederlands|dutch"),
    ("no", "norsk|norwegian"), ("pl", "polski|polish"), ("pt", "portugu\u{ea}s|portugues|portuguese"), ("ru", "russian|russkij"),
    ("sv", "svenska|swedish"), ("tr", "t\u{fc}rk\u{e7}e|turkce|turkish"),
    // Those that came with AmigaOS 4. It uses English names for all languages.
    ("be", "belarusian"), ("bg", "bulgarian"), ("bs", "bosnian"), ("ca", "catalan"), ("eo", "esperanto"), ("et", "estonian"), ("fo", "faroese"),
    ("ga", "irish"), ("gl", "galician"), ("hr", "croatian"), ("id", "malay-indonesian"), ("is", "icelandic"), ("lt", "lithuanian"),
    ("lv", "latvian"), ("mk", "macedonian"), ("ms", "malay-malaysian"), ("mt", "maltese"), ("nn", "norwegian-nynorsk"), ("pt-br", "portuguese-brazil"),
    ("ro", "romanian"), ("sk", "slovak"), ("sl", "slovenian"), ("sq", "albanian"), ("sr", "serbian"), ("th", "thai"), ("uk", "ukrainian"),
];
/// Is it a language, by a name that AmigaOS uses in Locale/Catalogs?
pub fn is_name(s: &str) -> bool { NAMES.iter().any(|(_, l)| l.split('|').any(|n| n == s.to_lowercase())) }
/// Alpaca's own words. Languages without them show the buttons in English.
const OWN: [(&str, &str); 1] = [("de", include_str!("../texts/de.toml"))];

/// The same words for the copy in SYS:Alpaca, which has no package: runtime/src/texts.c.
pub fn runtime_texts() -> String {
    let c = |s: &str| s.bytes().map(|b| match b {
        b'\n' => "\\n".into(),
        b'"' | b'\\' => format!("\\{}", b as char),
        b'?' | 0..=31 | 127.. => format!("\\{b:03o}"),
        _ => (b as char).to_string(),
    }).collect::<String>();
    let mut out = "/* Made from builder/texts by \"ALPACA_WRITE=1 cargo test\". For each language: its names, then English and translation in turn, then \"\". */\nchar own_texts[] =\n".to_string();
    for (code, _) in OWN {
        out += &format!("    \"{}\\0\"\n", c(names(code).unwrap()));
        for (k, v) in own(code) { out += &format!("    \"{}\\0\" \"{}\\0\"\n", c(&k), c(&v)) }
        out += "    \"\\0\"\n";
    }
    out + "    ;\n"
}

/// The number of a text in Alpaca.catalog. runtime/src/language.c has the same rule.
fn number(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) & 0x7FFF_FFFF
}

/// catalogs/Alpaca.cd, from which translators make a catalog with FlexCat or CatComp.
pub fn catalog_description() -> String {
    let texts: BTreeMap<u32, String> = own("de").into_keys().map(|k| (number(&k), k)).collect();
    assert_eq!(texts.len(), own("de").len(), "two texts have the same number");
    let mut out = "; Alpaca's own texts, for translators. Made from the sources by \"ALPACA_WRITE=1 cargo test\".\n; The numbers come from the English texts, so a catalog fits every version of Alpaca.\n; Keep every % sign with what follows it, in the same order. _ is the key of a button.\n;\n".to_string();
    for (n, k) in texts {
        assert!(k.is_ascii() && !k.starts_with(';'), "{k}");
        out += &format!("MSG_{n:08X} ({n}//)\n{}\n;\n", k.replace('\\', "\\\\").replace('\n', "\\n"));
    }
    out
}

#[derive(Debug)]
pub struct Language {
    pub names: String,
    pub texts: BTreeMap<String, String>,
    /// The number of an original page text, and of its translation.
    pub pages: Vec<(u32, u32)>,
}

pub fn names(code: &str) -> Result<&'static str, String> {
    NAMES.iter().find(|n| n.0 == code).map(|n| n.1)
        .ok_or_else(|| format!("language \"{code}\" is not known. Use one of {}", NAMES.map(|n| n.0).join(" ")))
}

pub fn own(code: &str) -> BTreeMap<String, String> {
    OWN.iter().find(|o| o.0 == code).map(|o| toml::from_str(o.1).expect("Alpaca's own texts")).unwrap_or_default()
}

/// %s and %lu have to be the same, in the same order, or the runtime would read the wrong values.
pub fn formats(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut c = s.chars();
    while let Some(x) = c.next() {
        if x != '%' { continue }
        let mut f = String::new();
        for x in c.by_ref() {
            f.push(x);
            if x.is_ascii_alphabetic() && !"lh".contains(x) || x == '%' { break }
        }
        out.push(f);
    }
    out
}

/// Every language that Alpaca knows: its code and its name.
pub fn all() -> Vec<(&'static str, String)> { NAMES.iter().map(|n| (n.0, title(n.0))).collect() }
/// The name of a language, to be shown.
pub fn title(code: &str) -> String {
    let n = names(code).unwrap_or(code).split('|').next().unwrap();
    let mut c = n.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// The file with the translation of a page: welcome.de.md for welcome.md
pub fn page(file: &str, code: &str) -> String {
    let at = file.rfind(['/', '\\']).map_or(0, |i| i + 1);
    match file[at..].rfind('.').filter(|i| *i > 0) { Some(i) => format!("{}.{code}{}", &file[..at + i], &file[at + i..]), None => format!("{file}.{code}") }
}
/// The package's own texts that the installer shows, each of them once.
pub fn of_package(s: &Settings) -> Vec<&str> {
    let mut l: Vec<&str> = Vec::new();
    for p in &s.pages {
        l.extend(p.title.as_deref());
        l.extend(p.intro.as_deref());
        for f in &p.fields { l.push(&f.label); l.extend(f.choices.iter().map(String::as_str)) }
    }
    for c in &s.components { l.extend([c.name.as_str(), &c.description]) }
    l.extend(s.components.iter().flat_map(|c| &c.files).filter_map(|x| x.reason.as_deref()));
    l.extend(s.write.iter().map(|x| &x.reason).chain(s.assigns.iter().map(|x| &x.reason)).chain(s.startup.iter().map(|x| &x.reason)).chain(s.variables.iter().map(|x| &x.reason)).chain(s.menus.iter().map(|x| &x.reason))
        .chain(s.docks.iter().map(|x| &x.reason)).chain(s.autostarts.iter().map(|x| &x.reason)).chain(s.urls.iter().map(|x| &x.reason)).chain(s.leftovers.iter().map(|x| &x.reason)).filter_map(|r| r.as_deref()));
    let mut seen = std::collections::HashSet::new();
    l.retain(|t| !t.is_empty() && seen.insert(*t));
    l
}
/// Texts that a script shows with say() and stop(), if they are written there as a whole.
pub fn of_script(code: &str) -> Vec<String> {
    let mut l = Vec::new();
    for line in code.lines().filter(|l| !l.trim_start().starts_with("--")) {
        for call in ["alpaca.say(", "alpaca.stop("] {
            for t in line.split(call).skip(1) {
                let t = t.trim_start();
                let Some(q) = t.chars().next().filter(|c| "\"'".contains(*c)) else { continue };
                if let Some((t, rest)) = t[1..].split_once(q) && rest.trim_start().starts_with(')') && !t.contains('\\') && !t.is_empty() && !l.iter().any(|x| x == t) { l.push(t.to_string()) }
            }
        }
    }
    l
}

/// read: gives the contents of a file, which may be one that isn't saved yet.
pub fn texts(s: &Settings, l: &crate::settings::Language, root: &Path, read: &dyn Fn(&Path) -> Result<String, String>) -> Result<BTreeMap<String, String>, String> {
    let mut all = own(&l.code);
    let Some(file) = &l.texts else { return Ok(all) };
    let path = root.at(file);
    let whom = |e: String| format!("{}: {e}", path.show());
    let theirs: BTreeMap<String, String> = toml::from_str(read(&path).map_err(whom)?.trim_start_matches('\u{feff}')).map_err(|e| whom(e.to_string()))?;
    // Alpaca's own words can be translated into any language. They are all in the German list.
    let ours = own("de");
    let known = of_package(s);
    for (k, v) in theirs {
        // A script can show texts too, so an unknown one may be right.
        if !known.contains(&k.as_str()) && !ours.contains_key(&k) && s.scripts.file.is_none() {
            return Err(whom(format!("nothing in the installer says \"{k}\"")));
        }
        if formats(&k) != formats(&v) && ours.contains_key(&k) { return Err(whom(format!("\"{v}\" needs the same % signs as \"{k}\""))) }
        all.insert(k, v);
    }
    Ok(all)
}
