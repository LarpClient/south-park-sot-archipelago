//! Gdy umiejętności są losowane. Pierdy to bramka: flaga "..._ready" otwiera u Cartmana lekcję pierda,
//! więc bez przedmiotu z Archipelago gra ma jej "nie widzieć" (zapisu nie zmieniamy).
//! Sondę i pył gnomów fabuła przyznaje skryptem i to przyznanie psujemy.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn WriteProcessMemory(p: isize, addr: usize, buf: *const u8, n: usize, written: *mut usize) -> i32;
}

/// Czy kiedykolwiek ukryliśmy flagę (wtedy trzeba ją umieć przywrócić nawet przy pustej liście).
static HIDDEN: AtomicBool = AtomicBool::new(false);
static LIST: Mutex<Option<(Instant, Vec<String>)>> = Mutex::new(None);

/// Lista blokad, odświeżana co sekundę.
fn refresh() -> Option<std::sync::MutexGuard<'static, Option<(Instant, Vec<String>)>>> {
    let mut list = LIST.lock().ok()?;
    if list.as_ref().is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(1)) {
        let names = crate::deliver::file("sp_ap_block.txt")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        *list = Some((Instant::now(), names.lines().map(str::to_string).collect()));
    }
    Some(list)
}

/// Ostrzeżenie dla zablokowanej nazwy (None = nie blokujemy).
fn blocked(name: &str) -> Option<String> {
    let list = refresh()?;
    list.as_ref()?.1.iter().find_map(|line| {
        let (id, warning) = line.split_once('\t').unwrap_or((line, ""));
        (id == name).then(|| warning.to_string())
    })
}

/// Ostrzeżenie w grze; to samo najwyżej raz na pół minuty.
fn say(warning: &str) {
    static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let Ok(mut last) = LAST.lock() else { return };
    if last.as_ref().is_some_and(|(t, w)| w == warning && t.elapsed() < Duration::from_secs(30)) {
        return;
    }
    *last = Some((Instant::now(), warning.to_string()));
    if let Some(path) = crate::deliver::file("sp_ap_msg.txt") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "!{warning}");
        }
    }
}

/// Flagi otwierające lekcje pierdów (skrypt domu Cartmana: LoadBackyardB i on_loaded).
const GATES: [&str; 2] = ["10202_b_dragonshout_ready", "10202_b_cup_spell_ready"];

/// Podmienia pierwszą literę napisu w pamięci skryptu (napis spakowany albo znak na komórkę).
fn first_letter(amx: usize, offset: u64, letter: u8) {
    let Some(data) = crate::data_address(amx) else { return };
    let at = data + offset as usize;
    let Some(cell) = crate::read::<8>(at).map(u64::from_le_bytes) else { return };
    let address = if cell > 0xff { at + 7 } else { at };
    let mut n = 0;
    unsafe { WriteProcessMemory(GetCurrentProcess(), address, &letter, 1, &mut n) };
}

pub fn block(function: &str, amx: usize, params: usize) {
    let (read, write, grant) = (
        function == "variable_get_bool",
        function == "variable_set_bool",
        function == "unlockable_give_to_player",
    );
    if !(read || write || grant) {
        return;
    }
    // Bez losowanych umiejętności nie czytamy pamięci przy każdym wywołaniu.
    let empty = refresh().is_none_or(|l| l.as_ref().is_none_or(|(_, n)| n.is_empty()));
    if empty && !HIDDEN.load(SeqCst) {
        return;
    }
    let Some(offset) = crate::read::<8>(params + 8).map(u64::from_le_bytes) else { return };
    let Some(name) = crate::pawn_string(amx, offset) else { return };
    // "x..." to flaga, którą sami wcześniej ukryliśmy w tym skrypcie.
    let real = match name.strip_prefix('x') {
        Some(rest) if GATES.iter().any(|g| &g[1..] == rest) => format!("1{rest}"),
        _ => name.clone(),
    };
    if GATES.contains(&real.as_str()) {
        let warning = blocked(&real);
        if read {
            let want = if warning.is_some() { b'x' } else { b'1' };
            if want == b'x' {
                HIDDEN.store(true, SeqCst);
            }
            if name.as_bytes()[0] != want {
                first_letter(amx, offset, want);
                crate::log(&format!("bramka {real}: {}", if want == b'x' { "zamknieta" } else { "otwarta" }));
            }
        } else if write && crate::read::<8>(params + 16).is_some_and(|v| v != [0; 8]) {
            if let Some(w) = warning.filter(|w| !w.is_empty()) {
                say(&w);
            }
        }
        return;
    }
    if grant {
        if let Some(warning) = blocked(&name) {
            if !warning.is_empty() {
                say(&warning);
            }
            first_letter(amx, offset, b'x'); // gra nie znajdzie takiej nagrody
            crate::log(&format!("zablokowano z fabuly: {name}"));
        }
    }
}
