//! Łata błąd samej gry. Kolejka okienek ("dostałeś przedmiot") ma stałą liczbę miejsc; gdy się
//! skończą, przydział zwraca zero, a jedna funkcja (0x824160) tego nie sprawdza i gra pada.
//! Wtedy podstawiamy brudnopis: nadmiarowe okienko po prostu się nie pokaże.

use std::arch::naked_asm;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(name: *const u8) -> *const u8;
    fn VirtualProtect(addr: *mut c_void, n: usize, prot: u32, old: *mut u32) -> i32;
    fn GetCurrentProcess() -> isize;
    fn FlushInstructionCache(process: isize, addr: *const c_void, n: usize) -> i32;
}

/// Węzeł kolejki ma 1176 bajtów; tu trafiają dane, których nikt nie przeczyta.
static mut SCRATCH: [u32; 512] = [0; 512];
static ORIG_POP: AtomicUsize = AtomicUsize::new(0);
static ORIG_INSERT: AtomicUsize = AtomicUsize::new(0);
static DONE: AtomicBool = AtomicBool::new(false);

/// Zamiast "weź wolne miejsce" (thiscall bez argumentów).
#[unsafe(naked)]
extern "C" fn pop_or_scratch() {
    naked_asm!(
        "call dword ptr [{orig}]",
        "test eax, eax",
        "jnz 2f",
        "mov eax, offset {scratch}",
        "2:",
        "ret",
        orig = sym ORIG_POP,
        scratch = sym SCRATCH,
    )
}

/// Zamiast "wstaw przed" (thiscall z jednym argumentem, sama go zdejmuje).
#[unsafe(naked)]
extern "C" fn insert_or_scratch() {
    naked_asm!(
        "push dword ptr [esp + 4]",
        "call dword ptr [{orig}]",
        "test eax, eax",
        "jnz 2f",
        "mov eax, offset {scratch}",
        "2:",
        "ret 4",
        orig = sym ORIG_INSERT,
        scratch = sym SCRATCH,
    )
}

/// Przestawia wywołanie (bajt E8) pod `at` na naszą funkcję; zwraca dotychczasowy cel.
unsafe fn redirect_call(at: usize, to: usize, original: &AtomicUsize) -> bool {
    let relative = (at as *const u8).add(1).cast::<i32>().read_unaligned();
    original.store((at + 5).wrapping_add(relative as usize), SeqCst);
    let mut old = 0;
    if VirtualProtect(at as *mut c_void, 5, 0x40, &mut old) == 0 {
        return false;
    }
    let new = to.wrapping_sub(at + 5) as u32;
    (at as *mut u8).add(1).cast::<u32>().write_unaligned(new);
    VirtualProtect(at as *mut c_void, 5, old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), at as *const c_void, 5);
    true
}

/// Woła się dopiero z wnętrza gry: przy starcie jej kod jest jeszcze zaszyfrowany.
pub fn apply() {
    if DONE.swap(true, SeqCst) {
        return;
    }
    unsafe {
        let shift = (GetModuleHandleA(std::ptr::null()) as usize).wrapping_sub(0x40_0000);
        let function = 0x82_4160usize.wrapping_add(shift);
        // Sprawdzamy początek funkcji i oba cele wywołań, zanim cokolwiek zmienimy.
        let starts = crate::read::<10>(function) == Some([0x55, 0x8b, 0xec, 0x83, 0xec, 0x08, 0x53, 0x8b, 0x99, 0x08]);
        let target = |offset: usize| {
            let code = crate::read::<5>(function + offset)?;
            let relative = i32::from_le_bytes([code[1], code[2], code[3], code[4]]);
            (code[0] == 0xe8).then(|| (function + offset + 5).wrapping_add(relative as usize).wrapping_sub(shift))
        };
        if !starts || target(49) != Some(0x82_3fe0) || target(101) != Some(0x82_4050) {
            crate::log("latka okienek: inna wersja gry, pomijam");
            return;
        }
        let ok = redirect_call(function + 49, pop_or_scratch as extern "C" fn() as usize, &ORIG_POP)
            && redirect_call(function + 101, insert_or_scratch as extern "C" fn() as usize, &ORIG_INSERT);
        crate::log(if ok { "latka okienek: zalozona" } else { "latka okienek: nie udalo sie" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "thiscall" fn empty(_this: usize) -> usize { 0 }
    extern "thiscall" fn full(this: usize) -> usize { this }
    extern "thiscall" fn insert(this: usize, at: usize) -> usize { if at == 0 { 0 } else { this + at } }

    #[test]
    fn scratch_only_when_the_game_returns_nothing() {
        type Pop = extern "thiscall" fn(usize) -> usize;
        type Insert = extern "thiscall" fn(usize, usize) -> usize;
        let pop: Pop = unsafe { std::mem::transmute(pop_or_scratch as extern "C" fn()) };
        let put: Insert = unsafe { std::mem::transmute(insert_or_scratch as extern "C" fn()) };
        let scratch = &raw const SCRATCH as usize;
        ORIG_POP.store(empty as Pop as usize, SeqCst);
        assert_eq!(pop(7), scratch);
        ORIG_POP.store(full as Pop as usize, SeqCst);
        assert_eq!(pop(7), 7);
        ORIG_INSERT.store(insert as Insert as usize, SeqCst);
        assert_eq!(put(7, 0), scratch);
        assert_eq!(put(7, 3), 10);
    }

    #[test]
    fn redirected_call_reaches_the_new_target() {
        // Atrapa: "call stary; ret" w zapisywalnej pamięci, potem przestawiona.
        let code: &mut [u8; 8] = Box::leak(Box::new([0xe8, 0, 0, 0, 0, 0xc3, 0, 0]));
        let at = code.as_ptr() as usize;
        code[1..5].copy_from_slice(&(0x1234usize.wrapping_sub(at + 5) as u32).to_le_bytes());
        static OLD: AtomicUsize = AtomicUsize::new(0);
        assert!(unsafe { redirect_call(at, 0x5678, &OLD) });
        assert_eq!(OLD.load(SeqCst), 0x1234);
        let relative = i32::from_le_bytes([code[1], code[2], code[3], code[4]]);
        assert_eq!((at + 5).wrapping_add(relative as usize), 0x5678);
    }
}
