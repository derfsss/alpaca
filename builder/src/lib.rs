pub mod files;
pub mod format;
pub mod settings;

use std::path::Path;

pub static RUNTIME: &[u8] = include_bytes!(env!("ALPACA_RUNTIME"));

/// Reads the settings, collects the files and returns the finished installer.
pub fn build(settings_file: &Path) -> Result<(settings::Settings, Vec<u8>, format::Summary), String> {
    let s = settings::read(settings_file)?;
    let root = settings_file.parent().unwrap_or(Path::new(""));
    let files = files::collect(&s, root)?;
    let (out, summary) = format::write(RUNTIME, &s.package, files)?;
    Ok((s, out, summary))
}
