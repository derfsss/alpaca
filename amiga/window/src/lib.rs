//! What Alpaca Studio needs of the crate eframe, for AmigaOS 4.
pub use egui;
pub mod paint;
#[cfg(target_os = "amigaos")]
mod window;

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
