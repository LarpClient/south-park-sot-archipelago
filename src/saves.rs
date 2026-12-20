//! Osobne zapisy dla moda: gra pytana o "Dokumenty" dostaje `Dokumenty\South Park Archipelago`.
//! Bez tej DLL gra wraca do zwykłych zapisów.

use std::ffi::{c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

const DIR: &str = "South Park Archipelago";
const GAME: &str = r"My Games\South Park - The Stick of Truth";
const CSIDL_PERSONAL: i32 = 5;

type GetFolder = unsafe extern "system" fn(isize, i32, isize, u32, *mut u8) -> i32;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(name: *const u8) -> *const c_void;
    fn GetProcAddress(m: *const c_void, name: *const u8) -> *const c_void;
}

static PREPARED: AtomicBool = AtomicBool::new(false);

unsafe fn real() -> Option<GetFolder> {
    let f = GetProcAddress(LoadLibraryA(c"shell32.dll".as_ptr().cast()), c"SHGetFolderPathA".as_ptr().cast());
    (!f.is_null()).then(|| std::mem::transmute::<*const c_void, GetFolder>(f))
}

/// Kopiuje ustawienia (bez zapisów), żeby w modzie nie ustawiać wszystkiego od nowa.
fn copy_settings(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else { return };
    for e in entries.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        let is_save = src.extension().is_some_and(|x| x.eq_ignore_ascii_case("sav"));
        if src.is_file() && !is_save && !dst.exists() {
            let _ = std::fs::copy(src, dst);
        }
    }
}

unsafe extern "system" fn folder(hwnd: isize, csidl: i32, token: isize, flags: u32, path: *mut u8) -> i32 {
    let Some(real) = real() else { return 0x8000_4005u32 as i32 };
    let hr = real(hwnd, csidl, token, flags, path);
    if hr != 0 || csidl & 0xff != CSIDL_PERSONAL {
        return hr;
    }
    // Ścieżka spoza ASCII: nie ryzykujemy złego kodowania, piszemy o tym w logu.
    let Ok(docs) = CStr::from_ptr(path.cast()).to_str() else {
        crate::log("zapisy: nietypowa sciezka Dokumentow, NIE przekierowano");
        return hr;
    };
    let docs = PathBuf::from(docs);
    let new = docs.join(DIR);
    let Some(text) = new.to_str().filter(|t| t.len() < 200) else { return hr };
    if !PREPARED.swap(true, SeqCst) {
        let target = new.join(GAME);
        if std::fs::create_dir_all(&target).is_ok() {
            copy_settings(&docs.join(GAME), &target);
        }
        crate::log(&format!("zapisy moda: {}", target.display()));
    }
    std::ptr::copy_nonoverlapping(text.as_ptr(), path, text.len());
    *path.add(text.len()) = 0;
    hr
}

pub fn redirect() {
    let ours = folder as GetFolder as usize as u32;
    match unsafe { crate::patch_import(b"shell32.dll", b"SHGetFolderPathA", ours) } {
        Some(true) => crate::log("zapisy: przekierowanie zalozone"),
        Some(false) => {}
        None => crate::log("zapisy: nie znaleziono SHGetFolderPathA, gra uzyje zwyklych zapisow"),
    }
}
