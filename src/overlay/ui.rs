//! Rysowanie menu: ciemne okno z listą kart po lewej i zaokrąglonymi wierszami w dwóch kolumnach.

use super::draw::Canvas;
use super::i18n::tr;
use super::pages::{Control, Item, Menu, PAGES};
use super::theme::rgb;

const BG: u32 = rgb(22, 21, 26);
const SIDE: u32 = rgb(29, 28, 34);
const ROW: u32 = rgb(36, 35, 42);
const HOVER: u32 = rgb(47, 46, 55);
const EDGE: u32 = rgb(58, 56, 68);
const TRACK: u32 = rgb(70, 68, 82);
const WHITE: u32 = rgb(234, 233, 240);
const GREY: u32 = rgb(138, 135, 154);
const ACCENT: u32 = rgb(255, 196, 64);
const GREEN: u32 = rgb(108, 214, 128);
const RED: u32 = rgb(240, 100, 96);

/// Rozmiar okna przy skali 100.
pub const SIZE: (i32, i32) = (760, 480);

/// Co robi kliknięcie w dany prostokąt.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Drag,
    Close,
    Tab(usize),
    Item(usize),
    Gear(u8),
    /// (wiersz, początek toru, koniec toru, najwyższa pozycja)
    Slider(usize, i32, i32, u32),
    ClosePopup,
}

#[derive(Clone, Copy)]
pub struct Hit {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub action: Action,
}

/// Prostokąty z ostatniego rysowania; późniejsze leżą wyżej.
pub static HITS: std::sync::Mutex<Vec<Hit>> = std::sync::Mutex::new(Vec::new());

pub fn hit(x: i32, y: i32) -> Option<Action> {
    let hits = HITS.lock().ok()?;
    hits.iter().rev().find(|h| x >= h.left && x < h.right && y >= h.top && y < h.bottom).map(|h| h.action)
}

/// Ikonki kart, rysowane z prostych kształtów.
unsafe fn icon(c: &Canvas, page: usize, x: i32, y: i32, color: u32, behind: u32) {
    let s = |v: i32| c.s(v);
    match page {
        0 => for (dx, dy) in [(0, 0), (8, 0), (0, 8), (8, 8)] {
            c.round(x + s(dx), y + s(dy), x + s(dx + 6), y + s(dy + 6), s(3), color);
        },
        1 => for (row, knob) in [(1, 8), (6, 2), (11, 6)] {
            c.round(x, y + s(row), x + s(14), y + s(row + 2), s(2), color);
            c.circle(x + s(knob), y + s(row - 2), s(6), color);
        },
        2 => {
            c.circle(x, y, s(14), color);
            c.circle(x + s(3), y + s(3), s(8), behind);
            c.circle(x + s(5), y + s(5), s(4), color);
        }
        3 => {
            c.circle(x, y, s(14), color);
            c.fill(x + s(6), y + s(3), x + s(8), y + s(8), behind);
            c.fill(x + s(6), y + s(6), x + s(11), y + s(8), behind);
        }
        4 => {
            c.circle(x + s(2), y - s(1), s(11), color);
            c.round(x + s(5), y + s(9), x + s(10), y + s(14), s(2), color);
        }
        7 => for (dx, h) in [(0, 6), (5, 10), (10, 14)] {
            c.round(x + s(dx), y + s(14 - h), x + s(dx + 4), y + s(14), s(2), color);
        },
        8 => {
            c.circle(x, y, s(14), color);
            c.fill(x + s(6), y + s(2), x + s(8), y + s(12), behind);
            c.fill(x + s(4), y + s(4), x + s(10), y + s(6), behind);
            c.fill(x + s(4), y + s(8), x + s(10), y + s(10), behind);
        }
        9 => {
            c.round(x + s(1), y, x + s(13), y + s(14), s(3), color);
            for row in [3, 6, 9] {
                c.fill(x + s(4), y + s(row), x + s(10), y + s(row + 1), behind);
            }
        }
        10 => c.shape(&[[x + s(8), y - s(1)], [x + s(2), y + s(8)], [x + s(7), y + s(8)], [x + s(5), y + s(15)], [x + s(12), y + s(5)], [x + s(7), y + s(5)]], color),
        11 => {
            c.shape(&[[x + s(7), y - s(1)], [x + s(14), y + s(7)], [x + s(10), y + s(7)], [x + s(10), y + s(14)], [x + s(4), y + s(14)], [x + s(4), y + s(7)], [x, y + s(7)]], color);
        }
        6 => {
            c.circle(x, y + s(2), s(9), color);
            c.circle(x + s(3), y + s(5), s(3), behind);
            c.fill(x + s(8), y + s(5), x + s(15), y + s(8), color);
            c.fill(x + s(12), y + s(8), x + s(15), y + s(11), color);
        }
        _ => {
            c.circle(x + s(1), y, s(6), color);
            c.circle(x + s(8), y + s(1), s(5), color);
            c.round(x - s(1), y + s(7), x + s(9), y + s(14), s(6), color);
            c.round(x + s(8), y + s(8), x + s(15), y + s(14), s(5), color);
        }
    }
}

struct Ui<'a> {
    c: &'a mut Canvas,
    hits: Vec<Hit>,
}

impl Ui<'_> {
    fn s(&self, v: i32) -> i32 { self.c.s(v) }

    fn hit(&mut self, left: i32, top: i32, right: i32, bottom: i32, action: Action) {
        self.hits.push(Hit { left, top, right, bottom, action });
    }

    unsafe fn text(&mut self, text: &str, font: usize, color: u32, left: i32, top: i32, right: i32, height: i32, align: u32) {
        self.c.y = top;
        self.c.text(text, font, color, left, right, height, align);
    }

    unsafe fn switch(&mut self, right: i32, middle: i32, on: bool) {
        let (w, h) = (self.s(32), self.s(18));
        let (left, top) = (right - w, middle - h / 2);
        self.c.round(left, top, right, top + h, h, if on { ACCENT } else { TRACK });
        let knob = h - self.s(6);
        let x = if on { right - knob - self.s(3) } else { left + self.s(3) };
        self.c.circle(x, top + self.s(3), knob, if on { BG } else { WHITE });
    }

    unsafe fn gear(&mut self, x: i32, middle: i32) {
        let r = self.s(6);
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            self.c.fill(x + dx * r - self.s(2), middle + dy * r - self.s(2), x + dx * r + self.s(2), middle + dy * r + self.s(2), GREY);
        }
        for (dx, dy) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
            self.c.circle(x + dx * r * 7 / 10 - self.s(2), middle + dy * r * 7 / 10 - self.s(2), self.s(4), GREY);
        }
        self.c.circle(x - r + self.s(1), middle - r + self.s(1), 2 * r - self.s(2), GREY);
        self.c.circle(x - self.s(2), middle - self.s(2), self.s(4), ROW);
    }

    unsafe fn row(&mut self, item: &Item, index: usize, left: i32, right: i32, top: i32, hot: bool, focused: bool) {
        let h = self.s(36);
        if focused {
            self.c.round(left - 1, top - 1, right + 1, top + h + 1, self.s(12), EDGE);
        }
        self.c.round(left, top, right, top + h, self.s(11), if hot { HOVER } else { ROW });
        self.hit(left, top, right, top + h, Action::Item(index));
        let (pad, middle) = (self.s(12), top + h / 2);
        let mut end = right - pad;
        match &item.control {
            Control::Toggle(on) => {
                self.switch(end, middle, *on);
                end -= self.s(42);
            }
            Control::Slider(position, max, label) => {
                let value = end - self.s(66);
                self.c.round(value, top + self.s(7), end, top + h - self.s(7), self.s(8), EDGE);
                self.text(label, 2, WHITE, value, top, end, h, 1);
                let (from, to) = (value - self.s(74), value - self.s(10));
                let x = from + (to - from) * *position as i32 / (*max).max(1) as i32;
                let line = self.s(4);
                self.c.round(from, middle - line / 2, to, middle + line / 2, line, TRACK);
                self.c.round(from, middle - line / 2, x.max(from + line), middle + line / 2, line, ACCENT);
                self.c.circle(x - self.s(6), middle - self.s(6), self.s(12), WHITE);
                self.hit(from - self.s(8), top, to + self.s(8), top + h, Action::Slider(index, from, to, *max));
                end = from - self.s(12);
            }
            Control::Choice(value) => {
                let from = end - self.s(108);
                self.c.round(from, top + self.s(6), end, top + h - self.s(6), self.s(8), EDGE);
                self.text(value, 2, WHITE, from + self.s(8), top, end - self.s(18), h, 1);
                // strzałka w dół
                let (x, y) = (end - self.s(12), middle - self.s(2));
                self.c.shape(&[[x - self.s(4), y], [x + self.s(4), y], [x, y + self.s(5)]], GREY);
                end = from - self.s(8);
            }
            Control::Button(label) => {
                let from = end - self.s(92);
                self.c.round(from, top + self.s(6), end, top + h - self.s(6), self.s(8), EDGE);
                self.text(label, 2, ACCENT, from, top, end, h, 1);
                end = from - self.s(8);
            }
            Control::Bar(done, total) => {
                let value = end - self.s(50);
                self.text(&format!("{done}/{total}"), 2, if done == total { GREEN } else { WHITE }, value, top, end, h, 2);
                let from = value - self.s(70);
                let line = self.s(4);
                self.c.round(from, middle - line / 2, value - self.s(8), middle + line / 2, line, TRACK);
                if *total > 0 && *done > 0 {
                    let x = from + (value - self.s(8) - from) * (*done).min(*total) as i32 / *total as i32;
                    self.c.round(from, middle - line / 2, x.max(from + line), middle + line / 2, line, ACCENT);
                }
                end = from - self.s(8);
            }
            Control::Value(value) => {
                let from = end - self.s(if value.len() > 12 { 190 } else { 96 });
                self.text(value, 2, ACCENT, from, top, end, h, 2);
                end = from - self.s(8);
            }
            Control::Text => {}
        }
        if let Some(group) = item.gear {
            let x = end - self.s(8);
            self.gear(x, middle);
            self.hit(x - self.s(13), top, x + self.s(13), top + h, Action::Gear(group));
            end = x - self.s(14);
        }
        self.text(&item.label, 1, if focused || hot { WHITE } else if item.control == Control::Text { GREY } else { WHITE }, left + pad, top, end, h, 0);
    }
}

pub unsafe fn draw(c: &mut Canvas, menu: &Menu) {
    let (width, height) = (c.s(SIZE.0), c.s(SIZE.1));
    let draw = c.draw;
    let mut ui = Ui { c, hits: Vec::new() };
    let (side, radius) = (ui.s(172), ui.s(18));
    ui.c.round(0, 0, width, height, radius, EDGE);
    ui.c.round(1, 1, width - 1, height - 1, radius, BG);
    ui.c.round(1, 1, side, height - 1, radius, SIDE);
    ui.c.fill(side - radius, 1, side, height - 1, SIDE);
    // nagłówek: za niego przeciąga się okno
    ui.hit(0, 0, width, ui.s(48), Action::Drag);

    // znak: trzy połączone wyspy
    for (x, y, size) in [(16, 19, 11), (27, 13, 8), (26, 28, 7)] {
        ui.c.circle(ui.s(x), ui.s(y), ui.s(size), ACCENT);
    }
    ui.text("ARCHIPELAGO", 1, WHITE, ui.s(44), ui.s(10), side - ui.s(4), ui.s(30), 0);
    ui.text("South Park", 2, GREY, ui.s(44), ui.s(32), side - ui.s(4), ui.s(18), 0);
    for (i, name) in PAGES.iter().enumerate() {
        let (top, h) = (ui.s(54 + 28 * i as i32), ui.s(26));
        let on = i == menu.page;
        if on {
            ui.c.round(ui.s(10), top, side - ui.s(10), top + h, ui.s(12), HOVER);
            ui.c.round(ui.s(10), top + ui.s(8), ui.s(14), top + h - ui.s(8), ui.s(4), ACCENT);
        }
        icon(ui.c, i, ui.s(24), top + h / 2 - ui.s(7), if on { ACCENT } else { GREY }, if on { HOVER } else { SIDE });
        ui.text(name, 1, if on { WHITE } else { GREY }, ui.s(48), top, side - ui.s(12), h, 0);
        ui.hit(ui.s(10), top, side - ui.s(10), top + h, Action::Tab(i));
    }
    // postęp całej gry i stan połączenia
    let (done, total) = menu.checks;
    let (left, right) = (ui.s(18), side - ui.s(18));
    ui.text("Skrzynki", 2, GREY, left, height - ui.s(84), right, ui.s(20), 0);
    ui.text(&format!("{done}/{total}"), 2, WHITE, left, height - ui.s(84), right, ui.s(20), 2);
    ui.c.round(left, height - ui.s(60), right, height - ui.s(54), ui.s(6), TRACK);
    if total > 0 && done > 0 {
        let x = left + (right - left) * done.min(total) as i32 / total as i32;
        ui.c.round(left, height - ui.s(60), x.max(left + ui.s(6)), height - ui.s(54), ui.s(6), ACCENT);
    }
    let (status, color) = if menu.connected { ("połączono", GREEN) } else { ("brak klienta", RED) };
    ui.c.circle(left, height - ui.s(33), ui.s(8), color);
    ui.text(status, 2, GREY, left + ui.s(14), height - ui.s(40), side, ui.s(22), 0);
    ui.text(PAGES[menu.page], 0, WHITE, side + ui.s(18), ui.s(10), width - ui.s(60), ui.s(32), 0);

    // krzyżyk
    let close = width - ui.s(36);
    ui.text("✕", 1, GREY, close, ui.s(10), close + ui.s(26), ui.s(26), 1);
    ui.hit(close, ui.s(10), close + ui.s(26), ui.s(36), Action::Close);

    let column = (width - side - ui.s(42)) / 2;
    let mut tops = [ui.s(58), ui.s(58)];
    let mut index = 0;
    for section in &menu.sections {
        let left = side + ui.s(14) + (column + ui.s(14)) * section.column as i32;
        let top = &mut tops[section.column];
        ui.text(section.title, 2, GREY, left + ui.s(4), *top - ui.s(2), left + column, ui.s(20), 0);
        *top += ui.s(22);
        for item in &section.items {
            let open = menu.popup.is_none();
            let right = if section.wide { width - ui.s(14) } else { left + column };
            ui.row(item, index, left, right, *top, open && menu.hover == Some(index), open && menu.focus == index);
            *top += ui.s(42);
            index += 1;
        }
    }
    // opis tego, na co patrzysz, a pod nim obsługa
    let help = if !menu.note.is_empty() { menu.note.as_str() } else if super::i18n::english() { menu.help.1 } else { menu.help.0 };
    if !help.is_empty() {
        // długi opis z gry dostaje dwie linie
        let top = height - ui.s(if menu.note.is_empty() { 58 } else { 76 });
        ui.c.round(side + ui.s(14), top, width - ui.s(14), height - ui.s(32), ui.s(10), SIDE);
        if menu.note.is_empty() {
            ui.text(help, 2, WHITE, side + ui.s(24), top, width - ui.s(20), ui.s(26), 0);
        } else {
            ui.c.wrap(help, 2, WHITE, side + ui.s(24), width - ui.s(24), top + ui.s(6), height - ui.s(34));
        }
    }
    ui.text("Klik albo ↑↓ Enter   ←→ karta   Spacja: zębatka   Insert: zamknij", 2, GREY, side + ui.s(14), height - ui.s(26), width - ui.s(14), ui.s(18), 1);

    if let Some((_, title, items)) = &menu.popup {
        // wszystko pod okienkiem tylko je zamyka
        ui.hit(0, 0, width, height, Action::ClosePopup);
        let (w, h) = (ui.s(320), ui.s(46 + 42 * items.len() as i32));
        let (left, top) = (side + (width - side - w) / 2, (height - h) / 2);
        ui.c.round(left - ui.s(2), top - ui.s(2), left + w + ui.s(2), top + h + ui.s(2), ui.s(16), ACCENT);
        ui.c.round(left, top, left + w, top + h, ui.s(14), BG);
        ui.hit(left, top, left + w, top + h, Action::Drag);
        ui.text(&tr(title), 2, ACCENT, left + ui.s(16), top + ui.s(8), left + w - ui.s(16), ui.s(24), 0);
        for (i, item) in items.iter().enumerate() {
            ui.row(item, i, left + ui.s(10), left + w - ui.s(10), top + ui.s(36 + 42 * i as i32), menu.hover == Some(i), menu.focus == i);
        }
    }

    let hits = ui.hits;
    c.y = height;
    if draw {
        if let Ok(mut stored) = HITS.lock() {
            *stored = hits;
        }
    }
}
