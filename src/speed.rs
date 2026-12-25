//! Przyspieszenie walki: gra pyta system o czas, a my w trakcie walki podajemy jej szybszy zegar.
//! Poza walką (albo gdy mod przestaje ją widzieć) zegar chodzi normalnie i nigdy się nie cofa.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::Mutex;

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(value: *mut i64) -> i32;
    fn GetTickCount() -> u32;
    fn GetTickCount64() -> u64;
}
#[link(name = "winmm")]
extern "system" {
    fn timeGetTime() -> u32;
}

/// w procentach; 100 = normalnie
static FACTOR: AtomicU32 = AtomicU32::new(100);
/// kiedy ostatnio mod potwierdził walkę (prawdziwe milisekundy)
static SEEN: AtomicU64 = AtomicU64::new(0);

pub fn set(percent: u32) {
    FACTOR.store(percent.clamp(100, 200), SeqCst);
    SEEN.store(unsafe { GetTickCount64() }, SeqCst);
}

fn factor() -> u64 {
    let percent = FACTOR.load(SeqCst);
    if percent > 100 && alive(unsafe { GetTickCount64() }.saturating_sub(SEEN.load(SeqCst)), crate::frame::level_recent()) {
        u64::from(percent)
    } else {
        100
    }
}

/// Czy wierzyć, że walka trwa. W walce skrypty potrafią milczeć po kilka sekund, więc sama cisza nie
/// kończy przyspieszenia (inaczej tempo skakało). Kończy je mod (koniec walki) albo powrót na mapę.
fn alive(silence_ms: u64, on_map: bool) -> bool {
    silence_ms < 1500 || !on_map && silence_ms < 180_000
}

/// Zegar pokazywany grze. Resztę z dzielenia trzymamy, żeby małe skoki nie ginęły.
#[derive(Clone, Copy)]
pub struct Clock {
    real: u64,
    shown_x100: u128,
}

impl Clock {
    /// `mask` to szerokość licznika (32 albo 64 bity), żeby przeżyć przekręcenie.
    pub fn advance(state: &mut Option<Clock>, real: u64, percent: u64, mask: u64) -> u64 {
        let clock = state.get_or_insert(Clock { real, shown_x100: u128::from(real) * 100 });
        let delta = real.wrapping_sub(clock.real) & mask;
        // skok "wstecz" (inny rdzeń) traktujemy jak brak upływu czasu
        if delta <= mask / 2 {
            clock.shown_x100 += u128::from(delta) * u128::from(percent);
            clock.real = real;
        }
        (clock.shown_x100 / 100) as u64 & mask
    }
}

static QPC: Mutex<Option<Clock>> = Mutex::new(None);
static TICK: Mutex<Option<Clock>> = Mutex::new(None);
static MULTIMEDIA: Mutex<Option<Clock>> = Mutex::new(None);

unsafe extern "system" fn counter(value: *mut i64) -> i32 {
    let ok = QueryPerformanceCounter(value);
    if ok != 0 {
        if let Ok(mut clock) = QPC.lock() {
            *value = Clock::advance(&mut clock, *value as u64, factor(), u64::MAX) as i64;
        }
    }
    ok
}

unsafe extern "system" fn tick() -> u32 {
    let now = GetTickCount();
    TICK.lock().map_or(now, |mut clock| Clock::advance(&mut clock, now.into(), factor(), u32::MAX.into()) as u32)
}

unsafe extern "system" fn multimedia() -> u32 {
    let now = timeGetTime();
    MULTIMEDIA.lock().map_or(now, |mut clock| Clock::advance(&mut clock, now.into(), factor(), u32::MAX.into()) as u32)
}

pub fn install() {
    type Counter = unsafe extern "system" fn(*mut i64) -> i32;
    type Ticks = unsafe extern "system" fn() -> u32;
    let done = unsafe {
        [
            crate::patch_import(b"kernel32.dll", b"QueryPerformanceCounter", counter as Counter as usize as u32),
            crate::patch_import(b"kernel32.dll", b"GetTickCount", tick as Ticks as usize as u32),
            crate::patch_import(b"winmm.dll", b"timeGetTime", multimedia as Ticks as usize as u32),
        ]
    };
    crate::log(&format!("zegary walki: {} z 3", done.iter().filter(|d| d.is_some()).count()));
}

/// Wczytuje pliki gry do pamięci podręcznej systemu w tle - na dysku talerzowym skraca to ładowanie.
pub fn preload() {
    std::thread::spawn(|| {
        let Ok(exe) = std::env::current_exe() else { return };
        let mut buffer = vec![0u8; 1 << 20];
        for name in ["data_archive.oaf", "data_archive_uncensored.oaf", "data_localized_pl.oaf"] {
            if let Ok(mut file) = std::fs::File::open(exe.with_file_name(name)) {
                while matches!(std::io::Read::read(&mut file, &mut buffer), Ok(n) if n > 0) {
                    std::thread::sleep(std::time::Duration::from_millis(2)); // nie zabieramy dysku grze
                }
            }
        }
        crate::log("pliki gry wczytane do pamieci podrecznej");
    });
}

#[cfg(test)]
#[test]
fn clock_speeds_up_only_when_asked_and_never_goes_back() {
    let mut state = None;
    let mask = u32::MAX as u64;
    assert_eq!(Clock::advance(&mut state, 1000, 100, mask), 1000);
    assert_eq!(Clock::advance(&mut state, 1100, 200, mask), 1200);
    for t in 1101..=1104 {
        Clock::advance(&mut state, t, 125, mask);
    }
    assert_eq!(Clock::advance(&mut state, 1104, 100, mask), 1205, "male skoki sie sumuja");
    assert_eq!(Clock::advance(&mut state, 1090, 100, mask), 1205, "wstecz nie idziemy");
    assert_eq!(Clock::advance(&mut state, 1114, 100, mask), 1215);
}

#[cfg(test)]
#[test]
fn combat_speed_survives_quiet_turns_but_not_the_map() {
    assert!(alive(100, true));
    assert!(alive(20_000, false));
    assert!(!alive(2000, true));
    assert!(!alive(200_000, false));
}
