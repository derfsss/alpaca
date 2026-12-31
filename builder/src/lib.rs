pub const VERSION: &str = env!("ALPACA_VERSION");
pub mod actions;
pub mod check;
pub mod edit;
pub mod files;
pub mod flow;
pub mod format;
pub mod icon;
pub mod instructions;
pub mod known;
pub mod language;
pub mod lha;
pub mod new;
pub mod notices;
pub mod os;
pub mod pages;
pub mod places;
pub mod preview;
pub mod script;
pub mod settings;
pub mod unpack;

use crate::os::{At, Show};
use std::path::Path;

pub static RUNTIME: &[u8] = include_bytes!(env!("ALPACA_RUNTIME"));

/// The folder of the settings file. "alpaca.toml" alone has the parent "", which can't be read as a folder.
pub fn folder_of(settings: &Path) -> &Path {
    settings.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
}

/// What AmiUpdate runs in the drawer where it has unpacked the archive. If it fails, or isn't there, AmiUpdate gives the archive to the user.
pub fn auto_install(s: &settings::Settings, installer: &str) -> Result<Option<Vec<u8>>, String> {
    if !s.output.amiupdate || s.asks_the_user().is_some() { return Ok(None) }
    let t = format!(".KEY platform\n.BRA {{\n.KET }}\n; AmiUpdate runs this. It updates {} where it is installed. If that isn't possible,\n; nothing is changed, and AmiUpdate keeps the archive so that you can install it yourself.\nFailAt 10\n\"{installer}\" UPDATE QUIET\n", s.package.name);
    Ok(Some(t.lines().map(files::amiga_text).collect::<Result<Vec<_>, _>>()?.iter().flat_map(|l| [&l[..], b"
"].concat()).collect()))
}
/// Why the archive has no AutoInstall although the settings ask for one.
pub fn no_auto_install(s: &settings::Settings) -> Option<String> {
    if !s.output.amiupdate { return None }
    if let Some(why) = s.asks_the_user() { return Some(format!("no AutoInstall for AmiUpdate, because the user has to agree to {why}. AmiUpdate then keeps the archive, and the user installs it by hand")) }
    (!s.output.make.contains(&settings::Kind::Lha)).then(|| "amiupdate = true does nothing without an .lha: use make = [\"lha\"]".into())
}

/// The installer and its icon in an .lha, for users who start it from Workbench, and what lies beside it.
pub fn archive(s: &settings::Settings, root: &Path, name: &str, installer: &[u8]) -> Result<Vec<u8>, String> {
    let picture = match &s.look.icon { Some(f) => icon::load(&root.at(f))?, None => files::builtin(INSTALLER)? };
    let i = icon::Icon { kind: icon::Type::Tool, picture, selected: None, tool: "", tooltypes: &[], stack: 131072 };
    let date = settings::dos_date(s.package.date.as_ref())?;
    let name_shown = name;
    let (name, info) = (files::check_part(name)?, files::check_part(&format!("{name}.info"))?);
    let mut beside = Vec::new();
    if s.output.amiupdate && s.output.beside.iter().any(|b| b.rsplit(['/', '\\']).next().unwrap().eq_ignore_ascii_case("AutoInstall")) { return Err("output.beside has an AutoInstall, and with amiupdate = true Alpaca makes one".into()) }
    for b in &s.output.beside {
        let f = root.at(b);
        beside.push((files::check_part(b.rsplit(['/', '\\']).next().unwrap())?, std::fs::read(&f).map_err(|e| format!("output.beside: {}: {e}", f.show()))?));
    }
    let icon = icon::make(&i)?;
    let auto = auto_install(s, name_shown)?;
    let mut l = vec![lha::Member { name: &name, protection: 0, date, data: installer }, lha::Member { name: &info, protection: 2, date, data: &icon }];
    if let Some(a) = &auto { l.push(lha::Member { name: b"AutoInstall", protection: 0, date, data: a }) }
    l.extend(beside.iter().map(|(name, data)| lha::Member { name, protection: 2, date, data }));
    lha::pack(&l)
}

/// Makes the installer and writes it where the settings say, or to this file. Gives the files with their sizes.
pub fn write(settings_file: &Path, runtime: &[u8], out: Option<&Path>) -> Result<(format::Summary, Vec<(std::path::PathBuf, usize)>), String> {
    use settings::Kind;
    let (s, data, mut sum) = build(settings_file, runtime)?;
    sum.note = sum.note.into_iter().chain(no_auto_install(&s)).reduce(|a, b| format!("{a}\nnote: {b}"));
    let name = format!("{}-{}-Install", s.output.name.as_ref().unwrap_or(&s.package.name).replace([' ', '/', ':', '\\'], "-").replace(['"', '<', '>', '|', '?', '*'], ""), s.package.version);
    let installer = format::installer_name(&s);
    let folder = folder_of(settings_file);
    // With a name there is one file, and its name says what it is.
    let make = match out {
        Some(o) => vec![(if o.show().to_ascii_lowercase().ends_with(".lha") { Kind::Lha } else { Kind::File }, o.to_path_buf())],
        None => s.output.make.iter().map(|k| (*k, folder.at(if *k == Kind::Lha { format!("{name}.lha") } else { installer.clone() }))).collect(),
    };
    let mut written = Vec::new();
    if os::stopped() { return Err("stopped".into()) }
    for (kind, file) in make {
        let archive;
        let bytes = if kind == Kind::File { &data } else { archive = self::archive(&s, folder, &installer, &data)?; &archive };
        std::fs::write(&file, bytes).and_then(|_| if kind == Kind::File { os::program(&file) } else { Ok(()) }).map_err(|e| format!("{}: {e}", file.show()))?;
        written.push((file, bytes.len()));
    }
    Ok((sum, written))
}

/// The program that records what another one opens. It isn't in any installer.
pub static TRACER: &[u8] = include_bytes!(env!("ALPACA_TRACER"));
/// The program that downloads. Only packages with a download have it.
pub static FETCHER: &[u8] = include_bytes!(env!("ALPACA_FETCHER"));
pub static INSTALLER: &[u8] = include_bytes!("../art/installer.png");
pub static UNINSTALL: &[u8] = include_bytes!("../art/uninstall.png");

/// What the package still needs.
pub fn check(settings_file: &Path, trace: Option<&Path>) -> Result<Vec<check::Finding>, String> {
    let s = settings::read(settings_file)?;
    let files = files::collect(&s, folder_of(settings_file))?;
    let long: Vec<_> = s.licences.iter().filter(|l| known::installed(&s, folder_of(settings_file), &files, l).is_none())
        .map(|l| check::Finding::Note(format!("[[licence]] {0}: the installer shows its whole text. With copy = \"{{drawer}}/Licences/{0}\" it is installed as a file, and the installer only says where it is", l.name))).collect();
    let Some(t) = trace else { return check::check(&s, &files, None).map(|mut l| { l.extend(long); l }) };
    let whom = |e: String| format!("{}: {e}", t.show());
    let trace = check::read_trace(&std::fs::read(t).map_err(|e| whom(e.to_string()))?).map_err(whom)?;
    let mut files = files;
    known::add_files(&s, folder_of(settings_file), &mut files)?;
    files::add_icons(&s, folder_of(settings_file), &mut files)?;
    check::check(&s, &files, Some(&trace)).map(|mut l| { l.extend(long); l }).map_err(whom)
}

/// The text about installing and removing it by hand, as "instructions = true" puts it into the installer.
pub fn instructions(settings_file: &Path) -> Result<String, String> {
    let (s, root) = (settings::read(settings_file)?, folder_of(settings_file));
    let mut files = files::collect(&s, root)?;
    known::add_files(&s, root, &mut files)?;
    files::add_icons(&s, root, &mut files)?;
    Ok(instructions::text(&s, &files))
}

/// Reads the settings, collects the files and returns the finished installer.
pub fn build(settings_file: &Path, runtime: &[u8]) -> Result<(settings::Settings, Vec<u8>, format::Summary), String> {
    let s = settings::read(settings_file)?;
    let root = folder_of(settings_file);
    let mut files = files::collect(&s, root)?;
    let missing: Vec<_> = check::check(&s, &files, None)?.into_iter().filter(|f| matches!(f, check::Finding::Missing { certain: true, .. })).collect();
    if !missing.is_empty() { return Err(format!("files are missing.\n{}", check::report(&missing).0)) }
    known::add_files(&s, root, &mut files)?;
    files::add_icons(&s, root, &mut files)?;
    let (look, mut actions) = (pages::collect(&s, root, &files)?, actions::collect(&s)?);
    actions::earlier(&mut actions, &files)?;
    actions.extend(actions::choices(&s, &files)?);
    actions.extend(actions::manual(&s, root, &files)?);
    let named = look.documents.iter().map(|d| ("the link", d)).chain(s.menus.iter().map(|m| ("the menu's program", &m.program))).chain(s.docks.iter().map(|d| ("the dock's program", &d.program))).chain(s.autostarts.iter().map(|d| ("the autostart program", &d.program))).chain(s.urls.iter().map(|u| ("the url's program", &u.program)));
    for (what, d) in named {
        let name = actions::inside(d, what)?;
        if name.contains([',', '<', '>', '&']) && what != "the link" { return Err(format!("{what} \"{d}\" can't have , < > or & in its name")) }
        let written = actions.iter().filter(|w| w.kind == actions::Kind::File).map(|w| &w.a);
        if !files.iter().map(|f| &f.name).chain(written).any(|n| n.eq_ignore_ascii_case(name.as_bytes())) { return Err(format!("{what} \"{d}\" isn't a file of this package")) }
        let icon = format!("{name}.info");
        if what == "the dock's program" && !name.to_ascii_lowercase().ends_with(".docky") && !files.iter().any(|f| f.name.eq_ignore_ascii_case(icon.as_bytes())) {
            return Err(format!("{what} \"{d}\" needs an icon, or AmiDock shows a requester: add an [[icon]] for it"));
        }
    }
    let spe = files.iter().filter_map(|f| check::for_the_a1222(&s, f)).reduce(|a, b| format!("{a}\nnote: {b}"));
    let (out, mut summary) = format::write(runtime, &s, &look, &actions, files)?;
    summary.note = spe;
    Ok((s, out, summary))
}
