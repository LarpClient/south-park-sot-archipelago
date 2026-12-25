//! Udaje grę: ma własną tabelę funkcji, ładuje DLL i sprawdza, czy hook działa i nic nie psuje.
use std::ffi::c_void;
use std::sync::Mutex;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *const c_void;
    fn GetProcAddress(m: *const c_void, name: *const u8) -> *const c_void;
    fn GetModuleHandleW(name: *const u16) -> *const c_void;
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetFolderPathA(hwnd: isize, csidl: i32, token: isize, flags: u32, path: *mut u8) -> i32;
}

type Native = extern "C" fn(*const u32, *const u64) -> u64;

static GIVEN: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

static OWNED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OTHER: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn name_at(amx: *const u32, p: *const u64) -> String {
    unsafe {
        let data = (*amx.add(2) as *const u8).add(*p.add(1) as usize) as *const u64;
        let bytes: Vec<u8> = (0..6).flat_map(|i| (*data.add(i)).to_be_bytes()).take_while(|&c| c != 0).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Atrapa zmiennej w zapisie gry.
static SAVED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

extern "C" fn variable_get_int(amx: *const u32, p: *const u64) -> u64 {
    assert_eq!(name_at(amx, p), "102_n_blacksmith_pieces");
    SAVED.load(std::sync::atomic::Ordering::SeqCst)
}

extern "C" fn variable_set_int(amx: *const u32, p: *const u64) -> u64 {
    assert_eq!(name_at(amx, p), "102_n_blacksmith_pieces");
    SAVED.store(unsafe { *p.add(2) }, std::sync::atomic::Ordering::SeqCst);
    0
}

extern "C" fn has_item(amx: *const u32, p: *const u64) -> u64 {
    OWNED.lock().unwrap().contains(&name_at(amx, p)) as u64
}

static COMBAT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const PLAYER: u64 = 0x0001_0200_0000_00AB; // uchwyt większy niż 32 bity, jak w grze

extern "C" fn game_state_in_combat(_amx: *const u32, _p: *const u64) -> u64 {
    COMBAT.load(std::sync::atomic::Ordering::SeqCst)
}

extern "C" fn object_get_by_tag(amx: *const u32, p: *const u64) -> u64 {
    assert_eq!(name_at(amx, p), "_player_1");
    PLAYER
}

extern "C" fn apply_status_effect(amx: *const u32, p: *const u64) -> u64 {
    unsafe {
        assert_eq!((*p, *p.add(1)), (16, PLAYER), "parametry efektu");
        let name = name_at(amx, p.add(1));
        OTHER.lock().unwrap().push(format!("effect {name}"));
    }
    0
}

static HEALTH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

extern "C" fn health_get_current(_amx: *const u32, p: *const u64) -> u64 {
    unsafe { assert_eq!(*p.add(1), PLAYER) };
    HEALTH.load(std::sync::atomic::Ordering::SeqCst)
}

extern "C" fn health_set_current(_amx: *const u32, p: *const u64) -> u64 {
    unsafe {
        assert_eq!((*p, *p.add(1)), (16, PLAYER));
        HEALTH.store(*p.add(2), std::sync::atomic::Ordering::SeqCst);
    }
    0
}

extern "C" fn health_get_max(_amx: *const u32, p: *const u64) -> u64 {
    unsafe { assert_eq!(*p.add(1), PLAYER) };
    200f64.to_bits()
}

static WORN: Mutex<Vec<String>> = Mutex::new(Vec::new());

extern "C" fn item_is_equipped(amx: *const u32, p: *const u64) -> u64 {
    WORN.lock().unwrap().contains(&name_at(amx, p)) as u64
}

extern "C" fn equip_item(amx: *const u32, p: *const u64) -> u64 {
    WORN.lock().unwrap().push(name_at(amx, p));
    OTHER.lock().unwrap().push(format!("equip {}", name_at(amx, p)));
    0
}

extern "C" fn remove_item(amx: *const u32, p: *const u64) -> u64 {
    let name = name_at(amx, p);
    OWNED.lock().unwrap().retain(|n| *n != name);
    0
}

extern "C" fn give_money(_amx: *const u32, p: *const u64) -> u64 {
    OTHER.lock().unwrap().push(format!("give_money {}", unsafe { *p.add(1) }));
    0
}

extern "C" fn take_money(_amx: *const u32, p: *const u64) -> u64 {
    OTHER.lock().unwrap().push(format!("take_money {}", unsafe { *p.add(1) }));
    0
}

/// Atrapa: czyta nazwę spod podanego przesunięcia tak, jak robi to Pawn (8 znaków na komórkę).
extern "C" fn give_item(amx: *const u32, p: *const u64) -> u64 {
    unsafe {
        let data = (*amx.add(2) as *const u8).add(*p.add(1) as usize) as *const u64;
        let bytes: Vec<u8> = (0..8).flat_map(|i| (*data.add(i)).to_be_bytes()).take_while(|&c| c != 0).collect();
        let name = name_at(amx, p);
        if !name.starts_with("zle") {
            OWNED.lock().unwrap().push(name.clone());
        }
        let _ = bytes;
        GIVEN.lock().unwrap().push((name, *p.add(2)));
        0x1_0000_0000 + *p.add(2)
    }
}

/// Atrapa: zapamiętuje pierwszą literę nazwy i drugi parametr, czyli to, co zobaczyłaby gra.
static SET: Mutex<Vec<(u8, u64)>> = Mutex::new(Vec::new());

fn seen(amx: *const u32, p: *const u64) {
    unsafe {
        let data = (*amx.add(2) as *const u8).add(*p.add(1) as usize) as *const u64;
        SET.lock().unwrap().push(((*data).to_be_bytes()[0], *p.add(2)));
    }
}

extern "C" fn unlockable_give_to_player(amx: *const u32, p: *const u64) -> u64 {
    seen(amx, p);
    0
}

extern "C" fn variable_set_bool(amx: *const u32, p: *const u64) -> u64 {
    seen(amx, p);
    0
}

static READ: Mutex<u8> = Mutex::new(0);

extern "C" fn variable_get_bool(amx: *const u32, p: *const u64) -> u64 {
    unsafe {
        let data = (*amx.add(2) as *const u8).add(*p.add(1) as usize) as *const u64;
        *READ.lock().unwrap() = (*data).to_be_bytes()[0];
    }
    1
}

#[repr(C)]
struct Entry(*const u8, Native);
unsafe impl Sync for Entry {}
static TABLE: [Entry; 18] = [
    Entry(b"give_item\0".as_ptr(), give_item),
    Entry(b"variable_get_bool\0".as_ptr(), variable_get_bool),
    Entry(b"unlockable_give_to_player\0".as_ptr(), unlockable_give_to_player),
    Entry(b"variable_set_bool\0".as_ptr(), variable_set_bool),
    Entry(b"has_item\0".as_ptr(), has_item),
    Entry(b"remove_item\0".as_ptr(), remove_item),
    Entry(b"item_is_equipped\0".as_ptr(), item_is_equipped),
    Entry(b"game_state_in_combat\0".as_ptr(), game_state_in_combat),
    Entry(b"object_get_by_tag\0".as_ptr(), object_get_by_tag),
    Entry(b"apply_status_effect\0".as_ptr(), apply_status_effect),
    Entry(b"health_get_current\0".as_ptr(), health_get_current),
    Entry(b"health_set_current\0".as_ptr(), health_set_current),
    Entry(b"variable_get_int\0".as_ptr(), variable_get_int),
    Entry(b"variable_set_int\0".as_ptr(), variable_set_int),
    Entry(b"equip_item\0".as_ptr(), equip_item),
    Entry(b"give_money\0".as_ptr(), give_money),
    Entry(b"take_money\0".as_ptr(), take_money),
    Entry(b"health_get_max\0".as_ptr(), health_get_max),
];

fn main() {
    let dll = std::env::current_exe().unwrap().parent().unwrap().parent().unwrap().join("dinput8.dll");
    let wide: Vec<u16> = dll.to_str().unwrap().encode_utf16().chain([0]).collect();
    let lib = unsafe { LoadLibraryW(wide.as_ptr()) };
    assert!(!lib.is_null(), "DLL sie nie zaladowala");

    // Atrapa AMX: {base, code, data}; napis spakowany w komórce 64-bit.
    let mut data = [0u64; 16];
    data[0] = u64::from_be_bytes(*b"sword\0\0\0");
    let amx: [u32; 3] = [0, 0, data.as_ptr() as u32];
    let params: [u64; 3] = [16, 0, 7];
    let f: Native = unsafe { std::ptr::read_volatile(&TABLE[0].1) };
    let hooked = f as usize != give_item as Native as usize;
    let result = f(amx.as_ptr(), params.as_ptr());
    assert!(hooked, "tabela nie zostala podmieniona");
    assert_eq!(result, 0x1_0000_0007, "oryginal zwrocil zly wynik");

    // Rozdawanie: dwa przedmioty czekają, rozdane mają być raz, a dane skryptu wrócić na miejsce.
    let next_to_exe = std::env::current_exe().unwrap().with_file_name("sp_ap_items.txt");
    std::fs::write(&next_to_exe, "seed1\ngive costume_mage_gloves_t01 1\ngive item_health_potion_sm 3\nunlock t_alien_probe 1\n").unwrap();
    let pump: Native = unsafe { std::ptr::read_volatile(&TABLE[1].1) };
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(600));
        GIVEN.lock().unwrap().truncate(3);
        assert_eq!(pump(amx.as_ptr(), params.as_ptr()), 1);
    }
    let given = GIVEN.lock().unwrap();
    assert_eq!(given[1..], [("costume_mage_gloves_t01".to_string(), 1), ("item_health_potion_sm".to_string(), 3)]);
    assert_eq!(data[0], u64::from_be_bytes(*b"sword\0\0\0"), "dane skryptu nie wrocily");

    assert_eq!(SET.lock().unwrap()[..], [(b't', 1)], "umiejetnosci z serwera");

    // Blokada: fabularne przyznanie zablokowanej umiejętności nie dochodzi do skutku, inne tak.
    std::fs::write(next_to_exe.with_file_name("sp_ap_block.txt"), "t_alien_probe\tNIE MASZ: Sonda! Zażółć.\n10202_b_cup_spell_ready\n").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    SET.lock().unwrap().clear();
    let unlock: Native = unsafe { std::ptr::read_volatile(&TABLE[2].1) };
    let set: Native = unsafe { std::ptr::read_volatile(&TABLE[3].1) };
    let get: Native = unsafe { std::ptr::read_volatile(&TABLE[1].1) };
    fn put(data: &mut [u64; 16], name: &str) {
        let mut bytes = [0u8; 32];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        for (i, chunk) in bytes.chunks(8).enumerate() {
            data[i] = u64::from_be_bytes(chunk.try_into().unwrap());
        }
    }
    let p: [u64; 3] = [16, 0, 1];
    for (f, name, expected) in [
        (unlock, "t_alien_probe", (b'x', 1)),
        (unlock, "t_smash", (b't', 1)),
        (set, "10202_b_cup_spell_ready", (b'1', 1)), // fabuła zapisuje flagę bez zmian
    ] {
        put(&mut data, name);
        f(amx.as_ptr(), p.as_ptr());
        assert_eq!(SET.lock().unwrap().pop(), Some(expected), "{name}");
    }
    // Bramka: bez pierda odczyt flagi trafia w nieistniejącą nazwę, po zdobyciu wraca do prawdziwej.
    put(&mut data, "10202_b_cup_spell_ready");
    get(amx.as_ptr(), p.as_ptr());
    assert_eq!(*READ.lock().unwrap(), b'x', "bramka otwarta mimo braku");
    std::fs::write(next_to_exe.with_file_name("sp_ap_block.txt"), "t_alien_probe\n").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    get(amx.as_ptr(), p.as_ptr());
    assert_eq!(*READ.lock().unwrap(), b'1', "bramka nie otworzyla sie po zdobyciu");

    drop(given); // inaczej atrapa zablokowałaby sama siebie
    // Kasa i pułapki, a potem odzyskanie sprzętu po "wczytaniu starszego zapisu".
    std::fs::write(&next_to_exe, "seed2\ngive costume_mage_gloves_t01 1\nmoney cash 5\ntrap money 5\ntrap weapon 1\n").unwrap();
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(600));
        pump(amx.as_ptr(), params.as_ptr());
    }
    assert_eq!(OTHER.lock().unwrap()[..], ["give_money 5", "take_money 5", "equip wpn_melee_toy_sword"]);
    assert_eq!(SAVED.load(std::sync::atomic::Ordering::SeqCst), 4, "licznik w zapisie");
    // "Wczytujemy zapis" sprzed wszystkiego: rzeczy wracają raz, pułapki nie.
    SAVED.store(0, std::sync::atomic::Ordering::SeqCst);
    GIVEN.lock().unwrap().clear();
    OTHER.lock().unwrap().clear();
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_millis(600));
        pump(amx.as_ptr(), params.as_ptr());
    }
    assert_eq!(GIVEN.lock().unwrap().iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(), ["costume_mage_gloves_t01"]);
    assert_eq!(OTHER.lock().unwrap()[..], ["give_money 5"]);
    assert_eq!(SAVED.load(std::sync::atomic::Ordering::SeqCst), 4);

    // Auto-equip: zakłada posiadane, nie tyka brakujących, po zdjęciu zakłada znowu.
    OWNED.lock().unwrap().push("costume_hat".to_string());
    std::fs::write(next_to_exe.with_file_name("sp_ap_equip.txt"), "costume_hat head 1\nwpn_missing melee 1\n").unwrap();
    // dwie rundy: z blokadą zakłada znowu po zdjęciu
    std::fs::write(next_to_exe.with_file_name("sp_ap_overlay.ini"), "equip_lock=1\n").unwrap();
    for round in 0..2 {
        WORN.lock().unwrap().clear();
        for _ in 0..2 {
            std::thread::sleep(std::time::Duration::from_millis(1600));
            pump(amx.as_ptr(), params.as_ptr());
        }
        assert_eq!(WORN.lock().unwrap()[..], ["costume_hat"], "auto-equip, runda {round}");
    }
    std::fs::remove_file(next_to_exe.with_file_name("sp_ap_equip.txt")).unwrap();
    std::fs::remove_file(next_to_exe.with_file_name("sp_ap_overlay.ini")).unwrap();

    // Efekt czeka, aż zacznie się walka, i wchodzi raz.
    std::fs::write(next_to_exe.with_file_name("sp_ap_effects.txt"), "se_bleeding_player\n").unwrap();
    OTHER.lock().unwrap().clear();
    std::thread::sleep(std::time::Duration::from_millis(600));
    pump(amx.as_ptr(), params.as_ptr());
    assert!(OTHER.lock().unwrap().is_empty(), "efekt poza walka");
    COMBAT.store(1, std::sync::atomic::Ordering::SeqCst);
    for _ in 0..2 {
        std::thread::sleep(std::time::Duration::from_millis(600));
        pump(amx.as_ptr(), params.as_ptr());
    }
    assert_eq!(OTHER.lock().unwrap().iter().filter(|l| l.starts_with("effect")).count(), 1);
    assert_eq!(OTHER.lock().unwrap().last().map(String::as_str), Some("effect se_bleeding_player"));

    // W trakcie walki auto-equip nic nie przebiera.
    std::fs::write(next_to_exe.with_file_name("sp_ap_equip.txt"), "costume_hat head 1\n").unwrap();
    WORN.lock().unwrap().clear();
    std::thread::sleep(std::time::Duration::from_millis(600));
    pump(amx.as_ptr(), params.as_ptr());
    assert!(WORN.lock().unwrap().is_empty(), "przebieranie w walce");
    std::fs::remove_file(next_to_exe.with_file_name("sp_ap_equip.txt")).unwrap();
    COMBAT.store(0, std::sync::atomic::Ordering::SeqCst);

    // Sklep: kupiona atrapa znika i zalicza ofertę; drugi zakup oddaje kasę.
    OTHER.lock().unwrap().clear();
    let step = || {
        std::thread::sleep(std::time::Duration::from_millis(600));
        pump(amx.as_ptr(), params.as_ptr());
    };
    std::fs::write(next_to_exe.with_file_name("sp_ap_shop.txt"), "item_qabc shop_1 75\n").unwrap();
    for round in 0..2 {
        OWNED.lock().unwrap().push("item_qabc".to_string());
        step();
        assert!(!OWNED.lock().unwrap().contains(&"item_qabc".to_string()), "atrapa zostala, runda {round}");
    }
    assert_eq!(std::fs::read_to_string(next_to_exe.with_file_name("sp_ap_checks.txt")).unwrap(), "shop_1\n");
    assert_eq!(OTHER.lock().unwrap()[..], ["give_money 75"]);
    // Własna mikstura: za każdym kolejnym zakupem dostajesz następną, bez zwrotu kasy.
    std::fs::write(next_to_exe.with_file_name("sp_ap_shop.txt"), "item_qdef shop_2 9 item_potion\n").unwrap();
    GIVEN.lock().unwrap().clear();
    for _ in 0..2 {
        OWNED.lock().unwrap().push("item_qdef".to_string());
        step();
    }
    assert_eq!(GIVEN.lock().unwrap()[..], [("item_potion".to_string(), 1)]);
    assert_eq!(OTHER.lock().unwrap().len(), 1);
    std::fs::remove_file(next_to_exe.with_file_name("sp_ap_shop.txt")).unwrap();
    // Ułatwienia w walce: bonus na start, druga szansa, nieśmiertelność i leczenie po walce.
    let ini = next_to_exe.with_file_name("sp_ap_overlay.ini");
    let health = || f64::from_bits(HEALTH.load(std::sync::atomic::Ordering::SeqCst));
    let set_health = |v: f64| HEALTH.store(v.to_bits(), std::sync::atomic::Ordering::SeqCst);
    let fight = |on: bool| COMBAT.store(u32::from(on) as _, std::sync::atomic::Ordering::SeqCst);
    let _ = std::fs::remove_file(next_to_exe.with_file_name("sp_ap_stats.txt"));
    fight(false);
    step();
    std::fs::write(&ini, "second_chance=1\nfight_bonus=1\ncombat_speed=3\n").unwrap();
    OTHER.lock().unwrap().clear();
    set_health(150.0);
    fight(true);
    step();
    assert!(OTHER.lock().unwrap().iter().any(|l| l.starts_with("effect se_")), "brak bonusu");
    set_health(30.0);
    step();
    assert_eq!(health(), 120.0, "druga szansa");
    set_health(30.0);
    step();
    assert_eq!(health(), 30.0, "tylko raz na walke");
    fight(false);
    step();
    assert_eq!(health(), 30.0, "po walce nic nie leczymy");
    std::fs::write(&ini, "god_mode=1\n").unwrap();
    fight(true);
    set_health(10.0);
    step();
    assert_eq!(health(), 200.0, "niesmiertelnosc");
    fight(false);
    step();
    assert_eq!(std::fs::read_to_string(next_to_exe.with_file_name("sp_ap_stats.txt")).unwrap(), "2 0\n");
    std::fs::remove_file(&ini).unwrap();
    // Wygrana walka to lokacja; krótka albo przegrana się nie liczy, a limit podaje klient.
    let checks = next_to_exe.with_file_name("sp_ap_checks.txt");
    let fights = || std::fs::read_to_string(&checks).unwrap_or_default().lines().filter(|l| l.starts_with("fight_")).count();
    std::fs::write(next_to_exe.with_file_name("sp_ap_fights.txt"), "1\n").unwrap();
    let brawl = |rounds: u32, health: f64| {
        set_health(100.0);
        fight(true);
        for _ in 0..rounds {
            step();
        }
        set_health(health);
        fight(false);
        step();
    };
    brawl(1, 100.0);
    assert_eq!(fights(), 0, "przerywnik to nie walka");
    brawl(8, 0.0);
    assert_eq!(fights(), 0, "przegrana sie nie liczy");
    brawl(8, 50.0);
    assert_eq!(fights(), 1);
    brawl(8, 50.0);
    assert_eq!(fights(), 1, "ponad limit nie zaliczamy");
    std::fs::remove_file(next_to_exe.with_file_name("sp_ap_fights.txt")).unwrap();
    // DeathLink: własny upadek w walce zgłoszony, cudza śmierć zeruje życie i nie wraca echem.
    let died = next_to_exe.with_file_name("sp_ap_died.txt");
    std::fs::write(next_to_exe.with_file_name("sp_ap_deathlink"), "1").unwrap();
    COMBAT.store(1, std::sync::atomic::Ordering::SeqCst);
    HEALTH.store(100f64.to_bits(), std::sync::atomic::Ordering::SeqCst);
    step();
    assert!(!died.exists());
    HEALTH.store(0f64.to_bits(), std::sync::atomic::Ordering::SeqCst);
    step();
    assert!(died.exists(), "nie zgloszono smierci");
    std::fs::remove_file(&died).unwrap();
    HEALTH.store(50f64.to_bits(), std::sync::atomic::Ordering::SeqCst);
    step();
    std::fs::write(next_to_exe.with_file_name("sp_ap_kill.txt"), "1").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(3)); // cudza śmierć czeka chwilę od początku walki
    step();
    assert_eq!(f64::from_bits(HEALTH.load(std::sync::atomic::Ordering::SeqCst)), 0.0);
    step();
    assert!(!died.exists(), "cudza smierc wrocila echem");
    COMBAT.store(0, std::sync::atomic::Ordering::SeqCst);

    // Ostrzeżenie trafia do pliku komunikatów, a wątek okienka je odczytuje.
    std::thread::sleep(std::time::Duration::from_millis(900));
    let msg = std::fs::read_to_string(next_to_exe.with_file_name("sp_ap_msg.txt")).unwrap();
    assert!(msg.starts_with("!NIE MASZ: Sonda!"), "{msg}");
    let log = std::fs::read_to_string(next_to_exe.with_file_name("sp_ap.log")).unwrap();
    assert!(log.contains("komunikaty: gotowe") && log.contains("komunikat: !NIE MASZ"), "okienko: {log}");

    let create = unsafe { GetProcAddress(lib, c"DirectInput8Create".as_ptr().cast()) };
    assert!(!create.is_null(), "brak eksportu DirectInput8Create");
    type Create = extern "system" fn(*const c_void, u32, *const [u8; 16], *mut *mut c_void, *const c_void) -> i32;
    let create: Create = unsafe { std::mem::transmute(create) };
    const IID_IDIRECTINPUT8W: [u8; 16] = [0x31, 0x80, 0x79, 0xbf, 0x3a, 0x48, 0xa2, 0x4d, 0xaa, 0x99, 0x5d, 0x64, 0xed, 0x36, 0x97, 0x00];
    let mut out = std::ptr::null_mut();
    let hr = create(unsafe { GetModuleHandleW(std::ptr::null()) }, 0x800, &IID_IDIRECTINPUT8W, &mut out, std::ptr::null());
    assert_eq!(hr, 0, "prawdziwy DirectInput nie odpowiedzial");
    let mut path = [0u8; 260];
    assert_eq!(unsafe { SHGetFolderPathA(0, 5, 0, 0, path.as_mut_ptr()) }, 0);
    let path = std::ffi::CStr::from_bytes_until_nul(&path).unwrap().to_str().unwrap();
    assert!(path.ends_with("\\South Park Archipelago"), "brak przekierowania: {path}");
    println!("OK {path}");
}
