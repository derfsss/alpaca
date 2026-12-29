//! File names, arguments and output, as the system that Alpaca runs on wants them.
//! Everything inside Alpaca is UTF-8, and AmigaOS has one byte for a character: ISO 8859-1, like the names in a package.
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// What AmigaOS can't have in a name becomes "?", which no file has.
pub fn to_latin(s: &str) -> Vec<u8> { s.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect() }
pub fn from_latin(b: &[u8]) -> String { b.iter().map(|&b| b as char).collect() }

#[cfg(target_os = "amigaos")]
mod system {
    use super::*;
    use std::os::unix::{ffi::{OsStrExt, OsStringExt}, fs::PermissionsExt};
    pub fn path(s: &str) -> PathBuf { std::ffi::OsString::from_vec(to_latin(s)).into() }
    pub fn text(s: &OsStr) -> Option<String> { Some(from_latin(s.as_bytes())) }
    pub fn line(s: &str) -> Vec<u8> { to_latin(s) }
    pub fn program(p: &Path) -> std::io::Result<()> { std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)) }
    pub fn argument(s: String) -> String { up(&s) }
    unsafe extern "C" { fn alpaca_stopped() -> std::ffi::c_int; }
    pub fn stopped() -> bool { unsafe { alpaca_stopped() != 0 } }
}
#[cfg(not(target_os = "amigaos"))]
mod system {
    use super::*;
    pub fn path(s: &str) -> PathBuf { s.into() }
    pub fn text(s: &OsStr) -> Option<String> { s.to_str().map(String::from) }
    pub fn line(s: &str) -> Vec<u8> { s.as_bytes().to_vec() }
    pub fn program(_: &Path) -> std::io::Result<()> { Ok(()) }
    pub fn argument(s: String) -> String { s }
    pub fn stopped() -> bool { false }
}

/// In the Shell each "/" at the start is the drawer above. Rust has ".." for that.
#[cfg_attr(not(target_os = "amigaos"), allow(dead_code))]
fn up(s: &str) -> String {
    let below = s.trim_start_matches('/');
    let way = "../".repeat(s.len() - below.len()) + below;
    if below.is_empty() { way.trim_end_matches('/').into() } else { way }
}

pub use system::{path, program};

/// Set to true by somebody else to stop what this thread is doing.
pub type Stop = std::sync::Arc<std::sync::atomic::AtomicBool>;
thread_local! { static STOP: std::cell::RefCell<Option<Stop>> = const { std::cell::RefCell::new(None) }; }
/// From now on this thread listens to it. Those that it starts have to be told too.
pub fn listen(to: Option<Stop>) { STOP.with(|s| *s.borrow_mut() = to) }
pub fn listening() -> Option<Stop> { STOP.with(|s| s.borrow().clone()) }
/// Also Ctrl-C in the Amiga's Shell, of which only the first thread is told. Other systems end the program themselves.
pub fn stopped() -> bool { system::stopped() || STOP.with(|s| s.borrow().as_ref().is_some_and(|s| s.load(std::sync::atomic::Ordering::Relaxed))) }

/// The name or the whole path as text.
pub trait Show {
    /// None if it isn't valid text.
    fn valid(&self) -> Option<String>;
    fn show(&self) -> String;
}
impl Show for OsStr {
    fn valid(&self) -> Option<String> { system::text(self) }
    fn show(&self) -> String { system::text(self).unwrap_or_else(|| self.to_string_lossy().into_owned()) }
}
impl Show for Path {
    fn valid(&self) -> Option<String> { self.as_os_str().valid() }
    fn show(&self) -> String { self.as_os_str().show() }
}

/// A file with this name in the folder. Use it in place of join for a name that comes from a text.
pub trait At { fn at(&self, name: impl AsRef<str>) -> PathBuf; }
impl At for Path { fn at(&self, name: impl AsRef<str>) -> PathBuf { self.join(path(name.as_ref())) } }

pub fn arguments() -> Vec<String> { std::env::args_os().skip(1).map(|a| system::argument(a.show())).collect() }

/// Writes to the output or the error stream. If nobody reads it any more, that is no error.
pub fn say(s: &str, error: bool) {
    use std::io::Write;
    let line = system::line(s);
    let _ = if error { std::io::stderr().write_all(&line) } else { let mut o = std::io::stdout().lock(); o.write_all(&line).and_then(|_| o.flush()) };
}

#[test]
fn names() {
    assert_eq!(to_latin("Gr\u{fc}\u{df}e \u{20ac}"), b"Gr\xfc\xdfe ?");
    assert_eq!(from_latin(b"Gr\xfc\xdfe"), "Gr\u{fc}\u{df}e");
    assert!((0..=255).all(|b| to_latin(&from_latin(&[b])) == [b]));
    for (shell, rust) in [("/", ".."), ("//", "../.."), ("/x/y", "../x/y"), ("//x", "../../x"), ("x/y", "x/y"), ("Work:x", "Work:x"), ("", "")] { assert_eq!(up(shell), rust) }
    assert_eq!(Path::new("a").at("Gr\u{fc}\u{df}e").file_name().unwrap().show(), "Gr\u{fc}\u{df}e");
}
