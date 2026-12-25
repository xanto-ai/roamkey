---
title: "Mouse Without Borders i Mac: jak wypada RoamKey"
description: Mouse Without Borders to część PowerToys, którego wymagania wymieniają tylko Windows. Jak wypada na tle RoamKey na macOS, Windows i Linuksie, ze źródłami.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders to narzędzie w Microsoft PowerToys, zestawie darmowych programów z otwartym kodem od Microsoftu[^pt]. Steruje do czterema komputerami z jednej klawiatury i myszy[^mwb], a wymagania systemowe PowerToys wymieniają tylko Windows[^ptinstall]. RoamKey działa na macOS, Windows i Linuksie. Jeśli wszystkie komputery na biurku działają pod Windows i jest ich cztery lub mniej, Mouse Without Borders dobrze się nadaje[^mwb]. RoamKey jest dla biurek, na których jest też Mac lub komputer z Linuksem albo więcej niż cztery komputery.

![RoamKey: Wskaźnik przechodzi z komputera Mac na komputer z Windows, tam wpisywany jest tekst na tej samej klawiaturze, a potem wskaźnik wraca](/media/mac-windows.webp)

## Obok siebie

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. | Za darmo i z otwartym kodem, jako część Microsoft PowerToys[^pt]. PowerToys jest na licencji MIT[^ptlicense]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł, dla pulpitów z Waylandem; w X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. | Windows 11 albo Windows 10 w wersji 2004 (20H1, kompilacja 19041) lub nowszej, na procesorze x64 lub ARM64. Wymagania wymieniają tylko Windows; strona nie wspomina o macOS ani Linuksie[^ptinstall]. |
| Konto lub specjalny sprzęt | Bez konta. Komputer główny to komputer z podłączoną klawiaturą i myszą. Bez limitu liczby komputerów. | Czy potrzebne jest konto: Niezweryfikowane; strona o tym nie wspomina. Dwa komputery łączy się kluczem bezpieczeństwa: generuje się go na jednym komputerze i wpisuje na drugim, razem z nazwą pierwszego komputera. Do czterech komputerów[^mwb]. |
| Schowek i pliki | Zwykły tekst do 100 MiB na jedno skopiowanie. Pliki i foldery dowolnej wielkości na macOS i Windows (w Windows nowe, wymaga dalszych testów; na Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Schowek jest współdzielony, a pliki są przesyłane między maszynami. Pliki są kopiowane przez schowek, z limitem 100 MB. Kopiowanie i wklejanie działa z jednym plikiem, podobnie jak przeciąganie, które nie działa z plikami sieciowymi. Foldery i kilka plików trzeba najpierw spakować do pliku zip[^mwb]. Obrazy przez schowek: Niezweryfikowane. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. | Niezweryfikowane. Dokumentacja opisuje klucz bezpieczeństwa i nie mówi, czy połączenie jest szyfrowane[^mwb]. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe są znajdowane same; przeciągnij każdy z nich do układu, w miejsce, w którym stoi na Twoim biurku. | W ustawieniach PowerToys. Nazwę drugiego komputera i klucz bezpieczeństwa wpisujesz ręcznie, a potem przeciągasz ikony urządzeń w odpowiedniej kolejności; układ to jeden rząd lub siatka 2 na 2. Można go zainstalować jako usługę, aby sterował też ekranem blokady i programami uruchomionymi z podwyższonymi uprawnieniami; Microsoft ostrzega, że wiąże się to z dodatkowym ryzykiem dla bezpieczeństwa[^mwb]. Automatyczne wykrywanie: Niezweryfikowane. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym publicznym wydaniem była wersja 0.19.0 z 2026-12-22. RoamKey nie aktualizuje się sam. | Najnowszym wydaniem PowerToys jest „Release v0.103.3551”, opublikowane 2026-12-22[^ptlatest]. Repozytorium nie jest zarchiwizowane, a ostatnia zmiana w nim pochodzi z 2026-12-24[^ptrepo]. Strona dokumentacji była ostatnio aktualizowana 2026-06-13[^mwb]. |

## Kiedy lepszy jest Mouse Without Borders

- **Wszystkie komputery działają pod Windows.** Mouse Without Borders pochodzi od Microsoftu, nic nie kosztuje i jest częścią PowerToys[^pt].
- **Chcesz pisać na wszystkich komputerach naraz.** Jeden skrót wysyła te same dane wejściowe do każdego komputera, a drugi blokuje je wszystkie[^mwb].
- **Potrzebujesz ekranu blokady lub programów z podwyższonymi uprawnieniami.** Zainstalowany jako usługa, Mouse Without Borders steruje ekranem blokady i programami uruchomionymi z podwyższonymi uprawnieniami[^mwb].
- **Masz komputer z Windows na procesorze ARM64.** PowerToys wymienia x64 i ARM64[^ptinstall]. Instalator RoamKey dla Windows to wersja x64.
- **Mieścisz się w czterech komputerach i jednym pliku naraz.** W tych granicach obsługiwane są schowek i pojedyncze pliki do 100 MB[^mwb].

## Kiedy lepszy jest RoamKey

- **Na biurku jest Mac lub komputer z Linuksem.** RoamKey ma instalatory dla macOS i Windows, a na Linuksie buduje się go ze źródeł. Jedna klawiatura i mysz działają wtedy we wszystkich trzech systemach. Poradnik [Współdzielenie klawiatury i myszy między Makiem a Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) pokazuje konfigurację.
- **Masz więcej niż cztery komputery.** RoamKey nie ogranicza liczby komputerów. Układasz je na planszy, z dowolnej strony, a wskaźnik może przejść przez kilka po kolei.
- **Kopiujesz foldery lub wiele plików.** Między macOS a Windows RoamKey kopiuje jeden plik lub wiele, a także całe foldery, dowolnej wielkości; są wysyłane przy wklejaniu. W Windows jest to nowe i wymaga dalszych testów. Zobacz [Kopiowanie plików](/docs/copying-files/).
- **Chcesz mieć pewność, że połączenie jest szyfrowane.** RoamKey zawsze szyfruje dane z klawiatury i myszy przez DTLS, a pliki przez TLS, i każdy komputer ma własny certyfikat.
- **Nie chcesz wpisywać nazw i kluczy.** Komputer główny sam znajduje pozostałe komputery w sieci lokalnej, a nowy komputer nic nie dostaje, dopóki nie przeciągniesz go do układu.

RoamKey ma własne ograniczenia: obrazy i tekst sformatowany nie są synchronizowane, a kopiowanie plików do i z Windows jest nowością.

## Jak przejść na RoamKey

Jeśli wszystkie komputery działają pod Windows, a obecna konfiguracja robi to, czego potrzebujesz, nie ma powodu niczego zmieniać. Gdy na biurku pojawi się Mac, RoamKey trafia na każdy komputer, także na te z Windows.

1. Pobierz instalatory ze [strony pobierania](/download/). Instalator dla Windows nie wymaga uprawnień administratora. Przy pierwszym uruchomieniu, jeśli Zapora Windows nie ma jeszcze reguły dla RoamKey, RoamKey raz prosi o potwierdzenie administratora i dodaje ją.
2. Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą, a potem przeciągnij każdy z pozostałych do układu. Na Macu macOS najpierw prosi o zezwolenie na Dostępność i Monitorowanie wprowadzania.

![RoamKey: Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

[Pierwsze kroki](/docs/getting-started/) zawierają każdy krok, a [przegląd](/compare/software-kvm-overview/) wymienia pozostałe programy.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, instalowanie PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repozytorium PowerToys, plik licencji, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interfejs GitHub, najnowsze wydanie PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Interfejs GitHub, repozytorium PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
