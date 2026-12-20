from .data import FILLER, GEAR, LOCATIONS
from .extra import CHINPOKOMON, FRIENDS, PATCHES, QUESTS
from .full import FULL

GAME = "South Park The Stick of Truth"
BASE_ID = 7_270_000

#: pierdy to klucze do lekcji u Cartmana (nic nie dajemy, tylko otwieramy bramkę)
FARTS = {
    "Pierd: Dragonshout": ("key", "10202_b_dragonshout_ready", 1),
    "Pierd: Cup-A-Spell": ("key", "10202_b_cup_spell_ready", 1),
}
#: sondę i pył gnomów przyznajemy w grze, a fabule tego zabraniamy
GADGETS = {
    "Sonda Kosmitow": ("unlock", "t_alien_probe", 1),
    "Pyl Gnomow": ("unlock", "t_underpants_gnomes", 1),
}
ABILITIES = {**FARTS, **GADGETS}

#: barwniki, których gra nie daje na start
DYES = {f"Barwnik: {label}": ("unlock", f"dye_{key}", 1) for label, key in (
    ("Blekitny", "blue_sky"), ("Limonka", "green_lime"), ("Indygo", "indigo"), ("Rozowy", "pink"),
    ("Fioletowy", "purple"), ("Morski", "teal"), ("Lawenda", "violet"), ("Bialy", "white"),
    ("Pomarancz", "yellow_orange"))}
MONEY = {"Kasa: 3$": ("money", "cash", 3), "Kasa: 5$": ("money", "cash", 5), "Kasa: 10$": ("money", "cash", 10)}
#: pułapka z mieczem nie ma sensu przy auto-equipie, więc wtedy wypada z puli
SWORD_TRAP = "Pulapka: Zabawkowy miecz"
TRAPS = {
    SWORD_TRAP: ("trap", "weapon", 1),
    "Pulapka: Kieszonkowiec": ("trap", "money", 5),
    # efekty wchodzą przy następnej walce
    "Pulapka: Krwawienie": ("trap", "se_bleeding_player", 1),
    "Pulapka: Slabszy atak": ("trap", "se_attack_down_25_1t", 1),
    "Pulapka: Slabsze moce": ("trap", "se_ability_down_25_1t", 1),
}
BONUSES = {
    "Bonus: Mocniejszy atak": ("effect", "se_attack_up_3t", 1),
    "Bonus: Mocniejsze moce": ("effect", "se_ability_up_25_3t", 1),
    "Bonus: Lepszy pancerz": ("effect", "se_armor_up", 1),
}
#: ile rzeczy każdego rodzaju da się zdobyć w zwykłej grze (dla opcji Obtainable Gear Only)
OBTAINABLE = {group: sum(1 for r in FULL if r[1] == group and r[4]) for group in ("weapon", "bow", "armor")}
PATCH_ITEMS = {name: ("give", game_id, 1) for name, game_id in PATCHES}
#: co konkretnie dostaniesz, losuje klient spośród sprzętu potwierdzonego w Twojej grze
RANDOM_GEAR = {"Losowa Bron": ("random", "weapon", 1), "Losowy Luk": ("random", "bow", 1),
               "Losowy Pancerz": ("random", "armor", 1)}

#: nazwa w Archipelago -> (sposób przyznania, identyfikator w grze, ilość)
GRANTS = {name: ("give", game_id, 1) for name, game_id in GEAR + FILLER}
for group in (ABILITIES, DYES, MONEY, TRAPS, PATCH_ITEMS, RANDOM_GEAR, BONUSES):
    GRANTS.update(group)

from .fixes import MISSING, REPLACE
from .keys import KEY_ITEMS as _KEYS

# nazwy, których gra nie zna, podmieniamy na to, co naprawdę da się dać
for _name, (_kind, _what, _count) in list(GRANTS.items()):
    if _kind == "give" and _what in REPLACE:
        GRANTS[_name] = ("give", REPLACE[_what], _count)
    elif _kind == "give" and _what in MISSING:
        GRANTS[_name] = ("money", "cash", 10)

GRANTS.update({name: ("set", ids, 1) for name, ids in _KEYS.items()})
ITEM_IDS = {name: BASE_ID + 1 + i for i, (name, _) in enumerate(GEAR + FILLER)}
for offset, group in ((500, ABILITIES), (520, DYES), (540, MONEY), (550, TRAPS), (600, PATCH_ITEMS), (700, RANDOM_GEAR), (720, BONUSES), (740, _KEYS)):
    ITEM_IDS.update({name: BASE_ID + offset + i for i, name in enumerate(group)})

LOCATION_IDS = {name: BASE_ID + 1000 + i for i, (_, name, _) in enumerate(LOCATIONS)}
LOCATION_IDS.update({name: BASE_ID + 2000 + i for i, (_, name) in enumerate(FRIENDS)})
LOCATION_IDS.update({name: BASE_ID + 2500 + i for i, (_, name) in enumerate(QUESTS)})

LOCATION_IDS.update({name: BASE_ID + 2700 + i for i, (_, name, _) in enumerate(CHINPOKOMON)})
SHOP = [f"Sklep: oferta {i}" for i in range(1, 41)]
LOCATION_IDS.update({name: BASE_ID + 2800 + i for i, name in enumerate(SHOP)})

#: to, co DLL wpisuje do sp_ap_checks.txt -> id lokacji
CHECK_IDS = {chest: LOCATION_IDS[name] for chest, name, _ in LOCATIONS}
CHECK_IDS.update({key: LOCATION_IDS[name] for key, name in FRIENDS + QUESTS})
CHECK_IDS.update({key: LOCATION_IDS[name] for key, name, _ in CHINPOKOMON})
CHECK_IDS.update({f"shop_{i}": LOCATION_IDS[name] for i, name in enumerate(SHOP, 1)})

#: rozdziały fabuły (przybliżone, po numerach poziomów): 0 początek i miasto, 1 środek, 2 końcówka
LATE = ("3", "109", "133", "134", "137")
MIDDLE = ("112", "113", "119", "129", "1073")


def chapter(chest: str) -> int:
    level = chest.split("_")[2]
    return 2 if level.startswith(LATE) else 1 if level.startswith(MIDDLE) else 0


#: skrzynki dostępne od początku gry (dom gracza i najbliższa okolica)
EARLY = [name for chest, name, _ in LOCATIONS if any(chest.startswith(f"chest_t3_{level}_") for level in (10201, 10203, 10204))]
#: wygrane walki: k-ta wygrana to k-ta lokacja (tylko drobiazgi i pułapki)
FIGHTS = [f"Walka: wygrana {i}" for i in range(1, 61)]
LOCATION_IDS.update({name: BASE_ID + 2900 + i for i, name in enumerate(FIGHTS)})
CHECK_IDS.update({f"fight_{i}": LOCATION_IDS[name] for i, name in enumerate(FIGHTS, 1)})

#: id lokacji -> (nazwa, czy można ją przegapić)
PLACES = {LOCATION_IDS[name]: (name, missable) for _, name, missable in LOCATIONS}
#: id lokacji -> rejon, do trackera
REGIONS = {LOCATION_IDS[name]: name.split(" (")[0] for _, name, _ in LOCATIONS}
REGIONS.update({LOCATION_IDS[name]: "Znajomi" for _, name in FRIENDS})
REGIONS.update({LOCATION_IDS[name]: "Questy" for _, name in QUESTS})
REGIONS.update({LOCATION_IDS[name]: "Chinpokomony" for _, name, _ in CHINPOKOMON})
REGIONS.update({LOCATION_IDS[name]: "Sklep" for name in SHOP})
REGIONS.update({LOCATION_IDS[name]: "Walki" for name in FIGHTS})
