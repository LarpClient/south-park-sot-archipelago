//! Ułatwienia dotyczące okna gry: wyciszanie po przełączeniu na inne okno.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *const c_void, kind: u32) -> i32;
    fn CoCreateInstance(class: *const Guid, outer: *const c_void, context: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
}
/// Wskaźnik na metodę numer `index` obiektu COM.
unsafe fn method(object: *mut c_void, index: usize) -> *const c_void {
    *(*(object as *const *const *const c_void)).add(index)
}
unsafe fn release(object: *mut c_void) {
    let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(method(object, 2));
    f(object);
}

/// Regulacja głośności tego procesu w mikserze Windows (ISimpleAudioVolume).
pub unsafe fn session_volume() -> Option<*mut c_void> {
    CoInitializeEx(null(), 0);
    let class = Guid(0xBCDE0395, 0xE52F, 0x467C, [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E]);
    let enumerator_id = Guid(0xA95664D2, 0x9614, 0x4F35, [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6]);
    let manager_id = Guid(0x77AA99A0, 0x1BD6, 0x484F, [0x8B, 0xC7, 0x2C, 0x65, 0x4C, 0x9A, 0x9B, 0x6F]);
    let mut enumerator = null_mut();
    if CoCreateInstance(&class, null(), 23, &enumerator_id, &mut enumerator) != 0 {
        return None;
    }
    let endpoint: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 = std::mem::transmute(method(enumerator, 4));
    let mut device = null_mut();
    let found = endpoint(enumerator, 0, 1, &mut device) == 0;
    release(enumerator);
    if !found {
        return None;
    }
    let activate: unsafe extern "system" fn(*mut c_void, *const Guid, u32, *const c_void, *mut *mut c_void) -> i32 = std::mem::transmute(method(device, 3));
    let mut manager = null_mut();
    let ok = activate(device, &manager_id, 23, null(), &mut manager) == 0;
    release(device);
    if !ok {
        return None;
    }
    let get: unsafe extern "system" fn(*mut c_void, *const Guid, u32, *mut *mut c_void) -> i32 = std::mem::transmute(method(manager, 4));
    let mut volume = null_mut();
    let ok = get(manager, null(), 0, &mut volume) == 0;
    release(manager);
    ok.then_some(volume)
}

pub unsafe fn set_mute(volume: *mut c_void, mute: bool) -> bool {
    let set: unsafe extern "system" fn(*mut c_void, i32, *const Guid) -> i32 = std::mem::transmute(method(volume, 5));
    set(volume, mute as i32, null()) == 0
}

#[cfg(test)]
pub unsafe fn muted(volume: *mut c_void) -> bool {
    let get: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 = std::mem::transmute(method(volume, 6));
    let mut value = 0;
    get(volume, &mut value) == 0 && value != 0
}

#[derive(Default)]
pub struct Window {
    volume: Option<*mut c_void>,
    silenced: bool,
    checked_marker: bool,
}

impl Window {
    pub unsafe fn update(&mut self, game_in_front: bool, mute_background: bool) {
        // Gra zamknięta w tle zostawiła wyciszenie: cofamy je przy następnym uruchomieniu.
        if !std::mem::replace(&mut self.checked_marker, true) && crate::deliver::file("sp_ap_muted").is_some_and(|m| m.exists()) {
            self.silenced = true;
        }
        let quiet = mute_background && !game_in_front;
        if quiet != self.silenced {
            if self.volume.is_none() {
                self.volume = session_volume();
            }
            if let Some(v) = self.volume {
                set_mute(v, quiet);
                self.silenced = quiet;
                // Windows pamięta wyciszenie po zamknięciu gry, więc zostawiamy sobie znacznik.
                if let Some(marker) = crate::deliver::file("sp_ap_muted") {
                    let _ = if quiet { std::fs::write(marker, "") } else { std::fs::remove_file(marker) };
                }
            }
        }
    }
}
