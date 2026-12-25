import logging

from BaseClasses import Item, ItemClassification, Location, LocationProgressType, Region
from worlds.AutoWorld import WebWorld, World
from worlds.generic.Rules import add_item_rule, add_rule, set_rule
from worlds.LauncherComponents import Component, Type, components, launch as launch_component

from .full import FULL
from .feed import fill_shops
from .gear_data import CHEST_RESERVED, HASH, PRICE, RESERVED, SLOT_PRICE, STARTER_COPIES, STARTERS, STORE_SLOTS
from .data import FILLER, GEAR, LOCATIONS
from .extra import CHINPOKOMON, FRIENDS, QUESTS
from .quest import QUEST_SHOP, SPOTS, UNPLACED_GEAR
from .keys import HOUSE_LEVELS, KEY_ITEMS, KEY_SOURCES, KEYS, LOCKS, OUTFIT_ITEMS, TOWN_LEVELS
from .names import (ABILITIES, BONUSES, DYES, EARLY, FARTS, GADGETS, GAME, ITEM_IDS, LOCATION_IDS, MONEY,
                    PATCH_ITEMS, RANDOM_GEAR, SHOP, SWORD_TRAP, FIGHTS,
                    TRAPS, chapter)
from .options import GROUPS, AbilityPlacement, Goal, SouthParkOptions


def launch_client(*args: str):
    from .client import launch
    launch_component(launch, name="South Park Client", args=args)


components.append(Component("South Park SoT Client", func=launch_client, component_type=Type.CLIENT,
                            game_name=GAME, supports_uri=True))

GEAR_NAMES = {name for name, _ in GEAR}
MASK = "Maska Przeciwgazowa"
HOUSE = [name for chest, name, _ in LOCATIONS if chest.startswith(HOUSE_LEVELS)]
#: tu mogą leżeć Twoje rzeczy fabularne: nazwa lokacji -> klucze potrzebne, żeby się tam dostać
SAFE = {name: LOCKS.get(chest.split("_")[2], ()) for chest, name, missable in LOCATIONS
        if not missable and (chest.startswith(TOWN_LEVELS) or chest.split("_")[2] in LOCKS)}


class SouthParkWeb(WebWorld):
    option_groups = GROUPS


class SPItem(Item):
    game = GAME


class SPLocation(Location):
    game = GAME


class SouthParkWorld(World):
    """Randomizer skrzynek, znajomych i questów w South Park: The Stick of Truth."""
    game = GAME
    web = SouthParkWeb()
    options_dataclass = SouthParkOptions
    options: SouthParkOptions
    item_name_to_id = ITEM_IDS
    location_name_to_id = LOCATION_IDS

    def shuffled(self) -> list:
        names = list(FARTS) if self.options.shuffle_farts else []
        return names + (list(GADGETS) if self.options.shuffle_probe_and_dust else [])

    def chinpokomon_on(self) -> bool:
        return bool(self.options.chinpokomon_checks) or self.options.goal == Goal.option_chinpokomon

    def friends_on(self) -> bool:
        return bool(self.options.friend_checks) or self.options.goal == Goal.option_friends

    def quests_on(self) -> bool:
        return bool(self.options.quest_checks)

    def create_item(self, name: str) -> SPItem:
        if name in ABILITIES or name in KEY_ITEMS:
            kind = ItemClassification.progression
        elif name in TRAPS:
            kind = ItemClassification.trap
        elif name in GEAR_NAMES or name in PATCH_ITEMS:
            kind = ItemClassification.useful
        else:
            kind = ItemClassification.filler
        return SPItem(name, kind, ITEM_IDS[name], self.player)

    def create_regions(self) -> None:
        menu = Region("Menu", self.player, self.multiworld)
        town = Region("South Park", self.player, self.multiworld)
        self.multiworld.regions += [menu, town]
        menu.connect(town)

        def add(name: str, excluded: bool):
            location = SPLocation(self.player, name, LOCATION_IDS[name], town)
            if excluded:
                location.progress_type = LocationProgressType.EXCLUDED
            town.locations.append(location)

        deepest = 2 - self.options.progression_depth.value
        for chest, name, missable in LOCATIONS:
            if missable and not self.options.missable_chests:
                continue
            # przy no_finale i town_only dalsze rozdziały dostają tylko drobiazgi
            add(name, missable or chapter(chest) > deepest)
        for enabled, rows in ((self.friends_on(), FRIENDS), (self.quests_on(), QUESTS)):
            if enabled:
                for _, name in rows:
                    add(name, True)

        if self.chinpokomon_on():
            for key, name, missable in CHINPOKOMON:
                add(name, missable)
        if self.options.shop:
            for name in SHOP[:self.options.shop_slots.value]:
                add(name, False)
        for name in FIGHTS[:self.options.fight_checks.value]:
            add(name, True)  # walkę da się ominąć albo jej zabraknąć: tylko drobiazgi i pułapki

        victory = SPLocation(self.player, "Koniec fabuly", None, town)
        victory.place_locked_item(SPItem("Victory", ItemClassification.progression, None, self.player))
        town.locations.append(victory)

    def create_items(self) -> None:
        keys = [self.create_item(name) for name in self.key_items()]
        if keys and self.options.randomize_key_items == 1:  # na sztywno w domu
            free_house = [n for n in HOUSE if self.multiworld.get_location(n, self.player).item is None]
            for item, spot in zip(keys, self.random.sample(free_house, len(keys))):
                self.multiworld.get_location(spot, self.player).place_locked_item(item)
            keys = []
        abilities = [self.create_item(name) for name in self.shuffled()]
        if abilities and self.options.ability_placement == AbilityPlacement.option_early_chests:
            free_early = [n for n in EARLY if self.multiworld.get_location(n, self.player).item is None]
            for item, spot in zip(abilities, self.random.sample(free_early, len(abilities))):
                self.multiworld.get_location(spot, self.player).place_locked_item(item)
            abilities = []
        # Maska leży zawsze u Ciebie w jednej z wczesnych skrzynek (bez niej ochroniarz nie przepuści).
        if self.options.randomize_key_items:
            mask = self.create_item(MASK)
            free = [n for n in EARLY if self.multiworld.get_location(n, self.player).item is None]
            if free:
                outside = [n for n in free if n not in HOUSE]
                self.multiworld.get_location(self.random.choice(outside or free), self.player).place_locked_item(mask)
            else:
                keys.append(mask)
        # "gdziekolwiek": Twoje umiejętności lądują blisko początku - u Ciebie albo na starcie u kumpla
        for item in abilities:
            self.multiworld.early_items[self.player][item.name] = 1
        abilities += keys

        unfilled = self.multiworld.get_unfilled_locations(self.player)
        free = len(unfilled)
        # w wykluczone lokacje wchodzą tylko drobiazgi, więc ważnych rzeczy może być najwyżej tyle, ile reszty
        room = sum(loc.progress_type != LocationProgressType.EXCLUDED for loc in unfilled) - len(abilities)
        available = self.stock_stores()
        gear = [name for name, game_id in GEAR if game_id not in self.gear_taken]
        self.random.shuffle(gear)
        useful = gear[:self.options.gear_items.value]
        if self.options.weapon_patches:
            useful += list(PATCH_ITEMS)
        self.random.shuffle(useful)
        # losowy sprzęt wybrany w opcjach wchodzi zawsze, reszta zajmuje to, co zostanie
        wanted = (self.options.random_weapons.value, self.options.random_bows.value, self.options.random_armor.value)
        # bez powtórek: najwyżej tyle, ile zostało po sklepach
        wanted = tuple(min(count, available[group]) for count, group in zip(wanted, ("weapon", "bow", "armor")))
        lucky = [name for name, count in zip(RANDOM_GEAR, wanted) for _ in range(count)]
        useful = useful[:max(0, room - 10)]
        self.gear_in_pool = [name for name in useful if name in GEAR_NAMES]

        # Pułapki i bonusy to procent CAŁEJ puli i mają miejsce z góry. Inaczej losowy sprzęt
        # zajmował prawie wszystko i "30% pułapek" dawało ich trzy.
        allowed = [name for name in TRAPS if not (self.options.auto_equip and name == SWORD_TRAP)]
        extras = [self.random.choice(allowed) for _ in range(free * self.options.trap_percent.value // 100)]
        extras += [self.random.choice(list(BONUSES)) for _ in range(free * self.options.bonus_percent.value // 100)]
        if self.options.dyes:
            extras += list(DYES)

        # gdy miejsca brakuje, losowy sprzęt przycinamy po równo, a nie od końca listy
        self.random.shuffle(lucky)
        lucky = lucky[:max(0, free - len(abilities) - len(useful) - len(extras))]
        pool = abilities + [self.create_item(name) for name in useful + lucky + extras]
        pool = pool[:free]
        rest = free - len(pool)
        cash = rest * self.options.money_percent.value // 100
        pool += [self.create_item(self.random.choice(list(MONEY))) for _ in range(cash)]
        pool += [self.create_item(self.get_filler_item_name()) for _ in range(free - len(pool))]
        self.multiworld.itempool += pool

    def pre_fill(self) -> None:
        """Wskazane rzeczy kumpli trafiają do skrzynek w Twoim domu (są dostępne od pierwszej minuty)."""
        wanted = list(self.options.friend_items_at_start.value)[:len(HOUSE)]
        for name in wanted:
            item = next((i for i in self.multiworld.itempool if i.name == name and i.player != self.player), None)
            if item is None:
                logging.warning(f"South Park: nie ma u kumpli przedmiotu {name!r} - pomijam.")
                continue
            spots = [spot for spot in (self.multiworld.get_location(n, self.player) for n in HOUSE)
                     if spot.item is None and spot.item_rule(item)]
            if not spots:
                logging.warning(f"South Park: w domu nie ma już wolnej skrzynki dla {name!r}.")
                continue
            self.multiworld.itempool.remove(item)
            self.random.choice(spots).place_locked_item(item)

    def key_items(self) -> list:
        """W domu: trzy zestawy (więcej się nie zmieści). Po mieście: dwa stroje i każdy klucz osobno."""
        mode = self.options.randomize_key_items.value
        if not mode:
            return []
        return [*OUTFIT_ITEMS, "Pek Kluczy"] if mode == 1 else [*OUTFIT_ITEMS, *KEYS]

    def stock_stores(self) -> dict:
        """Losuje, co stoi w sklepach. Każda sztuka jest tylko w jednym miejscu: w sklepie albo w puli
        losowego sprzętu. Zwraca, ile sztuk każdego rodzaju zostało dla skrzynek."""
        reserved = set(RESERVED) | UNPLACED_GEAR | (CHEST_RESERVED if self.options.chest_loot.value == 2 else set())
        taken = {HASH[i] for i in reserved}
        only = self.options.obtainable_gear_only
        # gra ma bliźniaki o tej samej nazwie - dla gracza to ta sama rzecz, więc liczymy po nazwie
        title = {game_id: name for game_id, _, name, _, _ in FULL}
        used = {title[i] for i in reserved if i in title} | STARTERS
        pool = list({name: (game_id, group) for game_id, group, name, _, normal in FULL
                     if (normal or not only) and HASH[game_id] not in taken and name not in used}.values())
        self.store_gear, stock = [], []
        if self.options.reroll_stores:
            # miejsca zajęte przez rzeczy z Archipelago zostawiamy w spokoju
            offers = set(SPOTS[:self.options.shop_slots.value]) if self.options.shop else set()
            spots = [(spot, price) for spot, price in zip(STORE_SLOTS, SLOT_PRICE) if spot not in offers | QUEST_SHOP]
            chosen = fill_shops(self.random, [(i, PRICE.get(HASH[i], 0)) for i, _ in pool],
                                [price for _, price in spots], len(pool) // 2)
            self.store_gear = [[store, position, HASH[name] if name else 0]
                               for ((store, position), _), name in zip(spots, chosen)]
            replaced = {(store, position) for store, position, _ in self.store_gear}
            self.store_gear += [[store, position, 0] for store, position in STARTER_COPIES
                                if (store, position) not in replaced | offers | QUEST_SHOP]
            stock = [name for name in chosen if name]
        if self.key_items():  # losowane przedmioty fabularne znikają ze swoich starych miejsc
            self.store_gear += [[table, position, 0] for table, position in KEY_SOURCES]
        in_stores = {HASH[name] for name in stock}
        used |= {name for game_id, name in title.items() if HASH[game_id] in in_stores}
        self.gear_taken = {game_id for game_id, code in HASH.items()
                           if code in taken or code in in_stores or title.get(game_id) in used}
        return {group: sum(g == group and i not in self.gear_taken for i, g in pool) for group in ("weapon", "bow", "armor")}

    def goal_amount(self) -> int:
        """Cel nie może przekraczać tego, co istnieje; część łatwo przegapić, więc najwyżej 3/4."""
        chests = sum(1 for _, _, missable in LOCATIONS if self.options.missable_chests or not missable)
        available = {Goal.option_friends: len(FRIENDS), Goal.option_chinpokomon: len(CHINPOKOMON)}
        return min(self.options.goal_amount.value, available.get(self.options.goal.value, chests) * 3 // 4)

    def get_filler_item_name(self) -> str:
        return self.random.choice(FILLER)[0]

    def set_rules(self) -> None:
        # rzecz w sklepie da się kupić od razu za grosze, więc kumplom nie dajemy tam nic kluczowego
        if self.options.shop and not self.options.shop_progression:
            for name in SHOP[:self.options.shop_slots.value]:
                try:
                    location = self.multiworld.get_location(name, self.player)
                except KeyError:
                    continue
                add_item_rule(location, lambda item: item.player == self.player or not item.advancement)
        keys = self.key_items()
        if keys:
            doors = [name for name in keys if name in KEYS or name == "Pek Kluczy"]
            for location in self.multiworld.get_locations(self.player):
                if location.address is None:
                    continue
                if location.name in SAFE:
                    # zamknięte biuro albo garaż: najpierw trzeba mieć klucz (pęk otwiera wszystko)
                    needed = [k for k in SAFE[location.name] if k in keys] or (
                        ["Pek Kluczy"] if SAFE[location.name] and "Pek Kluczy" in keys else [])
                    if needed:
                        set_rule(location, lambda state, needed=needed: state.has_all(needed, self.player))
                else:
                    # dalej w grze coś może być za drzwiami albo za zadaniem w stroju
                    add_item_rule(location, lambda item: item.player != self.player or item.name not in KEY_ITEMS)
                    set_rule(location, lambda state: state.has_all(keys, self.player))
        shuffled = self.shuffled()
        if shuffled:
            # Skrzynki nie mają wymagań. Jedyne zabezpieczenie: własna umiejętność nie może leżeć w dalszej
            # skrzynce, bo ta mogłaby być za questem, który jest zamknięty bez tej umiejętności.
            for location in self.multiworld.get_locations(self.player):
                if location.address is not None and location.name not in EARLY:
                    add_item_rule(location, lambda item: item.player != self.player or item.name not in ABILITIES)
                    # Kanały, dachy i dalsze rejony stoją za sondą, pyłem i pierdami: poza domem i ulicami
                    # miasta nic nie jest "w zasięgu", dopóki nie masz wszystkich tasowanych umiejętności.
                    if location.address is not None and location.name not in SAFE:
                        add_rule(location, lambda state: state.has_all(shuffled, self.player))
            set_rule(self.multiworld.get_location("Koniec fabuly", self.player),
                     lambda state: state.has_all(shuffled, self.player))
        if keys:
            set_rule(self.multiworld.get_location("Koniec fabuly", self.player),
                     lambda state: state.has_all(shuffled + keys, self.player))
        self.multiworld.completion_condition[self.player] = lambda state: state.has("Victory", self.player)

    def fill_slot_data(self) -> dict:
        o = self.options
        return {"goal": o.goal.value, "goal_amount": self.goal_amount(), "chest_extra": o.chest_extra_items.value,
            "remove_vanilla_loot": o.chest_loot.value != 2, "chest_bonus": o.chest_loot.value == 1, "abilities": self.shuffled(), "fight_checks": o.fight_checks.value, "replace_enemy_loot": bool(o.fight_checks and o.replace_enemy_loot), "key_items": self.key_items() + ([MASK] if self.options.randomize_key_items else []), "gadget_safety": bool(o.gadget_safety),
                "gear": self.gear_in_pool, "store_gear": self.store_gear, "gear_taken": sorted(self.gear_taken), "auto_equip": bool(o.auto_equip), "death_link": bool(o.death_link),
                "shop_slots": o.shop_slots.value if o.shop else 0, "shop_max_price": o.shop_max_price.value, "obtainable_only": bool(o.obtainable_gear_only), "missable_warnings": bool(o.missable_warnings),
                "panel": {"theme": o.panel_style.value, "lang": o.language.value}}
