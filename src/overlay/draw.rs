//! Rysowanie panelu przez GDI: karta z nagłówkiem, sekcje, pasek postępu, powiadomienia, menu.

use super::i18n::tr;
use super::model::{Config, Hud};
use super::pages::Menu;
use super::theme::{rgb, Theme, PAPER_THEME};

#[repr(C)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }

#[link(name = "user32")]
extern "system" {
    fn FillRect(dc: isize, r: *const Rect, brush: isize) -> i32;
    fn DrawTextW(dc: isize, text: *const u16, len: i32, r: *mut Rect, format: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> isize;
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn DeleteObject(o: isize) -> i32;
    fn Polygon(dc: isize, points: *const [i32; 2], count: i32) -> i32;
    fn GetStockObject(i: i32) -> isize;
    fn RoundRect(dc: isize, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn SetPixelV(dc: isize, x: i32, y: i32, color: u32) -> i32;
    fn SetBkMode(dc: isize, mode: i32) -> i32;
    fn SetTextColor(dc: isize, color: u32) -> u32;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32,
                   charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> isize;
    fn SelectObject(dc: isize, obj: isize) -> isize;
}

/// Kolor wycinany z okienka - tam widać grę.
pub const KEY: u32 = rgb(255, 0, 255);

pub struct View<'a> {
    pub hud: &'a Hud,
    pub config: &'a Config,
    pub toasts: &'a [String],
    /// Some = otwarte menu
    pub menu: Option<&'a Menu>,
    /// czas gry do pokazania (gdy włączony licznik)
    pub timer: Option<&'a str>,
}

pub struct Canvas {
    t: &'static Theme,
    dc: isize,
    scale: i32, // procenty
    pub width: i32,
    pub y: i32,
    pub draw: bool,
    fonts: [isize; 3], // tytuł, tekst, drobny
}

impl Canvas {
    pub fn s(&self, v: i32) -> i32 { v * self.scale / 100 }

    pub unsafe fn fill(&self, left: i32, top: i32, right: i32, bottom: i32, color: u32) {
        if self.draw {
            let brush = CreateSolidBrush(color);
            FillRect(self.dc, &Rect { left, top, right, bottom }, brush);
            DeleteObject(brush);
        }
    }

    /// Wysokość tekstu zawiniętego do podanej szerokości.
    pub unsafe fn measure(&self, text: &str, font: usize, width: i32) -> i32 {
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let mut r = Rect { left: 0, top: 0, right: width, bottom: 0 };
        let dc = CreateCompatibleDC(0);
        SelectObject(dc, self.fonts[font]);
        DrawTextW(dc, wide.as_ptr(), -1, &mut r, 0x0000_0C10);
        DeleteDC(dc);
        r.bottom
    }

    pub unsafe fn wrap(&self, text: &str, font: usize, color: u32, left: i32, right: i32, top: i32, bottom: i32) {
        if self.draw {
            SelectObject(self.dc, self.fonts[font]);
            SetTextColor(self.dc, color);
            let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
            let mut r = Rect { left, top, right, bottom };
            DrawTextW(self.dc, wide.as_ptr(), -1, &mut r, 0x0000_0810);
        }
    }

    /// Kawałek papieru wycięty nożyczkami: wielokąt o lekko krzywych brzegach. `seed` daje stały kształt.
    unsafe fn cut(&self, left: i32, top: i32, right: i32, bottom: i32, color: u32, seed: u32) {
        if !self.draw {
            return;
        }
        let amp = self.t.jitter;
        let cut = self.t.chamfer.min((bottom - top) / 2).min((right - left) / 2);
        if cut > 0 {
            self.shape(&[[left + cut, top], [right, top], [right, bottom - cut], [right - cut, bottom], [left, bottom], [left, top + cut]], color);
            return;
        }
        let mut rnd = seed.wrapping_mul(2_654_435_761) | 1;
        let mut jitter = move || {
            rnd ^= rnd << 13;
            rnd ^= rnd >> 17;
            rnd ^= rnd << 5;
            (rnd % (2 * amp as u32 + 1)) as i32 - amp
        };
        let mut points = Vec::new();
        let step = 34;
        let mut x = left;
        while x < right { points.push([x, top + jitter()]); x += step; }
        let mut y = top;
        while y < bottom { points.push([right + jitter(), y]); y += step; }
        let mut x = right;
        while x > left { points.push([x, bottom + jitter()]); x -= step; }
        let mut y = bottom;
        while y > top { points.push([left + jitter(), y]); y -= step; }
        self.shape(&points, color);
    }

    pub unsafe fn round(&self, left: i32, top: i32, right: i32, bottom: i32, radius: i32, color: u32) {
        if self.draw && right > left {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(self.dc, brush);
            let pen = SelectObject(self.dc, GetStockObject(8));
            RoundRect(self.dc, left, top, right + 1, bottom + 1, radius, radius);
            SelectObject(self.dc, pen);
            SelectObject(self.dc, old);
            DeleteObject(brush);
        }
    }

    pub unsafe fn circle(&self, left: i32, top: i32, size: i32, color: u32) {
        self.round(left, top, left + size, top + size, size, color);
    }

    pub unsafe fn shape(&self, points: &[[i32; 2]], color: u32) {
        if self.draw {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(self.dc, brush);
            let pen = SelectObject(self.dc, GetStockObject(8)); // bez obrysu
            Polygon(self.dc, points.as_ptr(), points.len() as i32);
            SelectObject(self.dc, pen);
            SelectObject(self.dc, old);
            DeleteObject(brush);
        }
    }

    /// Papier z cieniem pod spodem.
    unsafe fn card(&self, left: i32, top: i32, right: i32, bottom: i32, color: u32, seed: u32) {
        let d = self.t.depth;
        self.cut(left + d, top + d + 1, right + d, bottom + d + 1, self.t.shadow, seed);
        self.cut(left, top, right, bottom, color, seed);
    }

    /// Faktura papieru: rzadkie ciemniejsze i jaśniejsze kropki.
    unsafe fn grain(&self, left: i32, top: i32, right: i32, bottom: i32) {
        if !self.t.grain || !self.draw || right - left < 8 || bottom - top < 8 {
            return;
        }
        let mut rnd = 12_345u32;
        for i in 0..((right - left) * (bottom - top) / 90) {
            rnd = rnd.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let x = left + 4 + (rnd >> 8) as i32 % (right - left - 8);
            rnd = rnd.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let y = top + 4 + (rnd >> 8) as i32 % (bottom - top - 8);
            SetPixelV(self.dc, x, y, if i % 3 == 0 { self.t.cream } else { self.t.paper_dark });
        }
    }

    /// Kijek (ten od prawdy): sękaty patyk z dwiema gałązkami.
    unsafe fn stick(&self, left: i32, right: i32, y: i32) {
        let w = right - left;
        let at = |part: i32, dy: i32| [left + w * part / 100, y + self.s(dy)];
        self.shape(&[at(0, 0), at(22, -3), at(47, -1), at(71, -4), at(100, -2), at(100, 1), at(70, 2), at(46, 5), at(21, 2), at(1, 4)], rgb(214, 170, 110));
        self.shape(&[at(28, -2), at(33, -11), at(35, -10), at(32, -1)], rgb(214, 170, 110));
        self.shape(&[at(66, 1), at(73, 10), at(71, 11), at(62, 2)], rgb(214, 170, 110));
    }

    /// Napis z grubym ciemnym obrysem, jak na szyldzie.
    unsafe fn sign(&mut self, text: &str, left: i32, right: i32, height: i32) {
        let top = self.y;
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (-1, 1), (1, -1), (3, 3)] {
            self.y = top + dy;
            self.text(text, 0, self.t.outline, left + dx, right + dx, height, 0);
        }
        self.y = top;
        self.text(text, 0, self.t.title, left, right, height, 0);
    }

    /// format: 0 = do lewej, 1 = na środku, 2 = do prawej; zawsze jedna linia z wielokropkiem
    pub unsafe fn text(&self, s: &str, font: usize, color: u32, left: i32, right: i32, height: i32, format: u32) {
        if self.draw {
            SelectObject(self.dc, self.fonts[font]);
            SetTextColor(self.dc, color);
            let wide: Vec<u16> = tr(s).encode_utf16().chain([0]).collect();
            let mut r = Rect { left, top: self.y, right, bottom: self.y + height };
            DrawTextW(self.dc, wide.as_ptr(), -1, &mut r, format | 0x0000_8824); // jedna linia, w pionie na środku, "…"
        }
    }

    unsafe fn line(&mut self, left: &str, color: u32, right: &str, right_color: u32) {
        let (pad, h) = (self.s(14), self.s(23));
        let split = if right.is_empty() { self.width - pad } else { self.width - pad - self.s(124) };
        self.text(left, 1, color, pad, split, h, 0);
        if !right.is_empty() {
            self.text(right, 1, right_color, split, self.width - pad, h, 2);
        }
        self.y += h;
    }

    /// Nagłówek sekcji: czerwona wstążka z wyciętym końcem.
    unsafe fn section(&mut self, title: &str) {
        let (pad, h) = (self.s(14), self.s(23));
        let title = &tr(title);
        self.y += self.s(8);
        let end = (pad + self.s(26 + 10 * title.chars().count() as i32)).min(self.width - pad);
        let (top, bottom) = (self.y, self.y + h);
        self.shape(&[[pad - 3, top + 3], [end + 3, top + 3], [end - 7, (top + bottom) / 2 + 3], [end + 3, bottom + 3], [pad - 3, bottom + 3]], self.t.shadow);
        self.shape(&[[pad - 6, top], [end, top + 1], [end - 10, (top + bottom) / 2], [end, bottom], [pad - 6, bottom - 1]], self.t.ribbon);
        self.text(title, 2, self.t.ribbon_text, pad, end, h, 0);
        self.y += h + self.s(3);
    }
}

/// Rysuje panel i zwraca jego wysokość. Z `draw = false` tylko mierzy.
pub unsafe fn panel(dc: isize, view: &View, width: i32, draw: bool) -> i32 {
    let (hud, cfg) = (view.hud, view.config);
    super::i18n::set_english(cfg.lang == 1);
    // menu ma stałą wielkość, "Wielkość" dotyczy panelu na ekranie
    let scale = if view.menu.is_some() { 100 } else { [85, 100, 125][cfg.size as usize % 3] };
    let font = |face: &str, height: i32, weight: i32| {
        let face: Vec<u16> = face.encode_utf16().chain([0]).collect();
        // jakość 3 = bez wygładzania do koloru tła, żeby nie było różowych obwódek
        CreateFontW(-(height * scale / 100), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr())
    };
    let t = &PAPER_THEME;
    let style = if view.menu.is_some() { 3 } else { cfg.theme % 4 };
    let fonts = match style {
        1 => [font("Impact", 32, 400), font("Comic Sans MS", 16, 700), font("Impact", 18, 400)],
        3 => [font("Segoe UI", 19, 600), font("Segoe UI", 16, 400), font("Segoe UI", 13, 400)],
        2 => [font("Courier New", 21, 700), font("Courier New", 16, 700), font("Courier New", 15, 700)],
        _ => [font(t.fonts[0], 23, 700), font(t.fonts[1], 17, 600), font(t.fonts[2], 13, 700)],
    };
    let mut c = Canvas { t, dc, scale, width, y: 0, draw, fonts };
    if draw {
        SetBkMode(dc, 1);
    }
    let pad = c.s(18);
    let body = cfg.visible;
    let full = if draw { panel_height_hint(view, width) } else { 0 };
    if draw {
        let brush = CreateSolidBrush(KEY);
        FillRect(dc, &Rect { left: 0, top: 0, right: width, bottom: full }, brush);
        DeleteObject(brush);
    }

    if let Some(menu) = view.menu {
        super::ui::draw(&mut c, menu);
        for f in c.fonts {
            DeleteObject(f);
        }
        return c.y;
    }

    if style != 0 {
        match style {
            1 => super::comic::panel(&mut c, view),
            2 => super::retro::panel(&mut c, view),
            _ => super::minimal::panel(&mut c, view),
        }
        let height = c.y + if c.y > 0 && style != 3 { 10 } else { 0 };
        for f in c.fonts {
            DeleteObject(f);
        }
        return height;
    }

    if body {
        // Pergamin pod całą treścią (jego wysokość mierzymy bez powiadomień), na nim drewniany szyld.
        let paper_bottom = if draw {
            let bare = View { hud, config: cfg, toasts: &[], menu: view.menu, timer: view.timer };
            panel(0, &bare, width, false) - c.s(8)
        } else {
            0
        };
        c.card(6, c.s(30), width - 8, paper_bottom, c.t.paper, 7);
        c.grain(6, c.s(30), width - 8, paper_bottom);
        let h = c.s(46);
        c.card(2, 4, width - 6, h, c.t.header, 3);
        c.cut(10, c.s(13), width - 14, c.s(15), c.t.header_line, 11);
        c.y = c.s(7);
        c.sign("ARCHIPELAGO", pad, width - c.s(96), c.s(32));
        if c.t.stick {
            c.stick(pad, width / 2 + c.s(24), c.s(42));
        }
        let (status, color) = if hud.connected { ("połączono", c.t.green) } else { ("brak klienta", c.t.red) };
        let left = width - c.s(108);
        c.card(left, c.s(12), width - c.s(12), c.s(36), color, 5);
        c.y = c.s(12);
        c.text(status, 2, c.t.cream, left, width - c.s(12), c.s(24), 1);
        c.y = h + c.s(4);
    }

    if cfg.visible {
        if cfg.progress {
            c.section("POSTĘP");
            let (done, total) = hud.checks;
            c.line("Otwarte skrzynki", c.t.ink, &format!("{done} / {total}"), c.t.blue);
            let (top, bar) = (c.y + c.s(3), c.s(12));
            c.cut(pad, top, width - pad, top + bar, c.t.paper_dark, 21);
            if total > 0 && done > 0 {
                let filled = ((width - 2 * pad) * done.min(total) as i32 / total as i32).max(c.s(8));
                c.cut(pad, top, pad + filled, top + bar, c.t.bar, 22);
                c.cut(pad + filled - c.s(5), top - 2, pad + filled + c.s(2), top + bar + 2, c.t.gold, 23);
            }
            c.y = top + bar + c.s(3);
        }
        if let Some(time) = view.timer {
            c.line("Czas gry", c.t.ink, time, c.t.blue);
        }
        if cfg.area {
            if let Some((place, left, total)) = &hud.area {
                c.section("TUTAJ");
                let color = if *left == 0 { c.t.green } else { c.t.blue };
                c.line(place, c.t.ink, &if *left == 0 { "wszystkie!".to_string() } else { format!("zostało {left}/{total}") }, color);
            }
        }
        if cfg.on("chest_list") && !hud.chests.is_empty() {
            c.section("SKRZYNKI TUTAJ");
            for (name, done) in &hud.chests {
                c.line(name, if *done { c.t.faded } else { c.t.ink }, if *done { "otwarta" } else { "czeka" }, if *done { c.t.green } else { c.t.red });
            }
        }
        if cfg.abilities && !hud.abilities.is_empty() {
            c.section("UMIEJĘTNOŚCI");
            for (i, (name, have)) in hud.abilities.iter().enumerate() {
                let (left, top) = (width - c.s(94), c.y + 2);
                c.card(left, top, width - pad - 4, top + c.s(17), if *have { c.t.green } else { c.t.red }, 60 + i as u32);
                c.text(name, 1, if *have { c.t.ink } else { c.t.faded }, pad, left - 6, c.s(23), 0);
                c.text(if *have { "masz" } else { "brak" }, 2, c.t.cream, left, width - pad - 4, c.s(21), 1);
                c.y += c.s(24);
            }
        }
        for (on, title, list, color) in [(cfg.received, "OSTATNIO DOSTAŁEŚ", &hud.received, c.t.ink), (cfg.sent, "OSTATNIO WYSŁAŁEŚ", &hud.sent, c.t.blue)] {
            if on && !list.is_empty() {
                c.section(title);
                for (i, item) in list.iter().take(cfg.count as usize).enumerate() {
                    c.line(&format!("• {item}"), if i == 0 { color } else { c.t.faded }, "", c.t.faded);
                }
            }
        }
    }
    if body {
        c.y += c.s(22);
    }

    // Powiadomienia pod panelem (a gdy panel ukryty, same).
    if cfg.toasts {
        for text in view.toasts {
            let warning = text.starts_with('!');
            let wide: Vec<u16> = text.trim_start_matches('!').encode_utf16().chain([0]).collect();
            // Najpierw mierzymy tekst, żeby długie ostrzeżenie się nie ucinało.
            let mut r = Rect { left: pad + c.s(4), top: 0, right: width - c.s(16), bottom: 0 };
            let dc = measure_dc();
            SelectObject(dc, c.fonts[1]);
            DrawTextW(dc, wide.as_ptr(), -1, &mut r, 0x0000_0C10); // zawijanie, tylko pomiar
            DeleteDC(dc);
            let (h, gap) = ((r.bottom + c.s(16)).max(c.s(40)), c.s(7));
            c.y += gap;
            let paper = if warning { c.t.red } else { c.t.toast };
            c.card(6, c.y, width - 8, c.y + h, paper, 80 + text.len() as u32);
            c.cut(6, c.y, c.s(15), c.y + h, if warning { c.t.gold } else { c.t.blue }, 9);
            if c.draw {
                SelectObject(c.dc, c.fonts[1]);
                SetTextColor(c.dc, if warning { c.t.cream } else { c.t.toast_text });
                (r.left, r.top, r.bottom) = (pad + c.s(4), c.y + c.s(7), c.y + h);
                DrawTextW(c.dc, wide.as_ptr(), -1, &mut r, 0x0000_0810);
            }
            c.y += h;
        }
    }
    let height = c.y + if view.toasts.is_empty() || !cfg.toasts { 0 } else { 8 };
    for f in c.fonts {
        DeleteObject(f);
    }
    height
}

unsafe fn measure_dc() -> isize {
    CreateCompatibleDC(0)
}

unsafe fn panel_height_hint(view: &View, width: i32) -> i32 {
    panel(0, view, width, false)
}

pub fn width_for(config: &Config, menu: bool) -> i32 {
    if menu {
        return super::ui::SIZE.0;
    }
    let widths = if config.theme % 4 == 3 { [270, 310, 390] } else { [320, 376, 470] };
    widths[config.size as usize % 3]
}
