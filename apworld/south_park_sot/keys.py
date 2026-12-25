# Przedmioty fabularne do losowania (opcja "Losuj przedmioty fabularne"). Wygenerowane z plików gry.
#: pojedyncze klucze: nazwa w Archipelago -> (ładna nazwa, co otwiera, co dostajesz w grze)
KEYS = {
    'Klucz: Garaz Cartmana': ('Klucz: garaż Cartmana', 'garaż Cartmana', 'item_qzzzzzjz3faybaa'),
    'Klucz: Garaz Broflovskich': ('Klucz: garaż Broflovskich', 'garaż Broflovskich', 'item_qzzzzzcc35kxlaa'),
    'Klucz: Biuro Informacyjne': ('Klucz: biuro informacyjne', 'biuro informacyjne w centrum', 'item_qzzzzzh2ychkxba'),
    'Klucz: Cela': ('Klucz: cela', 'celę w areszcie', 'item_qzzzzzeh2zgaiba'),
    'Gacie': ('Gacie', 'zadanie z gaciami', 'item_qzzzzzcdjmaieca'),
    'Klucz: Garaz Jimmiego': ("Klucz: garaż Jimmy'ego", "garaż Jimmy'ego", 'item_qzzzzzigoumgraa'),
    'Klucz: Garaz Stotchow': ('Klucz: garaż Stotchów', 'garaż Stotchów', 'item_qzzzzzhhyqngcaa'),
    'Klucz: Skrytka Szefa': ('Klucz: skrytka Szefa', 'starą skrytkę na poczcie', 'item_qzzzzzf2tpe0xaa'),
    'Klucz: Oboz Elfow': ('Klucz: obóz elfów', 'obóz elfów', 'item_qzzzzzixde0oqaa'),
    'Klucz: Twoj Dom': ('Klucz: twój dom', 'drzwi Twojego domu', 'item_qzzzzzg5h0m41aa'),
    'Klucz: Biuro Biznesowe': ('Klucz: biuro biznesowe', 'biuro biznesowe w centrum', 'item_qzzzzzi2cdhjtaa'),
    'Klucz: Silownia': ('Klucz: siłownia', 'siłownię', 'item_qzzzzzh2tshsvaa'),
    'Klucz: Siedlisko Chaosu': ('Klucz: Siedlisko Chaosu', 'Siedlisko Chaosu', 'item_qzzzzzdypo41faa'),
    'Klucz: Sypialnia Stoleyow': ('Klucz: sypialnia Stoleyów', 'sypialnię rodziców Stoleya', 'item_qzzzzzhpqcqteaa'),
    'Klucz: Skrytka Policyjna': ('Klucz: skrytka policyjna 5', 'skrytkę policyjną nr 5', 'item_qzzzzzjpcl4ziaa'),
}
OUTFIT_ITEMS = ("Stroj Gota", "Kostium Serowy")
#: nazwa -> co dostajesz w grze (zestawy i pojedyncze klucze)
KEY_ITEMS = {
    "Stroj Gota": ("costume_goth_torso_t01", "costume_goth_helmet_t01", "costume_goth_gloves_t01"),
    "Kostium Serowy": ("costume_cheese_torso_t01", "costume_cheese_helmet_t01", "costume_cheese_gloves_t01"),
    "Pek Kluczy": ('item_qzzzzzjz3faybaa', 'item_qzzzzzcc35kxlaa', 'item_qzzzzzh2ychkxba', 'item_qzzzzzeh2zgaiba', 'item_qzzzzzcdjmaieca', 'item_qzzzzzigoumgraa', 'item_qzzzzzhhyqngcaa', 'item_qzzzzzf2tpe0xaa', 'item_qzzzzzixde0oqaa', 'item_qzzzzzg5h0m41aa', 'item_qzzzzzi2cdhjtaa', 'item_qzzzzzh2tshsvaa', 'item_qzzzzzdypo41faa', 'item_qzzzzzhpqcqteaa', 'item_qzzzzzjpcl4ziaa'),
    **{name: (grant,) for name, (_, _, grant) in KEYS.items()},
    # na końcu, żeby nie przesunąć numerów starszych przedmiotów
    "Maska Przeciwgazowa": ("costume_hazmat_helmet_t01",),
}
#: stroje z zadań: auto-equip ich nie zakłada, a gdy je nosisz, niczego nie przebiera
OUTFITS = frozenset(KEY_ITEMS["Stroj Gota"] + KEY_ITEMS["Kostium Serowy"])
#: (tabela łupu albo sklep, pozycja) - skąd te rzeczy znikają, gdy są losowane
KEY_SOURCES = [('102_p_duct_tape', 0), ('chest_n_10206_01', 3), ('chest_n_10604_00', 4), ('chest_n_10714_00', 0), ('chest_t3_10204_00', 1), ('chest_t3_10210_00', 1), ('chest_t3_10211_00', 1), ('chest_t3_10235_00', 1), ('chest_t3_10236_02', 0), ('chest_t3_10250_patch', 2), ('chest_t3_10259_02', 1), ('chest_t3_10709_02_k', 0), ('chest_t3_10732_01', 0), ('chest_t3_11002_cow2', 2), ('chest_t3_11402_key', 1), ('chest_t3_12302_00', 1), ('chest_t3_14003_00', 1), ('store_al_gore', 13), ('store_al_gore', 14), ('store_al_gore', 15), ('store_goth', 16), ('store_goth', 17), ('store_goth', 18)]
#: skrzynki w Twoim domu: otwarte od startu i zawsze można do nich wrócić
HOUSE_LEVELS = ("chest_t3_10201_", "chest_t3_10203_")
#: rejon -> klucze potrzebne, żeby dostać się do tamtejszych skrzynek (drzwi odczytane z map gry:
#: world\\cells\\*_artobj.opf i *_obj). Garaże są w rejonach osiedli i nie wiadomo, która skrzynka
#: jest za którymi drzwiami, więc całe osiedle liczymy jako "potrzebne klucze do garaży".
LOCKS = {
    "10204": ("Klucz: Garaz Cartmana", "Klucz: Garaz Stotchow"),
    "10215": ("Klucz: Garaz Broflovskich",),
    "10271": ("Klucz: Garaz Jimmiego",),
    "10243": ("Klucz: Biuro Informacyjne",),
    "10244": ("Klucz: Biuro Biznesowe",),
}
#: rejon, w którym stoją drzwi -> klucz do nich (do ostrzeżenia w grze)
DOORS = {
    "10204": ("Klucz: Garaz Cartmana", "Klucz: Garaz Stotchow"), "10207": ("Klucz: Biuro Informacyjne",),
    "10215": ("Klucz: Garaz Broflovskich",), "10237": ("Klucz: Skrytka Szefa",), "10252": ("Klucz: Biuro Biznesowe",),
    "10258": ("Klucz: Cela",), "10271": ("Klucz: Garaz Jimmiego",), "10903": ("Klucz: Siedlisko Chaosu",),
    "13902": ("Klucz: Sypialnia Stoleyow",),
}
#: dom i ulice dostępne od pierwszego dnia, bez drzwi i misji po drodze
TOWN_LEVELS = tuple(f"chest_t3_{level}_" for level in (10201, 10203, 10207, 10208, 10219, 10222, 10252, 10262, 10272, 10275))
#: słowa do /unlock
KEY_WORDS = {"got": "Stroj Gota", "serowy": "Kostium Serowy", "klucze": "Pek Kluczy", "maska": "Maska Przeciwgazowa"}
