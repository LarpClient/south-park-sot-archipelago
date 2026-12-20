//! Wygląd "Retro RPG": granatowe okno z podwójną ramką, czcionka maszynowa, bloki życia, kursor.

use super::draw::{Canvas, View};
use super::i18n::tr;
use super::theme::rgb;

const NAVY: u32 = rgb(16, 18, 92);
const WHITE: u32 = rgb(240, 240, 240);
const YELLOW: u32 = rgb(255, 232, 80);
const GREEN: u32 = rgb(96, 255, 120);
const RED: u32 = rgb(255, 96, 96);
const CYAN: u32 = rgb(120, 230, 255);
const GREY: u32 = rgb(140, 146, 196);
const BLACK: u32 = rgb(0, 0, 0);

/// Okno ze starego RPG: biała ramka, czarna przerwa, cienka biała linia, wcięte rogi.
unsafe fn window(c: &Canvas, top: i32, bottom: i32, edge: u32) {
    let right = c.width - 2;
    for (inset, color) in [(0, edge), (4, BLACK), (7, edge), (9, NAVY)] {
        let (l, t, r, b, n) = (2 + inset, top + inset, right - inset, bottom - inset, 6);
        c.shape(&[[l + n, t], [r - n, t], [r - n, t + n], [r, t + n], [r, b - n], [r - n, b - n], [r - n, b],
                  [l + n, b], [l + n, b - n], [l, b - n], [l, t + n], [l + n, t + n]], color);
    }
}

unsafe fn heading(c: &mut Canvas, title: &str) {
    c.y += c.s(8);
    c.text(&format!("═══ {} ═══", tr(title)), 2, YELLOW, c.s(14), c.width - c.s(14), c.s(22), 1);
    c.y += c.s(24);
}

unsafe fn row(c: &mut Canvas, cursor: &str, left: &str, color: u32, right: &str, right_color: u32) {
    let (pad, h) = (c.s(18), c.s(22));
    let split = if right.is_empty() { c.width - pad } else { c.width - pad - c.s(130) };
    c.text(cursor, 1, YELLOW, pad, pad + c.s(14), h, 0);
    c.text(left, 1, color, pad + c.s(15), split, h, 0);
    if !right.is_empty() {
        c.text(right, 1, right_color, split, c.width - pad, h, 2);
    }
    c.y += h;
}

/// Zawartość głównego okna; wywoływana raz do pomiaru i raz do rysowania.
unsafe fn content(c: &mut Canvas, view: &View) {
    let (hud, cfg) = (view.hud, view.config);
    let pad = c.s(18);
    c.y = c.s(14);
    c.text("◆ ARCHIPELAGO ◆", 0, WHITE, pad, c.width - pad, c.s(28), 1);
    c.y += c.s(28);
    let (status, color) = if hud.connected { ("ONLINE", GREEN) } else { ("OFFLINE - BRAK KLIENTA", RED) };
    c.text(status, 2, color, pad, c.width - pad, c.s(18), 1);
    c.y += c.s(18);

    if cfg.progress {
        heading(c, "SKRZYNKI");
        let (done, total) = hud.checks;
        let blocks = 20;
        let full = if total == 0 { 0 } else { (done.min(total) * blocks).div_ceil(total) as i32 };
        let step = (c.width - 2 * pad) / blocks as i32;
        for i in 0..blocks as i32 {
            c.fill(pad + i * step, c.y, pad + i * step + step - 3, c.y + c.s(16), if i < full { GREEN } else { rgb(50, 54, 130) });
        }
        c.y += c.s(20);
        c.text(&format!("{done:03}/{total:03}"), 1, WHITE, pad, c.width - pad, c.s(20), 1);
        c.y += c.s(20);
    }
    if cfg.area {
        if let Some((place, left, total)) = &hud.area {
            heading(c, "LOKACJA");
            row(c, "►", &place.to_uppercase(), WHITE, &if *left == 0 { "CZYSTO".to_string() } else { format!("{left}/{total}") }, if *left == 0 { GREEN } else { YELLOW });
        }
    }
    if let Some(time) = view.timer {
        row(c, "", "CZAS", WHITE, time, CYAN);
    }
    if cfg.on("chest_list") && !hud.chests.is_empty() {
        heading(c, "SKRZYNKI");
        for (name, done) in &hud.chests {
            row(c, "", name, if *done { GREY } else { WHITE }, if *done { "[X]" } else { "[ ]" }, if *done { GREEN } else { YELLOW });
        }
    }
    if cfg.abilities && !hud.abilities.is_empty() {
        heading(c, "ZAKLĘCIA");
        for (name, have) in &hud.abilities {
            row(c, "", name, if *have { WHITE } else { GREY }, if *have { "[X]" } else { "[ ]" }, if *have { GREEN } else { RED });
        }
    }
    for (on, title, list, color) in [(cfg.received, "ŁUPY", &hud.received, WHITE), (cfg.sent, "WYSŁANE", &hud.sent, CYAN)] {
        if on && !list.is_empty() {
            heading(c, title);
            for (i, item) in list.iter().take(cfg.count as usize).enumerate() {
                row(c, if i == 0 { "►" } else { "·" }, item, if i == 0 { color } else { GREY }, "", GREY);
            }
        }
    }
}

pub unsafe fn panel(c: &mut Canvas, view: &View) {
    let cfg = view.config;
    if cfg.visible {
        let draw = c.draw;
        c.draw = false;
        content(c, view);
        let bottom = c.y + c.s(16);
        c.draw = draw;
        window(c, 2, bottom, WHITE);
        content(c, view);
        c.y = bottom;
    }
    if cfg.toasts {
        for text in view.toasts {
            let warning = text.starts_with('!');
            let text = text.trim_start_matches('!');
            let (pad, width) = (c.s(20), c.width);
            let h = c.measure(text, 1, width - 2 * pad) + c.s(34);
            c.y += c.s(6);
            window(c, c.y, c.y + h, if warning { RED } else { WHITE });
            c.wrap(text, 1, if warning { YELLOW } else { WHITE }, pad, width - pad, c.y + c.s(14), c.y + h);
            let tip = c.y + h - c.s(18);
            c.shape(&[[width - c.s(36), tip], [width - c.s(22), tip], [width - c.s(29), tip + c.s(8)]], if warning { RED } else { WHITE });
            c.y += h;
        }
    }
}
