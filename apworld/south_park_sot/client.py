"""Klient: łączy serwer Archipelago z DLL w grze przez trzy pliki tekstowe w folderze gry."""
import asyncio
import ctypes
import json
import os
import struct
import pkgutil
import shutil
import time
from collections import deque

import Utils
from CommonClient import ClientCommandProcessor, CommonContext, get_base_parser, gui_enabled, logger, server_loop
from NetUtils import ClientStatus

from . import feed, loot, texts
from .data import GEAR
from .extra import CHINPOKOMON
from .quest import QUEST_SHOP, SPOTS
from .labels import LABELS
from .shop import TOKENS
from .full import FULL
from .keys import DOORS, KEY_ITEMS, KEY_WORDS, KEYS, OUTFITS
from .names import ABILITIES, CHECK_IDS, EARLY, GAME, GRANTS, ITEM_IDS, LOCATION_IDS, PLACES, REGIONS, SHOP

ID_TO_ITEM = {i: n for n, i in ITEM_IDS.items()}
GEAR_NAMES = [name for name, _ in GEAR]


def world_version() -> str:
    try:
        return json.loads(pkgutil.get_data(__package__, "archipelago.json"))["world_version"]
    except (OSError, ValueError, KeyError):
        return ""
CPM = {key: (LOCATION_IDS[name], name.split(": ")[1], missable) for key, name, missable in CHINPOKOMON}
SLOTS = {name: slot for name, _, _, slot, _ in FULL if name not in OUTFITS}
ID_TO_KEY = {location: key for key, location in CHECK_IDS.items()}
CHEST_IDS = {key: location for key, location in CHECK_IDS.items() if key.startswith("chest_")}
GAME_EXE = "South Park - The Stick of Truth.exe"
SETTLE = 2.0  # sekundy po połączeniu, w których lista przedmiotów dopiero dochodzi
GUESSES = [rf"{d}:\{p}\steamapps\common\South Park - The Stick of Truth"
           for d in "CDEFG" for p in ("SteamLibrary", r"Program Files (x86)\Steam")]


def save_folder() -> str:
    """Folder zapisów moda (DLL przekierowuje tam grę)."""
    buffer = ctypes.create_unicode_buffer(260)
    ctypes.windll.shell32.SHGetFolderPathW(0, 5, 0, 0, buffer)
    return os.path.join(buffer.value, "South Park Archipelago", "My Games", "South Park - The Stick of Truth", "save")


class Commands(ClientCommandProcessor):
    def _cmd_gamedir(self, *path: str) -> bool:
        """Ustaw folder gry: /gamedir D:\\...\\South Park - The Stick of Truth"""
        folder = " ".join(path).strip('"')
        if not os.path.isfile(os.path.join(folder, GAME_EXE)):
            logger.info("W tym folderze nie ma gry.")
            return False
        self.ctx.game_dir = folder
        logger.info(f"Folder gry: {folder}")
        return True

    def _cmd_resend(self) -> bool:
        """Daj jeszcze raz wszystkie przedmioty (po wczytaniu zapisu robi się to samo)."""
        if not self.ctx.game_dir:
            logger.info("Najpierw ustaw folder gry: /gamedir")
            return False
        self.ctx.resent = True  # po /resend dajemy też to, co leżało w skrzynkach
        self.ctx.write("sp_ap_resend", "1\n")
        logger.info("Przedmioty zostaną rozdane od nowa.")
        return True


    def _cmd_unlock(self, *name: str) -> bool:
        """Awaryjnie odblokuj, gdyby fabuła stanęła: /unlock sonda|pyl|dragonshout|cup|got|serowy|maska|klucze|nazwa klucza"""
        wanted = " ".join(name).lower()
        found = ([KEY_WORDS[wanted]] if wanted in KEY_WORDS
                 else [n for n in [*ABILITIES, *KEYS] if wanted and wanted in n.lower()])
        if len(found) != 1:
            logger.info("Podaj jedno z: sonda, pyl, dragonshout, cup, got, serowy, maska, klucze albo dokładniej nazwę klucza, np. garaz cartmana")
            return False
        if not self.ctx.game_dir or not self.ctx.ready:
            logger.info("Najpierw połącz się z serwerem.")
            return False
        forced = feed.parse_forced(self.ctx.read("sp_ap_forced.txt"))
        if any(ID_TO_ITEM.get(item.item) == found[0] for item in self.ctx.items_received):
            logger.info(f"To już masz: {found[0]}. Gdyby zniknęło z ekwipunku, użyj /resend.")
            return True
        if found[0] not in [n for _, n in forced]:
            forced.append((len(self.ctx.items_received), found[0]))
            self.ctx.write("sp_ap_forced.txt", "".join(f"{p}|{n}\n" for p, n in forced))
        logger.info(f"Odblokowuję: {found[0]}")
        return True

    def _cmd_klucze(self) -> bool:
        """Które przedmioty fabularne masz, których brakuje i co otwierają."""
        wanted = self.ctx.slot_data.get("key_items", [])
        if not wanted:
            logger.info("W tej rozgrywce przedmioty fabularne leżą tam, gdzie normalnie w grze.")
            return True
        have = self.ctx.have_names()
        for name in wanted:
            opens = f" - otwiera {KEYS[name][1]}" if name in KEYS else ""
            logger.info(f"{'[masz]' if name in have else '[brak]'} {self.ctx.pretty(name)}{opens}")
        return True

    def _cmd_status(self) -> bool:
        """Krótki raport: skrzynki, umiejętności, przedmioty fabularne, sklepy."""
        if not self.ctx.ready:
            logger.info("Najpierw połącz się z serwerem.")
            return False
        for title, value in self.ctx.status_rows():
            logger.info(f"{title}: {value}")
        return True

    def _cmd_skrzynki(self) -> bool:
        """W których rejonach zostało najwięcej do zebrania."""
        left = sorted(((total - got, name) for name, (got, total) in self.ctx.regions().items() if got < total), reverse=True)
        for count, name in left[:12]:
            logger.info(f"{name}: zostało {count}")
        if not left:
            logger.info("Wszystko zebrane!")
        return True

    def _cmd_sklep(self) -> bool:
        """Co jeszcze leży w sklepach: co, dla kogo i gdzie."""
        lines = self.ctx.shop_lines()
        for line in lines:
            logger.info(line)
        if not lines:
            logger.info("Nie ma nic do kupienia (albo sklepy są wyłączone).")
        return True

    def _cmd_gdzie(self, *name: str) -> bool:
        """Poproś o podpowiedź: /gdzie garaz cartmana, /gdzie got, /gdzie dragonshout"""
        wanted = " ".join(name).lower()
        known = [*self.ctx.slot_data.get("key_items", []), *self.ctx.slot_data.get("abilities", [])]
        found = ([KEY_WORDS[wanted]] if wanted in KEY_WORDS else [n for n in known if wanted and wanted in n.lower()])
        if len(found) != 1:
            logger.info("Nie wiem, o co chodzi. Możesz pytać o: " + (", ".join(known) or "nic w tej rozgrywce"))
            return False
        asyncio.create_task(self.ctx.send_msgs([{"cmd": "Say", "text": f"!hint {found[0]}"}]))
        return True

    def _cmd_przywroc(self) -> bool:
        """Przywróć zwykły łup w skrzynkach (np. przed odinstalowaniem moda)."""
        if not self.ctx.game_dir:
            logger.info("Najpierw ustaw folder gry: /gamedir")
            return False
        self.ctx.remove("sp_ap_shop.txt")
        self.ctx.remove("sp_ap_labels.txt")
        logger.info(loot.apply(self.ctx.game_dir, False, set()) or "Nie było czego przywracać.")
        return True

    def _cmd_goal(self) -> bool:
        """Zgłoś ukończenie gry ręcznie (gdyby klient nie wykrył zakończenia)."""
        if self.ctx.game_dir:
            self.ctx.write("sp_ap_goal.txt", "recznie\n")
        return True


class SouthParkContext(CommonContext):
    game = GAME
    items_handling = 0b111
    want_slot_data = True
    command_processor = Commands

    def __init__(self, server, password, game_dir):
        super().__init__(server, password)
        self.game_dir = game_dir or next((g for g in GUESSES if os.path.isfile(os.path.join(g, GAME_EXE))), None)
        self.seed = ""
        self.slot_data = {}
        self.prepared = False
        self.ready = False
        self.connected_at = 0.0
        self.warned_levels = set()
        self.sent = deque(maxlen=8)
        self.team_lines = []
        self.team_asked = 0.0
        self.shop_ready = False
        self.sold = frozenset()
        self.restart_notice = False
        self.version_warned = False
        self.cleared = None
        self.game_texts = None
        self.titles = None
        self.levels = None
        self.real_chests = {}
        self.inchest = set()
        self.resent = False
        self.lost = False
        self.milestone = None
        self.save_dir = save_folder()
        self.backed_up = 0.0
        self.started = time.time()
        self.reminded = 0.0

    def have_names(self) -> set:
        """Nazwy rzeczy, które masz; pęk kluczy liczy się za wszystkie klucze."""
        have = {ID_TO_ITEM.get(item.item, "") for item in self.items_received}
        have |= {name for _, name in feed.parse_forced(self.read("sp_ap_forced.txt"))} if self.game_dir else set()
        return have | set(KEYS) if "Pek Kluczy" in have else have

    def t(self, polish: str, english: str) -> str:
        """Komunikat w języku wybranym w panelu (albo w YAML-u)."""
        settings = feed.ini_values(self.read("sp_ap_overlay.ini")) if self.game_dir else {}
        return english if settings.get("lang") == "1" else polish

    def pretty(self, name) -> str:
        settings = feed.ini_values(self.read("sp_ap_overlay.ini")) if self.game_dir else {}
        english = settings.get("lang") == "1"
        grant = GRANTS.get(str(name))
        if grant and grant[0] == "money" and not str(name).startswith("Kasa"):
            return f"Kasa: {grant[2]}$"
        if grant and grant[0] == "give" and not english:
            # nazwa dokładnie taka jak w ekwipunku
            found = self.item_titles().get(texts.lookup3(grant[1]))
            if found:
                return found
        return feed.pretty(name, english)

    def item_titles(self) -> dict:
        """skrót przedmiotu -> jego polska nazwa z gry"""
        if self.titles is None:
            self.titles = {}
            try:
                code = (loot.languages(self.game_dir) or ["pl"])[0]
                table = loot.read_entry(os.path.join(self.game_dir, f"data_localized_{code}.oaf"), loot.STRINGS)
                names = dict(texts.strings(table))
                blueprints = loot.read_entry(os.path.join(self.game_dir, "data_archive.oaf"), loot.BLUEPRINTS)
                for i in range(struct.unpack_from("<I", blueprints, 44)[0]):
                    record = struct.unpack_from("<22I", blueprints, 22376 + 88 * i)
                    if record[5] in names:
                        self.titles[record[0]] = names[record[5]]
            except (OSError, ValueError, KeyError, struct.error) as e:
                logger.info(f"Nie odczytałem nazw przedmiotów: {e}")
        return self.titles

    def item_levels(self) -> dict:
        """nazwa sprzętu -> poziom, którego gra od Ciebie wymaga"""
        if self.levels is None:
            self.levels = {}
            try:
                table = loot.read_entry(os.path.join(self.game_dir, "data_archive.oaf"), loot.BLUEPRINTS)
                found = {}
                for i in range(struct.unpack_from("<I", table, 44)[0]):
                    record = struct.unpack_from("<22I", table, 22376 + 88 * i)
                    found[record[0]] = record[17]
                self.levels = {name: found[texts.lookup3(name)] for name in SLOTS if texts.lookup3(name) in found}
            except (OSError, ValueError, struct.error) as e:
                logger.info(f"Nie odczytałem poziomów sprzętu: {e}")
        return self.levels

    def game_running(self) -> bool:
        """DLL co kilka sekund zapisuje czas gry - świeży plik znaczy, że gra chodzi."""
        try:
            return time.time() - os.path.getmtime(self.path("sp_ap_time.txt")) < 25
        except OSError:
            return False

    def say(self, text: str, warning: bool = False):
        """Komunikat w grze (i w kliencie)."""
        logger.info(text)
        if self.game_dir:
            with open(self.path("sp_ap_msg.txt"), "a", encoding="utf-8", newline="\n") as f:
                f.write(("!" if warning else "") + text + "\n")

    def on_print_json(self, args: dict):
        super().on_print_json(args)
        if args.get("type") == "CommandResult" and time.monotonic() - self.team_asked < 5:
            text = "".join(part.get("text", "") for part in args.get("data", []))
            self.team_lines = [line.strip() for line in text.split("\n") if line.strip()][:20]
        if args.get("type") == "ItemSend" and self.ready:
            item, to = args["item"], args["receiving"]
            if item.player == self.slot:
                name = self.pretty(self.item_names.lookup_in_slot(item.item, to))
                key = ID_TO_KEY.get(item.location, "")
                source = (self.t("W skrzynce", "Chest had") if key.startswith("chest_")
                          else self.t("Za znajomego", "Friend gave") if key.startswith("friend_")
                          else self.t("Za walkę", "Fight gave") if key.startswith("fight_")
                          else self.t("W sklepie", "Shop gave") if key.startswith("shop_")
                          else self.t("Za questa", "Quest gave"))
                if to == self.slot:
                    self.say(f"{source}: {name}")
                else:
                    self.sent.appendleft(f"{name} → {self.player_names[to]}")
                    self.say(f"{source}: {name} → {self.player_names[to]}")

        if args.get("type") == "Hint" and self.ready:
            item, to = args["item"], args["receiving"]
            if self.slot in (to, item.player):
                name = self.pretty(self.item_names.lookup_in_slot(item.item, to))
                place = self.location_names.lookup_in_slot(item.location, item.player)
                self.say(f"{self.t('Podpowiedź', 'Hint')}: {name} ({self.player_names[to]}) "
                         f"{self.t('leży u', 'is at')} {self.player_names[item.player]}: {place}")

    def on_deathlink(self, data: dict):
        super().on_deathlink(data)
        if self.game_dir:
            self.write("sp_ap_kill.txt", f"{data.get('time', time.time())}\n")
            when = self.t("W walce padniesz, na mapie cofniesz się do punktu kontrolnego.", "In a fight you go down, on the map you return to the checkpoint.")
            self.say(f"DeathLink: {data.get('source', '?')} {self.t('nie żyje', 'died')}! {when}", True)

    async def server_auth(self, password_requested: bool = False):
        if password_requested and not self.password:
            await super().server_auth(password_requested)
        await self.get_username()
        await self.send_connect()

    def path(self, name: str) -> str:
        return os.path.join(self.game_dir, name)

    def remove(self, name: str):
        if self.game_dir and os.path.exists(self.path(name)):
            os.remove(self.path(name))

    def read(self, name: str) -> str:
        try:
            with open(self.path(name), encoding="utf-8") as f:
                return f.read()
        except OSError:
            return ""

    def write(self, name: str, text: str):
        """Zapis przez plik tymczasowy, żeby gra nigdy nie przeczytała połowy."""
        if self.read(name) == text:
            return
        temp = self.path(name + ".tmp")
        with open(temp, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        for attempt in range(5):
            try:
                os.replace(temp, self.path(name))
                return
            except PermissionError:  # gra akurat czyta
                if attempt == 4:
                    raise
                time.sleep(0.02)

    def on_package(self, cmd: str, args: dict):
        if cmd == "RoomInfo":
            if args["seed_name"] != self.seed:  # inny serwer: stare skrzynki i wygrana nie dotyczą tej gry
                self.locations_checked.clear()
                self.locations_info.clear()
                self.finished_game = False
            self.seed = args["seed_name"]
        elif cmd == "Connected":
            self.slot_data = args["slot_data"]
            self.prepared = False
            self.connected_at = time.monotonic()
            self.warned_levels.clear()
            self.sent.clear()
            self.ready = True
            self.cleared = None
            self.milestone = None
            if self.lost:
                self.lost = False
                self.say(self.t("Znowu połączono z serwerem.", "Connected to the server again."))
            logger.info("Komendy: /status /klucze /sklep /skrzynki /gdzie /unlock")
        elif cmd == "ReceivedItems" and self.ready:
            # index 0 zaraz po połączeniu to zaległości - nie zasypujemy nimi ekranu
            if args["index"] != 0 or time.monotonic() - self.connected_at >= SETTLE:
                # własne znaleziska zgłasza już komunikat o skrzynce
                for item in [i for i in args["items"] if i.player != self.slot][-5:]:
                    who = self.t("od", "from")
                    self.say(f"{self.t('Dostałeś', 'Received')}: {self.pretty(ID_TO_ITEM.get(item.item, item.item))} "
                             f"({who} {self.player_names[item.player]})")

    async def connection_closed(self):
        if self.ready:
            self.lost = True
            self.ready = False
            self.say(self.t("Zerwało połączenie z serwerem. Graj dalej - skrzynki dojdą po połączeniu.",
                            "Lost the server connection. Keep playing - checks are sent once it is back."), True)
            await self.disconnect_hud()
        await super().connection_closed()

    async def disconnect(self, allow_autoreconnect: bool = False):
        self.ready = False
        await self.disconnect_hud()
        await super().disconnect(allow_autoreconnect)

    async def sync(self):
        """Jeden obieg: skrzynki z gry na serwer, przedmioty z serwera do gry."""
        key = f"{self.seed}-{self.slot}"
        if self.read("sp_ap_seed.txt") != key:  # nowa rozgrywka: stare pliki są nieaktualne
            for name in ("sp_ap_checks.txt", "sp_ap_items.txt", "sp_ap_done.txt", "sp_ap_goal.txt", "sp_ap_msg.txt", "sp_ap_area.txt", "sp_ap_hud.txt",
                         "sp_ap_forced.txt", "sp_ap_block.txt",
                         "sp_ap_cmd.txt", "sp_ap_resend",
                         "sp_ap_picks.txt", "sp_ap_equip.txt", "sp_ap_worn.txt", "sp_ap_seen.txt", "sp_ap_effects.txt",
                         "sp_ap_kill.txt", "sp_ap_died.txt", "sp_ap_shop.txt", "sp_ap_bonus.txt", "sp_ap_stats.txt", "sp_ap_tasks.txt", "sp_ap_fights.txt", "sp_ap_labels.txt"):
                self.remove(name)
            # Panel ustawiamy z YAML-a raz na rozgrywkę; potem rządzą zmiany z gry.
            if self.slot_data.get("panel"):
                self.write("sp_ap_overlay.ini", feed.panel_ini(self.slot_data["panel"], self.read("sp_ap_overlay.ini")))
            self.write("sp_ap_seed.txt", key)

        if not self.prepared:
            self.prepared = True
            self.shop_ready = not self.scout_needed()
            self.restart_notice = True
            self.prepare()
            await self.update_death_link(bool(self.slot_data.get("death_link")))
            if self.slot_data.get("death_link"):
                self.write("sp_ap_deathlink", "1\n")
            else:
                self.remove("sp_ap_deathlink")
            spots = [LOCATION_IDS[n] for n in SHOP[:self.slot_data.get("shop_slots", 0)]]
            spots += [location for location, _, _ in CPM.values()]
            spots += self.chest_locations()
            here = self.missing_locations | self.checked_locations
            spots = [i for i in spots if i in here]
            if spots:  # żeby sklep i ostrzeżenia mogły powiedzieć, co tam leży
                await self.send_msgs([{"cmd": "LocationScouts", "locations": spots, "create_as_hint": 0}])
            if self.slot_data.get("abilities"):  # żeby ostrzeżenie mogło powiedzieć, gdzie szukać
                spots = [LOCATION_IDS[n] for n in EARLY]
                await self.send_msgs([{"cmd": "LocationScouts", "locations": spots, "create_as_hint": 0}])

        if not self.shop_ready and all(location in self.locations_info for location in self.scout_needed()):
            self.shop_ready = True
            self.prepare()

        sold = frozenset(self.shop_locations()) & (self.checked_locations | self.locations_checked)
        if self.shop_ready and self.slot_data.get("shop_slots") and sold != self.sold:
            self.sold = sold
            self.prepare()  # po restarcie gry wyprzedanych rzeczy już nie będzie

        opened = {CHECK_IDS[c] for c in self.read("sp_ap_checks.txt").split() if c in CHECK_IDS}
        new = (opened & self.missing_locations) - self.locations_checked
        if new:
            self.locations_checked |= new
            await self.send_msgs([{"cmd": "LocationChecks", "locations": list(new)}])

        # Tuż po połączeniu serwer jeszcze dosyła listę - nie nadpisujemy kolejki pustą.
        if time.monotonic() - self.connected_at < SETTLE:
            return
        received = [ID_TO_ITEM.get(item.item, "") for item in self.items_received]
        forced = feed.parse_forced(self.read("sp_ap_forced.txt"))
        places = [f"{item.player}:{item.location}" if item.location >= 0 else f"n{number}"
                  for number, item in enumerate(self.items_received)]
        if not self.shop_ready:
            return  # najpierw musimy wiedzieć, co leży w skrzynkach
        queue = feed.item_lines(received, forced, GRANTS, self.picker(key), places, set() if self.resent else self.inchest)
        self.write("sp_ap_items.txt", "\n".join([key, *queue]) + "\n")
        worn = feed.equip_lines(queue, SLOTS, self.item_levels()) if self.slot_data.get("auto_equip") else []
        self.write("sp_ap_equip.txt", "".join(f"{line}\n" for line in worn))
        if self.slot_data.get("auto_equip"):
            self.write("sp_ap_autoequip", "1\n")
        else:
            self.remove("sp_ap_autoequip")
        self.write("sp_ap_gear.txt", "".join(f"{line}\n" for line in feed.best_lines(SLOTS, self.item_levels())))
        names = received + [name for _, name in forced]
        await self.run_game_commands()
        if self.slot_data.get("death_link") and self.read("sp_ap_died.txt"):
            self.remove("sp_ap_died.txt")
            await self.send_death(f"{self.player_names[self.slot]} {self.t('padł w South Parku', 'died in South Park')}")
        self.save_care(feed.ini_values(self.read("sp_ap_overlay.ini")))
        self.write_blocks(set(names))
        self.warn_doors()
        self.warn_version()
        self.celebrate()
        self.warn_chinpokomon()
        if self.slot_data.get("missable_warnings", True):
            self.warn_missable()
        self.write_hud(set(names))

        goal = self.slot_data.get("goal", 0)
        if goal:
            done_keys = [ID_TO_KEY[i] for i in self.checked_locations | self.locations_checked if i in ID_TO_KEY]
            won = feed.goal_progress(goal, done_keys) >= self.slot_data["goal_amount"]
        else:
            won = bool(self.read("sp_ap_goal.txt"))  # koniec fabuły (filmik 436_end) albo /goal
        if not self.finished_game and won:
            self.finished_game = True
            await self.send_msgs([{"cmd": "StatusUpdate", "status": ClientStatus.CLIENT_GOAL}])
            done = self.checked_locations | self.locations_checked
            self.say(self.t(f"Cel osiągnięty - wygrana! Zebrane lokacje: {len(done)}/{len(self.missing_locations | done)}.",
                            f"Goal complete - you win! Checks: {len(done)}/{len(self.missing_locations | done)}."))

    def where(self, ability: str) -> str:
        for location, info in self.locations_info.items():
            if info.player == self.slot and ID_TO_ITEM.get(info.item) == ability and location in PLACES:
                return f"{self.t('Leży w skrzynce', 'It is in chest')}: {PLACES[location][0]}."
        return f"{self.t('Poproś o podpowiedź', 'Ask for a hint')}: !hint {ability}"

    def picker(self, key: str):
        """Wybór dla "Losowa Bron" itp. Raz wylosowane zapisujemy, żeby po skanie się nie zmieniło."""
        picks = dict(line.split("|", 1) for line in self.read("sp_ap_picks.txt").splitlines() if "|" in line)
        only = bool(self.slot_data.get("obtainable_only"))
        taken = set(self.slot_data.get("gear_taken", []))  # to jest w sklepach albo przypisane na stałe
        pool = list({title: (name, group) for name, group, title, _, normal in FULL
                     if (normal or not only) and name not in taken}.values())
        titles = {name: title for name, _, title, _, _ in FULL}

        def pick(position, kind: str) -> str:
            slot = f"{position}:{kind}"
            if slot not in picks:
                chosen = feed.choose(key, position, kind, pool, set(picks.values()))
                if chosen is None:
                    return None
                picks[slot] = chosen
                self.write("sp_ap_picks.txt", "".join(f"{k}|{v}\n" for k, v in picks.items()))
                self.say(f"{self.t('Wylosowano', 'Rolled')}: {titles.get(picks[slot], picks[slot])}")
            return picks[slot]

        return pick

    def write_blocks(self, have: set):
        """Blokujemy tylko to, czego jeszcze nie masz - inaczej fabuła zabrałaby przyznaną umiejętność."""
        lines = []
        for name in self.slot_data.get("abilities", []):
            kind, game_id, _ = ABILITIES[name]
            if kind == "unlock" and self.slot_data.get("gadget_safety", True):
                continue
            if name not in have:
                why = (self.t("Lekcja u Cartmana jest zamknięta.", "Cartman's lesson is locked.") if kind == "key"
                       else self.t("Nie idź dalej, bo utkniesz.", "Don't go further or you'll get stuck."))
                lines.append(f"{game_id}\t{self.t('NIE MASZ', 'MISSING')}: {name}! {why} {self.where(name)}\n")
        self.write("sp_ap_block.txt", "".join(lines))

    def write_hud(self, have: set):
        """Dane dla panelu w grze. Przepisywane co obieg - po tym panel poznaje, że klient żyje."""
        clean = lambda text: str(text).replace("|", "/").replace("\n", " ")
        done = self.checked_locations | self.locations_checked
        lines = [f"ts|{time.time():.0f}", "conn|1",
                 f"checks|{len(done)}|{len(self.missing_locations | done)}"]
        here = [CHEST_IDS[c] for c in self.read("sp_ap_area.txt").split() if c in CHEST_IDS]
        here = [i for i in here if i in self.missing_locations or i in done]
        if here:
            left = sum(i not in done for i in here)
            lines.append(f"area|{PLACES[here[0]][0].split(' (')[0]}|{left}|{len(here)}")
        lines += [f"ab|{name}|{int(name in have)}" for name in self.slot_data.get("abilities", [])]
        recent = []
        for item in reversed(self.items_received[-8:]):
            who = "" if item.player == self.slot else f" ({self.t('od', 'from')} {self.player_names[item.player]})"
            recent.append(f"recv|{clean(self.pretty(ID_TO_ITEM.get(item.item, item.item)) + who)}")
        lines += recent + [f"sent|{clean(text)}" for text in self.sent]
        lines += [f"team|{clean(line)}" for line in self.team_lines]
        for location in here[:14]:
            lines.append(f"chest|{clean(PLACES[location][0].split('(')[-1].rstrip(')'))}|{int(location in done)}")
        english = feed.ini_values(self.read("sp_ap_overlay.ini")).get("lang") == "1"
        for item in reversed(self.items_received):
            who = "" if item.player == self.slot else f" ({self.t('od', 'from')} {self.player_names[item.player]})"
            lines.append(f"hist|{clean(feed.pretty(ID_TO_ITEM.get(item.item, item.item), english) + who)}")
        # tracker: rejony, w których coś zostało, na górze
        regions = self.regions()
        for region, (count, total) in sorted(regions.items(), key=lambda r: (r[1][0] == r[1][1], r[0])):
            lines.append(f"reg|{clean(region)}|{count}|{total}")
        # O co można poprosić: brakujące umiejętności, potem sprzęt, którego jeszcze nie masz.
        missing = [n for n in self.slot_data.get("abilities", []) if n not in have]
        missing += [n for n in self.slot_data.get("key_items", []) if n not in have]
        missing += sorted(n for n in self.slot_data.get("gear", GEAR_NAMES) if n not in have)
        lines += [f"want|{name}" for name in missing]
        got = self.have_names()
        lines += [f"key|{clean(self.pretty(name))}|{int(name in got)}|{clean(name)}" for name in self.slot_data.get("key_items", [])]
        lines += [f"stat|{clean(title)}|{clean(value)}" for title, value in self.status_rows()]
        lines += self.text_lines(clean)
        lines += [f"shop|{price}|{clean(store)}|{clean(item)}|{clean(owner)}" for price, store, item, owner in self.shop_rows()]
        self.write("sp_ap_hud.txt", "\n".join(lines) + "\n")

    async def disconnect_hud(self):
        if self.game_dir and self.read("sp_ap_hud.txt"):
            self.write("sp_ap_hud.txt", "conn|0\n")

    async def run_game_commands(self):
        """Komendy kliknięte w panelu (na razie tylko podpowiedzi)."""
        text = self.read("sp_ap_cmd.txt")
        if not text:
            return
        self.remove("sp_ap_cmd.txt")
        for line in text.splitlines()[:3]:
            if line == "!status":
                self.team_asked = time.monotonic()
                await self.send_msgs([{"cmd": "Say", "text": line}])
            elif line.startswith("!hint "):
                await self.send_msgs([{"cmd": "Say", "text": line}])

    def save_care(self, settings: dict):
        """Kopie zapisów i przypominajka - włączane w panelu."""
        try:
            saves = [e for e in os.scandir(self.save_dir) if e.name.lower().endswith(".sav")]
        except OSError:
            return
        if not saves:
            return
        newest = max(saves, key=lambda e: e.stat().st_mtime)
        changed = newest.stat().st_mtime
        if settings.get("backups", "1") == "1" and changed != self.backed_up and time.time() - changed > 3:
            folder = os.path.join(os.path.dirname(self.save_dir), "kopie")
            stamp = time.strftime("%Y%m%d-%H%M%S", time.localtime(changed))
            target = os.path.join(folder, f"{stamp} {newest.name}")
            os.makedirs(folder, exist_ok=True)
            if not os.path.exists(target):
                shutil.copy2(newest.path, target)
            self.backed_up = changed  # dopiero po udanej kopii, inaczej spróbujemy jeszcze raz
            for name in feed.backups_to_remove([n for n in os.listdir(folder) if n.lower().endswith(".sav")]):
                os.remove(os.path.join(folder, name))
        idle = time.time() - max(changed, self.started)
        if settings.get("save_reminder") == "1" and idle > 900 and time.time() - self.reminded > 900:
            self.reminded = time.time()
            minutes = int(idle // 60)
            self.say(self.t(f"Od ostatniego zapisu minęło {minutes} minut. Zapisz grę!",
                            f"{minutes} minutes since your last save. Save now!"), True)

    def what_is_at(self, location: int) -> str:
        info = self.locations_info.get(location)
        if info is None:
            return "?"
        name = self.item_names.lookup_in_slot(info.item, info.player)
        name = self.pretty(name)
        return name if info.player == self.slot else f"{name} → {self.player_names[info.player]}"

    def warn_chinpokomon(self):
        """Wchodzisz tam, gdzie jest Chinpokomon: co za niego dostaniesz i czy można go przegapić."""
        for key in self.read("sp_ap_area.txt").split():
            if key not in CPM or key in self.warned_levels:
                continue
            location, name, missable = CPM[key]
            if location not in self.missing_locations or location in self.locations_checked:
                continue
            if location not in self.locations_info:
                continue  # odpowiedź serwera jeszcze nie przyszła
            self.warned_levels.add(key)
            text = self.t(f"Tu jest Chinpokomon {name}! Za niego: {self.what_is_at(location)}",
                          f"Chinpokomon {name} is here! It gives: {self.what_is_at(location)}")
            if missable:
                text += self.t(" MOŻNA GO PRZEGAPIĆ - zbierz teraz, później się nie da!",
                               " MISSABLE - grab it now, you cannot come back!")
            self.say(text, missable)

    def warn_missable(self):
        """Raz na poziom: są tu skrzynki, do których może nie dać się wrócić."""
        near = [CHEST_IDS[c] for c in self.read("sp_ap_area.txt").split() if c in CHEST_IDS]
        left = [i for i in near if i in self.missing_locations and i not in self.locations_checked and PLACES[i][1]]
        if not left:
            return
        level = PLACES[left[0]][0].split(" (")[0]
        if level not in self.warned_levels:
            self.warned_levels.add(level)
            self.say(self.t(f"UWAGA, {level}: {len(left)} skrzynek, do których możesz nie wrócić. Otwórz je teraz!",
                            f"WARNING, {level}: {len(left)} chests you may never reach again. Open them now!"), True)

    def regions(self) -> dict:
        """rejon -> (zebrane, wszystkie)"""
        done = self.checked_locations | self.locations_checked
        regions = {}
        for location in self.missing_locations | done:
            if location in REGIONS:
                got, total = regions.get(REGIONS[location], (0, 0))
                regions[REGIONS[location]] = (got + (location in done), total + 1)
        return regions

    def shop_rows(self) -> list:
        """Niekupione oferty: (cena, sklep, rzecz, dla kogo)."""
        done = self.checked_locations | self.locations_checked
        rows = []
        for number, location in enumerate(self.shop_locations(), 1):
            info = self.locations_info.get(location)
            if info is None or location in done:
                continue
            owner = self.t("Twoje", "Yours") if info.player == self.slot else self.player_names[info.player]
            item = self.pretty(self.item_names.lookup_in_slot(info.item, info.player))
            price = feed.shop_price(self.seed, number, self.slot_data.get("shop_max_price", 20))
            store = SPOTS[number - 1][0]
            rows.append((price, feed.STORES.get(store, store), item, owner))
        return rows

    def shop_lines(self) -> list:
        return [f"{price:>3}$  {store}: {item} ({owner})" for price, store, item, owner in self.shop_rows()]

    def status_rows(self) -> list:
        have = self.have_names()
        done = self.checked_locations | self.locations_checked
        rows = [(self.t("Lokacje", "Checks"), f"{len(done)}/{len(self.missing_locations | done)}")]
        for title, names in ((self.t("Umiejętności", "Abilities"), self.slot_data.get("abilities", [])),
                             (self.t("Przedmioty fabularne", "Story items"), self.slot_data.get("key_items", []))):
            if names:
                rows.append((title, f"{sum(n in have for n in names)}/{len(names)}"))
        shop = self.shop_locations()
        if shop:
            rows.append((self.t("Kupione w sklepach", "Bought in shops"), f"{sum(i in done for i in shop)}/{len(shop)}"))
        rows.append((self.t("Otrzymane rzeczy", "Items received"), str(len(self.items_received))))
        theirs = {}
        for location, info in self.locations_info.items():
            here = location in self.missing_locations or location in done
            if info.player != self.slot and here:
                sent, total = theirs.get(info.player, (0, 0))
                theirs[info.player] = (sent + (location in done), total + 1)
        for player, (sent, total) in sorted(theirs.items(), key=lambda row: self.player_names[row[0]]):
            rows.append((self.t(f"Dla {self.player_names[player]}", f"For {self.player_names[player]}"), f"{sent}/{total}"))
        fights = self.read("sp_ap_stats.txt").split()
        if len(fights) == 2:
            rows.append((self.t("Stoczone walki", "Fights"), fights[0]))
            rows.append((self.t("Upadki w walce", "Times downed"), fights[1]))
        rows.append((self.t("Cel", "Goal"), self.t("skończony", "complete") if self.finished_game
                     else [self.t("fabuła", "story"), self.t("skrzynki", "chests"), self.t("znajomi", "friends"), "Chinpokomon"][self.slot_data.get("goal", 0)]))
        return rows

    def load_texts(self) -> tuple:
        """(rekordy celów, napisy celów, efekty) - czytane z gry raz."""
        if self.game_texts is None:
            try:
                archive = os.path.join(self.game_dir, "data_archive.oaf")
                code = (loot.languages(self.game_dir) or ["pl"])[0]
                language = os.path.join(self.game_dir, f"data_localized_{code}.oaf")
                records = loot.read_entry(archive, "global\\mission_system\\objectives.ogd")
                titles = dict(texts.strings(loot.read_entry(language, "global\\strings\\objectives.std")))
                effects = texts.effects(texts.strings(loot.read_entry(language, "global\\strings\\status_effects.std")))
                names = dict(texts.strings(loot.read_entry(language, "global\\strings\\generated_items.std")))
                upgrades = texts.upgrades(loot.read_entry(archive, "global\\loot_system\\properties.ogd"),
                                          loot.read_entry(archive, loot.BLUEPRINTS), names)
                self.game_texts = (records, titles, effects, upgrades)
            except (OSError, ValueError, KeyError, struct.error) as e:
                logger.info(f"Nie odczytałem tekstów gry: {e}")
                self.game_texts = (b"", {}, [], [])
        return self.game_texts

    def text_lines(self, clean) -> list:
        records, titles, effects, upgrades = self.load_texts()
        lines = []
        for name in self.read("sp_ap_tasks.txt").split():
            found = texts.objective(records, titles, name) if records else None
            if found:
                lines.append(f"task|{clean(found[0])}|{clean(found[1])}")
        lines += [f"fx|{clean(name)}|{clean(text)}" for name, text in effects]
        lines += [f"up|{kind}|{clean(name)}|{clean(effect)}|{price}" for kind, name, effect, price in upgrades]
        return lines

    def celebrate(self):
        """Pochwała za wyczyszczony rejon i za kolejne ćwiartki skrzynek."""
        chests = set(CHEST_IDS.values()) & (self.missing_locations | self.checked_locations)
        done = len(chests & (self.checked_locations | self.locations_checked))
        quarter = done * 4 // len(chests) if chests else 0
        if self.milestone is not None and quarter > self.milestone:
            self.say(self.t(f"Skrzynki: {done}/{len(chests)} - to już {quarter * 25}%!",
                            f"Chests: {done}/{len(chests)} - that's {quarter * 25}%!"))
        self.milestone = quarter
        regions = self.regions()
        if self.cleared is None:  # to, co było zebrane przed połączeniem, nie jest nowiną
            self.cleared = set()
            feed.cleared_regions(regions, self.cleared)
            return
        for name in feed.cleared_regions(regions, self.cleared):
            self.say(self.t(f"Rejon wyczyszczony: {name}!", f"Area cleared: {name}!"))

    def warn_doors(self):
        """Wchodzisz w okolicę z zamkniętymi drzwiami, a klucza jeszcze nie masz."""
        keys = [k for k in self.slot_data.get("key_items", []) if k in KEYS]
        if not keys and "Pek Kluczy" not in self.slot_data.get("key_items", []):
            return
        missing = set(KEYS) - self.have_names()
        for level, key in feed.door_warnings(self.read("sp_ap_area.txt").split(), DOORS, missing):
            if f"{level}:{key}" not in self.warned_levels:
                self.warned_levels.add(f"{level}:{key}")
                self.say(self.t(f"Są tu drzwi: {KEYS[key][1]}. Nie masz jeszcze klucza.",
                                f"A locked door here ({key}). You don't have the key yet."))

    def warn_version(self):
        """Gra działa na starszym modzie niż klient: część rzeczy może nie działać."""
        running, mine = feed.dll_version(self.read("sp_ap.log")), world_version()
        try:  # log sprzed aktualizacji mówi o starym modzie - gra jeszcze nie była włączona
            old = os.path.getmtime(os.path.join(self.game_dir, "sp_ap.log")) < os.path.getmtime(
                os.path.join(self.game_dir, "dinput8.dll"))
        except (OSError, TypeError):
            old = False
        if old:
            return
        if running and mine and running != mine and not self.version_warned:
            self.version_warned = True
            self.say(self.t(f"Mod w grze ma wersję {running}, a klient {mine}. Uruchom instalator i włącz grę od nowa.",
                            f"Game mod is {running}, client is {mine}. Run the installer and restart the game."), True)

    def chest_locations(self) -> list:
        """Skrzynki, które mają dostać podpisaną rzecz (poza trybem zwykłego łupu)."""
        if not (self.slot_data.get("remove_vanilla_loot") or self.slot_data.get("random_chests")):
            return []
        here = self.missing_locations | self.checked_locations
        return sorted(location for location in CHEST_IDS.values() if location in here)

    def scout_needed(self) -> list:
        return self.chest_locations() + (self.shop_locations() if self.slot_data.get("shop_slots") else [])

    def chest_labels(self) -> list:
        """(skrzynka, skrót etykiety, id nazwy, id opisu, napis, opis) - dokładnie to, co w skrzynce dostaniesz."""
        english = feed.ini_values(self.read("sp_ap_overlay.ini")).get("lang") == "1"
        pick = self.picker(f"{self.seed}-{self.slot}")
        by_location = {location: chest for chest, location in CHEST_IDS.items()}
        wanted, real = [], {}
        for location in self.chest_locations():
            info = self.locations_info.get(location)
            if info is None:
                return []
            name = self.item_names.lookup_in_slot(info.item, info.player)
            mine = info.player == self.slot
            shown = self.pretty(name)
            if mine and name in GRANTS and GRANTS[name][0] == "random":
                # losujemy już teraz, żeby w skrzynce stała prawdziwa nazwa broni
                picked = pick(f"{self.slot}:{location}", GRANTS[name][1])
                shown = next((title for game_id, _, title, _, _ in FULL if game_id == picked), shown)
            if mine and name in GRANTS:
                # Swoje rzeczy, które da się włożyć do skrzynki, leżą tam naprawdę.
                kind, what, count = GRANTS[name]
                if kind == "random":
                    kind, what = "give", pick(f"{self.slot}:{location}", what)
                if kind == "give" and what:
                    real[by_location[location]] = (texts.lookup3(what), location)
                    continue
                if kind == "money":
                    real[by_location[location]] = (("cash", count), location)
                    continue
                if kind == "set" and len(what) == 1:  # pojedynczy klucz to też zwykły przedmiot
                    real[by_location[location]] = (texts.lookup3(what[0]), location)
                    continue
            owner = self.t("Twoje", "Yours") if mine else self.player_names[info.player]
            wanted.append((by_location[location], feed.chest_label(shown, owner, mine, english), owner))
        out = []
        # Imiennych etykiet jest mniej niż skrzynek: najpierw dostają je nieotwarte z początku gry.
        done = {chest for location, chest in by_location.items() if location in self.checked_locations}
        wanted.sort(key=lambda row: (row[0] in done, feed.chest_order(row[0])))
        for chest, (number, text) in feed.assign_labels(wanted, len(LABELS)).items():
            token, token_hash, name_id, text_id = LABELS[number]
            out.append((chest, token_hash, name_id, text_id, text,
                        self.t("Rzecz z Archipelago. Po wzięciu trafia tam, gdzie mówi nazwa.",
                               "Archipelago item. Taking it sends it where the name says.")))
        # pilnujemy wszystkich: gra mogła wczytać etykiety z poprzedniego układania
        self.write("sp_ap_labels.txt", "".join(f"{row[0]}\n" for row in LABELS))
        self.real_chests = {chest: f"{self.slot}:{location}" for chest, (_, location) in real.items()}
        out += [(chest, item, None, None, "", "") for chest, (item, _) in real.items()]
        return out

    def shop_locations(self) -> list:
        here = self.missing_locations | self.checked_locations
        return [i for i in (LOCATION_IDS[n] for n in SHOP[:self.slot_data.get("shop_slots", 0)]) if i in here]

    def offers(self) -> list:
        """Co leży w sklepach oraz lista dla DLL. Sprzedane rzeczy w jednej sztuce znikają ze sklepu
        (przy następnym uruchomieniu gry); Twoje mikstury zostają i można je dokupować."""
        offers, watched = [], []
        for number, location in enumerate(self.shop_locations(), 1):
            info = self.locations_info.get(location)
            if info is None:
                return []
            token, token_hash, name_id, text_id, _ = TOKENS[number - 1]
            price = feed.shop_price(self.seed, number, self.slot_data.get("shop_max_price", 20))
            item = self.item_names.lookup_in_slot(info.item, info.player)
            owner = self.t("Twoje", "Yours") if info.player == self.slot else self.player_names[info.player]
            kind, game_id = GRANTS.get(item, ("-", "-", 0))[:2]
            again = feed.restock(kind, game_id, info.player == self.slot)
            watched.append(f"{token} shop_{number} {price} {again}\n")
            if location in self.checked_locations | self.locations_checked and again == "-":
                continue  # wyprzedane
            stock = (self.t("Można dokupować.", "You can buy more.") if again != "-"
                     else self.t("Jedna sztuka.", "Only one in stock."))
            text = self.t(f"Przedmiot z Archipelago dla: {owner}. {stock}", f"Archipelago item for: {owner}. {stock}")
            offers.append((token_hash, name_id, text_id, f"{owner}: {self.pretty(item)}"[:60], text, price, number - 1))
        self.write("sp_ap_shop.txt", "".join(watched))
        return offers

    def store_gear(self, offers: list) -> list:
        """Przelosowany sprzęt w sklepach. Miejsce po kupionej rzeczy z Archipelago znika ze sklepu."""
        gear = self.slot_data.get("store_gear", [])
        if not gear:
            return []
        filled = {offer[6] for offer in offers}
        empty = [[store, position, 0] for number, (store, position) in enumerate(SPOTS[:self.slot_data.get("shop_slots", 0)])
                 if number not in filled]
        # rozgrywki wygenerowane wcześniej mogły mieć na liście pierwszy sklep - jego nie ruszamy nigdy
        return feed.safe_gear(gear, QUEST_SHOP, SPOTS[:self.slot_data.get("shop_slots", 0)]) + empty

    def prepare(self):
        """Ustawienia tego seeda, które DLL i gra czytają z plików."""
        if self.slot_data.get("fight_checks"):
            self.write("sp_ap_fights.txt", f"{self.slot_data['fight_checks']}\n")
        else:
            self.remove("sp_ap_fights.txt")
        if self.slot_data.get("chest_bonus"):
            self.write("sp_ap_bonus.txt", "1\n")
        else:
            self.remove("sp_ap_bonus.txt")
        here = self.missing_locations | self.checked_locations
        chests = {chest for chest, location in CHEST_IDS.items() if location in here}
        if not self.shop_ready:
            return  # najpierw serwer musi powiedzieć, co leży w sklepach
        try:
            offers = self.offers() if self.slot_data.get("shop_slots") else []
            self.real_chests, placed = {}, set()
            rows = self.chest_labels()
            message = loot.apply(self.game_dir, bool(self.slot_data.get("remove_vanilla_loot")), chests, offers,
                                 self.store_gear(offers), bool(self.slot_data.get("replace_enemy_loot")),
                                 rows, placed, str(self.seed), self.slot_data.get("chest_extra", 2))
            if rows:  # DLL przy starcie gry sprawdza, czy skrzynki są z tej rozgrywki
                self.write("sp_ap_lootseed.txt", f"{self.seed}-{self.slot}\n")
            # tylko to, co naprawdę trafiło do skrzynki, pomijamy przy rozdawaniu
            self.inchest = {self.real_chests[chest] for chest in placed or () if chest in self.real_chests}
        except (OSError, ValueError, KeyError) as e:
            message = f"Nie udało się zmienić plików gry: {e}"
        if message:
            logger.info(message)
            # Pierwsze ustawienie po połączeniu przy włączonej grze: ta zmiana zadziała dopiero po restarcie.
            if self.restart_notice and self.game_running():
                self.say(self.t("Uruchom grę ponownie, żeby sklepy i skrzynki się zmieniły!",
                                "Restart the game to apply shop and chest changes!"), True)
        self.restart_notice = False


async def watch(ctx: SouthParkContext):
    warned = False
    while not ctx.exit_event.is_set():
        if ctx.ready and ctx.slot is not None:
            if ctx.game_dir:
                try:
                    await ctx.sync()
                except OSError as e:
                    logger.warning(f"Nie mogę zapisać w folderze gry: {e}")
                except Exception:  # błąd w jednym obiegu nie może po cichu wyłączyć synchronizacji
                    logger.exception("Błąd synchronizacji z grą - próbuję dalej")
            elif not warned:
                warned = True
                logger.info("Nie znalazłem gry. Wpisz /gamedir i ścieżkę do folderu.")
        await asyncio.sleep(1)


async def main(args):
    ctx = SouthParkContext(args.connect, args.password, args.gamedir)
    ctx.auth = args.name
    ctx.server_task = asyncio.create_task(server_loop(ctx), name="server loop")
    if gui_enabled:
        ctx.run_gui()
    ctx.run_cli()
    watcher = asyncio.create_task(watch(ctx), name="south park watch")
    await ctx.exit_event.wait()
    await watcher
    await ctx.shutdown()


def launch(*argv: str):
    Utils.init_logging("SouthParkClient", exception_logger="Client")
    parser = get_base_parser(description="South Park: The Stick of Truth client")
    parser.add_argument("--name", default=None, help="Nazwa slotu")
    parser.add_argument("--gamedir", default=None, help="Folder gry")
    asyncio.run(main(parser.parse_args(argv)))
