//! Translations: Alpaca's own texts, the developer's table, and pages beside the original ones.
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

pub fn texts(s: &Settings, l: &crate::settings::Language, root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut all = own(&l.code);
    let Some(file) = &l.texts else { return Ok(all) };
    let path = root.join(file);
    let whom = |e: String| format!("{}: {e}", path.display());
    let theirs: BTreeMap<String, String> = toml::from_str(&std::fs::read_to_string(&path).map_err(|e| whom(e.to_string()))?).map_err(|e| whom(e.to_string()))?;
    // Alpaca's own words can be translated into any language. They are all in the German list.
    let ours = own("de");
    let mut known: Vec<&str> = Vec::new();
    for c in &s.components { known.extend([c.name.as_str(), &c.description]) }
    for p in &s.pages {
        known.extend(p.title.as_deref());
        known.extend(p.intro.as_deref());
        for f in &p.fields { known.push(&f.label); known.extend(f.choices.iter().map(String::as_str)) }
    }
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
