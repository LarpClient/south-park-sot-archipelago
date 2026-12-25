//! Licznik obrażeń: w walce odczytujemy (tylko odczyt!) życie wszystkich postaci i liczymy, ile ubyło.
//! Obiekty życia znajdujemy po tablicy klasy NY_Component_Health, a układ pól rozpoznajemy po
//! życiu gracza, które znamy z funkcji gry. Jak się nie uda, licznik po prostu milczy.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[repr(C)]
struct Region {
    base: usize,
    allocation: usize,
    allocation_protect: u32,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThread() -> isize;
    fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    fn VirtualQuery(address: usize, out: *mut Region, size: usize) -> usize;
    fn GetModuleHandleA(name: *const u8) -> *const u8;
}

const CLASS: &[u8] = b".?AVNY_Component_Health@Game_Component@OEI@@\0";
const OBJECT: usize = 0x300;
const INNER: usize = 0x200;

/// Czyta pamięć; false, gdy adres jest zły.
type Read<'a> = &'a dyn Fn(usize, &mut [u8]) -> bool;

fn process(address: usize, out: &mut [u8]) -> bool {
    crate::read_into(address, out)
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap_or_default())
}

/// Adres tablicy metod klasy o podanej nazwie RTTI. `image` to wczytany plik gry pod adresem `base`.
pub fn vtable(image: &[u8], base: u32, class: &[u8]) -> Option<u32> {
    let name = image.windows(class.len()).position(|w| w == class)?;
    let descriptor = base + name.checked_sub(8)? as u32;
    let find = |value: u32, from: usize| {
        (from..image.len().saturating_sub(3)).step_by(4).find(|&at| word(image, at) == value)
    };
    let mut at = 0;
    while let Some(found) = find(descriptor, at) {
        at = found + 4;
        // COL: {0, przesunięcie, cdOffset, wskaźnik na opis typu, ...}
        let Some(start) = found.checked_sub(12) else { continue };
        if word(image, start) == 0 && word(image, start + 4) == 0 {
            if let Some(slot) = find(base + start as u32, 0) {
                return Some(base + slot as u32 + 4);
            }
        }
    }
    None
}

/// Gdzie w obiekcie leży życie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Path {
    /// przez wskaźnik pod tym przesunięciem (None = prosto w obiekcie)
    pub via: Option<usize>,
    pub current: usize,
    pub max: usize,
    pub double: bool,
}

fn number(bytes: &[u8], at: usize, double: bool) -> Option<f64> {
    let size = if double { 8 } else { 4 };
    let slice = bytes.get(at..at + size)?;
    Some(if double { f64::from_le_bytes(slice.try_into().ok()?) } else { f64::from(f32::from_le_bytes(slice.try_into().ok()?)) })
}

/// Para (obecne, maksymalne) blisko siebie o wartościach znanych z gry.
fn pair(bytes: &[u8], current: f64, max: f64) -> Option<(usize, usize, bool)> {
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    for double in [false, true] {
        let step = if double { 8 } else { 4 };
        for at in (4..bytes.len()).step_by(4) {
            if !number(bytes, at, double).is_some_and(|v| near(v, current)) {
                continue;
            }
            for other in (at.saturating_sub(32)..at + 36).step_by(step) {
                if other != at && number(bytes, other, double).is_some_and(|v| near(v, max)) {
                    return Some((at, other, double));
                }
            }
        }
    }
    None
}

pub fn calibrate(read: Read, object: usize, current: f64, max: f64) -> Option<Path> {
    let mut outer = [0u8; OBJECT];
    if !read(object, &mut outer) {
        return None;
    }
    if let Some((current, max, double)) = pair(&outer, current, max) {
        return Some(Path { via: None, current, max, double });
    }
    let mut inner = [0u8; INNER];
    for via in (4..OBJECT).step_by(4) {
        let pointer = word(&outer, via) as usize;
        if pointer > 0x10000 && pointer % 4 == 0 && read(pointer, &mut inner) {
            if let Some((current, max, double)) = pair(&inner, current, max) {
                return Some(Path { via: Some(via), current, max, double });
            }
        }
    }
    None
}

/// Układ, który pasuje do największej liczby obiektów (co najmniej dwóch: gracz i ktoś jeszcze).
/// Sam pierwszy trafiony mógłby być przypadkiem, gdy życie gracza jest pełne.
pub fn choose(read: Read, objects: &[usize], current: f64, max: f64) -> Option<(Path, usize)> {
    let mut best: Option<(usize, Path, usize)> = None;
    for &object in objects {
        let Some(path) = calibrate(read, object, current, max) else { continue };
        let score = objects.iter().filter(|&&o| health(read, o, path).is_some_and(|(now, _)| now > 0.0)).count();
        if score >= 2 && best.is_none_or(|b| score > b.0) {
            best = Some((score, path, object));
        }
    }
    best.map(|(_, path, player)| (path, player))
}

/// Zrzut znalezionych obiektów do analizy, gdyby rozpoznanie zawiodło. Raz na uruchomienie gry.
fn dump(read: Read, objects: &[usize], current: f64, max: f64) {
    let Some(path) = crate::deliver::file("sp_ap_dmg_dump.txt") else { return };
    let mut text = format!("gracz {current} {max}\nobiektow {}\n", objects.len());
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for &object in objects.iter().take(40) {
        let mut outer = [0u8; OBJECT];
        if !read(object, &mut outer) {
            continue;
        }
        text.push_str(&format!("obiekt {object:x} {}\n", hex(&outer)));
        for via in (4..OBJECT).step_by(4) {
            let pointer = word(&outer, via) as usize;
            let mut inner = [0u8; INNER];
            if pointer > 0x10000 && pointer % 4 == 0 && read(pointer, &mut inner) {
                text.push_str(&format!("  +{via:x} {}\n", hex(&inner)));
            }
        }
    }
    let _ = std::fs::write(path, text);
}

/// (obecne, maksymalne) życie obiektu albo None, gdy to nie wygląda na życie.
pub fn health(read: Read, object: usize, path: Path) -> Option<(f64, f64)> {
    let start = match path.via {
        None => object,
        Some(via) => {
            let mut pointer = [0u8; 4];
            if !read(object + via, &mut pointer) {
                return None;
            }
            u32::from_le_bytes(pointer) as usize
        }
    };
    let value = |at: usize| {
        let mut bytes = [0u8; 8];
        let size = if path.double { 8 } else { 4 };
        read(start + at, &mut bytes[..size]).then(|| number(&bytes, 0, path.double)).flatten()
    };
    let (now, max) = (value(path.current)?, value(path.max)?);
    // obiekty z jednym punktem życia to rekwizyty do rozbicia, nie postacie
    (max > 1.5 && max < 1_000_000.0 && now >= 0.0 && now <= max * 1.5).then_some((now, max))
}

/// Liczby z jednej walki.
#[derive(Default)]
pub struct Meter {
    last: HashMap<usize, f64>,
    /// kto oberwał od nas: adres -> (życie, maksimum)
    pub foes: Vec<(usize, f64, f64)>,
    pub hit: u32,
    pub dealt: u32,
    pub taken: u32,
    pub hits: u32,
}

impl Meter {
    /// Kolejny odczyt; `player` to obiekt gracza. Zwraca true, gdy coś się zmieniło.
    pub fn sample(&mut self, readings: &[(usize, f64, f64)], player: usize) -> bool {
        let mut changed = false;
        for &(object, now, max) in readings {
            let before = self.last.insert(object, now);
            if let Some(foe) = self.foes.iter_mut().find(|f| f.0 == object) {
                changed |= foe.1 != now;
                (foe.1, foe.2) = (now, max);
            }
            let lost = before.map_or(0.0, |b| b - now).round();
            if lost >= 1.0 {
                changed = true;
                if object == player {
                    self.taken += lost as u32;
                } else {
                    (self.hit, self.dealt, self.hits) = (lost as u32, self.dealt + lost as u32, self.hits + 1);
                    if !self.foes.iter().any(|f| f.0 == object) {
                        self.foes.push((object, now, max));
                    }
                }
            }
        }
        changed
    }

    pub fn text(&self) -> String {
        let mut text = format!("dmg|{}|{}|{}|{}\n", self.hit, self.dealt, self.taken, self.hits);
        for (_, now, max) in self.foes.iter().rev().take(5) {
            text.push_str(&format!("foe|{now:.0}|{max:.0}\n"));
        }
        text
    }
}

struct Order {
    /// kiedy ostatnio była walka i życie gracza
    seen: Instant,
    current: f64,
    max: f64,
}
static ORDER: Mutex<Option<Order>> = Mutex::new(None);
/// Gra potwierdziła koniec walki. Sama cisza nie wystarcza: w walce skrypty potrafią milczeć długo.
static ENDED: AtomicBool = AtomicBool::new(false);

pub fn ended() {
    ENDED.store(true, SeqCst);
}

/// Wołane z gry co pół sekundy, dopóki trwa walka.
pub fn fighting(current: f64, max: f64) {
    ENDED.store(false, SeqCst);
    let Ok(mut order) = ORDER.lock() else { return };
    let start = order.is_none();
    *order = Some(Order { seen: Instant::now(), current, max });
    if start {
        std::thread::spawn(worker);
    }
}

/// Obiekty danej klasy w pamięci procesu.
fn objects(table: u32) -> Vec<usize> {
    let mut found = Vec::new();
    let mut buffer = vec![0u8; 1 << 20];
    let own = buffer.as_ptr() as usize..buffer.as_ptr() as usize + buffer.len();
    let mut address = 0x10000usize;
    while address < 0x7FFF_0000 && found.len() < 400 {
        let mut region: Region = unsafe { std::mem::zeroed() };
        if unsafe { VirtualQuery(address, &mut region, std::mem::size_of::<Region>()) } == 0 {
            break;
        }
        let next = region.base.saturating_add(region.size.max(0x1000));
        // tylko prywatna pamięć do zapisu - tam leżą obiekty gry
        if region.state == 0x1000 && region.protect == 0x04 && region.kind == 0x20000 {
            let mut at = region.base;
            while at < next {
                let take = buffer.len().min(next - at);
                if process(at, &mut buffer[..take]) {
                    for offset in (0..take.saturating_sub(3)).step_by(4) {
                        let object = at + offset;
                        if word(&buffer, offset) == table && !own.contains(&object) {
                            found.push(object);
                        }
                    }
                }
                at += take;
            }
        }
        if next <= address {
            break;
        }
        address = next;
    }
    found
}

/// Adres funkcji skryptowej gry po nazwie: w obrazie leży para (wskaźnik na nazwę, adres funkcji).
pub fn native(name: &str) -> Option<usize> {
    let (bytes, base) = image()?;
    find_native(bytes, base, name)
}

fn find_native(bytes: &[u8], base: u32, name: &str) -> Option<usize> {
    let wanted = format!("\0{name}\0");
    let at = bytes.windows(wanted.len()).position(|w| w == wanted.as_bytes())? + 1;
    let pointer = (base + at as u32).to_le_bytes();
    let pair = bytes.windows(4).position(|w| w == pointer)?;
    let function = u32::from_le_bytes(bytes.get(pair + 4..pair + 8)?.try_into().ok()?);
    // tylko adres w obrazie gry, który wygląda na początek funkcji
    let inside = function.checked_sub(base)? as usize;
    let code = bytes.get(inside..inside + 3)?;
    // zwykły początek funkcji albo od razu wywołanie (funkcje bez parametrów)
    if code != [0x55, 0x8B, 0xEC] && code[0] != 0xE8 {
        return None;
    }
    Some(function as usize)
}

fn image() -> Option<(&'static [u8], u32)> {
    unsafe {
        let base = GetModuleHandleA(std::ptr::null()) as usize;
        let header = base + *((base + 0x3c) as *const u32) as usize;
        let size = *((header + 80) as *const u32) as usize; // SizeOfImage
        let mut region: Region = std::mem::zeroed();
        // czytamy tylko to, co na pewno jest zmapowane
        let mut end = base;
        while end < base + size && VirtualQuery(end, &mut region, std::mem::size_of::<Region>()) != 0 {
            if region.state != 0x1000 || region.protect & 0x101 != 0 {
                break;
            }
            end = region.base + region.size;
        }
        Some((std::slice::from_raw_parts(base as *const u8, end.min(base + size) - base), base as u32))
    }
}

fn worker() {
    // skan pamięci nie może zabierać czasu grze
    unsafe { SetThreadPriority(GetCurrentThread(), -1) };
    let file = crate::deliver::file("sp_ap_fight.txt");
    let table = image().and_then(|(bytes, base)| vtable(bytes, base, CLASS));
    crate::log(&format!("licznik obrazen: tablica klasy {table:x?}"));
    let read: Read = &process;
    let (mut found, mut path, mut player) = (Vec::new(), None, 0usize);
    let mut meter = Meter::default();
    let mut scanned = Instant::now();
    let mut tries = 0;
    let mut dumped = false;
    loop {
        std::thread::sleep(Duration::from_millis(80));
        let Some((current, max, idle)) = ORDER.lock().ok().and_then(|o| o.as_ref().map(|o| (o.current, o.max, o.seen.elapsed()))) else { continue };
        let Some(table) = table else { return };
        if ENDED.load(SeqCst) || idle > Duration::from_secs(120) {
            tries = 0;
            // koniec walki: chowamy licznik i zapominamy liczby
            if !found.is_empty() {
                crate::log(&format!("licznik obrazen: koniec walki, zadane {} w {} ciosach, otrzymane {}", meter.dealt, meter.hits, meter.taken));
                (meter, found) = (Meter::default(), Vec::new());
                if let Some(path) = &file {
                    let _ = std::fs::remove_file(path);
                }
            }
            continue;
        }
        if found.is_empty() || scanned.elapsed() > Duration::from_secs(12) {
            found = objects(table);
            scanned = Instant::now();
        }
        if !dumped && !found.is_empty() {
            dumped = true;
            dump(read, &found, current, max);
        }
        if path.is_none() && tries < 60 {
            tries += 1;
            if let Some((layout, object)) = choose(read, &found, current, max) {
                (path, player) = (Some(layout), object);
                let lives: Vec<(f64, f64)> = found.iter().filter_map(|&o| health(read, o, layout)).take(8).collect();
                crate::log(&format!("licznik obrazen: rozpoznany uklad {layout:?}, obiektow {}, zycia {lives:?}", found.len()));
            } else if tries == 60 {
                crate::log(&format!("licznik obrazen: nie rozpoznalem ukladu, obiektow {}, zycie {current}/{max}", found.len()));
            }
        }
        let Some(layout) = path else { continue };
        // gracz mógł dostać nowy obiekt (nowa mapa) - rozpoznajemy go po życiu
        if !found.contains(&player) {
            player = found.iter().copied().find(|&o| health(read, o, layout).is_some_and(|(n, m)| (n - current).abs() < 0.5 && (m - max).abs() < 0.5)).unwrap_or(0);
        }
        let readings: Vec<(usize, f64, f64)> = found.iter().filter_map(|&o| health(read, o, layout).map(|(n, m)| (o, n, m))).collect();
        let before = (meter.hits, meter.taken);
        if let Some(path) = &file {
            // zapisujemy przy zmianie i gdy pliku jeszcze nie ma
            let changed = meter.sample(&readings, player);
            // pierwsze trafienia zapisujemy w logu - po nich widać, czy licznik liczy to, co trzeba
            if (meter.hits, meter.taken) != before && meter.hits < 40 {
                crate::log(&format!("licznik obrazen: cios {} (razem {}), otrzymane {}", meter.hit, meter.dealt, meter.taken));
            }
            if changed || !path.exists() {
                let _ = std::fs::write(path, meter.text());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_a_live_process_without_crashing() {
        let marker = vec![0x5A17_C0DEu32; 4];
        // 200 MB zapisanej pamięci, żeby czas był podobny jak przy grze
        let ballast = vec![1u8; 200 << 20];
        let start = Instant::now();
        let found = objects(0x5A17_C0DE);
        println!("skan: {:?}, trafien {}", start.elapsed(), found.len());
        assert!(found.contains(&(marker.as_ptr() as usize)));
        assert!(start.elapsed() < Duration::from_secs(3));
        let (bytes, base) = image().expect("obraz");
        assert!(bytes.len() > 0x1000 && base != 0);
        assert_eq!(vtable(bytes, base, b".?AVNie_Ma_Takiej@@\0"), None);
        std::hint::black_box(ballast);
    }

    #[test]
    fn finds_a_game_function_by_name() {
        let base = 0x40_0000u32;
        let mut image = vec![0u8; 128];
        image[9..20].copy_from_slice(b"player_test");
        image[40..44].copy_from_slice(&(base + 9).to_le_bytes());
        image[44..48].copy_from_slice(&(base + 64).to_le_bytes());
        image[64..67].copy_from_slice(&[0x55, 0x8B, 0xEC]);
        assert_eq!(find_native(&image, base, "player_test"), Some(base as usize + 64));
        assert_eq!(find_native(&image, base, "player_tes"), None);
    }

    #[test]
    fn finds_the_class_table_by_name() {
        let base = 0x40_0000u32;
        let mut image = vec![0u8; 256];
        image[64..64 + CLASS.len()].copy_from_slice(CLASS); // opis typu zaczyna się 8 bajtów wcześniej
        image[140..144].copy_from_slice(&(base + 56).to_le_bytes()); // COL (128..148) wskazuje opis typu
        image[200..204].copy_from_slice(&(base + 128).to_le_bytes()); // przed tablicą stoi adres COL
        assert_eq!(vtable(&image, base, CLASS), Some(base + 204));
    }

    #[test]
    fn learns_layout_and_counts_damage() {
        let memory = std::cell::RefCell::new(vec![0u8; 0x3000]);
        let read = |at: usize, out: &mut [u8]| {
            let memory = memory.borrow();
            let Some(start) = at.checked_sub(0x100000) else { return false };
            match memory.get(start..start + out.len()) {
                Some(slice) => { out.copy_from_slice(slice); true }
                None => false,
            }
        };
        // dwa obiekty (0x0 i 0x1000), statystyki za wskaźnikiem pod +0x40
        let set = |at: usize, v: f32| memory.borrow_mut()[at..at + 4].copy_from_slice(&v.to_le_bytes());
        for (object, stats, now, max) in [(0usize, 0x2000usize, 80.0, 100.0), (0x1000, 0x2400, 50.0, 60.0)] {
            memory.borrow_mut()[object + 0x40..object + 0x44].copy_from_slice(&((0x100000 + stats) as u32).to_le_bytes());
            set(stats + 0x10, now);
            set(stats + 0x14, max);
        }
        let path = calibrate(&read, 0x100000, 80.0, 100.0).expect("uklad");
        assert_eq!(path, Path { via: Some(0x40), current: 0x10, max: 0x14, double: false });
        let mut meter = Meter::default();
        let sample = |meter: &mut Meter| {
            let readings: Vec<_> = [0x100000, 0x101000].iter().filter_map(|&o| health(&read, o, path).map(|(n, m)| (o, n, m))).collect();
            meter.sample(&readings, 0x100000)
        };
        assert!(!sample(&mut meter));
        set(0x2400 + 0x10, 20.0);
        set(0x2000 + 0x10, 65.0);
        assert!(sample(&mut meter));
        assert_eq!((meter.hit, meter.dealt, meter.taken, meter.hits), (30, 30, 15, 1));
        assert_eq!(meter.text(), "dmg|30|30|15|1\nfoe|20|60\n");
        assert_eq!(choose(&read, &[0x100000, 0x101000], 65.0, 100.0).map(|c| c.1), Some(0x100000));
        assert_eq!(choose(&read, &[0x100000], 65.0, 100.0), None, "jeden obiekt to za malo");
    }
}
