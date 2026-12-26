pub mod actions;
pub mod files;
pub mod format;
pub mod icon;
pub mod language;
pub mod lha;
pub mod pages;
pub mod script;
pub mod settings;

use std::path::Path;

pub static RUNTIME: &[u8] = include_bytes!(env!("ALPACA_RUNTIME"));

/// The installer and its icon in an .lha, for users who start it from Workbench.
pub fn archive(s: &settings::Settings, root: &Path, name: &str, installer: &[u8]) -> Result<Vec<u8>, String> {
    let picture = match &s.look.icon { Some(f) => icon::load(&root.join(f))?, None => files::builtin(INSTALLER)? };
    let i = icon::Icon { kind: icon::Type::Tool, picture, selected: None, tool: "", tooltypes: &[], stack: 131072 };
    let date = settings::dos_date(s.package.date.as_ref())?;
    let (name, info) = (files::check_part(name)?, files::check_part(&format!("{name}.info"))?);
    lha::pack(&[lha::Member { name: &name, protection: 0, date, data: installer }, lha::Member { name: &info, protection: 2, date, data: &icon::make(&i)? }])
}

pub static INSTALLER: &[u8] = include_bytes!("../art/installer.png");
pub static UNINSTALL: &[u8] = include_bytes!("../art/uninstall.png");

/// Reads the settings, collects the files and returns the finished installer.
pub fn build(settings_file: &Path, runtime: &[u8]) -> Result<(settings::Settings, Vec<u8>, format::Summary), String> {
    let s = settings::read(settings_file)?;
    let root = settings_file.parent().unwrap_or(Path::new(""));
    let mut files = files::collect(&s, root)?;
    files::add_icons(&s, root, &mut files)?;
    let (out, summary) = format::write(runtime, &s, &pages::collect(&s, root)?, &actions::collect(&s)?, files)?;
    Ok((s, out, summary))
}
