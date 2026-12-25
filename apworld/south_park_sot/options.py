"""Ustawienia gracza. Nazwy (display_name), opisy i kategorie widać w Options Creatorze."""
from dataclasses import dataclass

from Options import Choice, DefaultOnToggle, OptionGroup, OptionList, PerGameCommonOptions, Range, Toggle


# ---------------------------------------------------------------- cel gry
class Goal(Choice):
    """Czym wygrywasz.
    story: przechodzisz grę do końca (domyślnie).
    chests / friends / chinpokomon: zbierasz tyle skrzynek, znajomych albo Chinpokomonów, ile ustawisz niżej."""
    display_name = "Cel gry"
    option_story = 0
    option_chests = 1
    option_friends = 2
    option_chinpokomon = 3


class GoalAmount(Range):
    """Ile trzeba zebrać, gdy cel to nie "story". Przy "story" nie ma znaczenia.
    Sam się zmniejsza do trzech czwartych tego, co istnieje, żeby dało się wygrać."""
    display_name = "Ile zebrać do celu"
    range_start = 5
    range_end = 250
    default = 20


# ---------------------------------------------------------------- miejsca z przedmiotami
class MissableChests(DefaultOnToggle):
    """Czy liczyć skrzynki z miejsc, do których może nie dać się wrócić (statek kosmitów, klinika, Kanada...).
    Nigdy nie leży w nich nic ważnego."""
    display_name = "Skrzynki do przegapienia"


class ChinpokomonChecks(Toggle):
    """30 Chinpokomonów to dodatkowe miejsca z przedmiotami. Gdy jesteś w pobliżu, gra mówi, co za niego
    dostaniesz, i ostrzega, jeśli możesz go potem już nie zdobyć."""
    display_name = "Chinpokomony"


class FriendChecks(Toggle):
    """Każdy nowy znajomy na portalu daje przedmiot. Nigdy nic ważnego, bo łatwo ich przegapić."""
    display_name = "Znajomi z portalu"


class QuestChecks(Toggle):
    """Każde skończone zadanie daje przedmiot. Nigdy nic ważnego, bo część łatwo przegapić."""
    display_name = "Zadania (questy)"


class ProgressionDepth(Choice):
    """Jak daleko w fabule mogą leżeć ważne rzeczy, Twoje i kumpli (rozdziały są przybliżone).
    anywhere: wszędzie. no_finale: nie w końcówce. town_only: tylko na początku i w mieście."""
    display_name = "Jak głęboko leżą ważne rzeczy"
    option_anywhere = 0
    option_no_finale = 1
    option_town_only = 2
    default = 1


class MissableWarnings(DefaultOnToggle):
    """Ostrzeżenie na ekranie, gdy wchodzisz tam, skąd możesz nie wrócić, a zostały Ci skrzynki."""
    display_name = "Ostrzeżenia o przegapieniu"


# ---------------------------------------------------------------- sprzęt
class RandomWeapons(Range):
    """Ile losowych broni białych krąży po grze (Twojej i kumpli). W grze jest ich 77."""
    display_name = "Losowe bronie"
    range_start = 0
    range_end = 77
    default = 77


class RandomBows(Range):
    """Ile losowych łuków, kusz i innej broni dystansowej. W grze jest ich 28."""
    display_name = "Losowe łuki"
    range_start = 0
    range_end = 28
    default = 28


class RandomArmor(Range):
    """Ile losowych części zbroi: hełmów, tułowi i rękawic. W grze jest ich 168."""
    display_name = "Losowe zbroje"
    range_start = 0
    range_end = 168
    default = 168


class ObtainableGearOnly(Toggle):
    """Losuj tylko sprzęt, który da się zdobyć w zwykłej grze: bez zestawów z DLC i rzeczy testowych."""
    display_name = "Tylko sprzęt ze zwykłej gry"


class AutoEquip(Toggle):
    """Najnowsza broń, łuk, hełm, tułów i rękawice zakładają się same i możesz je potem zmienić (blokadę włączysz w menu w grze).
    Wyłącza pułapkę z zabawkowym mieczem."""
    display_name = "Auto-equip"


class RandomizeKeyItems(Choice):
    """Strój gota i kostium serowy (całe komplety) oraz klucze trafiają do puli.
    in_your_house: w skrzynkach w Twoim domu. anywhere: w dowolnej skrzynce w domu i na ulicach miasta
    (dostępne od pierwszego dnia, także za zamkniętymi drzwiami, gdy klucz da się zdobyć
    wcześniej) albo u kumpli. W domu klucze są jednym pękiem, po mieście każdy osobno. Gdyby coś stanęło: /unlock got, serowy lub klucze."""
    display_name = "Losuj przedmioty fabularne"
    option_off = 0
    option_in_your_house = 1
    option_anywhere = 2
    default = 0


class FightChecks(Range):
    """Tyle wygranych walk to lokacje Archipelago (0 = wyłączone). Leżą w nich tylko drobiazgi i pułapki,
    więc walkę można spokojnie ominąć i nic ważnego nie przepadnie."""
    display_name = "Wygrane walki jako lokacje"
    range_start = 0
    range_end = 60
    default = 0


class ReplaceEnemyLoot(DefaultOnToggle):
    """Gdy walki są lokacjami: przeciwnicy nie upuszczają gratów ani sprzętu - zamiast tego jest rzecz
    z Archipelago. Kasa, mikstury i przedmioty z zadań wypadają jak zwykle."""
    display_name = "Podmień łup z przeciwników"


class RerollStores(DefaultOnToggle):
    """Broń i zbroje w sklepach są losowane z całej puli gry. Co trafi do sklepu, nie wypadnie ze skrzynki,
    więc nie dostaniesz dwa razy tego samego. Cztery startowe bronie klas zostają."""
    display_name = "Losowy sprzęt w sklepach"


class GearItems(Range):
    """Dodatkowe, z góry znane stroje i bronie (nielosowane)."""
    display_name = "Stałe części sprzętu"
    range_start = 0
    range_end = 100
    default = 0


class WeaponPatches(DefaultOnToggle):
    """Słabsze naszywki do broni i zbroi, po jednej z każdego rodzaju."""
    display_name = "Naszywki"


class Dyes(DefaultOnToggle):
    """Dziewięć dodatkowych kolorów barwników."""
    display_name = "Barwniki"


class MoneyPercent(Range):
    """Jaka część mikstur zamienia się w drobną kasę (3, 5 albo 10 dolarów)."""
    display_name = "Kasa zamiast mikstur (%)"
    range_start = 0
    range_end = 40
    default = 5


class ChestLoot(Choice):
    """Co widzisz w skrzynce. archipelago_item: rzecz z Archipelago (plus 0-2 drobiazgi), podpisaną tak jak to, co dostajesz
    (np. "Chopesz wyznawcy" albo "Dla Kumpel: Mothwing Cloak"). small_extra: to samo, a mod dorzuca
    Ci drobiazg. vanilla: cały zwykły łup z gry. Klucze i rzeczy z zadań zostają, chyba że je losujesz."""
    display_name = "Zawartość skrzynek"
    option_archipelago_item = 0
    alias_only_archipelago = 0
    alias_random_items = 0
    option_small_extra = 1
    option_vanilla = 2
    default = 0


# ---------------------------------------------------------------- pułapki i ekipa
class ChestExtraItems(Range):
    """Ile dodatkowych drobiazgów (mikstury, graty na sprzedaż) może wylosować jedna skrzynka, obok rzeczy
    z Archipelago. 2 = w skrzynce od 1 do 3 rzeczy. 0 = tylko rzecz z Archipelago."""
    display_name = "Dodatkowe rzeczy w skrzynce (max)"
    range_start = 0
    range_end = 4
    default = 2


class TrapPercent(Range):
    """Jaka część całej puli to pułapki: kradzież 5 dolarów, zabawkowy miecz w ręce
    albo zły efekt na następną walkę (krwawienie, słabszy atak, słabsze moce)."""
    display_name = "Pułapki (%)"
    range_start = 0
    range_end = 30
    default = 0


class BonusPercent(Range):
    """Jaka część całej puli to bonusy: na następną walkę mocniejszy atak, mocniejsze moce albo lepszy pancerz."""
    display_name = "Bonusy w walce (%)"
    range_start = 0
    range_end = 30
    default = 0


class ShopProgression(Toggle):
    """Czy w Twoich sklepach mogą leżeć kluczowe rzeczy kumpli. Wyłączone: tylko drobniejsze,
    żeby nikt nie przeszedł gry zakupami na samym początku."""
    display_name = "Kluczowe rzeczy kumpli w sklepach"


class DeathLink(Toggle):
    """Gdy ktoś z ekipy (z włączonym DeathLink) zginie, giniesz i Ty (w walce padasz, na mapie cofa Cię do punktu kontrolnego). Twoja śmierć zabija ich."""
    display_name = "DeathLink"


class Shop(Toggle):
    """W zwykłych sklepach w grze leżą dodatkowe rzeczy z Archipelago: Twoje i kumpli. Nazwa mówi, co to
    i dla kogo, a płacisz normalnie kasą z gry. Po zakupie wyjdź ze sklepu, żeby mod go zauważył."""
    display_name = "Rzeczy w sklepach"


class ShopSlots(Range):
    """Ile takich rzeczy jest rozrzuconych po sklepach."""
    display_name = "Ile rzeczy w sklepach"
    range_start = 3
    range_end = 40
    default = 15


class ShopMaxPrice(Range):
    """Każda rzecz z Archipelago w sklepie kosztuje losowo od 1 dolara do tej kwoty."""
    display_name = "Najwyższa cena w sklepie ($)"
    range_start = 1
    range_end = 100
    default = 20


# ---------------------------------------------------------------- umiejętności
class ShuffleFarts(Toggle):
    """Dragonshout i Cup-A-Spell są gdzieś w puli. Dopóki ich nie znajdziesz, lekcja pierda u Cartmana
    jest zamknięta, więc nie da się w niej utknąć."""
    display_name = "Losuj pierdy"


class ShuffleProbeAndDust(Toggle):
    """EKSPERYMENTALNE: sonda kosmitów i pył gnomów są gdzieś w puli, a fabuła ich nie daje.
    Może zablokować grę (awaryjnie komenda /unlock w kliencie)."""
    display_name = "Losuj sondę i pył gnomów"


class GadgetSafety(DefaultOnToggle):
    """Sonda i pył gnomów: fabuła i tak je przyzna w chwili, gdy są potrzebne (możesz je dostać wcześniej
    od kumpli). Wyłączone: tryb twardy - gra ich nie da i możesz utknąć (ratunek: /unlock)."""
    display_name = "Bezpiecznik sondy i pyłu"


class FriendItemsAtStart(OptionList):
    """Rzeczy kumpli, które mają leżeć w Twoich pierwszych skrzynkach (dom), żeby nie czekali na nie pół gry.
    Wpisz nazwy z ich gier, np. ["Mothwing_Cloak"] (dash z Hollow Knighta). Najwyżej 4."""
    display_name = "Rzeczy kumpli na Twoim starcie"


class AbilityPlacement(Choice):
    """Gdzie mogą leżeć losowane umiejętności.
    early_chests: w Twoich pierwszych skrzynkach (bezpieczniej). anywhere: także u kumpli."""
    display_name = "Gdzie leżą umiejętności"
    option_early_chests = 0
    option_anywhere = 1


# ---------------------------------------------------------------- wygląd
class PanelStyle(Choice):
    """Wygląd panelu w grze na start: minimal (prosty, ciemny), paper (wycinanki), comic (komiks), retro (stare RPG).
    W grze zmienisz go klawiszem Insert."""
    display_name = "Wygląd panelu"
    option_paper = 0
    option_comic = 1
    option_retro = 2
    option_minimal = 3
    default = 3


class Language(Choice):
    """Język panelu i komunikatów."""
    display_name = "Język"
    option_polish = 0
    option_english = 1


@dataclass
class SouthParkOptions(PerGameCommonOptions):
    goal: Goal
    goal_amount: GoalAmount
    missable_chests: MissableChests
    chinpokomon_checks: ChinpokomonChecks
    friend_checks: FriendChecks
    quest_checks: QuestChecks
    progression_depth: ProgressionDepth
    missable_warnings: MissableWarnings
    random_weapons: RandomWeapons
    random_bows: RandomBows
    random_armor: RandomArmor
    obtainable_gear_only: ObtainableGearOnly
    auto_equip: AutoEquip
    fight_checks: FightChecks
    replace_enemy_loot: ReplaceEnemyLoot
    reroll_stores: RerollStores
    randomize_key_items: RandomizeKeyItems
    gear_items: GearItems
    weapon_patches: WeaponPatches
    dyes: Dyes
    money_percent: MoneyPercent
    chest_loot: ChestLoot
    chest_extra_items: ChestExtraItems
    trap_percent: TrapPercent
    bonus_percent: BonusPercent
    death_link: DeathLink
    shop: Shop
    shop_slots: ShopSlots
    shop_max_price: ShopMaxPrice
    shop_progression: ShopProgression
    shuffle_farts: ShuffleFarts
    shuffle_probe_and_dust: ShuffleProbeAndDust
    gadget_safety: GadgetSafety
    friend_items_at_start: FriendItemsAtStart
    ability_placement: AbilityPlacement
    panel_style: PanelStyle
    language: Language


GROUPS = [
    OptionGroup("1. Cel gry", [Goal, GoalAmount]),
    OptionGroup("2. Gdzie leżą przedmioty", [MissableChests, ChinpokomonChecks, FriendChecks, QuestChecks,
                                            ProgressionDepth, MissableWarnings]),
    OptionGroup("3. Broń i zbroje", [RandomWeapons, RandomBows, RandomArmor, ObtainableGearOnly, AutoEquip, RerollStores, GearItems]),
    OptionGroup("4. Inne przedmioty", [WeaponPatches, Dyes, MoneyPercent, ChestLoot, ChestExtraItems]),
    OptionGroup("5. Pułapki i ekipa", [TrapPercent, BonusPercent, DeathLink]),
    OptionGroup("6. Sklep", [Shop, ShopSlots, ShopMaxPrice, ShopProgression]),
    OptionGroup("Ekipa na start", [FriendItemsAtStart]),
    OptionGroup("Walki", [FightChecks, ReplaceEnemyLoot]),
    OptionGroup("7. Umiejętności", [ShuffleFarts, ShuffleProbeAndDust, GadgetSafety, AbilityPlacement, RandomizeKeyItems]),
    OptionGroup("8. Wygląd", [PanelStyle, Language]),
]
