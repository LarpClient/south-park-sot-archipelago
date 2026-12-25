"""Czyste funkcje budujące pliki dla DLL (bez zależności od Archipelago, więc łatwe do testowania)."""

import re
import random

PANEL_KEYS = ("lang", "theme", "visible", "progress", "area", "abilities", "received", "sent", "toasts",
              "count", "corner", "size", "opacity")


def item_lines(received: list, forced: list, grants: dict, pick=None, keys: list = None,
               inchest: set = frozenset()) -> list:
    """Kolejka przedmiotów dla gry. DLL pamięta tylko, ile linii już rozdała, więc lista może wyłącznie
    rosnąć na końcu: rzeczy z /unlock wstawiamy tam, gdzie były w chwili wpisania komendy."""
    names = list(received)
    spots = list(keys) if keys else [None] * len(names)
    for offset, (position, name) in enumerate(sorted(forced, key=lambda pair: pair[0])):
        names.insert(min(position, len(received)) + offset, name)
        spots.insert(min(position, len(received)) + offset, f"f{position}:{name}" if keys else None)
    lines = []
    for name, spot in zip(names, spots):
        if name not in grants or grants[name][0] == "key":
            continue
        kind, what, count = grants[name]
        if kind == "random":
            picked = pick(len(lines) if spot is None else spot, what)
            kind, what, count = ("give", picked, count) if picked else ("money", "cash", 10)
        if kind == "set":  # zestaw: kilka rzeczy naraz, każda jako osobna linia
            lines += [f"{'chest' if spot in inchest else 'give'} {one} {count}" for one in what]
            continue
        if spot in inchest:
            kind = "chest"  # leżało w skrzynce - gracz już to ma, drugi raz nie dajemy
        lines.append(f"{kind} {what} {count}")
    return lines


def equip_lines(lines: list, slots: dict, levels: dict = {}) -> list:
    """Dla auto-equipa: "nazwa slot poziom", w każdym slocie od najnowszej. DLL zakłada pierwszą, którą
    masz i na którą masz poziom. `lines` jak w sp_ap_items.txt."""
    found = {}
    for line in lines:
        kind, name = line.split(" ")[:2]
        if kind in ("give", "chest") and name in slots:
            found.pop(name, None)
            found[name] = slots[name]
    newest = reversed(list(found.items()))
    return [f"{name} {slot} {levels.get(name, 1)}" for name, slot in sorted(newest, key=lambda pair: pair[1])]


def best_lines(slots: dict, levels: dict) -> list:
    """Cały sprzęt gry, w każdym slocie od najwyższego poziomu - do trybu "najmocniejsze, co masz"."""
    order = sorted(slots, key=lambda name: (slots[name], -levels.get(name, 1), name))
    return [f"{name} {slots[name]} {levels.get(name, 1)}" for name in order]


def category(game_id: str) -> str:
    if game_id.startswith("costume_"):
        return "armor"
    return "bow" if "bow" in game_id or "ranged" in game_id else "weapon"


def choose(seed: str, position: int, kind: str, pool: list, used=()) -> str:
    """Losowanie powtarzalne: ten sam seed i miejsce w kolejce dają to samo.
    `pool` to pary (nazwa, rodzaj). Nic się nie powtarza; gdy wszystko już było, zwraca None."""
    options = sorted({name for name, group in pool if group == kind and name not in used})
    if not options:
        return None
    return random.Random(f"{seed}/{position}/{kind}").choice(options)


def parse_forced(text: str) -> list:
    pairs = (line.split("|", 1) for line in text.splitlines() if "|" in line)
    return [(int(position), name) for position, name in pairs if position.isdigit()]


def ini_values(text: str) -> dict:
    pairs = (line.split("=", 1) for line in text.splitlines() if "=" in line)
    return {key.strip(): value.strip() for key, value in pairs}


def panel_ini(panel: dict, existing: str = "") -> str:
    """Nadpisuje tylko ustawienia z YAML-a; reszta (np. ułatwienia włączone w grze) zostaje."""
    values = ini_values(existing)
    values.update({key: str(int(panel[key])) for key in PANEL_KEYS if key in panel})
    return "".join(f"{key}={value}\n" for key, value in values.items())


GOALS = {1: "chest_", 2: "friend_", 3: "chinpokomon_"}


def goal_progress(goal: int, done_keys: list) -> int:
    """Ile zebrano do celu innego niż fabuła."""
    return sum(key.startswith(GOALS[goal]) for key in done_keys)


def shop_price(seed: str, number: int, highest: int) -> int:
    """Cena oferty: losowa od 1 do `highest`, ta sama przy każdym połączeniu z tą rozgrywką."""
    return random.Random(f"{seed}/cena/{number}").randint(1, highest)


def restock(kind: str, game_id: str, own: bool) -> str:
    """Co można dokupywać w sklepie: tylko własne rzeczy do zużycia (mikstury). Reszta jest w jednej sztuce."""
    return game_id if own and kind == "give" and game_id.startswith("item_") else "-"


def fill_shops(rng, pool: list, wanted: list, limit: int) -> list:
    """Sprzęt do sklepów. `pool` to pary (nazwa, cena), `wanted` to ceny rzeczy stojących tam normalnie.
    Na każde miejsce idzie coś z tej samej półki albo tańszego (losowo z 6 najbliższych), nigdy lepszego -
    w pierwszym sklepie nie ma sprzętu z końca gry. None = miejsce znika ze sklepu."""
    free = sorted((price, name) for name, price in pool if price >= 50)
    chosen, taken = [], 0
    for price in wanted:
        fitting = [entry for entry in free if entry[0] <= price * 1.15 + 50]
        if not fitting or taken >= limit:
            chosen.append(None)
            continue
        pick = rng.choice(fitting[-6:])
        free.remove(pick)
        chosen.append(pick[1])
        taken += 1
    return chosen


PRETTY = {"Kostium Serowy": "Kostium serowy", "Stroj Gota": "Strój gota", "Maska Przeciwgazowa": "Maska przeciwgazowa", "Pek Kluczy": "Pęk kluczy", "Losowa Bron": "Losowa broń", "Losowy Luk": "Losowy łuk", "Losowy Pancerz": "Losowy pancerz"}


def _key_names() -> dict:
    """Ładne nazwy kluczy z keys.py (ładowane z pliku, żeby testy działały bez Archipelago)."""
    try:
        from .keys import KEYS as keys
    except ImportError:  # testy ładują ten plik bez pakietu
        import pathlib
        import runpy
        keys = runpy.run_path(str(pathlib.Path(__file__).with_name("keys.py")))["KEYS"]
    return {name: shown for name, (shown, _, _) in keys.items()}


KEY_NAMES = _key_names()


def pretty(name, english: bool = False) -> str:
    """Nazwa do pokazania graczowi: bez podkreśleń z innych gier i z polskimi znakami."""
    text = str(name)
    if not english:
        text = PRETTY.get(text, KEY_NAMES.get(text, text))
    return " ".join(text.replace("_", " ").split())


def dll_version(log: str) -> str:
    """Wersja moda, który ostatnio wystartował w grze (z sp_ap.log), albo pusty napis."""
    starts = [line for line in log.splitlines() if line.startswith("--- sp_ap start ---") and "wersja" in line]
    return starts[-1].rsplit(" ", 1)[-1] if starts else ""


def door_warnings(area: list, doors: dict, missing: set) -> list:
    """(rejon, klucz) dla drzwi w wczytanej okolicy, do których jeszcze nie masz klucza."""
    levels = sorted({name.split("_")[2] for name in area if name.startswith("chest_t3_")})
    return [(level, key) for level in levels for key in doors.get(level, ()) if key in missing]


STORES = {"store_jimbo": "Jimbo", "store_city_wok": "City Wok", "store_goth": "Goci", "store_bum": "bezdomny",
          "store_ottawa": "Ottawa (Kanada)", "store_pta": "komitet rodzicielski", "store_clyde": "Clyde",
          "store_cartman_clyde": "fort KKK"}


def cleared_regions(regions: dict, seen: set) -> list:
    """Rejony, w których właśnie zebrałeś wszystko. `regions`: rejon -> (zebrane, wszystkie)."""
    new = sorted(name for name, (done, total) in regions.items() if total and done == total and name not in seen)
    seen.update(new)
    return new


def safe_gear(gear: list, protected: set, offers: list) -> list:
    """Z listy od serwera (także starszej) wyrzuca miejsca, których nie wolno ruszać, i te zajęte przez oferty."""
    return [row for row in gear if (row[0], row[1]) not in protected and (row[0], row[1]) not in offers]


def chest_label(item: str, owner: str, mine: bool, english: bool = False) -> str:
    """Napis na rzeczy w skrzynce: dokładnie to, co dostaniesz Ty albo kumpel."""
    text = item if mine else (f"For {owner}: {item}" if english else f"Dla {owner}: {item}")
    return text[:60]


def chest_order(chest: str) -> tuple:
    """Kolejność mniej więcej jak w grze: dom i osiedle (poziomy 102xx) na początku, reszta według numeru."""
    level = re.search(r"\d{3,5}", chest)
    number = int(level.group()) if level else 99999
    return (not 10200 <= number < 10300, number, chest)


def assign_labels(wanted: list, tokens: int) -> dict:
    """`wanted`: (skrzynka, napis, właściciel). Zwraca skrzynka -> (numer etykiety, napis). Ten sam napis
    to ta sama etykieta. Gdy różnych napisów jest więcej niż etykiet, nadmiar dostaje napis ogólny."""
    general = {}
    for _, _, owner in wanted:
        general.setdefault(owner, f"Archipelago: {owner}")
    used, out = {}, {}
    for text in general.values():
        used[text] = len(used)
    for chest, text, owner in wanted:
        if text not in used and len(used) < tokens:
            used[text] = len(used)
        if text not in used:
            text = general[owner]
        out[chest] = (used[text], text)
    return out


def backups_to_remove(names: list, keep: int = 10) -> list:
    """Nazwy kopii zaczynają się od daty, więc sortowanie po nazwie to sortowanie po czasie."""
    return sorted(names)[:-keep] if len(names) > keep else []
