//! Koniec fabuły: gra odtwarza filmik 436_end. Podglądamy otwieranie filmików.

use std::ffi::{c_char, c_void};

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(name: *const u8) -> *const u8;
    fn GetProcAddress(m: *const c_void, name: *const u8) -> *const c_void;
}

type BinkOpen = unsafe extern "system" fn(*const c_char, u32) -> *const c_void;

unsafe extern "system" fn bink_open(name: *const c_char, flags: u32) -> *const c_void {
    if path_has_end(name as usize) {
        if let Some(path) = crate::deliver::file("sp_ap_goal.txt") {
            let _ = std::fs::write(path, "koniec fabuly\n");
        }
        crate::log("KONIEC FABULY");
    }
    let real = GetProcAddress(GetModuleHandleA(c"bink2w32.dll".as_ptr().cast()).cast(), c"_BinkOpen@8".as_ptr().cast());
    if real.is_null() {
        return std::ptr::null();
    }
    std::mem::transmute::<*const c_void, BinkOpen>(real)(name, flags)
}

/// Czyta po bajcie, bezpiecznie: przy otwieraniu z pamięci `name` nie jest tekstem.
fn path_has_end(address: usize) -> bool {
    path_contains(address, b"436_end")
}

fn path_contains(address: usize, part: &[u8]) -> bool {
    let bytes: Vec<u8> = (0..260).map_while(|i| crate::read::<1>(address + i).map(|b| b[0]).filter(|&c| c != 0)).collect();
    bytes.windows(part.len()).any(|w| w == part)
}

pub fn watch() {
    let ours = bink_open as BinkOpen as usize as u32;
    match unsafe { crate::patch_import(b"bink2w32.dll", b"_BinkOpen@8", ours) } {
        Some(true) => crate::log("zakonczenie: podpiete"),
        Some(false) => {}
        None => crate::log("zakonczenie: nie znaleziono BinkOpen, na koncu wpisz /goal w kliencie"),
    }
}
