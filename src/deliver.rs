//! Rozdawanie przedmiotów od serwera. Robimy to w środku wywołania funkcji skryptu gry:
//! jesteśmy wtedy w wątku gry i mamy działający kontekst skryptu (AMX).

use std::arch::asm;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn WriteProcessMemory(p: isize, addr: usize, buf: *const u8, n: usize, written: *mut usize) -> i32;
}

static BUSY: AtomicBool = AtomicBool::new(false);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
const BUFFER: usize = 64;

pub(crate) fn file(name: &str) -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name(name))
}

/// (seed, cała kolejka od serwera). Kolejka tylko rośnie na końcu.
fn queue() -> Option<(String, Vec<(String, String, u64)>)> {
    let text = std::fs::read_to_string(file("sp_ap_items.txt")?).ok()?;
    let mut lines = text.lines();
    let seed = lines.next()?.to_string();
    // Zepsuta linia dostaje rodzaj "?" i zostanie pominięta, zamiast blokować resztę kolejki.
    let items = lines.map(|l| parse_item(l).unwrap_or_else(|| ("?".to_string(), "?".to_string(), 0))).collect();
    Some((seed, items))
}

/// sp_ap_done.txt: seed, najdalej rozdana pozycja, pozycja właśnie rozdawana (0 = żadna).
#[derive(Clone, Copy, Default)]
struct Progress {
    high: usize,
    attempt: usize,
}

fn load_progress(seed: &str) -> Progress {
    let text = file("sp_ap_done.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let mut lines = text.lines();
    if lines.next() != Some(seed) {
        return Progress::default();
    }
    let mut number = || lines.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0);
    Progress { high: number(), attempt: number() }
}

fn save_progress(seed: &str, p: Progress) -> bool {
    file("sp_ap_done.txt").is_some_and(|path| std::fs::write(path, format!("{seed}\n{}\n{}", p.high, p.attempt)).is_ok())
}

fn parse_item(line: &str) -> Option<(String, String, u64)> {
    let mut parts = line.split(' ');
    let (kind, name, count) = (parts.next()?, parts.next()?, parts.next()?);
    let valid = name.len() < BUFFER - 1 && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    Some((kind.to_string(), name.to_string(), count.parse().ok().filter(|_| valid)?))
}

/// Wywołanie funkcji skryptu niezależnie od tego, czy sama sprząta stos (cdecl i stdcall).
/// Zwraca młodsze 32 bity wyniku.
unsafe fn call(func: usize, amx: usize, params: *const u64) -> u64 {
    let low: u32;
    let high: u32;
    asm!(
        "mov edi, esp",
        "push {params}",
        "push {amx}",
        "call {func}",
        "mov esp, edi",
        params = in(reg) params,
        amx = in(reg) amx,
        func = in(reg) func,
        out("edi") _,
        lateout("eax") low,
        lateout("edx") high,
        clobber_abi("C"),
    );
    u64::from(high) << 32 | u64::from(low)
}

/// Woła funkcję gry, której pierwszy parametr to nazwa. Nazwę wpisujemy na chwilę na początek
/// danych skryptu i zaraz przywracamy. `None` = funkcji albo pamięci brak.
unsafe fn invoke(function: &str, amx: usize, name: &str, extra: &[u64]) -> Option<u32> {
    let mut params = vec![0u64];
    params.extend(extra);
    with_name(function, amx, name, &[], &params[1..]).map(|v| v as u32)
}

/// Jak `invoke`, ale z parametrami także przed nazwą (np. uchwyt postaci).
unsafe fn with_name(function: &str, amx: usize, name: &str, before: &[u64], extra: &[u64]) -> Option<u64> {
    let func = crate::original(function);
    let data = crate::data_address(amx)?;
    let saved = crate::read::<BUFFER>(data)?;
    if func == 0 {
        return None;
    }
    let mut text = [0u8; BUFFER];
    for (cell, chunk) in name.as_bytes().chunks(8).enumerate() {
        let mut eight = [0u8; 8];
        eight[..chunk.len()].copy_from_slice(chunk);
        text[cell * 8..][..8].copy_from_slice(&u64::from_be_bytes(eight).to_le_bytes());
    }
    let mut n = 0;
    if WriteProcessMemory(GetCurrentProcess(), data, text.as_ptr(), BUFFER, &mut n) == 0 {
        return None;
    }
    let mut params = vec![8 * (1 + before.len() + extra.len()) as u64];
    params.extend(before);
    params.push(0); // nazwa leży pod przesunięciem 0
    params.extend(extra);
    let result = call(func, amx, params.as_ptr());
    WriteProcessMemory(GetCurrentProcess(), data, saved.as_ptr(), BUFFER, &mut n);
    Some(result)
}

/// Woła funkcję gry z samą liczbą (pieniądze).
unsafe fn number(function: &str, amx: usize, value: u64) -> Option<u32> {
    let func = crate::original(function);
    let params = [8u64, value];
    (func != 0).then(|| call(func, amx, params.as_ptr()) as u32)
}

unsafe fn grant(amx: usize, kind: &str, name: &str, count: u64) -> bool {
    match kind {
        "give" => invoke("give_item", amx, name, &[count, 0]).is_some(), // tak woła to sama gra
        // gotówka ze skrzynki nie wpada do portfela sama, więc dopisujemy ją jak zwykłą
        "chest" if name == "cash" => number("give_money", amx, count).is_some(),
        "chest" => true, // leżało w skrzynce, gracz już to podniósł
        "unlock" => invoke("unlockable_give_to_player", amx, name, &[count]).is_some(),
        "money" => number("give_money", amx, count).is_some(),
        "trap" if name == "money" => number("take_money", amx, count).is_some(),
        "effect" => queue_effect(name),
        "trap" if name.starts_with("se_") => queue_effect(name),
        "trap" => {
            invoke("give_item", amx, TOY, &[1, 0]).is_some() && invoke("equip_item", amx, TOY, &[]).is_some()
        }
        _ => false,
    }
}

const TOY: &str = "wpn_melee_toy_sword";

/// Efekt poczeka w pliku na następną walkę (przetrwa też wyjście z gry).
fn queue_effect(name: &str) -> bool {
    let Some(path) = file("sp_ap_effects.txt") else { return false };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{name}\n").as_bytes()))
        .is_ok()
}

unsafe fn in_combat(amx: usize) -> bool {
    let check = crate::original("game_state_in_combat");
    let none = [0u64];
    check != 0 && call(check, amx, none.as_ptr()) as u32 != 0
}

/// Gdy trwa walka, nakładamy na gracza wszystkie czekające efekty.
unsafe fn effects(amx: usize) {
    let Some(path) = file("sp_ap_effects.txt") else { return };
    let Ok(list) = std::fs::read_to_string(&path) else { return };
    if !in_combat(amx) {
        return;
    }
    let Some(player) = with_name("object_get_by_tag", amx, "_player_1", &[], &[]).filter(|&h| h != 0) else { return };
    // Plik usuwamy przed nakładaniem: efekt, który wywali grę, nie wróci w kółko.
    if std::fs::remove_file(&path).is_err() {
        return;
    }
    for name in list.lines().filter(|n| !n.is_empty() && n.len() < BUFFER - 1) {
        crate::log(&format!("efekt w walce: {name}"));
        with_name("apply_status_effect", amx, name, &[player], &[]);
    }
}

/// Sklepy w grze sprzedają atrapy. Gdy któraś pojawi się w ekwipunku: zabieramy ją i zaliczamy lokację.
/// Kolejny zakup: własne mikstury dajemy jeszcze raz, resztę (jedna sztuka) oddajemy w kasie.
unsafe fn shop(amx: usize) {
    let Some(list) = file("sp_ap_shop.txt").and_then(|p| std::fs::read_to_string(p).ok()) else { return };
    for line in list.lines() {
        let mut parts = line.split(' ');
        let (Some(token), Some(offer), Some(price)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let again = parts.next().filter(|a| *a != "-" && a.len() < BUFFER - 1);
        if token.len() >= BUFFER - 1 || invoke("has_item", amx, token, &[]).is_none_or(|v| v == 0) {
            continue;
        }
        invoke("remove_item", amx, token, &[]);
        let bought = file("sp_ap_checks.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        if !bought.lines().any(|l| l == offer) {
            crate::spy::record(offer);
            say("Kupione!");
        } else if let Some(item) = again {
            invoke("give_item", amx, item, &[1, 0]);
            say("Dokupione!");
        } else {
            number("give_money", amx, price.parse().unwrap_or(0));
            say("Wyprzedane - oddaję kasę");
        }
        return; // jedna rzecz na obieg
    }
}

/// Kiedy ostatnio otwarto skrzynkę: przez chwilę po tym częściej szukamy etykiet w ekwipunku.
static OPENED: Mutex<Option<Instant>> = Mutex::new(None);

/// Rzecz w skrzynce to tylko etykieta (prawdziwy przedmiot dostarcza Archipelago) - po wzięciu znika.
unsafe fn labels(amx: usize) {
    static NEXT: Mutex<usize> = Mutex::new(0);
    let Some(list) = file("sp_ap_labels.txt").and_then(|p| std::fs::read_to_string(p).ok()) else { return };
    let tokens: Vec<&str> = list.lines().filter(|t| !t.is_empty() && t.len() < BUFFER - 1).collect();
    if tokens.is_empty() {
        return;
    }
    let fresh = OPENED.lock().is_ok_and(|o| o.is_some_and(|t| t.elapsed() < Duration::from_secs(45)));
    // po otwarciu skrzynki sprawdzamy wszystkie, a na co dzień po kilka na obieg
    let many = if fresh { tokens.len() } else { 6.min(tokens.len()) };
    let Ok(mut next) = NEXT.lock() else { return };
    for _ in 0..many {
        let token = tokens[*next % tokens.len()];
        *next = next.wrapping_add(1);
        if invoke("has_item", amx, token, &[]).is_some_and(|v| v != 0) {
            invoke("remove_item", amx, token, &[]);
            crate::log("etykieta ze skrzynki zabrana");
        }
    }
}

/// Ile otwartych skrzynek czeka na drobiazg dla Ciebie (opcja "Zawartość skrzynek").
static CHESTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn chest_opened() {
    if let Ok(mut opened) = OPENED.lock() {
        *opened = Some(Instant::now());
    }
    if file("sp_ap_bonus.txt").is_some_and(|p| p.exists()) {
        CHESTS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Drobiazg ze skrzynki: kilka dolarów, a co czwarty raz mała mikstura.
unsafe fn chest_bonus(amx: usize) {
    use std::sync::atomic::Ordering::SeqCst;
    if CHESTS.load(SeqCst) == 0 {
        return;
    }
    CHESTS.fetch_sub(1, SeqCst);
    let roll = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_micros());
    if roll % 4 == 0 {
        invoke("give_item", amx, "item_health_potion_sm", &[1, 0]);
        say("W skrzynce jeszcze: mała mikstura zdrowia");
    } else {
        let money = 1 + u64::from(roll / 4 % 5);
        number("give_money", amx, money);
        say(&format!("W skrzynce jeszcze: {money}$"));
    }
}

/// sp_ap_tasks.txt: otwarte cele zadań, najnowszy na końcu.
pub fn objective(name: &str, active: bool) {
    let Some(path) = file("sp_ap_tasks.txt") else { return };
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut tasks: Vec<&str> = old.lines().filter(|line| *line != name).collect();
    if active && name.len() < BUFFER {
        tasks.push(name);
    }
    let skip = tasks.len().saturating_sub(12);
    let text: String = tasks[skip..].iter().map(|t| format!("{t}\n")).collect();
    if text != old {
        let _ = std::fs::write(path, text);
    }
}

/// Kolejna wygrana walka jako lokacja, dopóki są jeszcze wolne (liczbę podaje klient).
fn won_fight() {
    let limit: usize = file("sp_ap_fights.txt").and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    let done = file("sp_ap_checks.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let next = done.lines().filter(|l| l.starts_with("fight_")).count() + 1;
    if next <= limit {
        crate::spy::record(&format!("fight_{next}"));
    }
}

fn say(text: &str) {
    if let Some(path) = file("sp_ap_msg.txt") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes());
        }
    }
}

/// DeathLink: cudzą śmierć wykonujemy w walce, a własny upadek zgłaszamy klientowi.
/// Życie to liczba zmiennoprzecinkowa (64-bitowa komórka).
unsafe fn death_link(amx: usize) {
    struct State { dead: bool, quiet_until: Option<Instant> }
    static STATE: Mutex<State> = Mutex::new(State { dead: false, quiet_until: None });
    let on = file("sp_ap_deathlink").is_some_and(|p| p.exists());
    if !on || !in_combat(amx) {
        return;
    }
    let Ok(mut state) = STATE.lock() else { return };
    let Some(player) = with_name("object_get_by_tag", amx, "_player_1", &[], &[]).filter(|&h| h != 0) else { return };
    let kill = file("sp_ap_kill.txt").filter(|p| p.exists());
    if let Some(path) = kill {
        let set = crate::original("health_set_current");
        if set != 0 && std::fs::remove_file(path).is_ok() {
            state.quiet_until = Some(Instant::now() + Duration::from_secs(30)); // nie odsyłamy cudzej śmierci
            let params = [16u64, player, 0.0f64.to_bits()];
            call(set, amx, params.as_ptr());
            crate::log("deathlink: zabity przez ekipe");
        }
        return;
    }
    let get = crate::original("health_get_current");
    if get == 0 {
        return;
    }
    let params = [8u64, player];
    let health = f64::from_bits(call(get, amx, params.as_ptr()));
    let dead = health <= 0.0;
    if dead && !state.dead && state.quiet_until.is_none_or(|t| Instant::now() > t) {
        if let Some(path) = file("sp_ap_died.txt") {
            let _ = std::fs::write(path, "1\n");
        }
    }
    state.dead = dead;
}

/// Co wiemy o trwającej walce (dla ułatwień i licznika).
#[derive(Default)]
struct Fight {
    fighting: bool,
    down: bool,
    /// druga szansa już zużyta w tej walce
    saved: bool,
    since: Option<Instant>,
}
static FIGHT: Mutex<Option<Fight>> = Mutex::new(None);

const BOOSTS: [&str; 3] = ["se_attack_up_3t", "se_ability_up_25_3t", "se_armor_up"];

unsafe fn health(function: &str, amx: usize, player: u64) -> Option<f64> {
    let get = crate::original(function);
    if get == 0 {
        return None;
    }
    let params = [8u64, player];
    Some(f64::from_bits(call(get, amx, params.as_ptr())))
}

unsafe fn heal(amx: usize, player: u64, value: f64) {
    let set = crate::original("health_set_current");
    // tylko sensowne wartości: jakby gra zwróciła coś innego, niczego nie ruszamy
    if set != 0 && value > 0.0 && value < 1_000_000.0 {
        let params = [16u64, player, value.to_bits()];
        call(set, amx, params.as_ptr());
    }
}

static IN_FIGHT: AtomicBool = AtomicBool::new(false);

/// Czy trwa walka (dla panelu).
pub fn fighting() -> bool {
    IN_FIGHT.load(SeqCst)
}

/// Ułatwienia w walce (włączane w menu, zakładka Ułatwienia) i licznik walk oraz upadków.
unsafe fn combat(amx: usize) {
    let settings = file("sp_ap_overlay.ini").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let on = |key: &str| settings.lines().any(|l| l.strip_prefix(key).is_some_and(|v| v.trim() == "=1"));
    let fighting = in_combat(amx);
    IN_FIGHT.store(fighting, SeqCst);
    // szybkość walki: 0..3 = 1x, 1.25x, 1.5x, 2x
    let speed = settings.lines().find_map(|l| l.strip_prefix("combat_speed=")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
    crate::speed::set(if fighting { [100, 125, 150, 200][speed.min(3)] } else { 100 });
    let Ok(mut guard) = FIGHT.lock() else { return };
    let fight = guard.get_or_insert_with(Fight::default);
    if !fighting && fight.fighting {
        crate::damage::ended();
        // Krótkie "walki" to przerywniki; przegrana (życie 0) się nie liczy.
        let long = fight.since.take().is_some_and(|t| t.elapsed() >= Duration::from_secs(4));
        let alive = with_name("object_get_by_tag", amx, "_player_1", &[], &[])
            .filter(|&h| h != 0)
            .and_then(|player| health("health_get_current", amx, player))
            .is_some_and(|now| now > 0.0);
        if long && alive {
            won_fight();
        }
    }
    if !fighting && !fight.fighting {
        return;
    }
    let player = with_name("object_get_by_tag", amx, "_player_1", &[], &[]).filter(|&h| h != 0);
    let Some(player) = player else { return };
    // licznik (walki, upadki) czytamy z pliku za każdym razem: nowa rozgrywka go kasuje
    let text = file("sp_ap_stats.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let mut numbers = text.split_whitespace().map(|v| v.parse().unwrap_or(0u32));
    let mut stats = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    let before = stats;
    // przy DeathLinku nieśmiertelność i druga szansa byłyby oszukiwaniem ekipy
    let shared = file("sp_ap_deathlink").is_some_and(|p| p.exists());
    let current = health("health_get_current", amx, player);
    let max = health("health_get_max", amx, player).filter(|m| *m > 0.0 && *m < 1_000_000.0);

    // licznik jest domyślnie włączony: starszy plik ustawień nie ma o nim wpisu
    let meter = !settings.lines().any(|l| l.trim() == "damage_meter=0");
    if fighting && !fight.fighting {
        crate::log(&format!("walka: zycie gracza {current:?}/{max:?}, licznik {meter}"));
    }
    if fighting && meter {
        if let (Some(now), Some(max)) = (current, max) {
            crate::damage::fighting(now, max);
        }
    }

    if fighting && !fight.fighting {
        stats.0 += 1;
        fight.since = Some(Instant::now());
        fight.saved = false;
        fight.down = false;
        if on("fight_bonus") {
            let name = BOOSTS[stats.0 as usize % BOOSTS.len()];
            with_name("apply_status_effect", amx, name, &[player], &[]);
            say("Bonus na start walki!");
        }
    }
    if fighting {
        if let Some(now) = current {
            if now <= 0.0 && !fight.down {
                stats.1 += 1;
            }
            fight.down = now <= 0.0;
            if let (Some(max), false, true) = (max, shared, now > 0.0) {
                if on("god_mode") && now < max {
                    heal(amx, player, max);
                } else if on("second_chance") && !fight.saved && now < max * 0.25 {
                    fight.saved = true;
                    heal(amx, player, max * 0.6);
                    say("Druga szansa!");
                }
            }
        }
    }
    fight.fighting = fighting;
    if stats != before {
        if let Some(path) = file("sp_ap_stats.txt") {
            let _ = std::fs::write(path, format!("{} {}\n", stats.0, stats.1));
        }
    }
}

pub fn pump(amx: usize) {
    if BUSY.swap(true, SeqCst) {
        return; // funkcja gry może sama uruchomić skrypt i wrócić tu rekurencyjnie
    }
    run(amx);
    BUSY.store(false, SeqCst);
}

/// Licznik rozdanych rzeczy trzymany w samym zapisie gry: nieużywana przez grę zmienna.
/// Wczytanie starszego zapisu cofa licznik, więc oddajemy dokładnie to, co przyszło później.
const COUNTER: &str = "102_n_blacksmith_pieces";

#[derive(Default)]
struct Sync {
    /// ostatnio widziana wartość licznika
    seen: usize,
    /// zmienna nie zachowuje wartości - liczymy tylko w pliku
    file_only: bool,
}
static SYNC: Mutex<Option<Sync>> = Mutex::new(None);

unsafe fn read_counter(amx: usize) -> Option<usize> {
    invoke("variable_get_int", amx, COUNTER, &[]).map(|v| v as usize)
}

unsafe fn write_counter(amx: usize, value: usize) -> bool {
    invoke("variable_set_int", amx, COUNTER, &[value as u64]).is_some() && read_counter(amx) == Some(value)
}

const OUTFITS: [&str; 6] = [
    "costume_goth_torso_t01", "costume_goth_helmet_t01", "costume_goth_gloves_t01",
    "costume_cheese_torso_t01", "costume_cheese_helmet_t01", "costume_cheese_gloves_t01",
];

/// Auto-equip: klient wypisuje w sp_ap_equip.txt najnowszą rzecz z każdego slotu. Jak ją masz, a nie
/// nosisz (nowa albo przed chwilą zdjęta), zakładamy. Gdy gra mimo to twierdzi, że nie nosisz,
/// odpuszczamy tę rzecz na minutę, żeby nie wołać w kółko.
unsafe fn auto_equip(amx: usize) {
    static REFUSED: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
    let Some(list) = file("sp_ap_equip.txt").and_then(|p| std::fs::read_to_string(p).ok()) else { return };
    if in_combat(amx) {
        return; // zmiana sprzętu w środku walki to proszenie się o kłopoty
    }
    // Zadania każą założyć strój gota albo serowy - wtedy niczego nie przebieramy.
    if OUTFITS.iter().any(|name| invoke("item_is_equipped", amx, name, &[]).is_some_and(|v| v != 0)) {
        return;
    }
    let Ok(mut refused) = REFUSED.lock() else { return };
    refused.retain(|(_, t)| t.elapsed() < Duration::from_secs(60));
    for name in list.lines().filter(|n| !n.is_empty() && n.len() < BUFFER - 1) {
        if refused.iter().any(|(n, _)| n == name)
            || invoke("has_item", amx, name, &[]).is_none_or(|v| v == 0)
            || invoke("item_is_equipped", amx, name, &[]) != Some(0)
        {
            continue;
        }
        invoke("equip_item", amx, name, &[]);
        crate::log(&format!("zakladam: {name}"));
        if invoke("item_is_equipped", amx, name, &[]) == Some(0) {
            refused.push((name.to_string(), Instant::now()));
        }
        return; // jedna rzecz na obieg
    }
}

/// Seed, dla którego gra wczytała skrzynki przy starcie (klient zapisuje go po ich ułożeniu).
fn loaded_seed() -> &'static str {
    static SEED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SEED.get_or_init(|| {
        file("sp_ap_lootseed.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default().trim().to_string()
    })
}

/// "chest" znaczy "gracz podniósł to ze skrzynki". Gdy gra ruszyła przed ułożeniem skrzynek, leżało tam
/// co innego, więc dajemy normalnie - inaczej rzecz by przepadła.
fn actual_kind<'a>(kind: &'a str, name: &str, seed: &str, loaded: &str) -> &'a str {
    match kind {
        "chest" if seed != loaded && name == "cash" => "money",
        "chest" if seed != loaded => "give",
        other => other,
    }
}

fn run(amx: usize) {
    let loaded = loaded_seed();
    let Ok(mut last) = LAST.lock() else { return };
    if last.is_some_and(|t| t.elapsed() < Duration::from_millis(500)) {
        return;
    }
    *last = Some(Instant::now());
    unsafe { combat(amx) };
    unsafe { effects(amx) };
    unsafe { death_link(amx) };
    unsafe { shop(amx) };
    unsafe { labels(amx) };
    unsafe { chest_bonus(amx) };
    unsafe { auto_equip(amx) };
    let Some((seed, items)) = queue() else { return };
    let Ok(mut guard) = SYNC.lock() else { return };
    let sync = guard.get_or_insert_with(Sync::default);
    let mut progress = load_progress(&seed);

    // /resend w kliencie: wszystko od początku.
    if let Some(flag) = file("sp_ap_resend").filter(|f| f.exists()) {
        let _ = std::fs::remove_file(flag);
        progress = Progress::default();
        sync.seen = 0;
        unsafe { write_counter(amx, 0) };
        save_progress(&seed, progress);
    }

    let mut at = progress.high;
    if !sync.file_only {
        match unsafe { read_counter(amx) } {
            Some(mut value) => {
                // Nowa rozgrywka (nic jeszcze nie rozdane), a zapis ma licznik z innego seeda: zerujemy.
                if progress.high == 0 && progress.attempt == 0 && value > 0 && unsafe { write_counter(amx, 0) } {
                    value = 0;
                    sync.seen = 0;
                }
                if value < sync.seen {
                    // Cofnięcie (wczytany starszy zapis albo nowa gra): potwierdzamy przy następnym obiegu.
                    sync.seen = value;
                    return;
                }
                sync.seen = value;
                at = value;
            }
            None => sync.file_only = true,
        }
    }

    // Po jednej rzeczy na obieg (2 na sekundę): seria kilkunastu naraz potrafi wywalić grę.
    for index in at..items.len().min(at + 1) {
        let (kind, name, count) = &items[index];
        let kind = actual_kind(kind, name, &seed, loaded);
        // Pułapek nie powtarzamy po wczytaniu. Rzecz, przy której gra padła, pomijamy.
        let skip = (kind == "trap" && index < progress.high) || progress.attempt == index + 1;
        progress.attempt = index + 1;
        if !save_progress(&seed, progress) {
            return;
        }
        if !skip {
            crate::log(&format!("daje: {kind} {name} x{count}"));
            if !unsafe { grant(amx, kind, name, *count) } {
                crate::log("nie udalo sie przyznac");
            }
        }
        progress = Progress { high: progress.high.max(index + 1), attempt: 0 };
        save_progress(&seed, progress);
        if !sync.file_only {
            if unsafe { write_counter(amx, index + 1) } {
                sync.seen = index + 1;
            } else {
                crate::log("licznik w zapisie nie dziala - po wczytaniu uzyj /resend");
                sync.file_only = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::actual_kind;

    #[test]
    fn chest_items_are_given_when_the_game_had_other_chests() {
        assert_eq!(actual_kind("chest", "item_x", "a-1", "a-1"), "chest");
        assert_eq!(actual_kind("chest", "item_x", "a-1", ""), "give");
        assert_eq!(actual_kind("chest", "cash", "a-1", "b-1"), "money");
        assert_eq!(actual_kind("give", "item_x", "a-1", ""), "give");
    }
}
