//! "Pomijanie scenek jednym kliknięciem": krótkie stuknięcie spacji zamienia się w przytrzymanie,
//! którego gra wymaga. Poza walką, żeby nie psuć reakcji w walce.

use std::time::{Duration, Instant};

const SPACE: i32 = 0x20;
/// tyle trzymamy spację za gracza
const HOLD: Duration = Duration::from_millis(2000);
/// dłuższe naciśnięcie to już zwykłe trzymanie - nie wtrącamy się
const TAP: Duration = Duration::from_millis(350);

#[repr(C)]
struct KeyInput {
    kind: u32,
    key: u16,
    scan: u16,
    flags: u32,
    time: u32,
    extra: usize,
    padding: [u32; 2],
}

#[link(name = "user32")]
extern "system" {
    fn SendInput(count: u32, inputs: *const KeyInput, size: i32) -> u32;
}

fn send(down: bool) {
    // kod sprzętowy (0x39), bo gra czyta klawiaturę przez DirectInput
    let flags = 0x0008 | if down { 0 } else { 0x0002 };
    let input = KeyInput { kind: 1, key: 0, scan: 0x39, flags, time: 0, extra: 0, padding: [0; 2] };
    unsafe { SendInput(1, &input, std::mem::size_of::<KeyInput>() as i32) };
}

/// Co mamy zrobić z klawiszem po kolejnym sprawdzeniu.
#[derive(PartialEq, Debug)]
pub enum Act {
    Nothing,
    Press,
    Release,
}

#[derive(Default)]
pub struct Skipper {
    pressed: Option<Instant>,
    holding: Option<Instant>,
}

impl Skipper {
    /// `down` to stan spacji, `allowed` = opcja włączona, gra na wierzchu, menu zamknięte, nie ma walki.
    pub fn step(&mut self, down: bool, allowed: bool, now: Instant) -> Act {
        if let Some(since) = self.holding {
            // puszczamy po czasie albo gdy przestało wolno (np. alt-tab w trakcie)
            if now.duration_since(since) >= HOLD || !allowed {
                self.holding = None;
                return Act::Release;
            }
            return Act::Nothing;
        }
        match (down, self.pressed) {
            (true, None) => self.pressed = Some(now),
            (false, Some(since)) => {
                self.pressed = None;
                if allowed && now.duration_since(since) <= TAP {
                    self.holding = Some(now);
                    return Act::Press;
                }
            }
            _ => {}
        }
        Act::Nothing
    }

    pub fn update(&mut self, allowed: bool) {
        let down = unsafe { super::window::GetAsyncKeyState(SPACE) } < 0;
        match self.step(down, allowed, Instant::now()) {
            Act::Press => send(true),
            Act::Release => send(false),
            Act::Nothing => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_becomes_a_hold_and_always_ends() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut s = Skipper::default();
        assert_eq!(s.step(true, true, at(0)), Act::Nothing);
        assert_eq!(s.step(false, true, at(100)), Act::Press);
        assert_eq!(s.step(true, true, at(500)), Act::Nothing);
        assert_eq!(s.step(true, true, at(2200)), Act::Release);
        let mut s = Skipper::default();
        s.step(true, true, at(0));
        assert_eq!(s.step(false, true, at(900)), Act::Nothing, "dlugie trzymanie zostawiamy");
        s.step(true, true, at(1000));
        assert_eq!(s.step(false, true, at(1100)), Act::Press);
        assert_eq!(s.step(true, false, at(1200)), Act::Release, "alt-tab puszcza klawisz");
        assert_eq!(s.step(false, false, at(1300)), Act::Nothing);
    }
}
