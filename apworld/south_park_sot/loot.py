"""Usuwa zwykły łup ze skrzynek: kładzie w data\\ kopię tabeli łupu z zerową liczbą przedmiotów.
Archiwum gry zostaje nietknięte."""
import mmap
import os
import re
import struct

ENTRY = "global\\loot_system\\loot_templates.ogd"
TARGET = os.path.join("data", "global", "loot_system", "loot_templates.ogd")
MARKER = "sp_ap_loot.txt"
#: tylko zwykłe skrzynki; questowe i specjalne (inne nazwy) zostają
try:
    from .quest import QUEST_CHESTS
except ImportError:  # testy ładują ten plik bez pakietu
    QUEST_CHESTS = frozenset()

GENERIC = re.compile(r"chest_(t\d|n)_\d{5}_\d\d")


def read_entry(archive: str, wanted: str) -> bytes:
    with open(archive, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
        magic, _, _, _, toc, count = struct.unpack_from("<4sHHIQI", m, 0)
        if magic != b"OAF!":
            raise ValueError("to nie jest archiwum gry")
        index = m[toc:].split(b"\0").index(wanted.encode())
        _, offset, size = struct.unpack_from("<IQQ", m, 0x18 + 20 * index)
        return m[offset:offset + size]


def emptied(table: bytes, chests: set) -> tuple:
    data, changed = bytearray(table), 0
    for match in re.finditer(rb"\x20\0\0\0(chest_[A-Za-z0-9_]+)\0", table):
        name = match.group(1).decode()
        if name not in chests or name in QUEST_CHESTS or not GENERIC.fullmatch(name):
            continue
        at = match.start() + 4 + 32  # za 32-bajtowym polem nazwy
        one, a, b, _, _, _, count, _ = struct.unpack_from("<fiiIIIII", table, at)
        if (one, a, b) != (1.0, -1, -1) or count > 60:
            raise ValueError(f"nieznany układ tabeli łupu przy {name}")
        struct.pack_into("<I", data, at + 24, 0)
        changed += 1
    return bytes(data), changed


def stocked(table: bytes, spots: list, hashes: list) -> bytes:
    """Wstawia atrapy do sklepów: w wybranej pozycji asortymentu podmienia przedmiot.
    Nagłówek 827 rekordów po 76 bajtów od 173484, pozycje po 48 bajtów od 22716."""
    data, wanted = bytearray(table), {}
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        _, _, length, width = struct.unpack_from("<4I", table, record)
        if width == 32 and length < 32:
            wanted[table[record + 16:record + 16 + length].decode("latin1")] = record
    for (store, position), token in zip(spots, hashes):
        record = wanted[store]
        first, count = struct.unpack_from("<2I", table, record + 68)
        entry = 22716 + 48 * (first // 4 + position)
        if position >= count or struct.unpack_from("<I", table, entry + 4)[0] != 0x42C80000:
            raise ValueError(f"nieznany układ sklepu {store}")
        struct.pack_into("<I", data, entry + 16, token)
    return bytes(data)


def restocked(table: bytes, gear: list) -> bytes:
    """Sklepy po losowaniu. `gear` to (sklep, pozycja, skrót nowego sprzętu albo 0 = usuń pozycję).
    Przesuwamy tylko treść pozycji (bajty 4-31) i zmniejszamy licznik sklepu."""
    data, wanted = bytearray(table), {}
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        _, _, length, width = struct.unpack_from("<4I", table, record)
        if width == 32 and length < 32:
            wanted[table[record + 16:record + 16 + length].decode("latin1")] = record
    stores = {}
    for store, position, item in gear:
        stores.setdefault(store, {})[position] = item
    for store, changes in stores.items():
        record = wanted[store]
        first, count = struct.unpack_from("<2I", table, record + 68)
        kept = []
        for position in range(count):
            entry = 22716 + 48 * (first // 4 + position)
            body = bytearray(table[entry + 4:entry + 32])
            if position in changes:
                if not changes[position]:
                    continue
                if struct.unpack_from("<I", body, 0)[0] != 0x42C80000:
                    raise ValueError(f"nieznany układ sklepu {store}")
                struct.pack_into("<I", body, 12, changes[position])
            kept.append(body)
        for position, body in enumerate(kept):
            entry = 22716 + 48 * (first // 4 + position)
            data[entry + 4:entry + 32] = body
        struct.pack_into("<I", data, record + 72, len(kept))
    return bytes(data)


def cheap_outfits(blueprints: bytes) -> list:
    """(skrót, nowa cena) dla strojów, które gra każe założyć w zadaniach."""
    try:
        from .gear_data import HASH
        from .keys import OUTFITS
    except ImportError:  # testy ładują ten plik bez pakietu
        return []
    wanted = {HASH[name] for name in OUTFITS if name in HASH}
    found = []
    for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
        at = 22376 + 88 * i
        item = struct.unpack_from("<I", blueprints, at)[0]
        if item in wanted:
            found.append((item, max(1, struct.unpack_from("<I", blueprints, at + 12)[0] // 10)))
    return found


def priced(blueprints: bytes, prices: dict) -> bytes:
    """Ustawia ceny atrap. Rekordy przedmiotów: 88 bajtów od 22376, skrót na początku, cena pod +12."""
    data, missing = bytearray(blueprints), dict(prices)
    for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
        at = 22376 + 88 * i
        item = struct.unpack_from("<I", blueprints, at)[0]
        if item in missing:
            struct.pack_into("<I", data, at + 12, missing.pop(item))
    if missing:
        raise ValueError("w tabeli przedmiotów brakuje atrap")
    return bytes(data)


BLUEPRINTS = "global\\loot_system\\generated_item_blueprints.ogd"
BLUEPRINTS_TARGET = os.path.join("data", "global", "loot_system", "generated_item_blueprints.ogd")


def renamed(strings: bytes, names: dict) -> bytes:
    """Podmienia napisy w tabeli .std: nowy tekst dopisujemy na końcu i przestawiamy wskaźnik."""
    data = bytearray(strings)
    missing = dict(names)
    for i in range(struct.unpack_from("<I", strings, 6)[0]):
        at = 10 + 36 * i
        number = struct.unpack_from("<I", strings, at)[0]
        if number in missing:
            text = missing.pop(number)
            raw = text.encode("utf-8")
            struct.pack_into("<I", data, at + 4, len(text))
            struct.pack_into("<I", data, at + 12, len(raw))
            struct.pack_into("<I", data, at + 20, len(data))
            data += raw + b"\0"
    if missing:
        raise ValueError("w tabeli napisów brakuje pozycji sklepowych")
    return bytes(data)


STRINGS = "global\\strings\\generated_items.std"
LANGUAGES = ("pl", "en", "de", "fr", "es", "it", "ru", "pt", "cz", "ja")


def languages(game_dir: str) -> list:
    """Języki tekstów, które ta kopia gry ma (data_localized_XX.oaf); polski pierwszy."""
    return [code for code in LANGUAGES if os.path.exists(os.path.join(game_dir, f"data_localized_{code}.oaf"))]


def strings_target(game_dir: str, code: str) -> str:
    return os.path.join(game_dir, f"data_{code}", "global", "strings", "generated_items.std")




def apply(game_dir: str, enabled: bool, chests: set, offers: list = (), gear: list = ()) -> str:
    """Układa podmienione pliki w data\\: puste skrzynki i towar w sklepach (z nazwami). `offers` to lista
    (skrót atrapy, id nazwy, id opisu, nazwa, opis, cena, numer miejsca). Zwraca komunikat, jeśli coś się zmieniło."""
    target, marker = os.path.join(game_dir, TARGET), os.path.join(game_dir, MARKER)
    names_targets = [strings_target(game_dir, code) for code in LANGUAGES]
    prices_target = os.path.join(game_dir, BLUEPRINTS_TARGET)
    ours = os.path.exists(marker)
    if os.path.exists(target) and not ours:
        return "W data\\ jest już inna tabela łupu (inny mod?) - nie ruszam." if enabled or offers or gear else ""
    if not enabled and not offers and not gear:
        if not ours:
            return ""
        for path in (target, *names_targets, prices_target, marker):
            if os.path.exists(path):
                os.remove(path)
        return "Przywróciłem zwykły łup i sklepy. Jeśli gra jest włączona, uruchom ją ponownie."

    table = read_entry(os.path.join(game_dir, "data_archive.oaf"), ENTRY)
    changed = 0
    if enabled:
        table, changed = emptied(table, chests)
    files = {}
    if offers:
        from .quest import SPOTS
        table = stocked(table, [SPOTS[o[6]] for o in offers], [o[0] for o in offers])
        names = {}
        for _, name_id, text_id, name, text, _, _ in offers:
            names[name_id], names[text_id] = name, text
        # nazwy podmieniamy w każdym języku, który jest w tej kopii gry
        for code in languages(game_dir):
            texts = read_entry(os.path.join(game_dir, f"data_localized_{code}.oaf"), STRINGS)
            files[strings_target(game_dir, code)] = renamed(texts, names)
    if gear:
        table = restocked(table, gear)  # po atrapach, bo zmienia numery pozycji
    files[target] = table
    # Stroje z zadań kosztują dziesiątą część: gra każe je kupić, a ze skrzynek wpada teraz mniej kasy.
    blueprints = read_entry(os.path.join(game_dir, "data_archive.oaf"), BLUEPRINTS)
    prices = dict(cheap_outfits(blueprints))
    prices.update({o[0]: o[5] for o in offers})
    files[prices_target] = priced(blueprints, prices)
    if all(os.path.exists(p) and open(p, "rb").read() == data for p, data in files.items()):
        return ""
    with open(marker, "w") as f:
        f.write("pliki w data podmienione przez South Park Archipelago\n")
    for path, data in files.items():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)
    if not offers:
        for path in names_targets:
            if os.path.exists(path):
                os.remove(path)
    parts = []
    if gear:
        parts.append("przelosowałem sprzęt w sklepach")
    if changed:
        parts.append(f"usunąłem zwykły łup z {changed} skrzynek")
    if offers:
        parts.append(f"wstawiłem {len(offers)} rzeczy do sklepów")
    return ("Gotowe: " + " i ".join(parts) + ". Jeśli gra jest włączona, uruchom ją ponownie.").replace("Gotowe: u", "Gotowe: U").replace("Gotowe: w", "Gotowe: W")
