//! Wyglądy panelu. Kolory w formacie GDI (0x00BBGGRR).

pub const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | g << 8 | b << 16 }

pub struct Theme {
    pub shadow: u32,
    pub paper: u32,
    pub paper_dark: u32,
    pub highlight: u32,
    pub header: u32,
    pub header_line: u32,
    pub ink: u32,
    pub faded: u32,
    pub cream: u32,
    pub gold: u32,
    pub title: u32,
    pub outline: u32,
    pub ribbon: u32,
    pub ribbon_text: u32,
    pub red: u32,
    pub green: u32,
    pub blue: u32,
    pub toast: u32,
    pub toast_text: u32,
    pub bar: u32,
    /// o ile pikseli "krzywe" są brzegi, przesunięcie cienia, ścięcie rogów
    pub jitter: i32,
    pub depth: i32,
    pub chamfer: i32,
    pub grain: bool,
    pub stick: bool,
    pub fonts: [&'static str; 3],
}

/// Nazwy wyglądów do menu. Układ "Komiks" i "Retro RPG" mają własne pliki.
pub const NAMES: [&str; 4] = ["Papier", "Komiks", "Retro RPG", "Minimal"];

/// Kolory i czcionki wyglądu "Papier".
pub const PAPER_THEME: Theme = Theme {
        shadow: rgb(24, 18, 14), paper: rgb(236, 219, 176), paper_dark: rgb(214, 192, 142),
        highlight: rgb(255, 214, 92), header: rgb(104, 64, 36), header_line: rgb(150, 100, 56), ink: rgb(48, 32, 20),
        faded: rgb(122, 100, 72), cream: rgb(255, 244, 214), gold: rgb(255, 204, 62), title: rgb(255, 204, 62),
        outline: rgb(24, 18, 14), ribbon: rgb(166, 42, 38), ribbon_text: rgb(255, 244, 214), red: rgb(166, 42, 38),
        green: rgb(52, 128, 62), blue: rgb(46, 84, 150), toast: rgb(250, 250, 246), toast_text: rgb(48, 32, 20),
        bar: rgb(150, 100, 56), jitter: 2, depth: 4, chamfer: 0, grain: true, stick: true,
        fonts: ["Georgia", "Palatino Linotype", "Georgia"],
    };
