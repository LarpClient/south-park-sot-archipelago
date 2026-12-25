//! Instalator jednym kliknięciem: kopiuje DLL do folderu gry i .apworld do Archipelago (albo to usuwa).
//! Pliki moda są wbudowane w ten exe.
#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};
use std::process::Command;

const DLL: &[u8] = include_bytes!("../../dist/dinput8.dll");
const APWORLD: &[u8] = include_bytes!("../../dist/south_park_sot.apworld");
const GAME_EXE: &str = "South Park - The Stick of Truth.exe";
const GAME_DIR: &str = r"steamapps\common\South Park - The Stick of Truth";

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(window: isize, text: *const u16, title: *const u16, kind: u32) -> i32;
}

fn message(text: &str, kind: u32) -> i32 {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("South Park Archipelago").as_ptr(), kind) }
}

/// Foldery bibliotek Steama: z rejestru i libraryfolders.vdf, plus typowe miejsca.
fn libraries() -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut command = Command::new("reg");
    command.args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]);
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // bez okienka konsoli
    if let Ok(out) = command.output() {
        if let Some(path) = String::from_utf8_lossy(&out.stdout).split("REG_SZ").nth(1) {
            let steam = PathBuf::from(path.trim());
            let vdf = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")).unwrap_or_default();
            found.push(steam);
            found.extend(library_paths(&vdf));
        }
    }
    for drive in ["C", "D", "E", "F", "G"] {
        found.push(PathBuf::from(format!(r"{drive}:\SteamLibrary")));
        found.push(PathBuf::from(format!(r"{drive}:\Program Files (x86)\Steam")));
    }
    found
}

fn library_paths(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|l| l.trim().strip_prefix("\"path\""))
        .map(|rest| PathBuf::from(rest.trim().trim_matches('"').replace("\\\\", "\\")))
        .collect()
}

fn game_dir() -> Option<PathBuf> {
    match std::env::var_os("SP_GAME_DIR") {
        Some(dir) => Some(PathBuf::from(dir)),
        None => libraries().into_iter().map(|l| l.join(GAME_DIR)).find(|d| d.join(GAME_EXE).is_file()),
    }
}

fn archipelago_dir() -> Option<PathBuf> {
    std::env::var_os("SP_AP_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("ProgramData").map(|p| PathBuf::from(p).join("Archipelago")))
        .filter(|d| d.is_dir())
}

/// Czy dinput8.dll w folderze gry to nasza (inny mod może używać tej samej nazwy).
fn ours(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|b| b.windows(5).any(|w| w == b"sp_ap"))
}

fn install(game: &Path, archipelago: Option<&Path>) -> Result<String, String> {
    let dll = game.join("dinput8.dll");
    if dll.exists() && !ours(&dll) {
        return Err("W folderze gry jest już dinput8.dll z innego moda. Nie nadpisuję go.".into());
    }
    std::fs::write(&dll, DLL).map_err(|e| format!("Nie mogę zapisać DLL (czy gra jest włączona?): {e}"))?;
    let mut report = format!("Mod zainstalowany w:\n{}", game.display());
    match archipelago {
        Some(ap) => {
            let worlds = ap.join("custom_worlds");
            std::fs::create_dir_all(&worlds)
                .and_then(|_| std::fs::write(worlds.join("south_park_sot.apworld"), APWORLD))
                .map_err(|e| format!("Nie mogę zapisać .apworld: {e}"))?;
            report += "\n\nAPWorld dodany do Archipelago.";
        }
        None => report += "\n\nNie znalazłem Archipelago - zainstaluj je i uruchom instalator jeszcze raz.",
    }
    Ok(report)
}

fn uninstall(game: &Path, archipelago: Option<&Path>) -> Result<String, String> {
    let fail = |e: std::io::Error| format!("Nie mogę usunąć pliku (czy gra jest włączona?): {e}");
    let marker = game.join("sp_ap_loot.txt");
    if marker.exists() {
        // nasze podmienione pliki - bez nich skrzynki i sklepy są jak zwykle
        let names = ["pl", "en", "de", "fr", "es", "it", "ru", "pt", "cz", "ja"]
            .map(|code| format!(r"data_{code}\global\strings\generated_items.std"));
        for ours in [
            r"data\global\loot_system\loot_templates.ogd".to_string(),
            r"data\global\loot_system\generated_item_blueprints.ogd".to_string(),
            r"data\global\loot_system\base_item_blueprints.ogd".to_string(),
            r"data\gui\ic_item_lost_ring.tga".to_string(),
        ].into_iter().chain(names) {
            let file = game.join(ours);
            if file.exists() {
                std::fs::remove_file(file).map_err(fail)?;
            }
        }
        std::fs::remove_file(marker).map_err(fail)?;
    }
    // gra wraca do swojego pełnego ekranu
    let backup = game.join("config.ini.sp_ap_bak");
    if backup.exists() {
        std::fs::copy(&backup, game.join("config.ini")).map_err(fail)?;
        std::fs::remove_file(backup).map_err(fail)?;
    }
    let dll = game.join("dinput8.dll");
    if ours(&dll) {
        std::fs::remove_file(dll).map_err(fail)?;
    }
    if let Some(ap) = archipelago {
        let world = ap.join(r"custom_worlds\south_park_sot.apworld");
        if world.exists() {
            std::fs::remove_file(world).map_err(fail)?;
        }
    }
    Ok("Mod usunięty. Twoje zapisy (zwykłe i z moda) zostały.".into())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let quiet = has("--quiet");
    let Some(game) = game_dir().filter(|d| d.join(GAME_EXE).is_file()) else {
        if !quiet {
            message("Nie znalazłem gry. Zainstaluj South Park: The Stick of Truth na Steamie.", 0x10);
        }
        std::process::exit(2);
    };
    let remove = if has("--install") {
        false
    } else if has("--uninstall") {
        true
    } else {
        let question = format!("Gra: {}\n\nTAK - zainstaluj albo zaktualizuj mod\nNIE - odinstaluj\nANULUJ - nic nie rób", game.display());
        match message(&question, 0x23) {
            6 => false,
            7 => true,
            _ => return,
        }
    };
    let archipelago = archipelago_dir();
    let result = if remove { uninstall(&game, archipelago.as_deref()) } else { install(&game, archipelago.as_deref()) };
    let code = result.is_err() as i32;
    if !quiet {
        match &result {
            Ok(text) => message(text, 0x40),
            Err(text) => message(text, 0x10),
        };
    }
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sp_inst_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn install_and_uninstall_leave_no_trace() {
        let (game, ap) = (temp("game"), temp("ap"));
        install(&game, Some(&ap)).unwrap();
        assert!(ours(&game.join("dinput8.dll")) && ap.join(r"custom_worlds\south_park_sot.apworld").exists());
        std::fs::create_dir_all(game.join(r"data\global\loot_system")).unwrap();
        std::fs::write(game.join(r"data\global\loot_system\loot_templates.ogd"), b"x").unwrap();
        std::fs::write(game.join("sp_ap_loot.txt"), b"x").unwrap();
        std::fs::create_dir_all(game.join(r"data_pl\global\strings")).unwrap();
        std::fs::write(game.join(r"data_pl\global\strings\generated_items.std"), b"x").unwrap();
        uninstall(&game, Some(&ap)).unwrap();
        assert!(!game.join(r"data_pl\global\strings\generated_items.std").exists());
        assert!(!game.join("dinput8.dll").exists() && !game.join(r"data\global\loot_system\loot_templates.ogd").exists());
        assert!(!ap.join(r"custom_worlds\south_park_sot.apworld").exists());
    }

    #[test]
    fn foreign_dll_and_foreign_loot_table_are_left_alone() {
        let game = temp("foreign");
        std::fs::write(game.join("dinput8.dll"), b"inny mod").unwrap();
        std::fs::create_dir_all(game.join(r"data\global\loot_system")).unwrap();
        std::fs::write(game.join(r"data\global\loot_system\loot_templates.ogd"), b"inny").unwrap();
        assert!(install(&game, None).is_err());
        uninstall(&game, None).unwrap();
        assert_eq!(std::fs::read(game.join("dinput8.dll")).unwrap(), b"inny mod");
        assert!(game.join(r"data\global\loot_system\loot_templates.ogd").exists());
    }

    #[test]
    fn reads_steam_library_list() {
        assert_eq!(library_paths("\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n"), [PathBuf::from(r"D:\SteamLibrary")]);
    }
}
