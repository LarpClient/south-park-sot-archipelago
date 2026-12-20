//! Okno bez ramek zamiast prawdziwego pełnego ekranu: po alt-tabie gra nie musi od nowa ładować grafiki,
//! więc nie ma kilkunastu sekund czarnego ekranu. Ustawiamy to w config.ini gry, zanim go przeczyta.

use std::path::Path;

#[link(name = "user32")]
extern "system" {
    fn EnumDisplaySettingsW(device: *const u16, mode: u32, out: *mut u8) -> i32;
}

/// Rozdzielczość pulpitu w prawdziwych punktach (bez skalowania Windowsa).
fn desktop() -> Option<(u32, u32)> {
    let mut mode = [0u8; 220]; // DEVMODEW
    mode[68..70].copy_from_slice(&220u16.to_le_bytes()); // dmSize
    if unsafe { EnumDisplaySettingsW(std::ptr::null(), u32::MAX, mode.as_mut_ptr()) } == 0 {
        return None;
    }
    let number = |at: usize| u32::from_le_bytes([mode[at], mode[at + 1], mode[at + 2], mode[at + 3]]);
    let size = (number(172), number(176)); // dmPelsWidth, dmPelsHeight
    (size.0 >= 640 && size.1 >= 480).then_some(size)
}

/// Ustawia w sekcji [Engine.Render] tryb okienkowy o podanym rozmiarze.
pub fn windowed(config: &str, width: u32, height: u32) -> String {
    let wanted = [("full_screen", "0".to_string()), ("window_width", width.to_string()), ("window_height", height.to_string())];
    let mut out = Vec::new();
    let mut inside = false;
    let mut added = false;
    for line in config.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            inside = trimmed == "[Engine.Render]";
        }
        let key = trimmed.split('=').next().unwrap_or("").trim();
        if inside && wanted.iter().any(|(name, _)| *name == key) {
            continue;
        }
        out.push(line.to_string());
        if inside && !added && trimmed == "[Engine.Render]" {
            out.extend(wanted.iter().map(|(name, value)| format!("{name} = {value}")));
            added = true;
        }
    }
    if !added {
        out.push("[Engine.Render]".to_string());
        out.extend(wanted.iter().map(|(name, value)| format!("{name} = {value}")));
    }
    out.join("\r\n") + "\r\n"
}

/// `want` = opcja włączona. Oryginał leży w config.ini.sp_ap_bak i wraca po wyłączeniu.
pub fn prepare(config: &Path, want: bool) {
    let backup = config.with_extension("ini.sp_ap_bak");
    if !want {
        if backup.exists() && std::fs::copy(&backup, config).is_ok() {
            let _ = std::fs::remove_file(&backup);
            crate::log("ekran: przywrocony pelny ekran z gry");
        }
        return;
    }
    let (Ok(text), Some((width, height))) = (std::fs::read_to_string(config), desktop()) else {
        crate::log("ekran: nie moge przeczytac config.ini albo rozdzielczosci");
        return;
    };
    let new = windowed(&text, width, height);
    if new == text {
        return;
    }
    if !backup.exists() && std::fs::write(&backup, &text).is_err() {
        return;
    }
    if std::fs::write(config, new).is_ok() {
        crate::log(&format!("ekran: okno bez ramek {width}x{height}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_to_a_window_and_keeps_the_rest() {
        let text = "; x\n[Engine.Render]\nfull_screen\t= 1\nshadow_quality = 3\n[Game.Default]\nfull_screen = 9\n";
        let new = windowed(text, 3440, 1440);
        assert!(new.contains("full_screen = 0\r\nwindow_width = 3440\r\nwindow_height = 1440"));
        assert!(!new.contains("full_screen\t= 1") && new.contains("shadow_quality = 3") && new.contains("full_screen = 9"));
        assert_eq!(windowed(&new, 3440, 1440), new, "drugi raz nic nie zmienia");
    }
}
