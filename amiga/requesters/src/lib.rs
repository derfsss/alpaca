//! What Alpaca Studio needs of the crate rfd, for AmigaOS 4: the file requesters of asl.library. Each waits for the user, so it
//! belongs into a thread. Names stay as AmigaOS has them, in ISO 8859-1.
#![cfg(target_os = "amigaos")]
use amigaos4::{library::Library, sys::{self, AslIFace, TagItem}};
use std::{ffi::{CStr, OsString}, os::unix::ffi::{OsStrExt, OsStringExt}, path::{Path, PathBuf}, sync::{Mutex, atomic::{AtomicPtr, AtomicUsize, Ordering::SeqCst}}};

/// The program's window: a requester opens on its screen, and the window sleeps meanwhile. Null for none.
pub static PARENT: AtomicPtr<sys::Window> = AtomicPtr::new(std::ptr::null_mut());
/// How many are open. The parent must not be closed before that is 0.
pub static OPEN: AtomicUsize = AtomicUsize::new(0);
/// The interface and the requester of each, as addresses.
static THEM: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
/// Asks all to close, as if the user had cancelled them. That takes a moment: see OPEN. One that has only just begun may not hear it, so ask again.
pub fn cancel() {
    let Ok(l) = THEM.try_lock() else { return };
    // SAFETY: a requester is given back only after it has left the list, and that needs the lock.
    for (i, r) in l.iter() { let i = *i as *mut AslIFace; unsafe { ((*i).AbortAslRequest)(i, *r as _) } }
}

/// Tags of libraries/asl.h.
mod tag {
    const D: u32 = 0x8008_0000;
    pub const TITLE: u32 = D + 1; pub const WINDOW: u32 = D + 2; pub const OWN_PORT: u32 = D + 42; pub const SLEEP: u32 = D + 43; pub const ON_TOP: u32 = D + 142; pub const DRAWER: u32 = D + 9; pub const PATTERN: u32 = D + 10; pub const SEVERAL: u32 = D + 45; pub const PATTERNS: u32 = D + 46;
    pub const DRAWERS_ONLY: u32 = D + 47; pub const NO_ICONS: u32 = D + 60; pub const TO_FRONT: u32 = D + 131; pub const ACTIVATE: u32 = D + 132;
}

#[derive(Default)]
pub struct FileDialog { drawer: Vec<u8>, title: String, kinds: Vec<String> }
impl FileDialog {
    pub fn new() -> Self { Self::default() }
    pub fn set_directory(mut self, p: impl AsRef<Path>) -> Self { self.drawer = p.as_ref().as_os_str().as_bytes().to_vec(); self }
    pub fn set_title(mut self, t: &str) -> Self { self.title = t.into(); self }
    pub fn add_filter(mut self, _: &str, kinds: &[&str]) -> Self { self.kinds.extend(kinds.iter().map(|k| k.to_string())); self }
    pub fn pick_file(self) -> Option<PathBuf> { self.ask(false, false).into_iter().next() }
    pub fn pick_folder(self) -> Option<PathBuf> { self.ask(true, false).into_iter().next() }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> { Some(self.ask(false, true)).filter(|l| !l.is_empty()) }
    /// asl.library can only give one drawer.
    pub fn pick_folders(self) -> Option<Vec<PathBuf>> { Some(self.ask(true, false)).filter(|l| !l.is_empty()) }

    fn ask(self, drawers: bool, several: bool) -> Vec<PathBuf> {
        let c = |t: &[u8]| { let mut t: Vec<u8> = t.iter().copied().filter(|b| *b != 0).collect(); t.push(0); t };
        let (title, drawer) = (c(&self.title.chars().map(|c| u8::try_from(c).unwrap_or(b'?')).collect::<Vec<u8>>()), c(&self.drawer));
        let pattern = c(match self.kinds.as_slice() { [] => String::new(), [k] => format!("#?.{k}"), l => format!("#?.({})", l.join("|")) }.as_bytes());
        let mut tags = vec![(tag::TITLE, title.as_ptr() as u32), (tag::TO_FRONT, 1), (tag::ACTIVATE, 1), (tag::NO_ICONS, !self.kinds.iter().any(|k| k == "info") as u32)];
        if drawer.len() > 1 { tags.push((tag::DRAWER, drawer.as_ptr() as u32)) }
        if drawers { tags.push((tag::DRAWERS_ONLY, 1)) } else if pattern.len() > 1 { tags.extend([(tag::PATTERNS, 1), (tag::PATTERN, pattern.as_ptr() as u32)]) }
        // Another task waits at the window's own port.
        let parent = PARENT.load(SeqCst);
        if !parent.is_null() { tags.extend([(tag::WINDOW, parent as u32), (tag::OWN_PORT, 1), (tag::SLEEP, 1)]) }
        // Behind the window that waits for it nobody would find it.
        tags.push((tag::ON_TOP, 1));
        if several { tags.push((tag::SEVERAL, 1)) }
        tags.push((0, 0));
        let tags: Vec<TagItem> = tags.into_iter().map(|(t, d)| TagItem { ti_Tag: t, ti_Data: d }).collect();
        let Ok(lib) = Library::open("asl.library", 53) else { return Vec::new() };
        let Ok(i) = lib.interface::<AslIFace>("main", 1) else { return Vec::new() };
        let i = i.as_ptr();
        // SAFETY: a requester of our own, used only here. Its texts (struct FileRequester) are copied before it is given back.
        unsafe {
            let r = ((*i).AllocAslRequest)(i, 0, std::ptr::null());
            if r.is_null() { return Vec::new() }
            let mut l = Vec::new();
            OPEN.fetch_add(1, SeqCst);
            THEM.lock().unwrap().push((i as usize, r as usize));
            let yes = ((*i).AslRequest)(i, r, tags.as_ptr()) != 0;
            THEM.lock().unwrap().retain(|t| t.1 != r as usize);
            OPEN.fetch_sub(1, SeqCst);
            if yes {
                let r = r as *const u8;
                let at = |o: usize| r.add(o).cast::<*const u8>().read_unaligned();
                let name = |p: *const u8| PathBuf::from(OsString::from_vec(if p.is_null() { Vec::new() } else { CStr::from_ptr(p.cast()).to_bytes().to_vec() }));
                let drawer = name(at(8));
                let (n, list) = (r.add(32).cast::<i32>().read_unaligned(), at(36));
                if several && n > 0 && !list.is_null() { for k in 0..n as usize { l.push(drawer.join(name(list.add(k * 8 + 4).cast::<*const u8>().read_unaligned()))) } }
                else if drawers { l.push(drawer) }
                else if !name(at(4)).as_os_str().is_empty() { l.push(drawer.join(name(at(4)))) }
            }
            ((*i).FreeAslRequest)(i, r);
            l
        }
    }
}
