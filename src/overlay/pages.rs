//! Zawartość menu i to, co robi kliknięcie (bez WinAPI, żeby dało się testować).

use super::model::{Config, Hud, QOL};

pub const PAGES: [&str; 12] = ["Panel", "Ułatwienia", "Tracker", "Historia", "Hinty", "Ekipa", "Klucze", "Status", "Sklep", "Zadania", "Efekty", "Ulepszenia"];
/// ile wierszy listy mieści się w jednej kolumnie
const COLUMN: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Id { Nothing, Theme, Corner, Size, Opacity, Lang, Visible, Progress, Abilities, Area, Received, Sent, Count, Toasts, Qol(usize), Next, Status, Hint(usize), KeyHint(usize), Speed }

#[derive(Clone, PartialEq, Debug)]
pub enum Control {
    Toggle(bool),
    /// (pozycja, najwyższa pozycja, podpis)
    Slider(u32, u32, &'static str),
    Choice(&'static str),
    Button(&'static str),
    Bar(u32, u32),
    /// krótka wartość po prawej, np. cena
    Value(String),
    Text,
}

pub struct Item {
    pub id: Id,
    pub label: String,
    pub control: Control,
    /// numer okienka pod zębatką
    pub gear: Option<u8>,
    /// opis do pokazania pod spodem (zadania, efekty)
    pub note: String,
}

pub struct Section {
    pub title: &'static str,
    pub column: usize,
    /// jedna kolumna na całą szerokość (długie opisy)
    pub wide: bool,
    pub items: Vec<Item>,
}

#[derive(Default, Clone, Copy)]
pub struct Cursor {
    pub page: usize,
    /// zaznaczony wiersz (liczony po wszystkich sekcjach, albo w okienku)
    pub focus: usize,
    pub offset: usize,
    pub armed: Option<usize>,
    pub popup: Option<u8>,
    /// wiersz pod myszką
    pub hover: Option<usize>,
}

pub struct Menu {
    pub page: usize,
    pub sections: Vec<Section>,
    pub popup: Option<(u8, &'static str, Vec<Item>)>,
    pub focus: usize,
    pub hover: Option<usize>,
    pub connected: bool,
    pub checks: (u32, u32),
    /// opis wiersza pod myszką albo kursorem
    pub help: (&'static str, &'static str),
    /// opis z gry dla zaznaczonego wiersza (ma pierwszeństwo)
    pub note: String,
}

impl Menu {
    /// Wiersze, po których chodzi kursor: okienko, jeśli otwarte, w przeciwnym razie cała strona.
    pub fn items(&self) -> Vec<&Item> {
        match &self.popup {
            Some((_, _, items)) => items.iter().collect(),
            None => self.sections.iter().flat_map(|s| &s.items).collect(),
        }
    }
}

fn item(id: Id, label: impl Into<String>, control: Control) -> Item {
    Item { id, label: label.into(), control, gear: None, note: String::new() }
}

fn gear(mut item: Item, group: u8) -> Item {
    item.gear = Some(group);
    item
}

fn toggle(id: Id, label: &str, on: bool) -> Item {
    item(id, label, Control::Toggle(on))
}

fn qol(config: &Config, i: usize) -> Item {
    toggle(Id::Qol(i), QOL[i].1, config.qol[i])
}

fn count_position(count: u32) -> u32 {
    match count { 3 => 0, 8 => 2, _ => 1 }
}

fn popup(group: u8, config: &Config) -> (u8, &'static str, Vec<Item>) {
    match group {
        0 => (0, "Skrzynki w okolicy", vec![qol(config, 0)]),
        1 => (1, "Ostatnie rzeczy", vec![
            toggle(Id::Sent, "Wysłane itemy", config.sent),
            item(Id::Count, "Długość list", Control::Slider(count_position(config.count), 2, match config.count { 3 => "3", 8 => "8", _ => "5" })),
        ]),
        3 => (3, "Auto-equip", vec![qol(config, 17), qol(config, 18), qol(config, 16), qol(config, 20)]),
        _ => (2, "Powiadomienia", vec![qol(config, 6), qol(config, 3)]),
    }
}

fn settings(config: &Config) -> Vec<Section> {
    let size = config.size % 3;
    let opacity = config.opacity % 3;
    vec![
        Section { title: "WYGLĄD", column: 0, wide: false, items: vec![
            item(Id::Theme, "Wygląd", Control::Choice(super::theme::NAMES[config.theme as usize % 4])),
            item(Id::Corner, "Róg ekranu", Control::Choice(["lewy górny", "prawy górny", "lewy dolny", "prawy dolny"][config.corner as usize % 4])),
            item(Id::Size, "Wielkość", Control::Slider(size, 2, ["mała", "normalna", "duża"][size as usize])),
            item(Id::Opacity, "Krycie", Control::Slider(opacity, 2, ["lekkie", "normalne", "pełne"][opacity as usize])),
            item(Id::Lang, "Język", Control::Choice(["polski", "English"][config.lang as usize % 2])),
        ] },
        Section { title: "CO POKAZYWAĆ", column: 1, wide: false, items: vec![
            toggle(Id::Visible, "Panel na ekranie", config.visible),
            toggle(Id::Progress, "Postęp skrzynek", config.progress),
            toggle(Id::Abilities, "Umiejętności", config.abilities),
            gear(toggle(Id::Area, "Skrzynki w okolicy", config.area), 0),
            gear(toggle(Id::Received, "Otrzymane itemy", config.received), 1),
            gear(toggle(Id::Toasts, "Powiadomienia", config.toasts), 2),
            qol(config, 4),
            qol(config, 11),
        ] },
    ]
}

/// Strap-ony i naszywki: szeroka lista z efektem i ceną pod spodem i po prawej.
fn upgrades(offset: usize, hud: &Hud) -> Vec<Section> {
    let total = hud.upgrades.len();
    let start = if offset < total { offset } else { 0 };
    let mut items: Vec<Item> = hud.upgrades.iter().skip(start).take(COLUMN - 1).map(|(name, effect)| {
        let mut row = item(Id::Nothing, name.clone(), Control::Value(effect.split("  (").next().unwrap_or_default().to_string()));
        row.note = effect.clone();
        row
    }).collect();
    if items.is_empty() {
        items.push(item(Id::Nothing, "(pusto)", Control::Text));
    }
    if total > COLUMN - 1 {
        items.push(item(Id::Next, format!("{}-{} / {total}", start + 1, total.min(start + COLUMN - 1)), Control::Button("Następne")));
    }
    vec![Section { title: "STRAP-ONY I NASZYWKI", column: 0, wide: true, items }]
}

/// Wiersz z opisem pokazywanym pod spodem.
fn noted(name: &str, text: &str) -> Item {
    let mut row = item(Id::Nothing, name, Control::Text);
    row.note = text.to_string();
    row
}

/// Oferty w sklepach: jedna szeroka kolumna.
fn shop(offset: usize, hud: &Hud) -> Vec<Section> {
    let total = hud.shop.len();
    let start = if offset < total { offset } else { 0 };
    let mut items: Vec<Item> = hud.shop.iter().skip(start).take(COLUMN - 1)
        .map(|(price, store, what)| item(Id::Nothing, format!("{store}: {what}"), Control::Value(format!("{price}$")))).collect();
    if items.is_empty() {
        items.push(item(Id::Nothing, "(pusto)", Control::Text));
    }
    if total > COLUMN - 1 {
        items.push(item(Id::Next, format!("{}-{} / {total}", start + 1, total.min(start + COLUMN - 1)), Control::Button("Następne")));
    }
    vec![Section { title: "DO KUPIENIA", column: 0, wide: true, items }]
}

/// Lista w dwóch kolumnach z przyciskiem "Następne".
fn list(title: &'static str, offset: usize, mut rows: Vec<Item>) -> Vec<Section> {
    let total = rows.len();
    // z przyciskiem "Następne" mieści się o jeden wiersz mniej
    let per_page = if total > 2 * COLUMN { 2 * COLUMN - 1 } else { 2 * COLUMN };
    let start = if offset < total { offset } else { 0 };
    let mut shown: Vec<Item> = rows.drain(start..total.min(start + per_page)).collect();
    if shown.is_empty() {
        shown.push(item(Id::Nothing, "(pusto)", Control::Text));
    }
    let right: Vec<Item> = if shown.len() > COLUMN { shown.split_off(COLUMN) } else { Vec::new() };
    let mut sections = vec![Section { title, column: 0, wide: false, items: shown }, Section { title: "", column: 1, wide: false, items: right }];
    if total > per_page {
        sections[1].items.push(item(Id::Next, format!("{}-{} / {total}", start + 1, total.min(start + per_page)), Control::Button("Następne")));
    }
    sections
}

pub fn page(cursor: Cursor, config: &Config, hud: &Hud) -> Menu {
    let page = cursor.page % PAGES.len();
    let sections = match page {
        0 => settings(config),
        1 => vec![
            Section { title: "GRA", column: 0, wide: false, items: vec![qol(config, 1), qol(config, 2), qol(config, 5), qol(config, 10), qol(config, 13), qol(config, 14), gear(qol(config, 19), 3)] },
            Section { title: "WALKA", column: 1, wide: false, items: vec![
                qol(config, 12),
                item(Id::Speed, "Tempo walki", Control::Slider(config.speed % 4, 3, ["1x", "1.25x", "1.5x", "2x"][config.speed as usize % 4])),
                qol(config, 7), qol(config, 8), qol(config, 9), qol(config, 15)] },
        ],
        2 => list("REJONY", cursor.offset, hud.regions.iter().map(|(name, done, total)| item(Id::Nothing, name.clone(), Control::Bar(*done, *total))).collect()),
        3 => list("CO DOSTAŁEŚ", cursor.offset, hud.history.iter().map(|name| item(Id::Nothing, name.clone(), Control::Text)).collect()),
        4 => list("POPROŚ O PODPOWIEDŹ", cursor.offset, hud.wanted.iter().enumerate().map(|(i, name)| {
            item(Id::Hint(i), name.clone(), Control::Button(if cursor.armed == Some(i) { "jeszcze raz!" } else { "!hint" }))
        }).collect()),
        // klik w brakujący przedmiot prosi serwer o podpowiedź (drugi klik potwierdza)
        6 => list("PRZEDMIOTY FABULARNE", cursor.offset, hud.keys.iter().enumerate().map(|(i, (name, have, _))| {
            if *have {
                item(Id::Nothing, name.clone(), Control::Value("masz".to_string()))
            } else {
                item(Id::KeyHint(i), name.clone(), Control::Button(if cursor.armed == Some(i) { "jeszcze raz!" } else { "gdzie?" }))
            }
        }).collect()),
        7 => vec![Section { title: "RAPORT", column: 0, wide: true, items: hud.status.iter()
            .map(|(label, value)| item(Id::Nothing, label.clone(), Control::Value(value.clone()))).collect() }],
        8 => shop(cursor.offset, hud),
        9 => list("CO TERAZ ZROBIĆ", cursor.offset, hud.tasks.iter().rev().map(|(name, text)| noted(name, text)).collect()),
        11 => upgrades(cursor.offset, hud),
        10 => list("EFEKTY W WALCE", cursor.offset, hud.effects.iter().map(|(name, text)| noted(name, text)).collect()),
        _ => list("EKIPA", cursor.offset, std::iter::once(item(Id::Status, "Stan drużyny", Control::Button("Odśwież")))
            .chain(hud.team.iter().map(|line| item(Id::Nothing, line.clone(), Control::Text))).collect()),
    };
    let mut menu = Menu { page, sections, popup: cursor.popup.map(|g| popup(g, config)), focus: 0, hover: cursor.hover, connected: hud.connected, checks: hud.checks, help: ("", ""), note: String::new() };
    menu.focus = cursor.focus.min(menu.items().len().saturating_sub(1));
    if let Some((id, note)) = menu.items().get(menu.hover.unwrap_or(menu.focus)).map(|item| (item.id, item.note.clone())) {
        menu.help = help(id);
        menu.note = note;
    }
    menu
}

/// Opis wiersza pod kursorem: po polsku i po angielsku.
pub fn help(id: Id) -> (&'static str, &'static str) {
    match id {
        Id::Theme => ("Styl panelu w rogu ekranu.", "Style of the corner panel."),
        Id::Corner => ("W którym rogu ma wisieć panel.", "Which corner the panel sits in."),
        Id::Size => ("Wielkość panelu w rogu.", "Size of the corner panel."),
        Id::Opacity => ("Jak bardzo panel prześwituje.", "How see-through the panel is."),
        Id::Lang => ("Język menu i komunikatów.", "Menu and message language."),
        Id::Visible => ("Pokazuje albo chowa panel w rogu (też klawisz Delete).", "Shows or hides the corner panel (also Delete)."),
        Id::Progress => ("Licznik zebranych skrzynek z paskiem.", "Collected chest counter with a bar."),
        Id::Abilities => ("Czy masz już pierdy, sondę i pył.", "Whether you have farts, probe and dust."),
        Id::Area => ("Ile skrzynek zostało w miejscu, w którym stoisz.", "Chests left where you stand."),
        Id::Received => ("Lista ostatnio otrzymanych rzeczy.", "Recently received items."),
        Id::Sent => ("Lista rzeczy wysłanych kumplom.", "Items you sent to friends."),
        Id::Count => ("Ile pozycji pokazują listy.", "How many entries lists show."),
        Id::Toasts => ("Dymki o znalezionych rzeczach i ostrzeżenia.", "Pop-ups about items and warnings."),
        Id::Qol(0) => ("Wypisuje skrzynki z okolicy: otwarta czy czeka.", "Lists nearby chests: opened or waiting."),
        Id::Qol(1) => ("Klient trzyma 10 ostatnich kopii Twoich zapisów.", "The client keeps the last 10 save copies."),
        Id::Qol(2) => ("Przypomina, gdy długo nie zapisywałeś.", "Reminds you when you haven't saved for a while."),
        Id::Qol(3) => ("Dźwięk, gdy coś dostaniesz.", "Sound when you get something."),
        Id::Qol(4) => ("Ile czasu grasz w tej rozgrywce.", "Play time of this run."),
        Id::Qol(5) => ("Wycisza grę, gdy przełączysz okno.", "Mutes the game when you switch away."),
        Id::Qol(6) => ("Dymki wiszą dwa razy dłużej.", "Pop-ups stay twice as long."),
        Id::Qol(7) => ("Raz na walkę: przy resztce zdrowia dostajesz 60%. Nie działa z DeathLinkiem.", "Once per fight a low-health rescue. Off with DeathLink."),
        Id::Qol(8) => ("Zdrowie odnawia się w trakcie walki. Mocny cios nadal może powalić. Nie z DeathLinkiem.", "Health refills during fights. A huge hit can still down you. Off with DeathLink."),
        Id::Qol(9) => ("Na początku walki dostajesz losowe wzmocnienie.", "A random boost when a fight starts."),
        Id::Qol(10) => ("Wczytuje pliki gry w tle, żeby lokacje ładowały się szybciej. Działa od następnego uruchomienia.", "Reads game files in the background for faster loading. Applies on next start."),
        Id::Qol(11) => ("Pokazuje aktualny cel zadania na panelu w rogu.", "Shows the current quest objective on the corner panel."),
        Id::Qol(12) => ("W walce pokazuje, ile naprawdę zabrał cios i ile życia mają wrogowie.", "Shows real damage and enemy health during fights."),
        Id::Qol(13) => ("Szybki alt-tab bez czarnego ekranu. Zmiana działa od następnego uruchomienia gry.", "Instant alt-tab. Applies on next start."),
        Id::Qol(14) => ("Krótkie kliknięcie spacji działa jak przytrzymanie, więc scenka od razu znika. Poza walką.", "A tap on space counts as holding it, so cutscenes skip at once. Not in fights."),
        Id::Qol(15) => ("W walce panel w rogu się zwija, żeby nie zasłaniał. Po walce wraca.", "The corner panel folds away during fights and comes back after."),
        Id::Qol(16) => ("Auto-equip zakłada też rzeczy, na które masz za niski poziom. Wyłączone: czeka, aż awansujesz.", "Auto-equip also wears gear above your level. Off: it waits until you level up."),
        Id::Qol(17) => ("Auto-equip zmienia broń w ręku i dystansową.", "Auto-equip changes melee and ranged weapons."),
        Id::Qol(18) => ("Auto-equip zmienia głowę, tułów i ręce.", "Auto-equip changes head, torso and hands."),
        Id::Qol(19) => ("Zakłada najwyższy poziomem sprzęt, jaki masz - też ze sklepu.", "Wears the highest-level gear you own, shop buys too."),
        Id::Qol(20) => ("Włączone: auto-equip cofa Twoje ręczne zmiany. Wyłączone: zakłada nową rzecz raz i daje spokój.", "On: auto-equip undoes your changes. Off: it wears each new item once and leaves you be."),
        Id::Speed => ("Przyspiesza grę tylko w czasie walki. Refleks i QTE też robią się szybsze.", "Speeds the game up in combat only. Quick-time events get faster too."),
        Id::KeyHint(_) | Id::Hint(_) => ("Dwa kliknięcia proszą serwer o podpowiedź, gdzie to leży.", "Two clicks ask the server where it is."),
        Id::Status => ("Pobiera od serwera postęp całej drużyny.", "Fetches the whole team's progress."),
        Id::Next => ("Dalsza część listy (działa też kółko myszy).", "More of the list (mouse wheel works too)."),
        _ => ("", ""),
    }
}

/// Kółko myszy na długiej liście: następna albo poprzednia strona.
pub fn scroll(cursor: &mut Cursor, forward: bool, hud: &Hud) -> bool {
    let (total, step) = match cursor.page % PAGES.len() {
        2 => (hud.regions.len(), 2 * COLUMN),
        3 => (hud.history.len(), 2 * COLUMN),
        4 => (hud.wanted.len(), 2 * COLUMN),
        5 => (hud.team.len() + 1, 2 * COLUMN),
        6 => (hud.keys.len(), 2 * COLUMN),
        8 => (hud.shop.len(), COLUMN - 1),
        9 => (hud.tasks.len(), 2 * COLUMN),
        10 => (hud.effects.len(), 2 * COLUMN),
        11 => (hud.upgrades.len(), COLUMN - 1),
        _ => return false,
    };
    let next = if forward { cursor.offset + step } else { cursor.offset.saturating_sub(step) };
    if next == cursor.offset || next >= total {
        return false;
    }
    (cursor.offset, cursor.focus, cursor.armed, cursor.hover) = (next, 0, None, None);
    true
}

/// Przejście na inną kartę.
pub fn open_page(cursor: &mut Cursor, page: usize) {
    *cursor = Cursor { page: page % PAGES.len(), ..Cursor::default() };
}

/// Kliknięcie (albo Enter) na wierszu. Zwraca komendę dla serwera, jeśli trzeba ją wysłać.
pub fn press(cursor: &mut Cursor, index: usize, config: &mut Config, hud: &Hud) -> Option<String> {
    let menu = page(*cursor, config, hud);
    let id = menu.items().get(index)?.id;
    cursor.focus = index;
    let armed = cursor.armed.take();
    match id {
        Id::Nothing => {}
        Id::Theme => config.theme = (config.theme + 1) % 4,
        Id::Corner => config.corner = (config.corner + 1) % 4,
        Id::Lang => config.lang = (config.lang + 1) % 2,
        Id::Size => config.size = (config.size + 1) % 3,
        Id::Opacity => config.opacity = (config.opacity + 1) % 3,
        Id::Speed => config.speed = (config.speed + 1) % 4,
        Id::Count => set(config, Id::Count, (count_position(config.count) + 1) % 3),
        Id::Visible => config.visible = !config.visible,
        Id::Progress => config.progress = !config.progress,
        Id::Abilities => config.abilities = !config.abilities,
        Id::Area => config.area = !config.area,
        Id::Received => config.received = !config.received,
        Id::Sent => config.sent = !config.sent,
        Id::Toasts => config.toasts = !config.toasts,
        Id::Qol(i) => config.qol[i] = !config.qol[i],
        Id::Next => {
            let step = if matches!(cursor.page % PAGES.len(), 8 | 11) { COLUMN - 1 } else { 2 * COLUMN - 1 };
            cursor.offset += step;
            let total = match cursor.page % PAGES.len() { 2 => hud.regions.len(), 3 => hud.history.len(), 4 => hud.wanted.len(), 6 => hud.keys.len(), 8 => hud.shop.len(), 9 => hud.tasks.len(), 10 => hud.effects.len(), 11 => hud.upgrades.len(), _ => hud.team.len() + 1 };
            if cursor.offset >= total {
                cursor.offset = 0;
            }
            cursor.focus = 0;
        }
        Id::Status => return Some("!status".to_string()),
        Id::KeyHint(i) => {
            if armed == Some(i) {
                return hud.keys.get(i).map(|key| format!("!hint {}", key.2));
            }
            cursor.armed = Some(i);
        }
        Id::Hint(i) => {
            if armed == Some(i) {
                return hud.wanted.get(i).map(|name| format!("!hint {name}"));
            }
            cursor.armed = Some(i); // pierwsze kliknięcie tylko pyta
        }
    }
    None
}

/// Ustawienie suwaka na konkretną pozycję (przeciąganie myszką).
pub fn set(config: &mut Config, id: Id, position: u32) {
    match id {
        Id::Size => config.size = position.min(2),
        Id::Opacity => config.opacity = position.min(2),
        Id::Count => config.count = [3, 5, 8][position.min(2) as usize],
        Id::Speed => config.speed = position.min(3),
        _ => {}
    }
}
