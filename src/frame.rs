//! Praca "co klatkę". Skrypty gry odzywają się tylko przy zdarzeniach, więc gdy postać stoi,
//! przedmioty by czekały. Podpinamy się pod pętlę komunikatów okna (wątek gry, między klatkami)
//! i wołamy funkcje gry na kopii ostatnio widzianego kontekstu skryptu.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn GetTickCount() -> u32;
    fn LoadLibraryA(name: *const u8) -> *const c_void;
    fn GetProcAddress(m: *const c_void, name: *const u8) -> *const c_void;
}

const AMX_BYTES: usize = 192;

/// Nasz własny "skrypt": kopia struktury AMX i nagłówka oraz prywatny bufor danych.
struct Context {
    amx: [u8; AMX_BYTES],
    header: [u8; 64],
    data: [u8; 4096],
}
static CONTEXT: Mutex<Option<Box<Context>>> = Mutex::new(None);
/// Wątek, w którym gra uruchamia skrypty - tylko w nim wolno wołać jej funkcje.
static THREAD: AtomicU32 = AtomicU32::new(0);
/// Kiedy ostatnio żył poziom (skrzynki odzywają się co klatkę). Bez tego nie ruszamy gry.
static LEVEL: AtomicU32 = AtomicU32::new(0);
static REAL: AtomicU32 = AtomicU32::new(0);

pub fn level_alive() {
    LEVEL.store(unsafe { GetTickCount() }.max(1), SeqCst);
}

/// Czy poziom (mapa) przed chwilą żył.
pub fn level_recent() -> bool {
    let level = LEVEL.load(SeqCst);
    level != 0 && unsafe { GetTickCount().wrapping_sub(level) } < 1000
}

pub fn remember(amx: usize) {
    THREAD.store(unsafe { GetCurrentThreadId() }, SeqCst);
    let Some(copy) = crate::read::<AMX_BYTES>(amx) else { return };
    let base = u32::from_le_bytes([copy[0], copy[1], copy[2], copy[3]]) as usize;
    let Some(header) = crate::read::<64>(base) else { return };
    let Ok(mut guard) = CONTEXT.try_lock() else { return };
    let context = guard.get_or_insert_with(|| Box::new(Context { amx: [0; AMX_BYTES], header: [0; 64], data: [0; 4096] }));
    context.amx = copy;
    context.header = header;
    let (header, data) = (context.header.as_ptr() as u32, context.data.as_ptr() as u32);
    context.amx[0..4].copy_from_slice(&header.to_le_bytes()); // base
    context.amx[8..12].copy_from_slice(&data.to_le_bytes()); // data
}

fn tick() {
    let level = LEVEL.load(SeqCst);
    if level == 0 || unsafe { GetTickCount().wrapping_sub(level) } > 500 {
        return; // menu, ładowanie albo pauza
    }
    if THREAD.load(SeqCst) != unsafe { GetCurrentThreadId() } {
        return;
    }
    // Zwalniamy blokadę przed wywołaniem: funkcja gry może uruchomić skrypt i wrócić do remember().
    let amx = match CONTEXT.try_lock() {
        Ok(guard) => guard.as_ref().map(|c| c.amx.as_ptr() as usize),
        Err(_) => None,
    };
    if let Some(amx) = amx {
        crate::deliver::pump(amx);
    }
}

type Peek = unsafe extern "system" fn(*mut u8, isize, u32, u32, u32) -> i32;

unsafe extern "system" fn peek(message: *mut u8, window: isize, min: u32, max: u32, remove: u32) -> i32 {
    tick();
    let real: Peek = std::mem::transmute(REAL.load(SeqCst) as usize);
    real(message, window, min, max, remove)
}

pub unsafe fn install() {
    let user32 = LoadLibraryA(c"user32.dll".as_ptr().cast());
    for name in [c"PeekMessageA", c"PeekMessageW"] {
        let real = GetProcAddress(user32, name.as_ptr().cast());
        REAL.store(real as u32, SeqCst);
        if crate::patch_import(b"user32.dll", name.to_bytes(), peek as Peek as usize as u32).is_some() {
            crate::log("klatki: podpiete");
            return;
        }
    }
    crate::log("klatki: nie znaleziono petli komunikatow - przedmioty tylko przy zdarzeniach");
}
