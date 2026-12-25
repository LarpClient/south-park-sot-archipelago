//! Dane i ustawienia panelu (bez WinAPI, żeby dało się je testować).

/// To, co klient zapisuje do sp_ap_hud.txt.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Hud {
    pub connected: bool,
    pub checks: (u32, u32),
    /// (miejsce, ile zostało, ile wszystkich)
    pub area: Option<(String, u32, u32)>,
    pub abilities: Vec<(String, bool)>,
    pub received: Vec<String>,
    pub sent: Vec<String>,
    /// skrzynki w okolicy: (nazwa, czy otwarta)
    pub chests: Vec<(String, bool)>,
    /// wszystko, co dostałeś (od najnowszych)
    pub history: Vec<String>,
    /// rzeczy, o które można poprosić o podpowiedź
    pub wanted: Vec<String>,
    /// przedmioty fabularne: (nazwa, czy masz, nazwa do podpowiedzi)
    pub keys: Vec<(String, bool, String)>,
    /// raport: (opis, wartość)
    pub status: Vec<(String, String)>,
    /// otwarte cele zadań i efekty walki: (nazwa, opis)
    pub tasks: Vec<(String, String)>,
    pub effects: Vec<(String, String)>,
    /// strap-ony i naszywki z gry: (rodzaj i nazwa, efekt)
    pub upgrades: Vec<(String, String)>,
    /// trwająca walka: (ostatni cios, zadane, otrzymane, liczba ciosów) i życie wrogów
    pub fight: Option<(u32, u32, u32, u32)>,
    pub enemies: Vec<(u32, u32)>,
    /// sklepy: (cena, sklep, rzecz i dla kogo)
    pub shop: Vec<(u32, String, String)>,
    /// tracker: (rejon, zebrane, wszystkie)
    pub regions: Vec<(String, u32, u32)>,
    /// odpowiedź serwera na !status
    pub team: Vec<String>,
}

pub fn parse(text: &str) -> Hud {
    let mut hud = Hud::default();
    let number = |s: Option<&&str>| s.and_then(|v| v.parse().ok()).unwrap_or(0);
    for line in text.lines() {
        let p: Vec<&str> = line.split('|').collect();
        let second = || p.get(1).map(|s| s.to_string()).unwrap_or_default();
        match p[0] {
            "conn" => hud.connected = p.get(1) == Some(&"1"),
            "checks" => hud.checks = (number(p.get(1)), number(p.get(2))),
            "area" => hud.area = Some((second(), number(p.get(2)), number(p.get(3)))),
            "ab" => hud.abilities.push((second(), p.get(2) == Some(&"1"))),
            "recv" => hud.received.push(second()),
            "sent" => hud.sent.push(second()),
            "chest" => hud.chests.push((second(), p.get(2) == Some(&"1"))),
            "hist" => hud.history.push(second()),
            "want" => hud.wanted.push(second()),
            "key" => hud.keys.push((second(), p.get(2) == Some(&"1"), p.get(3).map(|s| s.to_string()).unwrap_or_default())),
            "task" => hud.tasks.push((second(), p.get(2).map(|s| s.to_string()).unwrap_or_default())),
            "fx" => hud.effects.push((second(), p.get(2).map(|s| s.to_string()).unwrap_or_default())),
            "up" => {
                let part = |i: usize| p.get(i).copied().unwrap_or_default();
                hud.upgrades.push((format!("{}: {}", part(1), part(2)), format!("{}  ({}$)", part(3), part(4))));
            }
            "dmg" => hud.fight = Some((number(p.get(1)), number(p.get(2)), number(p.get(3)), number(p.get(4)))),
            "foe" => hud.enemies.push((number(p.get(1)), number(p.get(2)))),
            "stat" => hud.status.push((second(), p.get(2).map(|s| s.to_string()).unwrap_or_default())),
            "shop" => {
                let part = |i: usize| p.get(i).copied().unwrap_or_default();
                hud.shop.push((number(p.get(1)), part(2).to_string(), format!("{} ({})", part(3), part(4))));
            }
            "team" => hud.team.push(second()),
            "reg" => hud.regions.push((second(), number(p.get(2)), number(p.get(3)))),
            _ => {}
        }
    }
    hud
}

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    /// 0 polski, 1 angielski
    pub lang: u32,
    /// ułatwienia w kolejności z QOL
    pub qol: [bool; 21],
    /// 0..3 = 1x, 1.25x, 1.5x, 2x
    pub speed: u32,
    /// 0 Papier, 1 Komiks, 2 Retro RPG, 3 Minimal
    pub theme: u32,
    pub visible: bool,
    pub progress: bool,
    pub area: bool,
    pub abilities: bool,
    pub received: bool,
    pub sent: bool,
    pub toasts: bool,
    /// ile ostatnich rzeczy na liście (3, 5, 8)
    pub count: u32,
    /// 0 lewy górny, 1 prawy górny, 2 lewy dolny, 3 prawy dolny
    pub corner: u32,
    /// 0 mały, 1 normalny, 2 duży
    pub size: u32,
    /// 0 przezroczysty, 1 normalny, 2 pełny
    pub opacity: u32,
    /// położenie menu względem okna gry; None = na środku
    pub place: Option<(u32, u32)>,
}

impl Default for Config {
    fn default() -> Self {
        Config { lang: 0, qol: [false, true, false, true, false, false, false, false, false, false, true, true, true, true, false, false, false, true, true, false, false], speed: 0, theme: 3, visible: true, progress: true, area: false, abilities: true, received: false, sent: false,
                 toasts: true, count: 5, corner: 1, size: 1, opacity: 1, place: None }
    }
}

/// (klucz w sp_ap_overlay.ini, opis w menu)
pub const QOL: [(&str, &str); 21] = [
    ("chest_list", "Lista skrzynek w okolicy"),
    ("backups", "Kopie zapisów (10)"),
    ("save_reminder", "Przypominaj o zapisie"),
    ("sound", "Dźwięk przy itemie"),
    ("timer", "Licznik czasu gry"),
    ("mute_background", "Wycisz po alt-tabie"),
    ("big_toasts", "Dłuższe powiadomienia"),
    ("second_chance", "Druga szansa w walce"),
    ("god_mode", "Nieśmiertelność w walce"),
    ("fight_bonus", "Bonus na start walki"),
    ("preload", "Szybsze wczytywanie"),
    ("show_goal", "Cel zadania na panelu"),
    ("damage_meter", "Licznik obrażeń w walce"),
    ("borderless", "Okno bez ramek"),
    ("tap_skip", "Scenki: pomiń kliknięciem"),
    ("hide_in_fight", "Schowaj panel w walce"),
    ("equip_any_level", "Auto-equip ponad poziom"),
    ("equip_weapons", "Auto-equip: broń"),
    ("equip_armor", "Auto-equip: pancerz"),
    ("equip_best", "Zakładaj najmocniejsze"),
    ("equip_lock", "Auto-equip: blokuj zmiany"),
];
impl Config {
    pub fn save(&self) -> String {
        let b = |v: bool| v as u32;
        let mut text = format!("lang={}\ntheme={}\nvisible={}\nprogress={}\narea={}\nabilities={}\nreceived={}\nsent={}\ntoasts={}\ncount={}\ncorner={}\nsize={}\nopacity={}\n",
                self.lang, self.theme, b(self.visible), b(self.progress), b(self.area), b(self.abilities), b(self.received), b(self.sent),
                b(self.toasts), self.count, self.corner, self.size, self.opacity);
        if let Some((x, y)) = self.place {
            text.push_str(&format!("menu_x={x}\nmenu_y={y}\n"));
        }
        text.push_str(&format!("combat_speed={}\n", self.speed));
        for (i, (key, _)) in QOL.iter().enumerate() {
            text.push_str(&format!("{key}={}\n", b(self.qol[i])));
        }
        text
    }

    pub fn on(&self, key: &str) -> bool {
        QOL.iter().position(|(k, _)| *k == key).is_some_and(|i| self.qol[i])
    }

    pub fn load(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Ok(v) = value.trim().parse::<u32>() else { continue };
            match key.trim() {
                "lang" => c.lang = v % 2,
                "theme" => c.theme = v % 4,
                "visible" => c.visible = v != 0,
                "progress" => c.progress = v != 0,
                "area" => c.area = v != 0,
                "abilities" => c.abilities = v != 0,
                "received" => c.received = v != 0,
                "sent" => c.sent = v != 0,
                "toasts" => c.toasts = v != 0,
                "count" => c.count = v.clamp(3, 8),
                "corner" => c.corner = v % 4,
                "size" => c.size = v % 3,
                "opacity" => c.opacity = v % 3,
                "combat_speed" => c.speed = v % 4,
                "menu_x" => c.place = Some((v, c.place.map_or(0, |p| p.1))),
                "menu_y" => c.place = Some((c.place.map_or(0, |p| p.0), v)),
                other => {
                    if let Some(i) = QOL.iter().position(|(k, _)| *k == other) {
                        c.qol[i] = v != 0;
                    }
                }
            }
        }
        c
    }
}
