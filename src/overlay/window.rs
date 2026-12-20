//! Okienko nad grą (przezroczyste dla myszy) i klawisze panelu.
//! Działa w oknie i trybie bez ramek; w wyłącznym pełnym ekranie może być niewidoczne.

use super::draw::{panel, width_for, Rect, View};
use super::model::{parse, Config, Hud};
use super::pages::{open_page, page, press, scroll, set, Cursor, PAGES};
use super::ui::{self, Action};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use super::render::render;
use std::ffi::c_void;
use std::ptr::null;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

#[repr(C)]
struct WndClass {
    style: u32,
    proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
    cls_extra: i32,
    wnd_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: isize,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
struct Msg { hwnd: isize, message: u32, wparam: usize, lparam: isize, time: u32, x: i32, y: i32 }

#[link(name = "user32")]
extern "system" {
    pub(super) fn GetAsyncKeyState(key: i32) -> i16;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
                       parent: isize, menu: isize, instance: isize, param: *const c_void) -> isize;
    fn DefWindowProcW(h: isize, m: u32, w: usize, l: isize) -> isize;
    fn UpdateLayeredWindow(h: isize, screen: isize, position: *const [i32; 2], size: *const [i32; 2], src: isize,
                           source: *const [i32; 2], key: u32, blend: *const u32, flags: u32) -> i32;
    fn PeekMessageW(m: *mut Msg, h: isize, min: u32, max: u32, remove: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(h: isize, pid: *mut u32) -> u32;
    fn ClientToScreen(h: isize, point: *mut [i32; 2]) -> i32;
    fn GetClientRect(h: isize, r: *mut Rect) -> i32;
    fn SetWindowLongW(h: isize, index: i32, value: i32) -> i32;
    fn SetCursor(cursor: isize) -> isize;
    fn LoadCursorW(instance: isize, name: usize) -> isize;
    fn MessageBeep(kind: u32) -> i32;
    fn GetWindowLongW(h: isize, index: i32) -> i32;
    fn MonitorFromWindow(h: isize, flags: u32) -> isize;
    fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
    fn SetWindowsHookExW(id: i32, proc: unsafe extern "system" fn(i32, usize, isize) -> isize, module: isize, thread: u32) -> isize;
    fn UnhookWindowsHookEx(hook: isize) -> i32;
    fn CallNextHookEx(hook: isize, code: i32, w: usize, l: isize) -> isize;
    fn MsgWaitForMultipleObjects(count: u32, handles: *const isize, all: i32, ms: u32, wake: u32) -> u32;
    fn GetCursorPos(point: *mut [i32; 2]) -> i32;
    fn SetCapture(h: isize) -> isize;
    fn ReleaseCapture() -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *const u8;
}

/// Klawisze, które otwarte menu zabiera grze: strzałki, Enter, Esc, spacja.
const MENU_KEYS: [u32; 7] = [0x26, 0x28, 0x25, 0x27, 0x0D, 0x1B, 0x20];
static PRESSED: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicU32 = AtomicU32::new(0);
static REDRAW: AtomicBool = AtomicBool::new(false);

/// Hak klawiatury działa tylko przy otwartym menu i aktywnej grze - dzięki temu postać nie chodzi.
unsafe extern "system" fn keyboard(code: i32, message: usize, data: isize) -> isize {
    if code >= 0 {
        let key = *(data as *const u32);
        if let Some(i) = MENU_KEYS.iter().position(|k| *k == key) {
            let bit = 1u32 << i;
            if message == 0x100 || message == 0x104 {
                PRESSED.fetch_or(bit, SeqCst);
                HELD.fetch_or(bit, SeqCst);
                return 1;
            }
            // puszczenie zabieramy tylko wtedy, gdy zabraliśmy też wciśnięcie
            if HELD.fetch_and(!bit, SeqCst) & bit != 0 {
                return 1;
            }
        }
    }
    CallNextHookEx(0, code, message, data)
}

#[derive(Default)]
struct State {
    hud: Hud,
    config: Config,
    toasts: Vec<(Instant, String)>,
    menu: Option<Cursor>,
    /// sekundy gry w tej rozgrywce
    played: f64,
    /// lewy górny róg obszaru gry na ekranie i jego rozmiar
    game: (i32, i32, i32, i32),
    drag: Option<Drag>,
    /// karta, na której zamknąłeś menu - otwiera się na niej
    last_page: usize,
}

enum Drag {
    /// (kursor na początku, pozycja menu na początku)
    Window([i32; 2], (i32, i32)),
    /// (wiersz, początek toru, koniec toru, najwyższa pozycja)
    Slider(usize, i32, i32, u32),
}

impl State {
    /// Kliknięcie wiersza (myszka albo Enter).
    fn click(&mut self, row: usize) {
        let Some(cursor) = self.menu.as_mut() else { return };
        if let Some(command) = press(cursor, row, &mut self.config, &self.hud) {
            if let Some(path) = crate::deliver::file("sp_ap_cmd.txt") {
                let _ = std::fs::OpenOptions::new().create(true).append(true).open(path)
                    .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{command}\n").as_bytes()));
            }
        }
        self.save();
    }

    fn save(&self) {
        if let Some(path) = crate::deliver::file("sp_ap_overlay.ini") {
            let _ = std::fs::write(path, self.config.save());
        }
    }

    /// Gdzie na ekranie stoi menu: tam, gdzie je przeciągnięto, inaczej na środku gry.
    fn menu_position(&self) -> (i32, i32) {
        let (left, top, width, height) = self.game;
        let (w, h) = ui::SIZE;
        let (x, y) = self.config.place.map_or(((width - w) / 2, (height - h) / 2), |(x, y)| (x as i32, y as i32));
        (left + x.clamp(0, (width - w).max(0)), top + y.clamp(0, (height - h).max(0)))
    }

    fn slide(&mut self, x: i32, row: usize, from: i32, to: i32, max: u32) {
        let Some(cursor) = self.menu else { return };
        let Some(id) = page(cursor, &self.config, &self.hud).items().get(row).map(|item| item.id) else { return };
        let part = (x - from).clamp(0, to - from);
        set(&mut self.config, id, ((part * max as i32 + (to - from) / 2) / (to - from).max(1)) as u32);
    }

    /// Wciśnięty lewy przycisk. Zwraca true, gdy trzeba trzymać mysz do puszczenia.
    fn mouse_down(&mut self, x: i32, y: i32, screen: [i32; 2]) -> bool {
        let action = ui::hit(x, y);
        let Some(cursor) = self.menu.as_mut() else { return false };
        match action {
            Some(Action::Drag) => {
                let at = self.menu_position();
                self.drag = Some(Drag::Window(screen, at));
                return true;
            }
            Some(Action::Close) => self.menu = None,
            Some(Action::Tab(i)) => open_page(cursor, i),
            Some(Action::Gear(group)) => (cursor.popup, cursor.focus, cursor.hover) = (Some(group), 0, None),
            Some(Action::ClosePopup) => (cursor.popup, cursor.focus, cursor.hover) = (None, 0, None),
            Some(Action::Item(i)) => self.click(i),
            Some(Action::Slider(row, from, to, max)) => {
                cursor.focus = row;
                self.drag = Some(Drag::Slider(row, from, to, max));
                self.slide(x, row, from, to, max);
                return true;
            }
            None => {}
        }
        false
    }

    /// Ruch myszy: przeciąganie albo podświetlanie. Zwraca true, gdy trzeba przerysować.
    fn mouse_move(&mut self, x: i32, y: i32, screen: [i32; 2]) -> bool {
        match self.drag {
            Some(Drag::Window(from, start)) => {
                let (left, top, _, _) = self.game;
                let at = (start.0 + screen[0] - from[0] - left, start.1 + screen[1] - from[1] - top);
                self.config.place = Some((at.0.max(0) as u32, at.1.max(0) as u32));
                true
            }
            Some(Drag::Slider(row, from, to, max)) => {
                self.slide(x, row, from, to, max);
                true
            }
            None => {
                let hover = match ui::hit(x, y) {
                    Some(Action::Item(i) | Action::Slider(i, ..)) => Some(i),
                    _ => None,
                };
                let Some(cursor) = self.menu.as_mut() else { return false };
                let changed = cursor.hover != hover;
                cursor.hover = hover;
                changed
            }
        }
    }
}
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn with_view<R>(f: impl FnOnce(&View) -> R) -> Option<R> {
    let guard = STATE.lock().ok()?;
    let s = guard.as_ref()?;
    let toasts: Vec<String> = s.toasts.iter().map(|(_, t)| t.clone()).collect();
    let open = s.menu.map(|c| page(c, &s.config, &s.hud));
    let secs = s.played as u64;
    let time = format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60);
    let timer = s.config.on("timer").then_some(time.as_str());
    // w walce panel może się sam zwinąć, żeby nie zasłaniał
    let mut config = s.config.clone();
    if config.on("hide_in_fight") && s.menu.is_none() && crate::deliver::fighting() {
        config.visible = false;
    }
    Some(f(&View { hud: &s.hud, config: &config, toasts: &toasts, menu: open.as_ref(), timer }))
}

unsafe extern "system" fn proc(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> isize {
    match message {
        0x0021 => return 3, // WM_MOUSEACTIVATE: klik nie zabiera grze fokusu
        0x0020 => {
            SetCursor(LoadCursorW(0, 32512)); // zwykła strzałka nad menu
            return 1;
        }
        0x020A => {
            // kółko myszy: kolejna albo poprzednia strona listy
            let down = ((wparam >> 16) as u16 as i16) < 0;
            if let Ok(mut guard) = STATE.lock() {
                if let Some(state) = guard.as_mut() {
                    if let Some(cursor) = state.menu.as_mut() {
                        if scroll(cursor, down, &state.hud) {
                            REDRAW.store(true, SeqCst);
                        }
                    }
                }
            }
            return 0;
        }
        0x0200..=0x0202 => {
            let x = (lparam & 0xffff) as i16 as i32;
            let y = ((lparam >> 16) & 0xffff) as i16 as i32;
            let mut screen = [0, 0];
            GetCursorPos(&mut screen);
            let (mut hold, mut changed, mut at) = (false, message != 0x0200, None);
            if let Ok(mut guard) = STATE.lock() {
                if let Some(state) = guard.as_mut() {
                    if let Some(cursor) = state.menu {
                        state.last_page = cursor.page;
                    }
                    if state.menu.is_none() {
                        // panel w rogu działa jak przycisk: klik otwiera menu
                        if message == 0x0202 {
                            state.menu = Some(Cursor { page: state.last_page, ..Cursor::default() });
                            changed = true;
                        }
                        drop(guard);
                        if changed && message == 0x0202 {
                            REDRAW.store(true, SeqCst);
                        }
                        return 0;
                    }
                    match message {
                        0x0201 => hold = state.mouse_down(x, y, screen),
                        0x0200 => changed = state.mouse_move(x, y, screen),
                        _ => {
                            if state.drag.take().is_some() {
                                state.save();
                            }
                        }
                    }
                    if matches!(state.drag, Some(Drag::Window(..))) {
                        at = Some(state.menu_position());
                    }
                }
            }
            // poza blokadą: te wywołania potrafią od razu wrócić komunikatem do okienka
            if hold {
                SetCapture(hwnd);
            }
            if message == 0x0202 {
                ReleaseCapture();
            }
            if let Some((x, y)) = at {
                SetWindowPos(hwnd, -1, x, y, 0, 0, 0x0011); // tylko przesuń
            }
            if changed {
                REDRAW.store(true, SeqCst);
            }
            return 0;
        }
        _ => return DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

/// Wkleja wygładzony obraz do okienka (z przezroczystością na każdym punkcie).
unsafe fn present(hwnd: isize, x: i32, y: i32, width: i32, height: i32, alpha: u8) -> bool {
    let Some(Some(surface)) = with_view(|v| render(v, width, height)) else { return false };
    let (position, size, source) = ([x, y], [width, height], [0, 0]);
    let blend = u32::from(alpha) << 16 | 1 << 24; // AC_SRC_OVER, przezroczystość z kanału alfa
    UpdateLayeredWindow(hwnd, 0, &position, &size, surface.dc, &source, 0, &blend, 2) != 0
}

/// Obsługa klawiszy; zwraca true, gdy coś się zmieniło.
fn key(state: &mut State, code: i32) -> bool {
    match code {
        0x2D => state.menu = match state.menu { None => Some(Cursor { page: state.last_page, ..Cursor::default() }), Some(_) => None }, // Insert
        0x2E => state.config.visible = !state.config.visible, // Delete
        _ => {
            let Some(mut cursor) = state.menu else { return false };
            let open = page(cursor, &state.config, &state.hud);
            let rows = open.items().len().max(1);
            match code {
                0x21 | 0x26 => cursor.focus = (open.focus + rows - 1) % rows, // w górę
                0x22 | 0x28 => cursor.focus = (open.focus + 1) % rows,        // w dół
                0x25 => open_page(&mut cursor, open.page + PAGES.len() - 1),
                0x27 => open_page(&mut cursor, open.page + 1),
                0x20 => match open.items().get(open.focus).and_then(|item| item.gear) {
                    Some(group) => (cursor.popup, cursor.focus) = (Some(group), 0), // spacja: zębatka
                    None => return false,
                },
                0x1B if cursor.popup.is_some() => (cursor.popup, cursor.focus) = (None, 0),
                0x1B => {
                    state.menu = None;
                    return true;
                }
                0x24 | 0x0D => {
                    state.click(open.focus);
                    return true;
                }
                _ => return false,
            }
            state.menu = Some(cursor);
        }
    }
    true
}

#[repr(C)]
struct MonitorInfo { size: u32, monitor: Rect, work: Rect, flags: u32 }

/// Gra w trybie okienkowym ma pasek tytułu - zdejmujemy go i rozciągamy okno na cały monitor.
unsafe fn remove_frame(game: isize) {
    let style = GetWindowLongW(game, -16);
    if style & 0x00C0_0000 != 0x00C0_0000 {
        return; // już bez ramki albo pełny ekran
    }
    let mut info: MonitorInfo = std::mem::zeroed();
    info.size = std::mem::size_of::<MonitorInfo>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(game, 2), &mut info) != 0 {
        let m = &info.monitor;
        SetWindowLongW(game, -16, style & !0x00CF_0000);
        SetWindowPos(game, 0, m.left, m.top, m.right - m.left, m.bottom - m.top, 0x0024);
        crate::log("ekran: ramka zdjeta");
    }
}

fn run() {
    let file = crate::deliver::file;
    let (Some(msg_path), Some(hud_path), Some(cfg_path)) = (file("sp_ap_msg.txt"), file("sp_ap_hud.txt"), file("sp_ap_overlay.ini")) else {
        return;
    };
    let modified = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut read = std::fs::read_to_string(&msg_path).map_or(0, |t| t.len()); // starych nie powtarzamy
    let config = Config::load(&std::fs::read_to_string(&cfg_path).unwrap_or_default());
    // zapisujemy zawsze: plik ze starszej wersji dostaje brakujące wpisy
    let _ = std::fs::write(&cfg_path, config.save());
    if let Ok(mut s) = STATE.lock() {
        *s = Some(State { config, ..State::default() });
    }
    let mut cfg_time = modified(&cfg_path);
    unsafe {
        let name = wide("SpApOverlay");
        let class = WndClass { style: 0, proc, cls_extra: 0, wnd_extra: 0, instance: 0, icon: 0, cursor: 0,
                               background: 0, menu: null(), name: name.as_ptr() };
        RegisterClassW(&class);
        // TOPMOST | TRANSPARENT | TOOLWINDOW | LAYERED | NOACTIVATE, styl POPUP
        let hwnd = CreateWindowExW(0x0808_00A8, name.as_ptr(), name.as_ptr(), 0x8000_0000, 0, 0, 10, 10, 0, 0, 0, null());
        if hwnd == 0 {
            crate::log("komunikaty: nie udalo sie utworzyc okienka");
            return;
        }
        crate::log("komunikaty: gotowe");
        let keys = [0x2D, 0x2E, 0x21, 0x22, 0x24];
        let mut down = [false; 5];
        let mut checked: Option<Instant> = None;
        let (mut placed, mut dirty) = ((0, 0, 0, 0), true);
        // rozmiar i wygląd z ostatniego liczenia oraz chwila otwarcia menu (do płynnego pojawiania)
        let (mut shape, mut opened): ((i32, i32, u32, u32), Option<Instant>) = ((0, 0, 0, 0), None);
        let mut was_open = false;
        let mut was_fighting = false;
        let mut clickable = false;
        let mut hook = 0isize;
        let (mut tick, mut saved_time) = (Instant::now(), Instant::now());
        let mut window_tools = super::qol::Window::default();
        let mut skipper = super::skip::Skipper::default();
        let time_path = file("sp_ap_time.txt");
        let seed = file("sp_ap_seed.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let mut seed = seed.trim().to_string();
        let stored = time_path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        if let (Some((s, t)), Ok(mut guard)) = (stored.split_once('\n'), STATE.lock()) {
            if let (true, Ok(t), Some(state)) = (s == seed, t.trim().parse::<f64>(), guard.as_mut()) {
                state.played = t;
            }
        }
        loop {
            let mut msg: Msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, 0, 0, 0, 1) != 0 {
                DispatchMessageW(&msg);
            }
            // czekanie, które od razu obsługuje hak klawiatury (zwykły sen opóźniałby klawisze)
            MsgWaitForMultipleObjects(0, null(), 0, 30, 0x04FF);
            let front = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(front, &mut pid);
            let active = pid == std::process::id() && front != hwnd;
            // Po kliknięciu okienko bywa "na wierzchu" - wtedy nie przestawiamy go względem samego siebie.

            let step = tick.elapsed().as_secs_f64();
            tick = Instant::now();
            let ours = pid == std::process::id();
            if let Ok(mut guard) = STATE.lock() {
                let Some(state) = guard.as_mut() else { return };
                if ours {
                    let before = state.played as u64;
                    state.played += step.min(1.0);
                    dirty |= state.config.on("timer") && state.played as u64 != before;
                }
                if saved_time.elapsed() > Duration::from_secs(10) {
                    saved_time = Instant::now();
                    let now = file("sp_ap_seed.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
                    if now.trim() != seed {
                        seed = now.trim().to_string();
                        state.played = 0.0; // nowa rozgrywka
                    }
                    if let Some(p) = &time_path {
                        let _ = std::fs::write(p, format!("{seed}\n{:.0}", state.played));
                    }
                }
                window_tools.update(ours, state.config.on("mute_background"));
                skipper.update(active && state.menu.is_none() && state.config.on("tap_skip") && !crate::deliver::fighting());
                if active && state.config.on("borderless") {
                    remove_frame(front);
                }
                for (i, code) in keys.iter().enumerate() {
                    let now = active && GetAsyncKeyState(*code) < 0;
                    if now && !down[i] && key(state, *code) {
                        dirty = true;
                        let _ = std::fs::write(&cfg_path, state.config.save());
                        cfg_time = modified(&cfg_path);
                    }
                    down[i] = now;
                }
                if let Some(cursor) = state.menu {
                    state.last_page = cursor.page;
                }
                let pressed = PRESSED.swap(0, SeqCst);
                for (i, code) in MENU_KEYS.iter().enumerate() {
                    if pressed & (1 << i) != 0 && key(state, *code as i32) {
                        dirty = true;
                        let _ = std::fs::write(&cfg_path, state.config.save());
                        cfg_time = modified(&cfg_path);
                    }
                }
                if checked.is_none_or(|t| t.elapsed() >= Duration::from_millis(400)) {
                    checked = Some(Instant::now());
                    // Klient ustawia panel z YAML-a, gdy gra już działa - wczytujemy zmiany.
                    if modified(&cfg_path) != cfg_time {
                        cfg_time = modified(&cfg_path);
                        if let Ok(text) = std::fs::read_to_string(&cfg_path) {
                            state.config = Config::load(&text);
                            dirty = true;
                        }
                    }
                    // Klient przepisuje plik co sekundę; stary plik = klient nie działa.
                    let fresh = std::fs::metadata(&hud_path)
                        .and_then(|m| m.modified())
                        .is_ok_and(|t| SystemTime::now().duration_since(t).map_or(true, |age| age < Duration::from_secs(6)));
                    let mut text = std::fs::read_to_string(&hud_path).unwrap_or_default();
                    // liczby z trwającej walki dopisuje sama gra
                    text.push_str(&crate::deliver::file("sp_ap_fight.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default());
                    let mut hud = parse(&text);
                    hud.connected &= fresh;
                    dirty |= hud != state.hud;
                    state.hud = hud;

                    let text = std::fs::read_to_string(&msg_path).unwrap_or_default();
                    if text.len() < read {
                        read = 0;
                    }
                    // Plik podmieniony na inny może nie mieć w tym miejscu granicy znaku - zaczynamy od końca.
                    if text.get(read..).is_none() {
                        read = text.len();
                    }
                    let new = &text[read..];
                    let complete = new.rfind('\n').map_or(0, |i| i + 1);
                    for line in new[..complete].lines() {
                        crate::log(&format!("komunikat: {line}"));
                        if state.config.on("sound") && (line.starts_with("Dostałeś") || line.starts_with('!')) {
                            MessageBeep(if line.starts_with('!') { 0x30 } else { 0x40 });
                        }
                        state.toasts.push((Instant::now(), line.to_string()));
                    }
                    read += complete;
                    if state.menu.is_some() {
                        for (time, _) in &mut state.toasts {
                            *time = Instant::now();
                        }
                    }
                    let before = state.toasts.len();
                    let long = if state.config.on("big_toasts") { 2 } else { 1 };
                    state.toasts.retain(|(t, s)| t.elapsed() < Duration::from_secs(long * if s.starts_with('!') { 20 } else { 7 }));
                    let extra = state.toasts.len().saturating_sub(4);
                    state.toasts.drain(..extra);
                    dirty |= complete > 0 || state.toasts.len() != before;
                }
            }

            let menu_open = STATE.lock().ok().and_then(|g| g.as_ref().map(|s| s.menu.is_some())).unwrap_or(false);
            if (active && menu_open) != (hook != 0) {
                if hook == 0 {
                    hook = SetWindowsHookExW(13, keyboard, GetModuleHandleW(null()) as isize, 0);
                } else {
                    UnhookWindowsHookEx(hook);
                    hook = 0;
                    HELD.store(0, SeqCst);
                }
            }

            if !active {
                ShowWindow(hwnd, 0);
                dirty = true; // po powrocie do gry rysujemy od nowa
                placed = (0, 0, 0, 0);
                continue;
            }
            dirty |= REDRAW.swap(false, SeqCst);
            if was_fighting != crate::deliver::fighting() {
                was_fighting = !was_fighting;
                dirty = true;
            }
            let menu_now = STATE.lock().ok().and_then(|g| g.as_ref().map(|s| s.menu.is_some())).unwrap_or(false);
            if menu_now != was_open {
                was_open = menu_now;
                opened = menu_now.then(Instant::now);
                dirty = true;
            }
            if dirty {
                let Some(new) = with_view(|v| {
                    let w = width_for(v.config, v.menu.is_some());
                    // menu jest zawsze w pełni kryjące
                    (w, panel(0, v, w, false), v.config.corner, if v.menu.is_some() { 2 } else { v.config.opacity })
                }) else { continue };
                shape = new;
            }
            let (width, height, corner, opacity) = shape;
            if height <= 0 {
                ShowWindow(hwnd, 0);
                placed = (0, 0, 0, 0);
                continue;
            }
            // Otwarte menu łapie myszkę; zamknięte przepuszcza kliknięcia do gry.
            // klikalne jest tylko to, co narysowane (przezroczyste punkty przepuszczają mysz do gry)
            let want_clicks = STATE.lock().ok().and_then(|g| g.as_ref().map(|s| s.menu.is_some() || s.config.visible)).unwrap_or(false);
            if want_clicks != clickable {
                clickable = want_clicks;
                SetWindowLongW(hwnd, -20, if clickable { 0x0808_0088 } else { 0x0808_00A8 });
            }
            let mut origin = [0, 0];
            let mut client: Rect = std::mem::zeroed();
            ClientToScreen(front, &mut origin);
            GetClientRect(front, &mut client);
            let mut x = origin[0] + if corner % 2 == 0 { 16 } else { client.right - width - 16 };
            let mut y = origin[1] + if corner < 2 { 16 } else { client.bottom - height - 16 };
            if let Ok(mut guard) = STATE.lock() {
                if let Some(state) = guard.as_mut() {
                    state.game = (origin[0], origin[1], client.right, client.bottom);
                    if state.menu.is_some() {
                        (x, y) = state.menu_position();
                    }
                }
            }
            // menu rozjaśnia się przez chwilę po otwarciu
            let mut alpha = f32::from([220u8, 242, 255][opacity as usize % 3]);
            if let Some(start) = opened {
                let part = start.elapsed().as_secs_f32() / 0.14;
                if part < 1.0 {
                    alpha *= 0.25 + 0.75 * part;
                    dirty = true;
                } else {
                    opened = None;
                    dirty = true;
                }
            }
            if dirty {
                present(hwnd, x, y, width, height, alpha as u8);
                SetWindowPos(hwnd, -1, x, y, width, height, 0x0050); // pokaż bez aktywacji
                placed = (x, y, width, height);
                dirty = false;
            } else if placed != (x, y, width, height) {
                SetWindowPos(hwnd, -1, x, y, width, height, 0x0050);
                placed = (x, y, width, height);
            }
        }
    }
}

pub fn start() {
    std::thread::spawn(run);
}

/// Prawdziwa droga na ekran: okienko warstwowe musi przyjąć obraz. Okienko zostaje ukryte.
#[cfg(test)]
#[test]
fn window_accepts_the_picture() {
    *STATE.lock().unwrap() = Some(State { menu: Some(Cursor::default()), ..State::default() });
    let (class, title) = (wide("STATIC"), wide(""));
    unsafe {
        let hwnd = CreateWindowExW(0x0808_00A8, class.as_ptr(), title.as_ptr(), 0x8000_0000, 0, 0, 10, 10, 0, 0, 0, null());
        assert!(hwnd != 0);
        let (width, height) = ui::SIZE;
        let start = Instant::now();
        for _ in 0..20 {
            assert!(present(hwnd, 0, 0, width, height, 255));
        }
        let each = start.elapsed() / 20;
        println!("rysowanie menu: {each:?}");
        assert!(each < Duration::from_millis(60), "{each:?}");
    }
}
