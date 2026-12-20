//! Wygląd "Komiks": osobne kadry z grubym obrysem, żółte etykiety, czcionki Impact i Comic Sans, dymki.

use super::draw::{Canvas, View};
use super::i18n::tr;
use super::theme::rgb;

const BLACK: u32 = rgb(16, 16, 16);
const WHITE: u32 = rgb(255, 255, 255);
const YELLOW: u32 = rgb(255, 222, 0);
const RED: u32 = rgb(232, 44, 44);
const GREEN: u32 = rgb(30, 170, 70);
const BLUE: u32 = rgb(30, 110, 230);
const GREY: u32 = rgb(110, 110, 110);
const SKY: u32 = rgb(120, 205, 255);

/// Kadr: czarny cień, czarna ramka, wypełnienie.
unsafe fn frame(c: &Canvas, left: i32, top: i32, right: i32, bottom: i32, fill: u32) {
    c.fill(left + 6, top + 6, right + 6, bottom + 6, BLACK);
    c.fill(left, top, right, bottom, BLACK);
    c.fill(left + 3, top + 3, right - 3, bottom - 3, fill);
}

/// Kadr z etykietą na górnej krawędzi; `body` to wysokość zawartości. Ustawia `y` na początek zawartości.
unsafe fn card(c: &mut Canvas, title: &str, body: i32, fill: u32) -> i32 {
    let title = &tr(title);
    let top = c.y + c.s(14);
    let bottom = top + c.s(20) + body;
    frame(c, 4, top, c.width - 10, bottom, fill);
    let end = (c.s(34) + c.s(11) * title.chars().count() as i32).min(c.width - 20);
    c.shape(&[[c.s(12), c.y + c.s(2)], [end + c.s(6), c.y], [end, c.y + c.s(28)], [c.s(8), c.y + c.s(30)]], BLACK);
    c.shape(&[[c.s(15), c.y + c.s(5)], [end + c.s(1), c.y + c.s(3)], [end - c.s(3), c.y + c.s(25)], [c.s(12), c.y + c.s(27)]], YELLOW);
    c.y += c.s(3);
    c.text(title, 2, BLACK, c.s(18), end, c.s(23), 0);
    c.y = top + c.s(17);
    bottom
}

pub unsafe fn panel(c: &mut Canvas, view: &View) {
    let (hud, cfg, w) = (view.hud, view.config, c.width);
    let (pad, line) = (c.s(16), c.s(24));
    let inner = w - c.s(20);
    let body = cfg.visible;

    if body {
        // Tytuł: wybuch za wielkim napisem.
        let h = c.s(52);
        let mid = w / 2;
        let mut burst = Vec::new();
        for i in 0..24 {
            let x = 4 + (w - 12) * if i < 12 { i } else { 23 - i } / 11;
            let y = match (i < 12, i % 2 == 0) { (true, true) => 2, (true, false) => c.s(14), (false, false) => h, (false, true) => h - c.s(12) };
            burst.push([x, y]);
        }
        c.shape(&burst.iter().map(|p| [p[0] + 5, p[1] + 5]).collect::<Vec<_>>(), BLACK);
        c.shape(&burst, RED);
        c.y = c.s(6);
        for (dx, dy) in [(-2, -2), (2, -2), (-2, 2), (2, 2), (4, 4)] {
            c.y += dy;
            c.text("ARCHIPELAGO!", 0, BLACK, dx, w + dx, c.s(40), 1);
            c.y -= dy;
        }
        c.text("ARCHIPELAGO!", 0, YELLOW, 0, w, c.s(40), 1);
        c.y = h + c.s(6);
        let (status, color) = if hud.connected { ("POŁĄCZONO!", GREEN) } else { ("BRAK KLIENTA!", RED) };
        frame(c, mid - c.s(70), c.y, mid + c.s(70), c.y + c.s(28), color);
        c.y += c.s(3);
        c.text(status, 2, WHITE, mid - c.s(70), mid + c.s(70), c.s(22), 1);
        c.y += c.s(31);
    }

    if cfg.visible {
        if cfg.progress {
            let (done, total) = hud.checks;
            let bottom = card(c, "SKRZYNKI", c.s(62), SKY);
            for (dx, dy) in [(3, 3), (0, 0)] {
                c.y += dy;
                c.text(&format!("{done} / {total}"), 0, if dx == 0 { WHITE } else { BLACK }, dx, inner + dx, c.s(38), 1);
                c.y -= dy;
            }
            c.y += c.s(42);
            c.fill(pad, c.y, inner - c.s(8), c.y + c.s(16), BLACK);
            c.fill(pad + 3, c.y + 3, inner - c.s(8) - 3, c.y + c.s(16) - 3, WHITE);
            if total > 0 && done > 0 {
                let filled = (inner - c.s(8) - pad - 6) * done.min(total) as i32 / total as i32;
                c.fill(pad + 3, c.y + 3, pad + 3 + filled.max(4), c.y + c.s(16) - 3, RED);
            }
            c.y = bottom + c.s(4);
        }
        if cfg.area {
            if let Some((place, left, total)) = &hud.area {
                let bottom = card(c, "TUTAJ", line * 2, if *left == 0 { GREEN } else { YELLOW });
                c.text(place, 1, BLACK, pad, inner, line, 1);
                c.y += line;
                let text = if *left == 0 { "WSZYSTKO ZEBRANE!".to_string() } else { format!("ZOSTAŁO {left} Z {total}!") };
                c.text(&text, 2, BLACK, pad, inner, line, 1);
                c.y = bottom + c.s(4);
            }
        }
        if let Some(time) = view.timer {
            let bottom = card(c, "CZAS", line, WHITE);
            c.text(time, 1, BLACK, pad, inner, line, 1);
            c.y = bottom + c.s(4);
        }
        if cfg.on("chest_list") && !hud.chests.is_empty() {
            let bottom = card(c, "SKRZYNKI TUTAJ", line * hud.chests.len() as i32, WHITE);
            for (name, done) in &hud.chests {
                c.text(name, 1, if *done { GREY } else { BLACK }, pad, inner - c.s(80), line, 0);
                c.text(if *done { "OK" } else { "CZEKA" }, 2, if *done { GREEN } else { RED }, inner - c.s(80), inner - c.s(8), line, 2);
                c.y += line;
            }
            c.y = bottom + c.s(4);
        }
        if cfg.abilities && !hud.abilities.is_empty() {
            let each = c.s(30);
            let bottom = card(c, "MOCE", each * hud.abilities.len() as i32, WHITE);
            for (name, have) in &hud.abilities {
                frame(c, pad, c.y, inner - c.s(14), c.y + each - c.s(9), if *have { GREEN } else { rgb(205, 205, 205) });
                c.text(name, 1, if *have { WHITE } else { GREY }, pad + c.s(8), inner - c.s(20), each - c.s(9), 1);
                c.y += each;
            }
            c.y = bottom + c.s(4);
        }
        for (on, title, list, color) in [(cfg.received, "DOSTAŁEŚ", &hud.received, RED), (cfg.sent, "WYSŁAŁEŚ", &hud.sent, BLUE)] {
            let shown = list.len().min(cfg.count as usize);
            if on && shown > 0 {
                let bottom = card(c, title, line * shown as i32, WHITE);
                for (i, item) in list.iter().take(shown).enumerate() {
                    c.text(if i == 0 { "★" } else { "•" }, 2, color, pad, pad + c.s(16), line, 0);
                    c.text(item, 1, if i == 0 { BLACK } else { GREY }, pad + c.s(18), inner - c.s(6), line, 0);
                    c.y += line;
                }
                c.y = bottom + c.s(4);
            }
        }
    }

    if cfg.toasts {
        for text in view.toasts {
            let warning = text.starts_with('!');
            let text = text.trim_start_matches('!');
            let h = (c.measure(text, 1, inner - pad - c.s(6)) + c.s(18)).max(c.s(40));
            c.y += c.s(8);
            let fill = if warning { YELLOW } else { WHITE };
            frame(c, 4, c.y, w - 10, c.y + h, fill);
            // ogonek dymka
            c.shape(&[[c.s(34), c.y + h - 3], [c.s(58), c.y + h - 3], [c.s(30), c.y + h + c.s(18)]], BLACK);
            c.shape(&[[c.s(38), c.y + h - 4], [c.s(53), c.y + h - 4], [c.s(34), c.y + h + c.s(10)]], fill);
            c.wrap(text, 1, if warning { RED } else { BLACK }, pad, inner - c.s(6), c.y + c.s(8), c.y + h);
            c.y += h + c.s(18);
        }
    }
}
