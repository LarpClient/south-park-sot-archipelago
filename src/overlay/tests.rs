use super::draw::{panel, width_for, View};
use super::model::{parse, Config};
use super::pages::{open_page, page as menu, press, set, Cursor, Id};

#[repr(C)]
struct BitmapInfo { size: u32, width: i32, height: i32, planes: u16, bits: u16, rest: [u32; 6] }

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn CreateDIBSection(dc: isize, info: *const BitmapInfo, usage: u32, bits: *mut *mut u8, section: isize, offset: u32) -> isize;
    fn SelectObject(dc: isize, obj: isize) -> isize;
}

const SAMPLE: &str = "up|Strap-on|Piorunochron|+100 elektryczność|2000\nup|Naszywka|Naszywka z toporem|+10% broń dwuręczna|500\ndmg|42|180|35|6\nfoe|120|200\nfoe|30|200\ntask|Kup broń od Clyde'a|Zanim Cartman da ci zadanie, potrzebujesz broni.\nfx|Krwawienie|Obrażenia na koniec każdej tury.\nstat|Lokacje|47/368\nstat|Umiejętności|1/2\nstat|Cel|fabuła\nshop|14|fort KKK|Losowa broń|Twoje\nshop|3|Jimbo|Mask Shard|Kumpel\nconn|1\nchecks|47|328\narea|Neighborhood|2|5\nab|Pierd: Dragonshout|1\nab|Pierd: Cup-A-Spell|0\nrecv|Mage Gloves Tier 1 (od Kumpel)\nrecv|Health Potion Lg\nrecv|Jew Helmet Tier 2\nsent|Mothwing Cloak → Kumpel\nsent|Estus Shard → Solaire\nchest|t3_10204_00|1\nchest|t3_10204_01|0\nhist|Mage Gloves Tier 1\nwant|Pierd: Cup-A-Spell\nwant|Jew Lance\nreg|Neighborhood|2|5\nreg|Player Room|1|1\n";

#[test]
fn reads_hud_and_settings_round_trip() {
    let hud = parse(SAMPLE);
    assert_eq!((hud.connected, hud.checks, hud.received.len(), hud.sent.len()), (true, (47, 328), 3, 2));
    assert_eq!(hud.abilities[1], ("Pierd: Cup-A-Spell".to_string(), false));
    let mut config = Config::default();
    (config.theme, config.corner, config.area, config.count, config.place) = (1, 2, true, 8, Some((40, 25)));
    assert_eq!(Config::load(&config.save()), config);
}

/// Z ustawionym SP_AP_PREVIEW zapisuje obrazki panelu (BMP) do obejrzenia.
#[test]
fn renders() {
    let hud = parse(SAMPLE);
    let toasts = vec!["Dostałeś: Mage Gloves Tier 1 (od Kumpel)".to_string(),
                      "!NIE MASZ: Pierd: Cup-A-Spell! Lekcja u Cartmana jest zamknięta. Leży w skrzynce: Living Room (t3_10203_00).".to_string()];
    for (name, theme, page, toasts) in [("panel", 0, None, &toasts[..]), ("komiks", 1, None, &toasts[..]), ("retro", 2, None, &toasts[..]), ("menu", 0, Some(0), &[][..]), ("menu_hinty", 2, Some(4), &[][..]), ("menu_tracker", 1, Some(2), &[][..]), ("minimal", 3, None, &toasts[..]), ("menu_popup", 3, Some(0), &[][..]), ("menu_sklep", 3, Some(8), &[][..]), ("menu_status", 3, Some(7), &[][..]), ("menu_zadania", 3, Some(9), &[][..]), ("menu_walka", 3, Some(1), &[][..]), ("menu_ulepszenia", 3, Some(11), &[][..])] {
        let mut config = Config { theme, ..Config::default() };
        config.qol[0] = true;
        if name == "menu_komiks" || name == "retro" { config.lang = 1; } // lista skrzynek w podglądzie
        let popup = (name == "menu_popup").then_some(1);
        let open = page.map(|page| menu(Cursor { page, popup, hover: Some(1), ..Cursor::default() }, &config, &hud));
        let view = View { hud: &hud, config: &config, toasts, menu: open.as_ref(), timer: Some("1:23:45") };
        let width = width_for(&config, open.is_some());
        unsafe {
            let height = panel(0, &view, width, false);
            assert!(height > 200 && height < 1400, "wysokosc {height}");
            let dc = CreateCompatibleDC(0);
            let info = BitmapInfo { size: 40, width, height: -height, planes: 1, bits: 32, rest: [0; 6] };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, 0, 0);
            SelectObject(dc, bitmap);
            assert_eq!(panel(dc, &view, width, true), height);
            // Każdy wiersz menu da się kliknąć i wszystko mieści się w oknie.
            if let Some(m) = &open {
                use super::ui::{Action, HITS};
                let hits = HITS.lock().unwrap().clone();
                for i in 0..m.items().len() {
                    assert!(hits.iter().any(|h| h.action == Action::Item(i)), "{name}: wiersz {i}");
                }
                assert!(hits.iter().all(|h| h.left >= 0 && h.right <= width && h.top >= 0 && h.bottom <= height), "{name}");
            }
            let mut smooth = super::render::render(&view, width, height).expect("render");
            let pixels: Vec<u8> = smooth.pixels().iter().flat_map(|p| p.to_le_bytes()).collect();
            assert!(pixels.chunks(4).any(|p| p[1] > 150 && (p[0] < 200 || p[2] < 200)), "brak rysunku {name}");
            if let Ok(dir) = std::env::var("SP_AP_PREVIEW") {
                let mut file = Vec::from(&b"BM"[..]);
                file.extend((54 + pixels.len() as u32).to_le_bytes());
                file.extend([0; 4]);
                file.extend(54u32.to_le_bytes());
                for v in [40, width as u32, (-height) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
                    file.extend(v.to_le_bytes());
                }
                file.extend(pixels);
                std::fs::write(format!("{dir}/{name}.bmp"), file).unwrap();
            }
        }
    }
}

#[test]
fn menu_clicks() {
    let hud = parse(&(0..23).map(|i| format!("want|Item {i}\n")).collect::<String>());
    let (mut cursor, mut config) = (Cursor::default(), Config::default());
    // przełącznik i zębatka
    let rows = menu(cursor, &config, &hud);
    let area = rows.items().iter().position(|item| item.id == Id::Area).unwrap();
    assert_eq!(rows.items()[area].gear, Some(0));
    press(&mut cursor, area, &mut config, &hud);
    assert!(config.area);
    cursor.popup = Some(0);
    press(&mut cursor, 0, &mut config, &hud);
    assert!(config.on("chest_list"));
    assert_eq!(Config::load(&config.save()), config);
    set(&mut config, Id::Count, 2);
    assert_eq!(config.count, 8);

    // podpowiedź wymaga drugiego kliknięcia, lista ma dalszą stronę
    open_page(&mut cursor, 4);
    assert_eq!(press(&mut cursor, 1, &mut config, &hud), None, "pierwsze kliknięcie tylko pyta");
    assert_eq!(press(&mut cursor, 2, &mut config, &hud), None, "inny wiersz nie potwierdza");
    assert_eq!(press(&mut cursor, 1, &mut config, &hud), None);
    assert_eq!(press(&mut cursor, 1, &mut config, &hud), Some("!hint Item 1".to_string()));
    let next = menu(cursor, &config, &hud).items().len() - 1;
    press(&mut cursor, next, &mut config, &hud);
    assert_eq!(press(&mut cursor, 0, &mut config, &hud), None);
    assert_eq!(press(&mut cursor, 0, &mut config, &hud), Some("!hint Item 16".to_string()));
}

#[test]
fn smooth_edges() {
    let key = super::draw::KEY;
    let white = 0x00FF_FFFF;
    let mut out = [0u32; 3];
    // trzy punkty wyniku = obraz 6x2: pełny, w połowie przykryty, pusty
    let big = [white, white, white, key, key, key, white, white, white, key, key, key];
    super::render::shrink(&big, 3, &mut out);
    assert_eq!(out, [0xFFFF_FFFF, 0x7F7F_7F7F, 0]);
}

#[test]
fn key_page_lists_story_items() {
    let hud = parse("key|Klucz: cela|0|Klucz: Cela\nkey|Gacie|1|Gacie\nshop|14|Jimbo|Miecz|Twoje\nstat|Lokacje|1/9\n");
    let mut cursor = Cursor { page: 6, ..Cursor::default() };
    let mut config = Config::default();
    assert_eq!(menu(cursor, &config, &hud).items().len(), 2);
    assert_eq!(press(&mut cursor, 0, &mut config, &hud), None, "pierwsze klikniecie tylko pyta");
    assert_eq!(press(&mut cursor, 0, &mut config, &hud), Some("!hint Klucz: Cela".to_string()));
    for page in [7, 8] {
        assert_eq!(menu(Cursor { page, ..Cursor::default() }, &config, &hud).items().len(), 1);
    }
}

#[test]
fn every_option_has_a_description_and_lists_scroll() {
    use super::pages::{help, scroll, PAGES};
    let hud = parse(&(0..40).map(|i| format!("hist|Rzecz {i}\n")).collect::<String>());
    let config = Config::default();
    for page in [0, 1] {
        for item in menu(Cursor { page, ..Cursor::default() }, &config, &hud).items() {
            assert!(!help(item.id).0.is_empty() && !help(item.id).1.is_empty(), "{}", item.label);
        }
        for popup in 0..3 {
            for item in menu(Cursor { page, popup: Some(popup), ..Cursor::default() }, &config, &hud).items() {
                assert!(!help(item.id).0.is_empty(), "{}", item.label);
            }
        }
    }
    assert!(PAGES.len() == 12);
    let mut cursor = Cursor { page: 3, ..Cursor::default() };
    assert!(scroll(&mut cursor, true, &hud) && cursor.offset == 16);
    assert!(scroll(&mut cursor, true, &hud) && cursor.offset == 32);
    assert!(!scroll(&mut cursor, true, &hud), "za koncem listy stoimy");
    assert!(scroll(&mut cursor, false, &hud) && cursor.offset == 16);
}

#[test]
fn mute_round_trip() {
    unsafe {
        // Na maszynie bez karty dźwiękowej nie ma czego sprawdzać.
        let Some(volume) = super::qol::session_volume() else { return };
        assert!(super::qol::set_mute(volume, true) && super::qol::muted(volume));
        assert!(super::qol::set_mute(volume, false) && !super::qol::muted(volume));
    }
}

#[test]
fn english_translation() {
    use super::i18n::{set_english, tr};
    set_english(true);
    let (a, b, c) = (tr("Zakładka"), tr("ZOSTAŁO 2 Z 5!"), tr("Mage Gloves"));
    set_english(false);
    assert_eq!((a.as_str(), b.as_str(), c.as_str()), ("Tab", "LEFT: 2 OF 5!", "Mage Gloves"));
}

#[test]
fn team_page_refreshes() {
    let hud = parse("team|Mordo 3/10\n");
    let mut config = Config::default();
    let mut cursor = Cursor { page: 5, ..Cursor::default() };
    assert_eq!(press(&mut cursor, 0, &mut config, &hud), Some("!status".to_string()));
    assert_eq!(menu(cursor, &config, &hud).items().len(), 2);
}
