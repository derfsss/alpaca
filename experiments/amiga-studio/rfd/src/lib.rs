use std::path::PathBuf;
pub struct FileDialog;
impl FileDialog {
    pub fn new() -> Self { Self }
    pub fn set_directory(self, _: impl AsRef<std::path::Path>) -> Self { self }
    pub fn set_title(self, _: &str) -> Self { self }
    pub fn add_filter(self, _: &str, _: &[&str]) -> Self { self }
    pub fn pick_file(self) -> Option<PathBuf> { None }
    pub fn pick_folder(self) -> Option<PathBuf> { None }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> { None }
    pub fn pick_folders(self) -> Option<Vec<PathBuf>> { None }
}
