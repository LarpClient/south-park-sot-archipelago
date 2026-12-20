//! Wykrywanie otwartych skrzynek: metoda 17 spawnera łupu odzywa się w chwili otwarcia (sprawdzone w grze).

use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Write;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *const u8;
    fn VirtualAlloc(addr: *const c_void, n: usize, kind: u32, prot: u32) -> *mut u8;
    fn VirtualProtect(addr: *mut c_void, n: usize, prot: u32, old: *mut u32) -> i32;
}

/// Szuka w obiekcie (i o jeden lub dwa wskaźniki dalej) nazwy skrzynki.
fn chest_name(this: usize) -> Option<String> {
    let text = |a: usize| -> Option<String> {
        let raw = crate::read::<48>(a)?;
        let s = std::str::from_utf8(raw.split(|&c| c == 0).next()?).ok()?;
        ((s.starts_with("chest_") || s.starts_with("chinpokomon_")) && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')).then(|| s.to_string())
    };
    (0..0x180).step_by(4).find_map(|off| {
        let p = crate::read_u32(this + off)? as usize;
        text(this + off)
            .or_else(|| text(p))
            .or_else(|| (0..0x60).step_by(4).find_map(|o| text(crate::read_u32(p + o)? as usize)))
    })
}

pub(crate) fn record(chest: &str) {
    let Some(path) = crate::deliver::file("sp_ap_checks.txt") else { return };
    if std::fs::read_to_string(&path).unwrap_or_default().lines().any(|l| l == chest) {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{chest}");
        crate::log(&format!("LOKACJA: {chest}"));
    }
}

static NEAR: Mutex<Option<Near>> = Mutex::new(None);

#[derive(Default)]
struct Near {
    /// obiekt -> (nazwa skrzynki, kiedy ostatnio się odezwał)
    seen: HashMap<u32, (Option<String>, Instant)>,
    written: String,
    checked: Option<Instant>,
}

/// Co sekundę zapisuje do sp_ap_area.txt skrzynki, które gra ma teraz wczytane.
extern "C" fn on_near(_id: u32, this: u32) {
    crate::frame::level_alive();
    let Ok(mut guard) = NEAR.lock() else { return };
    let near = guard.get_or_insert_with(Near::default);
    let now = Instant::now();
    let entry = near.seen.entry(this).or_insert_with(|| (chest_name(this as usize), now));
    if now.duration_since(entry.1) > Duration::from_secs(3) {
        entry.0 = chest_name(this as usize); // ten adres mógł dostać nowy obiekt
    }
    entry.1 = now;
    if near.checked.is_some_and(|t| now.duration_since(t) < Duration::from_secs(1)) {
        return;
    }
    near.checked = Some(now);
    near.seen.retain(|_, (_, t)| now.duration_since(*t) < Duration::from_secs(3));
    let mut names: Vec<&str> = near.seen.values().filter_map(|(n, _)| n.as_deref()).collect();
    names.sort_unstable();
    let text = names.join("\n");
    if text != near.written {
        if let Some(path) = crate::deliver::file("sp_ap_area.txt") {
            let _ = std::fs::write(path, &text);
        }
        near.written = text;
    }
}

extern "C" fn on_open(_id: u32, this: u32) {
    match chest_name(this as usize) {
        Some(chest) => {
            record(&chest);
            if chest.starts_with("chest_") {
                crate::deliver::chest_opened();
            }
        }
        None => crate::log(&format!("otwarto pojemnik bez nazwy chest_* (obj={this:#x}) - nie liczy sie")),
    }
}

/// Zastępuje wpis w tablicy wirtualnej krótką wstawką: zapisz rejestry, zawołaj nas, skocz do oryginału.
pub unsafe fn hook_slot(slot: *mut u32, id: u32, handler: extern "C" fn(u32, u32)) -> bool {
    let code = VirtualAlloc(std::ptr::null(), 64, 0x3000, 0x40);
    if code.is_null() {
        return false;
    }
    let orig = Box::leak(Box::new(slot.read()));
    let mut c = vec![0x9C, 0x60, 0x51, 0x68]; // pushfd; pushad; push ecx; push id
    c.extend(id.to_le_bytes());
    c.push(0xE8); // call handler
    let next = code as usize + c.len() + 4;
    c.extend((handler as usize).wrapping_sub(next).to_le_bytes());
    c.extend([0x83, 0xC4, 0x08, 0x61, 0x9D, 0xFF, 0x25]); // add esp,8; popad; popfd; jmp [orig]
    c.extend((orig as *mut u32 as u32).to_le_bytes());
    std::ptr::copy_nonoverlapping(c.as_ptr(), code, c.len());
    let mut old = 0;
    if VirtualProtect(slot.cast(), 4, 0x04, &mut old) == 0 {
        return false;
    }
    slot.write(code as u32);
    VirtualProtect(slot.cast(), 4, old, &mut old);
    true
}

/// Adres tablicy wirtualnej DS_Component_Loot_Spawner, potwierdzany przez RTTI.
pub unsafe fn install() {
    let shift = (GetModuleHandleW(std::ptr::null()) as usize).wrapping_sub(0x40_0000);
    let table = 0xbcc094usize.wrapping_add(shift);
    let ok = crate::read_u32(table.wrapping_sub(4))
        .and_then(|col| crate::read_u32(col as usize + 12))
        .and_then(|td| crate::read::<64>(td as usize + 8))
        .is_some_and(|raw| raw.starts_with(b".?AVDS_Component_Loot_Spawner@Game_Component@OEI@@"));
    let done = ok
        && hook_slot((table + 17 * 4) as *mut u32, 17, on_open)
        && hook_slot((table + 9 * 4) as *mut u32, 9, on_near);
    crate::log(if done { "skrzynki: podpiete" } else { "skrzynki: inna wersja gry, NIE podpiete" });
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

    static SEEN: AtomicU32 = AtomicU32::new(0);

    extern "C" fn handler(_id: u32, this: u32) {
        SEEN.store(this, SeqCst);
    }

    extern "thiscall" fn method(this: *const u32, x: u32) -> u32 {
        unsafe { *this + x }
    }

    #[test]
    fn hooked_method_still_works() {
        type M = extern "thiscall" fn(*const u32, u32) -> u32;
        let table: &mut [u32; 1] = Box::leak(Box::new([method as M as usize as u32]));
        assert!(unsafe { super::hook_slot(table.as_mut_ptr(), 0, handler) });
        let f: M = unsafe { std::mem::transmute(std::ptr::read_volatile(table.as_ptr()) as usize) };
        let obj = 40u32;
        assert_eq!(f(&obj, 2), 42);
        assert_eq!(f(&obj, 3), 43);
        assert_eq!(SEEN.load(SeqCst), &obj as *const u32 as u32);
    }
}
