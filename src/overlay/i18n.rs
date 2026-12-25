//! Angielska wersja napisów panelu. Kod pisze po polsku; tu jest słownik stosowany przy rysowaniu.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn english() -> bool {
    ENGLISH.load(Relaxed)
}

pub fn set_english(on: bool) {
    ENGLISH.store(on, Relaxed);
}

#[rustfmt::skip]
const WORDS: &[(&str, &str)] = &[
    ("połączono", "connected"), ("brak klienta", "no client"), ("POŁĄCZONO!", "CONNECTED!"), ("BRAK KLIENTA!", "NO CLIENT!"),
    ("OFFLINE - BRAK KLIENTA", "OFFLINE - NO CLIENT"),
    ("POSTĘP", "PROGRESS"), ("SKRZYNKI", "CHESTS"), ("TUTAJ", "HERE"), ("LOKACJA", "AREA"), ("SKRZYNKI TUTAJ", "CHESTS HERE"),
    ("UMIEJĘTNOŚCI", "ABILITIES"), ("MOCE", "POWERS"), ("ZAKLĘCIA", "SPELLS"), ("CZAS", "TIME"), ("Czas gry", "Play time"),
    ("OSTATNIO DOSTAŁEŚ", "RECENTLY RECEIVED"), ("OSTATNIO WYSŁAŁEŚ", "RECENTLY SENT"), ("DOSTAŁEŚ", "RECEIVED"),
    ("WYSŁAŁEŚ", "SENT"), ("ŁUPY", "LOOT"), ("WYSŁANE", "SENT"), ("Otwarte skrzynki", "Opened chests"),
    ("wszystkie!", "all done!"), ("WSZYSTKO ZEBRANE!", "ALL COLLECTED!"), ("CZYSTO", "CLEAR"),
    ("masz", "got it"), ("brak", "missing"), ("otwarta", "opened"), ("czeka", "waiting"), ("CZEKA", "WAITING"),
    ("USTAWIENIA", "SETTINGS"), ("OPCJE", "OPTIONS"), ("PANEL", "PANEL"), ("UŁATWIENIA", "QUALITY OF LIFE"),
    ("TRACKER", "TRACKER"), ("HISTORIA", "HISTORY"), ("HINTY", "HINTS"),
    ("Zakładka", "Tab"), ("Wygląd", "Style"), ("Postęp skrzynek", "Chest progress"), ("Skrzynki w okolicy", "Chests nearby"),
    ("Umiejętności", "Abilities"), ("Otrzymane itemy", "Received items"), ("Wysłane itemy", "Sent items"),
    ("Powiadomienia", "Notifications"), ("Długość list", "List length"), ("Róg ekranu", "Screen corner"),
    ("Wielkość", "Size"), ("Krycie", "Opacity"), ("TAK", "ON"), ("NIE", "OFF"),
    ("Papier", "Paper"), ("Komiks", "Comic"), ("lewy górny", "top left"), ("prawy górny", "top right"),
    ("lewy dolny", "bottom left"), ("prawy dolny", "bottom right"), ("mała", "small"), ("normalna", "normal"),
    ("duża", "large"), ("lekkie", "light"), ("normalne", "normal"), ("pełne", "solid"),
    ("Lista skrzynek w okolicy", "List nearby chests"), ("Kopie zapisów (10)", "Save backups (10)"),
    ("Przypominaj o zapisie", "Save reminder"), ("Dźwięk przy itemie", "Item sound"), ("Licznik czasu gry", "Play timer"),
    ("Wycisz po alt-tabie", "Mute on alt-tab"), ("Dłuższe powiadomienia", "Longer notifications"),
    ("Następne", "Next"), ("(pusto)", "(empty)"), ("jeszcze raz!", "click again!"), ("Znajomi", "Friends"), ("Questy", "Quests"),
    ("Klik albo PageUp/Down + Home", "Click or PageUp/Down + Home"), ("Insert: zamknij   Delete: ukryj", "Insert: close   Delete: hide"),
    ("Insert: zamknij, Delete: ukryj", "Insert: close, Delete: hide"), ("Insert zamknij, Delete ukryj", "Insert close, Delete hide"),
    ("Klik / PgUp PgDn + Home", "Click / PgUp PgDn + Home"),
    ("Ile pokazywać", "Show"), ("nic", "nothing"), ("mało", "little"), ("dużo", "a lot"), ("Panel", "Panel"), ("Ułatwienia", "Extras"),
    ("Tracker", "Tracker"), ("Historia", "History"), ("Hinty", "Hints"), ("Ekipa", "Team"), ("↑↓ wybór   ←→ karta   Enter   Esc", "↑↓ select   ←→ tab   Enter   Esc"),
    ("WYGLĄD", "LOOK"), ("CO POKAZYWAĆ", "WHAT TO SHOW"), ("Panel na ekranie", "On-screen panel"), ("Otrzymane itemy", "Received items"),
    ("Ostatnie rzeczy", "Recent items"), ("GRA", "GAME"), ("REJONY", "REGIONS"), ("CO DOSTAŁEŚ", "WHAT YOU GOT"),
    ("POPROŚ O PODPOWIEDŹ", "ASK FOR A HINT"), ("Stan drużyny", "Team status"),
    ("Klik albo ↑↓ Enter   ←→ karta   Spacja: zębatka   Insert: zamknij", "Click or ↑↓ Enter   ←→ tab   Space: gear   Insert: close"),
    ("Kupione!", "Bought!"), ("Dokupione!", "Bought another!"), ("Wyprzedane - oddaję kasę", "Sold out - money returned"),
    ("W skrzynce jeszcze: mała mikstura zdrowia", "Also in the chest: small health potion"), ("Status", "Status"), ("RAPORT", "REPORT"), ("DO KUPIENIA", "FOR SALE"), ("gdzie?", "where?"), ("Klik w panel otwiera menu", "Click the panel to open the menu"), ("Zadania", "Quests"), ("Efekty", "Effects"), ("CO TERAZ ZROBIĆ", "WHAT TO DO NOW"), ("EFEKTY W WALCE", "COMBAT EFFECTS"), ("Tempo walki", "Combat speed"), ("Szybsze wczytywanie", "Faster loading"), ("Cel zadania na panelu", "Quest objective on panel"), ("Ulepszenia", "Upgrades"), ("STRAP-ONY I NASZYWKI", "STRAP-ONS AND PATCHES"), ("Licznik obrażeń w walce", "Damage meter"), ("OBRAŻENIA", "DAMAGE"), ("Ostatni cios", "Last hit"), ("Zadane w walce", "Dealt"), ("Otrzymane", "Taken"), ("Wróg", "Enemy"), ("Okno bez ramek", "Borderless window"), ("Scenki: pomiń kliknięciem", "Cutscenes: tap to skip"), ("Schowaj panel w walce", "Hide panel in combat"), ("Auto-equip ponad poziom", "Auto-equip above level"), ("Auto-equip: blokuj zmiany", "Auto-equip: lock gear"), ("Auto-equip: broń", "Auto-equip: weapons"), ("Auto-equip: pancerz", "Auto-equip: armour"), ("Zakładaj najmocniejsze", "Wear the strongest"), ("Auto-equip", "Auto-equip"), ("WALKA", "COMBAT"), ("Druga szansa w walce", "Second chance"), ("Nieśmiertelność w walce", "God mode"), ("Bonus na start walki", "Opening boost"), ("Bonus na start walki!", "Opening boost!"), ("Druga szansa!", "Second chance!"), ("Klucze", "Keys"), ("PRZEDMIOTY FABULARNE", "STORY ITEMS"), ("Skrzynki", "Chests"), ("Język", "Language"), ("SKLEP", "SHOP"), ("EKIPA", "TEAM"), ("Odśwież", "Refresh"), ("kupione", "bought"), ("Sklep", "Shop"), ("Chinpokomony", "Chinpokomon"),
];

const PREFIXES: &[(&str, &str)] = &[
    ("zostało ", "left "), ("ZOSTAŁO ", "LEFT: "), ("Ułatwienia (", "Extras ("), ("Historia (", "History ("),
    ("Wysłano: ", "Sent: "), ("W skrzynce jeszcze: ", "Also in the chest: "),
];

pub fn tr(text: &str) -> String {
    if !ENGLISH.load(Relaxed) {
        return text.to_string();
    }
    if let Some((_, en)) = WORDS.iter().find(|(pl, _)| *pl == text) {
        return en.to_string();
    }
    match PREFIXES.iter().find_map(|(pl, en)| text.strip_prefix(pl).map(|rest| (en, rest))) {
        Some((en, rest)) => format!("{en}{}", rest.replace(" Z ", " OF ")),
        None => text.to_string(),
    }
}
