# Opcje rozgrywki

Klucz to nazwa w pliku YAML. Te same opcje są w Options Creatorze.

## 1. Cel gry

### Cel gry (`goal`)
Wartości: story / chests / friends / chinpokomon. Domyślnie: story.

Czym wygrywasz. story: przechodzisz grę do końca (domyślnie). chests / friends / chinpokomon: zbierasz tyle skrzynek, znajomych albo Chinpokomonów, ile ustawisz niżej.

### Ile zebrać do celu (`goal_amount`)
Wartości: 5-250. Domyślnie: 20.

Ile trzeba zebrać, gdy cel to nie "story". Przy "story" nie ma znaczenia. Sam się zmniejsza do trzech czwartych tego, co istnieje, żeby dało się wygrać.

## 2. Gdzie leżą przedmioty

### Skrzynki do przegapienia (`missable_chests`)
Wartości: true / false. Domyślnie: true.

Czy liczyć skrzynki z miejsc, do których może nie dać się wrócić (statek kosmitów, klinika, Kanada...). Nigdy nie leży w nich nic ważnego.

### Chinpokomony (`chinpokomon_checks`)
Wartości: true / false. Domyślnie: false.

30 Chinpokomonów to dodatkowe miejsca z przedmiotami. Gdy jesteś w pobliżu, gra mówi, co za niego dostaniesz, i ostrzega, jeśli możesz go potem już nie zdobyć.

### Znajomi z portalu (`friend_checks`)
Wartości: true / false. Domyślnie: false.

Każdy nowy znajomy na portalu daje przedmiot. Nigdy nic ważnego, bo łatwo ich przegapić.

### Zadania (questy) (`quest_checks`)
Wartości: true / false. Domyślnie: false.

Każde skończone zadanie daje przedmiot. Nigdy nic ważnego, bo część łatwo przegapić.

### Jak głęboko leżą ważne rzeczy (`progression_depth`)
Wartości: anywhere / no_finale / town_only. Domyślnie: no_finale.

Jak daleko w fabule mogą leżeć ważne rzeczy, Twoje i kumpli (rozdziały są przybliżone). anywhere: wszędzie. no_finale: nie w końcówce. town_only: tylko na początku i w mieście.

### Ostrzeżenia o przegapieniu (`missable_warnings`)
Wartości: true / false. Domyślnie: true.

Ostrzeżenie na ekranie, gdy wchodzisz tam, skąd możesz nie wrócić, a zostały Ci skrzynki.

## 3. Broń i zbroje

### Losowe bronie (`random_weapons`)
Wartości: 0-77. Domyślnie: 77.

Ile losowych broni białych krąży po grze (Twojej i kumpli). W grze jest ich 77.

### Losowe łuki (`random_bows`)
Wartości: 0-28. Domyślnie: 28.

Ile losowych łuków, kusz i innej broni dystansowej. W grze jest ich 28.

### Losowe zbroje (`random_armor`)
Wartości: 0-168. Domyślnie: 168.

Ile losowych części zbroi: hełmów, tułowi i rękawic. W grze jest ich 168.

### Tylko sprzęt ze zwykłej gry (`obtainable_gear_only`)
Wartości: true / false. Domyślnie: false.

Losuj tylko sprzęt, który da się zdobyć w zwykłej grze: bez zestawów z DLC i rzeczy testowych.

### Auto-equip (`auto_equip`)
Wartości: true / false. Domyślnie: false.

Najnowsza broń, łuk, hełm, tułów i rękawice zakładają się same i możesz je potem zmienić (blokadę włączysz w menu w grze). Wyłącza pułapkę z zabawkowym mieczem.

### Losowy sprzęt w sklepach (`reroll_stores`)
Wartości: true / false. Domyślnie: true.

Broń i zbroje w sklepach są losowane z całej puli gry. Co trafi do sklepu, nie wypadnie ze skrzynki, więc nie dostaniesz dwa razy tego samego. Cztery startowe bronie klas zostają.

### Stałe części sprzętu (`gear_items`)
Wartości: 0-100. Domyślnie: 0.

Dodatkowe, z góry znane stroje i bronie (nielosowane).

## 4. Inne przedmioty

### Naszywki (`weapon_patches`)
Wartości: true / false. Domyślnie: true.

Słabsze naszywki do broni i zbroi, po jednej z każdego rodzaju.

### Barwniki (`dyes`)
Wartości: true / false. Domyślnie: true.

Dziewięć dodatkowych kolorów barwników.

### Kasa zamiast mikstur (%) (`money_percent`)
Wartości: 0-40. Domyślnie: 5.

Jaka część mikstur zamienia się w drobną kasę (3, 5 albo 10 dolarów).

### Zawartość skrzynek (`chest_loot`)
Wartości: archipelago_item / small_extra / vanilla. Domyślnie: archipelago_item.

Co widzisz w skrzynce. archipelago_item: rzecz z Archipelago (plus 0-2 drobiazgi), podpisaną tak jak to, co dostajesz (np. "Chopesz wyznawcy" albo "Dla Kumpel: Mothwing Cloak"). small_extra: to samo, a mod dorzuca Ci drobiazg. vanilla: cały zwykły łup z gry. Klucze i rzeczy z zadań zostają, chyba że je losujesz.

### Dodatkowe rzeczy w skrzynce (max) (`chest_extra_items`)
Wartości: 0-4. Domyślnie: 2.

Ile dodatkowych drobiazgów (mikstury, graty na sprzedaż) może wylosować jedna skrzynka, obok rzeczy z Archipelago. 2 = w skrzynce od 1 do 3 rzeczy. 0 = tylko rzecz z Archipelago.

## 5. Pułapki i ekipa

### Pułapki (%) (`trap_percent`)
Wartości: 0-30. Domyślnie: 0.

Jaka część całej puli to pułapki: kradzież 5 dolarów, zabawkowy miecz w ręce albo zły efekt na następną walkę (krwawienie, słabszy atak, słabsze moce).

### Bonusy w walce (%) (`bonus_percent`)
Wartości: 0-30. Domyślnie: 0.

Jaka część całej puli to bonusy: na następną walkę mocniejszy atak, mocniejsze moce albo lepszy pancerz.

### DeathLink (`death_link`)
Wartości: true / false. Domyślnie: false.

Gdy ktoś z ekipy (z włączonym DeathLink) zginie, giniesz i Ty (w walce padasz, na mapie cofa Cię do punktu kontrolnego). Twoja śmierć zabija ich.

## 6. Sklep

### Rzeczy w sklepach (`shop`)
Wartości: true / false. Domyślnie: false.

W zwykłych sklepach w grze leżą dodatkowe rzeczy z Archipelago: Twoje i kumpli. Nazwa mówi, co to i dla kogo, a płacisz normalnie kasą z gry. Po zakupie wyjdź ze sklepu, żeby mod go zauważył.

### Ile rzeczy w sklepach (`shop_slots`)
Wartości: 3-40. Domyślnie: 15.

Ile takich rzeczy jest rozrzuconych po sklepach.

### Najwyższa cena w sklepie ($) (`shop_max_price`)
Wartości: 1-100. Domyślnie: 20.

Każda rzecz z Archipelago w sklepie kosztuje losowo od 1 dolara do tej kwoty.

### Kluczowe rzeczy kumpli w sklepach (`shop_progression`)
Wartości: true / false. Domyślnie: false.

Czy w Twoich sklepach mogą leżeć kluczowe rzeczy kumpli. Wyłączone: tylko drobniejsze, żeby nikt nie przeszedł gry zakupami na samym początku.

## Ekipa na start

### Rzeczy kumpli na Twoim starcie (`friend_items_at_start`)
Wartości: lista. Domyślnie: [].

Rzeczy kumpli, które mają leżeć w Twoich pierwszych skrzynkach (dom), żeby nie czekali na nie pół gry. Wpisz nazwy z ich gier, np. ["Mothwing_Cloak"] (dash z Hollow Knighta). Najwyżej 4.

## Walki

### Wygrane walki jako lokacje (`fight_checks`)
Wartości: 0-60. Domyślnie: 0.

Tyle wygranych walk to lokacje Archipelago (0 = wyłączone). Leżą w nich tylko drobiazgi i pułapki, więc walkę można spokojnie ominąć i nic ważnego nie przepadnie.

### Podmień łup z przeciwników (`replace_enemy_loot`)
Wartości: true / false. Domyślnie: true.

Gdy walki są lokacjami: przeciwnicy nie upuszczają gratów ani sprzętu - zamiast tego jest rzecz z Archipelago. Kasa, mikstury i przedmioty z zadań wypadają jak zwykle.

## 7. Umiejętności

### Losuj pierdy (`shuffle_farts`)
Wartości: true / false. Domyślnie: false.

Dragonshout i Cup-A-Spell są gdzieś w puli. Dopóki ich nie znajdziesz, lekcja pierda u Cartmana jest zamknięta, więc nie da się w niej utknąć.

### Losuj sondę i pył gnomów (`shuffle_probe_and_dust`)
Wartości: true / false. Domyślnie: false.

EKSPERYMENTALNE: sonda kosmitów i pył gnomów są gdzieś w puli, a fabuła ich nie daje. Może zablokować grę (awaryjnie komenda /unlock w kliencie).

### Bezpiecznik sondy i pyłu (`gadget_safety`)
Wartości: true / false. Domyślnie: true.

Sonda i pył gnomów: fabuła i tak je przyzna w chwili, gdy są potrzebne (możesz je dostać wcześniej od kumpli). Wyłączone: tryb twardy - gra ich nie da i możesz utknąć (ratunek: /unlock).

### Gdzie leżą umiejętności (`ability_placement`)
Wartości: early_chests / anywhere. Domyślnie: early_chests.

Gdzie mogą leżeć losowane umiejętności. early_chests: w Twoich pierwszych skrzynkach (bezpieczniej). anywhere: także u kumpli.

### Losuj przedmioty fabularne (`randomize_key_items`)
Wartości: off / in_your_house / anywhere. Domyślnie: off.

Strój gota i kostium serowy (całe komplety) oraz klucze trafiają do puli. in_your_house: w skrzynkach w Twoim domu. anywhere: w dowolnej skrzynce w domu i na ulicach miasta (dostępne od pierwszego dnia, także za zamkniętymi drzwiami, gdy klucz da się zdobyć wcześniej) albo u kumpli. W domu klucze są jednym pękiem, po mieście każdy osobno. Gdyby coś stanęło: /unlock got, serowy lub klucze.

## 8. Wygląd

### Wygląd panelu (`panel_style`)
Wartości: paper / comic / retro / minimal. Domyślnie: minimal.

Wygląd panelu w grze na start: minimal (prosty, ciemny), paper (wycinanki), comic (komiks), retro (stare RPG). W grze zmienisz go klawiszem Insert.

### Język (`language`)
Wartości: polish / english. Domyślnie: polish.

Język panelu i komunikatów.
