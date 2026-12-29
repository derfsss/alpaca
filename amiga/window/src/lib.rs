//! What Alpaca Studio needs of the crate eframe, for AmigaOS 4.
pub use egui;
pub mod paint;
#[cfg(target_os = "amigaos")]
mod window;

/// A line of a menu: its text ("" for a bar), its key, if it can be chosen, and the lines of a menu beside it.
pub type Line = (String, String, bool, Vec<String>);
/// The window's menus are these from now on. Gives what the user has chosen since the last time.
pub fn menus(ctx: &egui::Context, all: Vec<(String, Vec<Line>)>) -> Option<String> {
    ctx.data_mut(|d| { d.insert_temp(egui::Id::NULL, Menus(all)); d.remove_temp::<Chosen>(egui::Id::NULL).map(|c| c.0) })
}
#[derive(Clone, PartialEq)]
struct Menus(Vec<(String, Vec<Line>)>);
#[derive(Clone, Default)]
struct Chosen(String);

/// Opens a drawer in Workbench, also one that has no icon.
#[cfg(target_os = "amigaos")]
pub fn show_drawer(f: &std::path::Path) { window::show_drawer(f) }
/// Starts a program that then goes on by itself.
#[cfg(target_os = "amigaos")]
pub fn start(f: &std::path::Path) -> bool { window::start(f) }

/// This thread, and those that it starts, only get the time that others don't want.
#[cfg(target_os = "amigaos")]
pub fn background() { window::background() }

pub struct Frame;
pub trait App {
    fn logic(&mut self, _: &egui::Context, _: &mut Frame) {}
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame);
}
/// The window has no icon on AmigaOS.
pub mod icon_data { pub fn from_png_bytes(_: &[u8]) -> Result<egui::IconData, String> { Ok(Default::default()) } }
pub struct CreationContext { pub egui_ctx: egui::Context }
#[derive(Default)]
pub struct NativeOptions { pub viewport: egui::ViewportBuilder, pub centered: bool }
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T = (), E = Error> = std::result::Result<T, E>;
pub type Make = Box<dyn FnOnce(&CreationContext) -> Result<Box<dyn App>>>;

#[cfg(target_os = "amigaos")]
pub fn run_native(name: &str, options: NativeOptions, make: Make) -> Result { window::run(name, options, make) }
#[cfg(not(target_os = "amigaos"))]
pub fn run_native(_: &str, _: NativeOptions, _: Make) -> Result { Err("only for AmigaOS".into()) }
