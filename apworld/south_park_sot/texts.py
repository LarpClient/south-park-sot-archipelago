"""Polskie teksty prosto z plików gry: cele zadań i opisy efektów w walce."""
import re
import struct


def lookup3(name: str) -> int:
    """Skrót nazwy używany przez grę (Bob Jenkins "hashbig", ziarno 42)."""
    mask = 0xFFFFFFFF
    data = name.lower().replace("\\", "/").encode("latin1", "replace")
    a = b = c = (0xDEADBEEF + len(data) + 42) & mask

    def rot(x, k):
        return ((x << k) | (x >> (32 - k))) & mask

    def word(chunk):
        return int.from_bytes(chunk.ljust(4, b"\0"), "big")

    while len(data) > 12:
        a, b, c = (a + word(data[0:4])) & mask, (b + word(data[4:8])) & mask, (c + word(data[8:12])) & mask
        a = ((a - c) ^ rot(c, 4)) & mask
        c = (c + b) & mask
        b = ((b - a) ^ rot(a, 6)) & mask
        a = (a + c) & mask
        c = ((c - b) ^ rot(b, 8)) & mask
        b = (b + a) & mask
        a = ((a - c) ^ rot(c, 16)) & mask
        c = (c + b) & mask
        b = ((b - a) ^ rot(a, 19)) & mask
        a = (a + c) & mask
        c = ((c - b) ^ rot(b, 4)) & mask
        b = (b + a) & mask
        data = data[12:]
    if data:
        a, b, c = (a + word(data[0:4])) & mask, (b + word(data[4:8])) & mask, (c + word(data[8:12])) & mask
        c = ((c ^ b) - rot(b, 14)) & mask
        a = ((a ^ c) - rot(c, 11)) & mask
        b = ((b ^ a) - rot(a, 25)) & mask
        c = ((c ^ b) - rot(b, 16)) & mask
        a = ((a ^ c) - rot(c, 4)) & mask
        b = ((b ^ a) - rot(a, 14)) & mask
        c = ((c ^ b) - rot(b, 24)) & mask
    return c


def strings(table: bytes) -> list:
    """Tabela .std -> lista (numer, tekst) w kolejności z pliku."""
    out = []
    for i in range(struct.unpack_from("<I", table, 6)[0]):
        entry = struct.unpack_from("<9I", table, 10 + 36 * i)
        out.append((entry[0], table[entry[5]:entry[5] + entry[3]].decode("utf-8", "replace")))
    return out


def objective(records: bytes, texts: dict, name: str):
    """(tytuł, opis) celu o wewnętrznej nazwie z gry albo None."""
    at = records.find(struct.pack("<I", lookup3(name)))
    while at >= 0:
        if at + 52 <= len(records):
            title, description = struct.unpack_from("<2I", records, at + 44)
            if title in texts:
                return texts[title], texts.get(description, "")
        at = records.find(struct.pack("<I", lookup3(name)), at + 1)
    return None


def effects(entries: list) -> list:
    """Pary (nazwa efektu, opis): w tabeli opis stoi zaraz za nazwą i kończy się kropką."""
    found, seen, i = [], set(), 0
    while i + 1 < len(entries):
        name, text = entries[i][1].strip(), entries[i + 1][1].strip()
        if name and len(name) < 40 and name[-1] not in ".!?" and text.endswith((".", "!")) and len(text) > len(name):
            if name not in seen:
                seen.add(name)
                found.append((name, text))
            i += 2
        else:
            i += 1
    return found


#: początek nazwy w grze -> co robi (polski opis, czy wartość to ułamek)
EFFECTS = (
    ("so_armor_pierce", "przebija pancerz", False), ("so_blocking", "lepsze blokowanie", True),
    ("so_dmg", "obrażenia", False), ("so_fire", "ogień", False), ("so_frost", "mróz", False),
    ("so_gross_out", "obrzydzenie", False), ("so_shock", "elektryczność", False), ("so_vamp", "wysysanie życia", False),
    ("so_jagged", "krwawienie", False), ("so_rend", "rozrywa pancerz", False), ("so_shield_smash", "rozbija tarcze", False),
    ("so_sharp", "ostrość (obrażenia)", True), ("so_daze", "oszołomienie", False), ("so_numb", "odrętwienie", False),
    ("so_weaken", "osłabienie", False), ("so_power_gain", "szybsze ładowanie mocy", False),
    ("patch_ability_strength", "siła umiejętności", True), ("patch_armor", "pancerz", False),
    ("patch_bonus_dmg_1hs", "broń jednoręczna", True), ("patch_bonus_dmg_2hs", "broń dwuręczna", True),
    ("patch_bonus_dmg_bow", "łuk", True), ("patch_bonus_dmg_gun", "broń palna", True),
    ("patch_bonus_dmg_throw", "rzucane", True), ("patch_bonus_fire", "obrażenia od ognia", True),
    ("patch_bonus_frost", "obrażenia od mrozu", True), ("patch_bonus_gross", "obrażenia od obrzydzenia", True),
    ("patch_bonus_shock", "obrażenia elektryczne", True), ("patch_hp", "życie", True),
    ("patch_life_drain", "wysysanie życia", False), ("patch_max_pp", "maksymalne PP", False),
    ("patch_melee_dmg", "obrażenia wręcz", False), ("patch_penny_pincher", "więcej kasy", True),
    ("patch_ranged_dmg", "obrażenia z dystansu", False), ("patch_recovery", "lepsze leczenie", False),
    ("patch_regen", "regeneracja", False), ("patch_thorns", "kolce (oddaje obrażenia)", False),
    ("patch_vengeance", "zemsta", True), ("patch_pp_regen", "regeneracja PP", False),
    ("patch_pg_", "premia do Perfect Guard", False), ("patch_se_soc", "wzmocnienie na start", False),
)


def records(properties: bytes) -> dict:
    """Nazwa właściwości -> jej liczba (np. so_shock_100 -> 100.0)."""
    found = {}
    for match in re.finditer(rb"\x20\0\0\0((?:so|patch)_[A-Za-z0-9_]{2,27})\0", properties):
        at = match.start() - 8
        name = match.group(1).decode()
        if name not in found and at + 52 <= len(properties):
            found[name] = struct.unpack_from("<f", properties, at + 48)[0]
    return found


def effect_text(name: str, value: float) -> str:
    for prefix, text, fraction in EFFECTS:
        if name.startswith(prefix):
            if fraction and value:
                return f"+{round(value * 100)}% {text}"
            return f"+{value:g} {text}" if value else text
    return ""


def upgrades(properties: bytes, blueprints: bytes, names: dict) -> list:
    """(rodzaj, nazwa w grze, efekt, cena) dla strap-onów i naszywek, które mają polską nazwę."""
    items = {struct.unpack_from("<I", blueprints, 22376 + 88 * i)[0]: struct.unpack_from("<22I", blueprints, 22376 + 88 * i)
             for i in range(struct.unpack_from("<I", blueprints, 44)[0])}
    out = []
    for name, value in records(properties).items():
        record = items.get(lookup3(name))
        effect = effect_text(name, value)
        if record and effect and record[5] in names:
            kind = "Strap-on" if name.startswith("so_") else "Naszywka"
            out.append((kind, names[record[5]], effect, record[3]))
    # ten sam rodzaj efektu obok siebie, mocniejsze niżej
    return sorted(out, key=lambda row: (row[0], row[2].lstrip("+0123456789.% "), row[3]))
