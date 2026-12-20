//! Wygląd "Minimal" (domyślny): ciemna płaska karta, jedna czcionka, żadnych ozdób.

use super::draw::{Canvas, View};
use super::i18n::tr;
use super::theme::rgb;

const BG: u32 = rgb(20, 20, 24);
const EDGE: u32 = rgb(52, 52, 60);
const WHITE: u32 = rgb(236, 236, 240);
const GREY: u32 = rgb(140, 140, 152);
const GOLD: u32 = rgb(255, 196, 64);
const GREEN: u32 = rgb(108, 214, 128);
const RED: u32 = rgb(240, 100, 96);

unsafe fn row(c: &mut Canvas, left: &str, color: u32, right: &str, right_color: u32) {
    let (pad, h) = (c.s(14), c.s(24));
    let split = if right.is_empty() { c.width - pad } else { c.width - pad - c.s(108) };
    c.text(left, 1, color, pad, split, h, 0);
    if !right.is_empty() {
        c.text(right, 1, right_color, split, c.width - pad, h, 2);
    }
    c.y += h;
}

unsafe fn rule(c: &mut Canvas) {
    c.y += c.s(6);
    c.fill(c.s(14), c.y, c.width - c.s(14), c.y + 1, EDGE);
    c.y += c.s(7);
}

unsafe fn content(c: &mut Canvas, view: &View) {
    let (hud, cfg) = (view.hud, view.config);
    let pad = c.s(14);
    c.y = c.s(10);

    let (done, total) = hud.checks;
    let h = c.s(24);
    c.circle(pad, c.y + c.s(8), c.s(8), if hud.connected { GREEN } else { RED });
    let right = view.timer.unwrap_or("");
    if cfg.progress {
        c.text(&format!("{done} / {total}"), 0, WHITE, pad + c.s(15), c.width - pad - c.s(80), h, 0);
    } else {
        c.text(if hud.connected { "połączono" } else { "brak klienta" }, 1, GREY, pad + c.s(15), c.width - pad - c.s(80), h, 0);
    }
    c.text(right, 2, GREY, c.width - pad - c.s(80), c.width - pad, h, 2);
    c.y += h;
    if cfg.progress {
        c.y += c.s(3);
        c.round(pad, c.y, c.width - pad, c.y + c.s(5), c.s(5), EDGE);
        if total > 0 && done > 0 {
            let filled = ((c.width - 2 * pad) * done.min(total) as i32 / total as i32).max(2);
            c.round(pad, c.y, pad + filled.max(c.s(6)), c.y + c.s(5), c.s(5), GOLD);
        }
        c.y += c.s(5);
    }
    // tylko w trakcie walki: ile naprawdę schodzi
    if let (true, Some((last, dealt, taken, hits))) = (cfg.on("damage_meter"), hud.fight) {
        rule(c);
        row(c, "Ostatni cios", GREY, &last.to_string(), GOLD);
        row(c, "Zadane w walce", GREY, &format!("{dealt} ({hits})"), WHITE);
        row(c, "Otrzymane", GREY, &taken.to_string(), RED);
        for (i, (now, max)) in hud.enemies.iter().take(5).enumerate() {
            row(c, &format!("{} {}", tr("Wróg"), i + 1), GREY, &format!("{now}/{max}"), if *now * 4 < *max { RED } else { WHITE });
        }
    }
    if cfg.on("show_goal") {
        if let Some((task, _)) = hud.tasks.last() {
            rule(c);
            let width = c.width - 2 * pad;
            let h = c.measure(task, 1, width);
            c.wrap(task, 1, GOLD, pad, c.width - pad, c.y, c.y + h);
            c.y += h;
        }
    }
    if cfg.area {
        if let Some((place, left, all)) = &hud.area {
            rule(c);
            let value = if *left == 0 { "wszystkie!".to_string() } else { format!("{left}/{all}") };
            row(c, place, WHITE, &value, if *left == 0 { GREEN } else { GOLD });
        }
        if cfg.on("chest_list") {
            for (name, done) in &hud.chests {
                row(c, name, GREY, if *done { "otwarta" } else { "czeka" }, if *done { GREEN } else { GOLD });
            }
        }
    }
    if cfg.abilities && !hud.abilities.is_empty() {
        rule(c);
        for (name, have) in &hud.abilities {
            row(c, name, if *have { WHITE } else { GREY }, if *have { "masz" } else { "brak" }, if *have { GREEN } else { RED });
        }
    }
    for (on, list) in [(cfg.received, &hud.received), (cfg.sent, &hud.sent)] {
        if on && !list.is_empty() {
            rule(c);
            for (i, item) in list.iter().take(3).enumerate() {
                row(c, item, if i == 0 { WHITE } else { GREY }, "", GREY);
            }
        }
    }
}

unsafe fn card(c: &Canvas, top: i32, bottom: i32, accent: u32) {
    let radius = c.s(18);
    c.round(0, top, c.width, bottom, radius, EDGE);
    c.round(1, top + 1, c.width - 1, bottom - 1, radius - 1, BG);
    c.round(c.s(5), top + c.s(9), c.s(8), bottom - c.s(9), c.s(3), accent);
}

pub unsafe fn panel(c: &mut Canvas, view: &View) {
    let cfg = view.config;
    c.y = 0;
    if cfg.visible {
        let draw = c.draw;
        c.draw = false;
        content(c, view);
        let bottom = c.y + c.s(10);
        c.draw = draw;
        card(c, 0, bottom, GOLD);
        content(c, view);
        c.y = bottom;
    }
    if cfg.toasts {
        for text in view.toasts {
            let warning = text.starts_with('!');
            let text = tr(text.trim_start_matches('!'));
            let (pad, width) = (c.s(14), c.width);
            let h = c.measure(&text, 1, width - 2 * pad) + c.s(20);
            if c.y > 0 {
                c.y += c.s(6);
            }
            card(c, c.y, c.y + h, if warning { RED } else { GREEN });
            c.wrap(&text, 1, WHITE, pad, width - pad, c.y + c.s(8), c.y + h);
            c.y += h;
        }
    }
}
