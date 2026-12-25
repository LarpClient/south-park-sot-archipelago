# Tego mod nie rusza, bo gra tego wymaga (klucze, rzeczy z zadań, stroje gotów i serowy). Wygenerowane z plików gry.
from .shop import SPOTS as _ALL

#: skrzynki z kluczami, Chinpokomonami i rzeczami z zadań - zachowują swoją zawartość
QUEST_CHESTS = frozenset(['chest_n_10206_01', 'chest_n_10237_00', 'chest_n_10604_00', 'chest_n_10728_00', 'chest_t3_10204_00', 'chest_t3_10210_00', 'chest_t3_10211_00', 'chest_t3_10211_01', 'chest_t3_10234_01', 'chest_t3_10235_00', 'chest_t3_10236_02', 'chest_t3_10259_02', 'chest_t3_10259_03', 'chest_t3_10262_00', 'chest_t3_10271_02', 'chest_t3_10733_00', 'chest_t3_10901_01', 'chest_t3_12302_00', 'chest_t3_14003_00', 'chest_t3_30101_00', 'chest_t3_30202_00', 'chest_t3_30501_00', 'chest_t3_30602_00', 'chest_t3_31101_00'])
#: (sklep, pozycja) - nie podmieniamy ani nie zakrywamy
QUEST_SHOP = frozenset([('store_al_gore', 13), ('store_al_gore', 14), ('store_al_gore', 15), ('store_cartman', 1), ('store_elf', 27), ('store_elf', 38), ('store_goth', 16), ('store_goth', 17), ('store_goth', 18), ('store_rhinoplasty', 0), ('store_rhinoplasty', 1), ('store_rhinoplasty', 2), ('store_rhinoplasty', 3), ('store_rhinoplasty', 4), ('store_sparkle', 17), ('store_sparkle', 18), ('store_sparkle', 19), ('store_sparkle', 20), ('store_tweek', 0)])
#: miejsca na rzeczy z Archipelago po odjęciu chronionych
SPOTS = [s for s in _ALL if s not in QUEST_SHOP] + [('store_clyde', 1), ('store_pta', 16), ('store_bum', 19)]

#: Sklep z tutorialu (w plikach gry nazywa się "store_banff", choć stoi w forcie): tam kupujesz broń klasy
#: na 1. poziom, żeby w ogóle zacząć pierwszą walkę. Nie wolno w nim nic ruszać.
FIRST_STORE = "store_banff"
QUEST_SHOP = QUEST_SHOP | {(FIRST_STORE, position) for position in range(17)}
SPOTS = [s for s in SPOTS if s[0] != FIRST_STORE]

#: Pozycje, których gracz może nigdy nie zobaczyć (warunki "StoreHidden..." i "StoreTest..." z plików gry)
#: oraz sklepy, których nie ma nigdzie w świecie. Nic tam nie wkładamy.
HIDDEN = frozenset([('store_bum', 22), ('store_bum', 23), ('store_bum', 24), ('store_cartman', 8), ('store_cartman', 9), ('store_cartman', 10), ('store_cartman_clyde', 4), ('store_cartman_clyde', 5), ('store_cartman_clyde', 6), ('store_cartman_clyde', 7), ('store_scott_school_atk', 12), ('store_scott_school_atk', 13), ('store_sparkle', 32)])
UNPLACED = ('store_rhinoplasty_jobs', 'store_elf_school_atk')
QUEST_SHOP = QUEST_SHOP | HIDDEN | {(store, position) for store in UNPLACED for position in range(50)}
SPOTS = [s for s in SPOTS if s not in QUEST_SHOP] + [('store_pta', 15), ('store_pta', 14), ('store_pta', 13)]
#: maska przeciwgazowa u elfów: bez niej ochroniarz przy bramie nie przepuści (quest 102_mq10), więc
#: nie wolno jej przelosować. Dopisana po wyliczeniu SPOTS, żeby nie przesunąć ofert w starych rozgrywkach.
QUEST_SHOP = QUEST_SHOP | {("store_elf", 37)}
#: sprzęt z tamtych sklepów nie bierze udziału w losowaniu, żeby nie mógł się powtórzyć
UNPLACED_GEAR = frozenset(['costume_hazmat_helmet_t01', 'costume_qzzbrsz0xeaa', 'costume_qzzc21fhdhaa', 'costume_qzze5tsirhaa', 'costume_qzzgsarwwfaa', 'costume_qzzhd32bacaa', 'wpn_qzzzzzziycsiydaa'])
