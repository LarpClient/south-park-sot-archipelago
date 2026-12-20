# South Park: The Stick of Truth - Archipelago

**Nieoficjalna** integracja gry *South Park: The Stick of Truth* („Kijek Prawdy”) z
[Archipelago](https://archipelago.gg) - multiworld randomizerem. Grasz z kumplami w różne gry i znajdujecie
przedmioty dla siebie nawzajem.

*English: an unofficial, community-made Archipelago integration for South Park: The Stick of Truth (Windows,
Steam). The mod and its menu are Polish/English; documentation is Polish. Download from Releases.*

> Projekt fanowski. Nie jest powiązany z twórcami gry, właścicielami marki South Park ani zespołem Archipelago.
> Nie zawiera plików gry - potrzebujesz własnej kopii.

## [⬇ Pobierz najnowszą wersję](../../releases/latest)

![Animowana instrukcja instalacji](docs/instalacja.gif)

## Co potrzebujesz
- Windows i **South Park: The Stick of Truth** ze Steama (testowane na polskiej wersji).
- [Archipelago](https://github.com/ArchipelagoMW/Archipelago/releases) 0.6.x.

## Instalacja
1. Wejdź w [Releases](../../releases/latest) i pobierz `SouthPark-Archipelago.exe`.
2. **Zamknij grę**, uruchom plik i kliknij **TAK**. Instalator kopiuje `dinput8.dll` do folderu gry
   i `south_park_sot.apworld` do Archipelago.
3. Windows może ostrzec przed nieznanym wydawcą (plik nie jest podpisany). Źródła są w tym repozytorium,
   możesz zbudować wszystko samodzielnie.

Ręcznie: `south_park_sot.apworld` wrzuć do `C:\ProgramData\Archipelago\custom_worlds`, a `dinput8.dll`
(z budowania ze źródeł) do folderu gry.

## Konfiguracja rozgrywki
1. Pobierz `SouthPark.yaml` z wydania (albo użyj **Options Creator** w Archipelago). Ustaw w nim swoją nazwę.
2. Włóż swój YAML i YAML-e kumpli do `Archipelago\Players`, uruchom **Generate**.
3. Postaw serwer: **Host** z wygenerowanym plikiem albo wgraj go na archipelago.gg.
4. W Archipelago Launcherze otwórz **South Park SoT Client**, wpisz adres serwera i nazwę slotu.
5. **Dopiero teraz włącz grę** i zacznij **nową grę**.

Mod ma osobne zapisy (`Dokumenty\South Park Archipelago`), więc zwykłe save'y są bezpieczne.
Po pierwszym połączeniu z nową rozgrywką uruchom grę ponownie, jeśli była włączona (sklepy i skrzynki).

Wszystkie opcje opisane są w **[docs/OPCJE.md](docs/OPCJE.md)**. Przydatne dla ekipy:
- `friend_items_at_start: ["Mothwing_Cloak"]` - wskazane rzeczy kumpli leżą w Twoim domu na starcie,
- `ability_placement: anywhere` - Twoje pierdy lądują blisko początku gry, też u kumpli,
- wbudowane w Archipelago `early_items` i `progression_balancing` działają jak w każdej grze.

## W grze
- **Insert** albo klik w panel w rogu otwiera menu (myszka, strzałki, Enter, Esc, kółko). **Delete** chowa panel.
- Karty: Panel, Ułatwienia, Tracker, Historia, Hinty, Ekipa, Klucze, Status, Sklep, Zadania, Efekty, Ulepszenia.
- Ułatwienia w walce są domyślnie wyłączone.
- W skrzynce leży dokładnie to, co dostajesz; rzeczy dla kumpli są podpisane ("Dla Ktoś: ..."). Przy wielu graczach część ma tylko napis "Archipelago: Ktoś".
- Ile dodatkowych rzeczy może być w skrzynce, ustawia `chest_extra_items` (domyślnie razem 1-3).

![Menu i panel](docs/menu.png)

## Komendy klienta
`/status` `/klucze` `/sklep` `/skrzynki` `/gdzie <co>` `/unlock <co>` `/resend` `/przywroc` `/goal` `/gamedir`

**Gdy coś stanie:** `/unlock got`, `/unlock serowy`, `/unlock klucze`, `/unlock sonda|pyl|dragonshout|cup`.

## Aktualizacja
Zamknij grę i klienta, pobierz nowy `SouthPark-Archipelago.exe` z Releases i uruchom (TAK). Klient ostrzeże,
jeśli gra działa na starszej wersji moda. Po aktualizacji w trakcie rozgrywki zwykle wystarczy ponownie
połączyć klienta i włączyć grę; nową rozgrywkę generuj, gdy tak mówi opis wydania.

## Odinstalowanie
Uruchom instalator i kliknij **NIE**. Zapisy zostają.

## Stan projektu - czytaj przed graniem
Logika jest sprawdzana symulacjami generowania, ale **nikt jeszcze nie przeszedł całej gry z modem**.
Sprawdzone w prawdziwej grze: skrzynki, sklepy, zdejmowanie etykiet, licznik obrażeń.
Niesprawdzone: tempo walki, walki jako lokacje, część ułatwień, klucze dane przez mod w zamkniętych drzwiach,
kasa ze skrzynek, gry w językach innych niż polski.

Coś nie działa? Załóż [zgłoszenie](../../issues) i dołącz `sp_ap.log` z folderu gry, wersję moda
i swój YAML. Przed wysłaniem przejrzyj log: zawiera ścieżki z Twojego komputera.

## Budowanie ze źródeł
Potrzebne: Rust (`rustup target add i686-pc-windows-msvc`), Visual Studio Build Tools, Python 3.

```
cargo build --release
python tools/pakuj.py dist/south_park_sot.apworld
copy target\i686-pc-windows-msvc\release\dinput8.dll dist\
cd installer && cargo build --release
```
Testy: `cargo test --release`, `cargo run --release --example host`, `python tests_py/test_feed.py`.

- `apworld/south_park_sot/` - świat i klient Archipelago,
- `src/` - `dinput8.dll`: haki, przedmioty, panel, licznik obrażeń, tempo walki,
- `installer/` - instalator, `tools/` - narzędzia do danych gry.

`gear_data.py`, `quest.py`, `keys.py`, `shop.py` to dane wyciągnięte z plików gry. Zanim coś tam zmienisz,
sprawdź w plikach, który sklep naprawdę otwiera fabuła - nazwy potrafią mylić.

## Licencja
MIT (kod tego repozytorium). Nazwy i treści z gry należą do ich właścicieli.
