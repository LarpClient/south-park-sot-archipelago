//! Testowa DLL (udaje dinput8.dll): podpina się pod funkcje skryptów gry i loguje ich wywołania.
//! Niczego w grze nie zmienia poza wskaźnikami w tabeli funkcji w pamięci.

mod abilities;
mod damage;
mod display;
mod deliver;
mod fix;
mod frame;
mod goal;
mod overlay;
mod saves;
mod spy;
mod speed;

use std::arch::naked_asm;
use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

const HOOKS: [&str; 30] = [
    "give_item", "remove_item", "give_money", "give_ability", "remove_ability",
    "unlockable_give_to_player", "unlock_friend_via_unlockable", "variable_set_bool",
    "variable_set_int", "mission_set_status", "objective_set_status",
    "loot_spawner_mark_expended", "spawn_loot", "party_grant_xp_award",
    "change_level", "trigger_transition", // przejścia między poziomami: pod przyszłą bramkę na questy
    // Częste wywołania: nie logujemy, służą tylko jako okazja do rozdania przedmiotów.
    "variable_get_bool", "variable_get_int", "variable_get_float", "has_item",
    // Potrzebne tylko ich adresy (pułapki, odzyskiwanie).
    "equip_item", "take_money", "unlockable_get_current_stack_size",
    "item_is_equipped", // auto-equip
    "object_get_by_tag", "apply_status_effect", "game_state_in_combat", // efekty na walkę
    "health_get_current", "health_set_current", // DeathLink
    "health_get_max", // ułatwienia w walce
];
const LOGGED: usize = 16;
/// Oryginalna funkcja gry o tej nazwie (0, jeśli nie znaleziona).
pub(crate) fn original(name: &str) -> usize {
    HOOKS.iter().position(|h| *h == name).map_or(0, |i| unsafe { (*(&raw const ORIG))[i] })
}
const MAX_LINES: usize = 20_000;

static mut ORIG: [usize; 30] = [0; 30];
static LINES: AtomicUsize = AtomicUsize::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *const u8;
    fn GetModuleHandleA(name: *const u8) -> *const u8;
    fn LoadLibraryW(name: *const u16) -> *const c_void;
    fn GetProcAddress(m: *const c_void, name: *const u8) -> *const c_void;
    fn GetSystemDirectoryW(buf: *mut u16, len: u32) -> u32;
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(p: isize, addr: usize, buf: *mut u8, n: usize, read: *mut usize) -> i32;
    fn VirtualProtect(addr: *mut c_void, n: usize, prot: u32, old: *mut u32) -> i32;
}

/// Log nie rośnie bez końca: po 1 MB zaczynamy nowy, stary zostaje jako sp_ap.old.log.
fn rotate_log() {
    let Some(path) = deliver::file("sp_ap.log") else { return };
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 1 << 20) {
        let _ = std::fs::rename(&path, path.with_file_name("sp_ap.old.log"));
    }
}

pub(crate) fn log(line: &str) {
    if LINES.fetch_add(1, SeqCst) >= MAX_LINES {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let path = exe.with_file_name("sp_ap.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

/// Podmienia wpis w tablicy importów exe. `Some(true)` = podmieniono, `Some(false)` = już było.
pub(crate) unsafe fn patch_import(dll: &[u8], function: &[u8], ours: u32) -> Option<bool> {
    let base = GetModuleHandleA(std::ptr::null());
    let u32_at = |o: usize| (base.add(o) as *const u32).read_unaligned() as usize;
    let name_at = |o: usize| std::ffi::CStr::from_ptr(base.add(o).cast()).to_bytes();
    let mut desc = u32_at(u32_at(0x3c) + 24 + 96 + 8);
    while desc != 0 && u32_at(desc + 12) != 0 {
        let (names, iat) = (u32_at(desc), u32_at(desc + 16));
        if names != 0 && name_at(u32_at(desc + 12)).eq_ignore_ascii_case(dll) {
            let mut i = 0;
            while u32_at(names + i) != 0 {
                let n = u32_at(names + i);
                if n & 0x8000_0000 == 0 && name_at(n + 2) == function {
                    let slot = base.add(iat + i) as *mut u32;
                    let mut old = 0;
                    if slot.read() == ours || VirtualProtect(slot.cast(), 4, 0x04, &mut old) == 0 {
                        return Some(false);
                    }
                    slot.write(ours);
                    VirtualProtect(slot.cast(), 4, old, &mut old);
                    return Some(true);
                }
                i += 4;
            }
        }
        desc += 20;
    }
    None
}

/// Jak `read`, ale do gotowego bufora dowolnej wielkości.
pub(crate) fn read_into(addr: usize, out: &mut [u8]) -> bool {
    let mut got = 0;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), addr, out.as_mut_ptr(), out.len(), &mut got) };
    ok != 0 && got == out.len()
}

/// Czytanie, które nie wywali gry przy złym adresie.
pub(crate) fn read<const N: usize>(addr: usize) -> Option<[u8; N]> {
    let mut b = [0u8; N];
    let mut got = 0;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), addr, b.as_mut_ptr(), N, &mut got) };
    (ok != 0 && got == N).then_some(b)
}

pub(crate) fn read_u32(addr: usize) -> Option<u32> {
    read::<4>(addr).map(u32::from_le_bytes)
}

/// Adres danych skryptu. Pawn 4: {base, code, data}; gdy `data` puste, liczymy z nagłówka.
pub(crate) fn data_address(amx: usize) -> Option<usize> {
    match read_u32(amx + 8)? as usize {
        0 => {
            let base = read_u32(amx)? as usize;
            Some(base + read_u32(base + 16)? as usize)
        }
        data => Some(data),
    }
}

/// Napis Pawna (komórki 64-bit): spakowany albo znak na komórkę.
fn pawn_string(amx: usize, offset: u64) -> Option<String> {
    let data = data_address(amx)?;
    let at = data.checked_add(usize::try_from(offset).ok()?)?;
    let mut out = String::new();
    'cells: for i in 0..24 {
        let cell = u64::from_le_bytes(read::<8>(at + i * 8)?);
        if cell == 0 {
            break;
        }
        let chars: Vec<u8> = if cell > 0xff {
            cell.to_be_bytes().to_vec()
        } else {
            vec![cell as u8]
        };
        for c in chars {
            if c == 0 {
                break 'cells;
            }
            if !(0x20..0x7f).contains(&c) {
                return None;
            }
            out.push(c as char);
        }
    }
    (out.len() > 1).then_some(out)
}

extern "C" fn on_call(index: usize, amx: usize, params: usize) {
    fix::apply();
    frame::remember(amx);
    deliver::pump(amx);
    let function = HOOKS[index.min(HOOKS.len() - 1)];
    abilities::block(function, amx, params);
    checks(function, amx, params);
    if index >= LOGGED {
        return;
    }
    let count = read::<8>(params).map_or(0, u64::from_le_bytes) / 8;
    let mut args = Vec::new();
    for i in 1..=count.min(8) as usize {
        let Some(v) = read::<8>(params + i * 8).map(u64::from_le_bytes) else { break };
        match pawn_string(amx, v) {
            Some(s) => args.push(format!("{} \"{s}\"", v as i64)),
            None => args.push(format!("{}", v as i64)),
        }
    }
    log(&format!("{}({})", HOOKS[index], args.join(", ")));
}

/// Lokacje inne niż skrzynki: nowy znajomy i skończony quest.
fn checks(function: &str, amx: usize, params: usize) {
    let arg = |i: usize| read::<8>(params + i * 8).map(u64::from_le_bytes);
    // Cele zadań: 2 = nowy, 0 = wykonany. Klient pokazuje ich polskie tytuły.
    if function == "objective_set_status" {
        if let (Some(status @ (0 | 2)), Some(name)) = (arg(2), arg(1).and_then(|offset| pawn_string(amx, offset))) {
            deliver::objective(&name, status == 2);
        }
        return;
    }
    let friend = function == "unlock_friend_via_unlockable";
    // Status questa: 3 = ukończony, 4 = zakończony porażką (tak ustawia je biblioteka misji gry).
    if !(friend || function == "mission_set_status" && matches!(arg(2), Some(3 | 4))) {
        return;
    }
    let Some(name) = arg(1).and_then(|offset| pawn_string(amx, offset)) else { return };
    if !friend || name.starts_with("friend_") {
        spy::record(&name);
    }
}

/// Loguje i skacze do oryginału; stos i rejestry zostają nietknięte, więc konwencja wywołania nie gra roli.
#[unsafe(naked)]
extern "C" fn thunk<const I: usize>() {
    naked_asm!(
        "pushfd",
        "pushad",
        "push dword ptr [esp + 44]", // params
        "push dword ptr [esp + 44]", // amx
        "push {i}",
        "call {f}",
        "add esp, 12",
        "popad",
        "popfd",
        "jmp dword ptr [{orig} + {off}]",
        i = const I,
        off = const I * 4,
        f = sym on_call,
        orig = sym ORIG,
    )
}

macro_rules! thunks {
    ($($i:literal)*) => { [$(thunk::<$i> as extern "C" fn()),*] };
}

/// Sekcje głównego exe: (adres, rozmiar, czy to kod).
unsafe fn sections(base: *const u8) -> Vec<(usize, usize, bool)> {
    let u16_at = |o: usize| (base.add(o) as *const u16).read_unaligned() as usize;
    let u32_at = |o: usize| (base.add(o) as *const u32).read_unaligned() as usize;
    let pe = u32_at(0x3c);
    let first = pe + 24 + u16_at(pe + 20);
    (0..u16_at(pe + 6))
        .map(|i| {
            let s = first + i * 40;
            let name = std::slice::from_raw_parts(base.add(s), 8);
            (base as usize + u32_at(s + 12), u32_at(s + 8), name.starts_with(b".text"))
        })
        .collect()
}

unsafe fn install() {
    let thunks = thunks!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29);
    let secs = sections(GetModuleHandleW(std::ptr::null()));
    let code: Vec<_> = secs.iter().filter(|s| s.2).collect();
    let in_code = |a: usize| code.iter().any(|s| a >= s.0 && a < s.0 + s.1);
    let mut found = [0usize; 30];

    // Tabela to pary {wskaźnik na nazwę, wskaźnik na funkcję}.
    for &(start, size, is_code) in &secs {
        if is_code {
            continue;
        }
        let mut at = start;
        while at + 8 <= start + size {
            let name_ptr = (at as *const u32).read() as usize;
            let func = ((at + 4) as *const u32).read() as usize;
            let slot = at + 4;
            at += 4;
            if !in_code(func) {
                continue;
            }
            let Some(raw) = read::<32>(name_ptr) else { continue };
            let name = raw.split(|&c| c == 0).next().unwrap_or(&[]);
            let Some(i) = HOOKS.iter().position(|h| h.as_bytes() == name) else { continue };
            let orig = &raw mut ORIG;
            if (*orig)[i] != 0 && (*orig)[i] != func {
                log(&format!("pominięto drugi wpis {} o innym adresie {func:#x}", HOOKS[i]));
                continue;
            }
            let mut old = 0;
            if VirtualProtect(slot as *mut c_void, 4, 0x04, &mut old) == 0 {
                continue;
            }
            (*orig)[i] = func;
            (slot as *mut u32).write(thunks[i] as usize as u32);
            VirtualProtect(slot as *mut c_void, 4, old, &mut old);
            found[i] += 1;
        }
    }
    for (i, name) in HOOKS.iter().enumerate() {
        log(&format!("hook {name}: {}", found[i]));
    }
}

#[no_mangle]
extern "system" fn DllMain(_module: *const c_void, reason: u32, _reserved: *const c_void) -> i32 {
    if reason == 1 {
        rotate_log();
        log(concat!("--- sp_ap start --- wersja ", env!("CARGO_PKG_VERSION")));
        unsafe {
            saves::redirect();
            // liczby z walki przerwanej zamknięciem gry nie mogą wisieć w panelu
            if let Some(fight) = deliver::file("sp_ap_fight.txt") {
                let _ = std::fs::remove_file(fight);
            }
            goal::watch();
            if let (Some(config), Some(settings)) = (deliver::file("config.ini"), deliver::file("sp_ap_overlay.ini")) {
                let off = std::fs::read_to_string(settings).is_ok_and(|t| t.lines().any(|l| l.trim() == "borderless=0"));
                display::prepare(&config, !off);
            }
            speed::install();
            if std::fs::read_to_string(std::env::current_exe().map(|e| e.with_file_name("sp_ap_overlay.ini")).unwrap_or_default()).map_or(true, |t| !t.contains("preload=0")) {
                speed::preload();
            }
            install();
            spy::install();
            frame::install();
            overlay::start();
        }
    }
    1
}

type Create = unsafe extern "system" fn(*const c_void, u32, *const c_void, *mut *mut c_void, *const c_void) -> i32;

/// Przekazanie jedynej używanej przez grę funkcji do prawdziwego dinput8.dll.
#[no_mangle]
unsafe extern "system" fn DirectInput8Create(
    inst: *const c_void,
    version: u32,
    iid: *const c_void,
    out: *mut *mut c_void,
    outer: *const c_void,
) -> i32 {
    goal::watch();
    saves::redirect(); // na wypadek, gdyby loader nadpisał tablicę importów po DllMain
    let mut dir = [0u16; 260];
    let n = GetSystemDirectoryW(dir.as_mut_ptr(), 260) as usize;
    let mut path = dir[..n].to_vec();
    path.extend("\\dinput8.dll\0".encode_utf16());
    let lib = LoadLibraryW(path.as_ptr());
    let f = GetProcAddress(lib, c"DirectInput8Create".as_ptr().cast());
    if f.is_null() {
        log("brak systemowego DirectInput8Create");
        return 0x8000_4005u32 as i32;
    }
    let hr = std::mem::transmute::<*const c_void, Create>(f)(inst, version, iid, out, outer);
    log(&format!("DirectInput8Create -> {hr:#x}"));
    hr
}
