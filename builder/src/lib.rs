pub mod actions;
pub mod check;
pub mod files;
pub mod format;
pub mod icon;
pub mod language;
pub mod lha;
pub mod new;
pub mod notices;
pub mod pages;
pub mod script;
pub mod settings;

use std::path::Path;

pub static RUNTIME: &[u8] = include_bytes!(env!("ALPACA_RUNTIME"));

/// The folder of the settings file. "alpaca.toml" alone has the parent "", which can't be read as a folder.
pub fn folder_of(settings: &Path) -> &Path {
    settings.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
}

/// The installer and its icon in an .lha, for users who start it from Workbench.
pub fn archive(s: &settings::Settings, root: &Path, name: &str, installer: &[u8]) -> Result<Vec<u8>, String> {
    let picture = match &s.look.icon { Some(f) => icon::load(&root.join(f))?, None => files::builtin(INSTALLER)? };
    let i = icon::Icon { kind: icon::Type::Tool, picture, selected: None, tool: "", tooltypes: &[], stack: 131072 };
    let date = settings::dos_date(s.package.date.as_ref())?;
    let (name, info) = (files::check_part(name)?, files::check_part(&format!("{name}.info"))?);
    lha::pack(&[lha::Member { name: &name, protection: 0, date, data: installer }, lha::Member { name: &info, protection: 2, date, data: &icon::make(&i)? }])
}

/// The program that records what another one opens. It isn't in any installer.
pub static TRACER: &[u8] = include_bytes!(env!("ALPACA_TRACER"));
pub static INSTALLER: &[u8] = include_bytes!("../art/installer.png");
pub static UNINSTALL: &[u8] = include_bytes!("../art/uninstall.png");

/// What the package still needs.
pub fn check(settings_file: &Path, trace: Option<&Path>) -> Result<Vec<check::Finding>, String> {
    let s = settings::read(settings_file)?;
    let files = files::collect(&s, folder_of(settings_file))?;
    let Some(t) = trace else { return check::check(&s, &files, None) };
    let whom = |e: String| format!("{}: {e}", t.display());
    let trace = check::read_trace(&std::fs::read(t).map_err(|e| whom(e.to_string()))?).map_err(whom)?;
    let mut files = files;
    files::add_icons(&s, folder_of(settings_file), &mut files)?;
    check::check(&s, &files, Some(&trace)).map_err(whom)
}

/// Reads the settings, collects the files and returns the finished installer.
pub fn build(settings_file: &Path, runtime: &[u8]) -> Result<(settings::Settings, Vec<u8>, format::Summary), String> {
    let s = settings::read(settings_file)?;
    let root = folder_of(settings_file);
    let mut files = files::collect(&s, root)?;
    let missing: Vec<_> = check::check(&s, &files, None)?.into_iter().filter(|f| matches!(f, check::Finding::Missing { certain: true, .. })).collect();
    if !missing.is_empty() { return Err(format!("files are missing.\n{}", check::report(&missing).0)) }
    files::add_icons(&s, root, &mut files)?;
    let (out, summary) = format::write(runtime, &s, &pages::collect(&s, root)?, &actions::collect(&s)?, files)?;
    Ok((s, out, summary))
}
