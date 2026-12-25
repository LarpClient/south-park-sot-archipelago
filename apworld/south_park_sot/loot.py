"""Usuwa zwykły łup ze skrzynek: kładzie w data\\ kopię tabeli łupu z zerową liczbą przedmiotów.
Archiwum gry zostaje nietknięte."""
import mmap
import os
import random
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


#: rodzaje łupu z przeciwników, które znikają: graty, ozdoby, sprzęt i naszywki. Kasa (2), mikstury (10)
#: i przedmioty z zadań (24, 32) wypadają jak zwykle.
ENEMY_JUNK = frozenset({1, 3, 4, 5, 8, 14, 16, 22, 23, 25, 26, 27, 28})
NOTHING = 0xDEADBF19


def item_types(blueprints: bytes, bases: bytes) -> dict:
    """skrót przedmiotu -> jego rodzaj"""
    kinds = {}
    for i in range(struct.unpack_from("<I", bases, 44)[0]):
        record = struct.unpack_from("<22I", bases, 65816 + 88 * i)
        kinds[record[0]] = record[2]
    types = {}
    for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
        record = struct.unpack_from("<22I", blueprints, 22376 + 88 * i)
        types[record[0]] = kinds.get(record[4], kinds.get(record[0]))
    return types


def money_items(blueprints: bytes, types: dict) -> dict:
    """wartość w dolarach -> skrót przedmiotu-kasy (rodzaj 2; wartość to jego cena)"""
    found = {}
    for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
        item, _, _, value = struct.unpack_from("<4I", blueprints, 22376 + 88 * i)
        if types.get(item) == 2:
            found.setdefault(value, item)
    return found


#: mikstura, którą na pewno sprzedają sklepy - na jej wzór przerabiamy atrapy
SHELF_ITEM = "item_health_potion_sm"


def as_potions(blueprints: bytes, tokens: set, template: int) -> bytes:
    """Sklepy w grze nie pokazują "śmieci", a atrapy to śmieci. Dostają więc wszystko od mikstury
    poza własnym skrótem, ceną, nazwą i opisem - i stoją na półce z miksturami."""
    data, records = bytearray(blueprints), {}
    for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
        record = 22376 + 88 * i
        records[struct.unpack_from("<I", blueprints, record)[0]] = record
    if template not in records:
        raise ValueError("brak mikstury-wzoru w bazie przedmiotów")
    source = blueprints[records[template]:records[template] + 88]
    for token in tokens:
        record = records.get(token)
        if record is None:
            continue
        for field in range(1, 22):
            if field not in (3, 5, 6):
                data[record + 4 * field:record + 4 * field + 4] = source[4 * field:4 * field + 4]
    return bytes(data)


BASES_TARGET = os.path.join("data", "global", "loot_system", "base_item_blueprints.ogd")
ICON_TARGET = os.path.join("data", "gui", "ic_item_lost_ring.tga")


def quiet_enemies(table: bytes, types: dict) -> bytes:
    """Tabele łupu przeciwników (enc_*): graty i sprzęt zamienia na "nic"."""
    data = bytearray(table)
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        _, _, length, width = struct.unpack_from("<4I", table, record)
        if width != 32 or length >= 32 or table[record + 16:record + 20] != b"enc_":
            continue
        first, count = struct.unpack_from("<2I", table, record + 68)
        for position in range(count if count < 200 else 0):
            at = 22716 + 48 * (first // 4 + position) + 16
            if at + 4 <= 173484 and types.get(struct.unpack_from("<I", table, at)[0]) in ENEMY_JUNK:
                struct.pack_into("<I", data, at, NOTHING)
    return bytes(data)


BASES = "global\\loot_system\\base_item_blueprints.ogd"


def scrubbed(table: bytes, tokens: set, filler: int) -> bytes:
    """Atrapy (sklepy, etykiety) to prawdziwe graty z gry - usuwamy je z całego łupu poza sklepami,
    inaczej znaleziony grat nazywałby się jak rzecz z Archipelago i mod by go zabrał."""
    data = bytearray(table)
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        _, _, length, width = struct.unpack_from("<4I", table, record)
        if width == 32 and length < 32 and table[record + 16:record + 22] == b"store_":
            continue
        first, count = struct.unpack_from("<2I", table, record + 68)
        for position in range(count if count < 200 else 0):
            at = 22716 + 48 * (first // 4 + position) + 16
            if at + 4 <= 173484 and struct.unpack_from("<I", table, at)[0] in tokens:
                struct.pack_into("<I", data, at, filler)
    return bytes(data)


def labelled(table: bytes, types: dict, contents: dict, moved: set = frozenset(), placed: set = None,
             extras: dict = None) -> bytes:
    """W skrzynce leży rzecz z Archipelago (przedmiot albo etykieta), dorzucone drobiazgi z `extras` i rzeczy
    z zadań, których nie losujemy. Miejsca po starej zawartości wszystkich skrzynek dzielimy na nowo, bo
    część miała tylko jedno. `placed` zbiera obsłużone skrzynki; `moved`: (skrzynka, pozycja) poszło gdzie indziej."""
    data = bytearray(table)
    chests, runs = [], []
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        _, _, length, width = struct.unpack_from("<4I", table, record)
        name = table[record + 16:record + 16 + length].decode("latin1") if width == 32 and length < 32 else ""
        if name not in contents:
            continue
        first, count = struct.unpack_from("<2I", table, record + 68)
        if not 0 < count < 200:
            continue
        keep = []
        for position in range(count):
            at = 22716 + 48 * (first // 4 + position)
            if (name, position) not in moved and types.get(struct.unpack_from("<I", table, at + 16)[0]) in (24, 32):
                keep.append(table[at:at + 48])
        start = 22716 + 48 * (first // 4)
        chests.append((name, record, table[start:start + 48], keep))
        runs.append([first // 4, count])
    runs.sort()
    joined = []  # wolne odcinki wpisów: [pierwszy, ile]
    for first, count in runs:
        if joined and joined[-1][0] + joined[-1][1] == first:
            joined[-1][1] += count
        else:
            joined.append([first, count])
    spare = sum(count for _, count in joined) - sum(1 + len(keep) for *_, keep in chests)
    wanted = []
    for name, record, template, keep in chests:
        bonus = list((extras or {}).get(name, ()))[:max(spare, 0)]
        spare -= len(bonus)
        items = [contents[name], *bonus]
        bodies = [template[:4] + struct.pack("<IIIIiiI", 0x42C80000, 1, 0, item, -1, -1, 0) + template[32:]
                  for item in items] + keep
        wanted.append((name, record, bodies))
    for name, record, bodies in sorted(wanted, key=lambda row: -len(row[2])):
        while True:
            fits = [run for run in joined if run[1] >= len(bodies)]
            if fits or len(bodies) <= 1:
                break
            bodies = bodies[:-1]  # poszatkowane miejsce: ta skrzynka dostaje o drobiazg mniej
        if not fits:
            continue
        run = min(fits, key=lambda r: r[1])
        first = run[0]
        run[0] += len(bodies)
        run[1] -= len(bodies)
        for position, body in enumerate(bodies):
            at = 22716 + 48 * (first + position)
            data[at:at + 48] = struct.pack("<I", position) + body[4:]
        struct.pack_into("<2I", data, record + 68, first * 4, len(bodies))
        if placed is not None:
            placed.add(name)
    return bytes(data)


#: dorzucane do skrzynek: zwykłe graty (na sprzedaż) i mikstury, które i tak leżą w łupie tej gry
BONUS_TYPES = (1, 10)


def bonus_items(table: bytes, types: dict, tokens: set) -> list:
    found = set()
    for i in range(struct.unpack_from("<I", table, 44)[0]):
        record = 173484 + 76 * i
        first, count = struct.unpack_from("<2I", table, record + 68)
        for position in range(count if count < 200 else 0):
            item = struct.unpack_from("<I", table, 22716 + 48 * (first // 4 + position) + 16)[0]
            if types.get(item) in BONUS_TYPES and item not in tokens:
                found.add(item)
    return sorted(found)


def bonuses(chests: list, items: list, types: dict, salt: str, most: int = 2) -> dict:
    """skrzynka -> od 0 do `most` różnych drobiazgów; ta sama rozgrywka losuje to samo"""
    potions = [item for item in items if types.get(item) == 10]
    junk = [item for item in items if types.get(item) != 10]
    found = {}
    for chest in chests:
        rng = random.Random(f"{salt}:{chest}")
        picked = []
        for _ in range(rng.randrange(most + 1)):
            pool = potions if potions and (rng.random() < 0.4 or not junk) else junk
            if pool:
                picked.append(rng.choice(pool))
        found[chest] = list(dict.fromkeys(picked))
    return found


def cheap_outfits(blueprints: bytes) -> list:
    """(skrót, nowa cena) dla strojów, które gra każe założyć w zadaniach."""
    try:
        from .gear_data import HASH
        from .keys import OUTFITS
    except ImportError:  # testy ładują ten plik bez pakietu
        return []
    wanted = {HASH[name] for name in (*OUTFITS, "costume_hazmat_helmet_t01") if name in HASH}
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




def apply(game_dir: str, enabled: bool, chests: set, offers: list = (), gear: list = (),
          quiet: bool = False, labels: list = (), placed: set = None, salt: str = "", extra: int = 2) -> str:
    """Układa podmienione pliki w data\\: puste skrzynki i towar w sklepach (z nazwami). `offers` to lista
    (skrót atrapy, id nazwy, id opisu, nazwa, opis, cena, numer miejsca). Zwraca komunikat, jeśli coś się zmieniło."""
    target, marker = os.path.join(game_dir, TARGET), os.path.join(game_dir, MARKER)
    names_targets = [strings_target(game_dir, code) for code in LANGUAGES]
    prices_target = os.path.join(game_dir, BLUEPRINTS_TARGET)
    bases_target, icon_target = os.path.join(game_dir, BASES_TARGET), os.path.join(game_dir, ICON_TARGET)
    ours = os.path.exists(marker)
    if os.path.exists(target) and not ours:
        return "W data\\ jest już inna tabela łupu (inny mod?) - nie ruszam." if enabled or offers or gear else ""
    if not enabled and not offers and not gear and not quiet and not labels:
        if not ours:
            return ""
        for path in (target, *names_targets, prices_target, bases_target, icon_target, marker):
            if os.path.exists(path):
                os.remove(path)
        return "Przywróciłem zwykły łup i sklepy. Jeśli gra jest włączona, uruchom ją ponownie."

    table = read_entry(os.path.join(game_dir, "data_archive.oaf"), ENTRY)
    changed = 0
    archive = os.path.join(game_dir, "data_archive.oaf")
    types = {}
    if quiet or labels:
        types = item_types(read_entry(archive, BLUEPRINTS), read_entry(archive, BASES))
    tokens = set()
    if offers or labels:
        from .labels import LABELS
        from .shop import FILLER_HASH, TOKENS
        tokens = {row[1] for row in LABELS} | {row[1] for row in TOKENS}
    if enabled and not labels:
        table, changed = emptied(table, chests)
    if quiet:
        table = quiet_enemies(table, types)
    if tokens:
        table = scrubbed(table, tokens, FILLER_HASH)
    if labels:
        contents = {row[0]: row[1] for row in labels}
        moved = {(store, position) for store, position, item in gear if not item and store in contents}
        # prawdziwe przedmioty (bez nazwy do podmiany): kasa to przedmiot o tej wartości z gry
        cash = money_items(read_entry(archive, BLUEPRINTS), types)
        for chest, item in list(contents.items()):
            if isinstance(item, tuple):  # ("cash", kwota)
                contents[chest] = cash[min(cash, key=lambda value: (abs(value - item[1]), value))]
        extras = bonuses(sorted(contents), bonus_items(table, types, tokens), types, salt, extra)
        table = labelled(table, types, contents, moved, placed, extras)
        gear = [row for row in gear if row[0] not in contents]
    files = {}
    names = {}
    if offers:
        from .quest import SPOTS
        table = stocked(table, [SPOTS[o[6]] for o in offers], [o[0] for o in offers])
        for _, name_id, text_id, name, text, _, _ in offers:
            names[name_id], names[text_id] = name, text
    for _, _, name_id, text_id, name, text in labels:
        if name_id is not None:
            names[name_id], names[text_id] = name, text
    if names:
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
    prices.update({row[1]: 0 for row in labels if row[2] is not None})
    table_items = priced(blueprints, prices)
    if offers:
        from .texts import lookup3
        table_items = as_potions(table_items, {o[0] for o in offers}, lookup3(SHELF_ITEM))
    # rzeczy z Archipelago w skrzynkach mają archipelagową ikonkę
    stickers = [row[1] for row in labels if row[2] is not None]
    if stickers:
        from . import icon
        try:
            table_items, files[bases_target] = icon.with_icon(table_items, read_entry(archive, BASES), stickers)
            files[icon_target] = icon.tga()
        except (ValueError, KeyError, struct.error):
            pass  # inna wersja gry: zostaje zwykła ikonka, a skrzynki i sklepy działają
    elif ours:
        for path in (bases_target, icon_target):
            if os.path.exists(path):
                os.remove(path)
    files[prices_target] = table_items
    if all(os.path.exists(p) and open(p, "rb").read() == data for p, data in files.items()):
        return ""
    with open(marker, "w") as f:
        f.write("pliki w data podmienione przez South Park Archipelago\n")
    for path, data in files.items():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)
    if not names:
        for path in names_targets:
            if os.path.exists(path):
                os.remove(path)
    parts = []
    if gear:
        parts.append("przelosowałem sprzęt w sklepach")
    if changed:
        parts.append(f"usunąłem zwykły łup z {changed} skrzynek")
    if labels:
        parts.append(f"włożyłem rzeczy z Archipelago do {len(labels)} skrzynek")
    if offers:
        parts.append(f"wstawiłem {len(offers)} rzeczy do sklepów")
    return ("Gotowe: " + " i ".join(parts) + ". Jeśli gra jest włączona, uruchom ją ponownie.").replace("Gotowe: u", "Gotowe: U").replace("Gotowe: w", "Gotowe: W")
