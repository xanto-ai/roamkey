---
title: Porównanie RoamKey i Synergy
description: Czym RoamKey różni się od Synergy pod względem ceny, licencji, systemów, schowka, plików, szyfrowania i konfiguracji, ze źródłem każdej informacji o Synergy.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy to komercyjny program, który współdzieli jedną klawiaturę i mysz między komputerami. Jest sprzedawany jako trzy produkty: Synergy 1, Synergy 3 i Synergy 4 Dragon, a każdy ma poziomy, które określają liczbę komputerów i część funkcji[^features]. RoamKey to wolne oprogramowanie z jednym pobraniem i bez poziomów. Synergy jest dla osób, które chcą firmy testującej każde wydanie i oferującej obsługę klienta albo które używają dystrybucji Linuksa z długoterminowym wsparciem[^sdeskflow]. RoamKey jest dla osób, które chcą darmowego programu z otwartym kodem dla Maców, komputerów z Windows i pulpitów Linuksa z Waylandem, z szyfrowaniem zawsze włączonym.

Uwaga o nazwach: firma przez kilka lat nazywała się Symless, a w lipcu 2026 wróciła do nazwy Synergy[^about]. Strona nadal znajduje się pod adresem symless.com, a jej stopka podaje Synergy App Ltd[^shome]. Strona pobierania nazywa trzeci produkt „Synergy 4 Dragon Beta”[^sdownload].

![RoamKey: Trzy komputery z trzema klawiaturami i trzema myszami; dwa zestawy znikają z biurka, a jeden wystarcza dla wszystkich trzech komputerów](/media/one-desk.webp)

## Zestawienie

| | RoamKey | Synergy |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. Bez płatnej wersji i bez limitu liczby komputerów. | Płatny. Licencja osobista to jednorazowa opłata[^purchase]. Ceny widoczne 2026-12-24 dla odwiedzającego ze Stanów Zjednoczonych, w dolarach amerykańskich: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. W dniu 2026-12-25 strona proponowała niektórym odwiedzającym także subskrypcję za $5 miesięcznie, obejmującą wszystkie produkty Synergy[^purchase]. Ceny Synergy 4 Dragon: Niezweryfikowane. Strona dobiera walutę według kraju odwiedzającego, więc ceny różnią się w zależności od regionu[^purchase]. Poziom określa liczbę komputerów: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licencja: Synergy podaje, że Synergy 1 oraz Core wewnątrz Synergy 3 i Synergy 4 są na licencji GPL 2.0[^sdeskflow]; wiki Deskflow na liście oznaczonej jako aktualna na październik 2024 podaje Synergy 3 jako własnościowy[^forks]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł: GNOME 45 lub nowszy, KDE Plasma 6.1 lub nowsza i większość kompozytorów opartych na wlroots. W X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. | Windows 10 i nowszy: x64 i Arm dla Synergy 1, x64 dla Synergy 3 i Synergy 4 Dragon. macOS 12 i nowszy na Apple silicon i Intel dla wszystkich trzech. Linux: Synergy 1 wymienia najszerszy zakres, w tym Rocky 8 i Ubuntu 22.04, na x64 i Arm; Synergy 3 wymienia deb, rpm, Arch i Flatpak, na x64 i Arm; Synergy 4 Dragon wymienia Debian 13, Fedora 43 i nowsze, Ubuntu 26.04 i Arch, na x64[^features]. Wszystkie trzy działają w Waylandzie i w X11[^sdeskflow]. Strona zakupu wymienia też Raspberry Pi OS[^purchase]. |
| Konto lub specjalny sprzęt | Bez konta i bez klucza licencyjnego. Komputerem głównym jest komputer z podłączoną klawiaturą i myszą, a komputery są w tej samej sieci lokalnej. | Wymagania systemowe ze strony zakupu: komputery są w tej samej sieci i każdy ma własny ekran. Do używania nie jest wymagane połączenie z internetem. Licencja osobista jest aktywowana przy pierwszym uruchomieniu programu jako serwera lub klienta; dla sieci offline konto oferuje offline'owy klucz seryjny[^purchase]. Synergy 4 Dragon jest we wczesnym dostępie i w tym czasie nie wymaga aktywacji[^features]. Strona pobierania ma logowanie, w którym można sprawdzić, jaki produkt posiadasz[^sdownload]. Czy trzeba być zalogowanym, aby uruchomić program: Niezweryfikowane. |
| Schowek i pliki | Zwykły tekst do 100 MiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowość, wymaga dalszych testów; na Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Tekst i obrazy są kopiowane i wklejane na każdym poziomie wszystkich trzech produktów. Przesyłanie plików: brak w Synergy 1 i Synergy 3; w Synergy 4 Dragon tylko na poziomach Plus i Max[^features]. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. Każdy komputer ma własny certyfikat. | Zależy od produktu i poziomu. TLS jest w Synergy 1 Pro, w Synergy 3 Plus i Max oraz na każdym poziomie Synergy 4 Dragon, gdzie jest domyślnie włączony. Synergy 1 Basic i Synergy 3 Lite go nie zawierają[^features]. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe znajdują się same; przeciągnij każdy z nich do układu, w miejsce, w którym stoi na Twoim biurku. | Synergy 1 nie ma automatycznego wykrywania: wpisujesz adres IP. Synergy 3 i Synergy 4 Dragon znajdują komputery automatycznie[^features]. Czy komputery układa się przeciąganiem w interfejsie: Niezweryfikowane. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym wydaniem publicznym była wersja 0.19.0 z 2026-12-22. RoamKey nie aktualizuje się sam: nowe wersje instaluje się ręcznie. | Strona pobierania pokazywała 2026-12-24: Synergy 1 v1.22.5 (16 grudnia 2026), Synergy 3 v3.9.1 (29 października 2026), Synergy 4 Dragon Beta v4.2.0 (21 grudnia 2026)[^sdownload]. Synergy podaje, że wszystkie trzy są rozwijane i dostają nowe funkcje oraz poprawki[^sdeskflow]. |

## Kiedy lepsze jest Synergy

- **Chcesz, żeby za programem stała firma.** Synergy opisuje się jako produkt komercyjny zbudowany na Deskflow, projekcie z otwartym kodem. Firma testuje wydania przed publikacją i oferuje obsługę klienta, a jej licencje biznesowe dodają priorytetowe wsparcie, zablokowane ustawienia i pomoc we wdrożeniu na wielu komputerach[^sdeskflow]. W przypadku RoamKey błędy i pytania trafiają na listę zgłoszeń na GitHubie.
- **Używasz dystrybucji Linuksa z długoterminowym wsparciem.** Synergy 1 obsługuje takie dystrybucje, na przykład Ubuntu 22.04 i Rocky Linux 8[^sdeskflow]. RoamKey nie ma jeszcze pakietu dla Linuksa i buduje się go ze źródeł.
- **Twoje komputery z Linuksem działają w X11.** Synergy podaje, że wszystkie trzy produkty działają w X11, tak samo jak w Waylandzie[^sdeskflow]. W RoamKey komputer z Linuksem w X11 może być tylko sterowany.
- **Masz Maca z procesorem Intel albo starszy macOS.** Synergy wymienia macOS 12 i nowszy, na Apple silicon i na Intel[^features]. Instalator RoamKey wymaga Apple silicon i macOS 15 lub nowszego; na Macu z procesorem Intel RoamKey buduje się ze źródeł.
- **Kopiujesz obrazy między komputerami.** Każdy poziom Synergy kopiuje i wkleja tekst i obrazy[^features]. RoamKey synchronizuje zwykły tekst i pliki, a nie obrazy.
- **Chcesz najpierw wypróbować i zapłacić jednorazowo.** Licencje osobiste to jednorazowa opłata, z darmowym okresem próbnym 30 dni, który nie wymaga karty, i zwrotem w ciągu 30 dni[^purchase].
- **Cenisz długą historię.** Synergy wydano po raz pierwszy w 2001 roku, a firma przejęła go w 2008[^about].

## Kiedy lepszy jest RoamKey

- **Nie chcesz płacić ani wybierać poziomu.** RoamKey jest darmowy, a każda funkcja jest w jednym pobraniu: szyfrowanie, synchronizacja schowka, kopiowanie plików i dowolna liczba komputerów. W Synergy poziom decyduje o liczbie komputerów, a w Synergy 1 i Synergy 3 także o tym, czy jest TLS[^features].
- **Kopiujesz pliki między Makiem a komputerem z Windows.** RoamKey kopiuje pliki i foldery między macOS i Windows przez kopiuj i wklej; w Windows jest to nowość i wymaga dalszych testów. Synergy 1 i Synergy 3 nie wymieniają przesyłania plików[^features]. Zobacz [Kopiowanie plików](/docs/copying-files/).
- **Nie chcesz konta ani aktywacji.** W RoamKey nie ma się do czego logować ani czego aktywować. Licencja osobista Synergy 1 lub Synergy 3 jest aktywowana przy pierwszym uruchomieniu programu[^purchase]; Synergy 4 Dragon nie wymaga aktywacji podczas wczesnego dostępu[^features].
- **Oprogramowanie opłaca Twoja firma.** RoamKey ma jedną licencję dla wszystkich i nie ma osobnej edycji biznesowej. W przypadku Synergy strona zakupu mówi, że licencja Business jest potrzebna, gdy firma płaci za Synergy, zwraca za nie koszty, wdraża je lub nim zarządza, a licencja osobista jest właściwa, gdy płacisz własnymi pieniędzmi, nawet jeśli używasz Synergy do pracy[^purchase].

RoamKey ma też ograniczenia, które tu mają znaczenie. Wersja 0.19.0 jest jego pierwszym wydaniem publicznym, obrazy i tekst sformatowany nie są synchronizowane, a na Linuksie nie ma jeszcze pakietu ani kopiowania plików. Pełną listę znajdziesz w [Obsłudze systemów](/docs/os-support/).

## Jak przejść na RoamKey

1. Zainstaluj RoamKey na każdym komputerze, który współdzieli klawiaturę i mysz. Instalatory są na [stronie pobierania](/download/); szczegóły opisuje [Instalacja](/docs/installation/).
2. Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Przeciągnij do układu każdy komputer, który rozpoznajesz. [Pierwsze kroki](/docs/getting-started/) pokazują każdy krok.
3. Przeciągaj kafelki, aż odpowiadają Twojemu biurku.

![RoamKey: Kliknięcie „Ustaw jako komputer główny”, a potem przeciągnięcie kart dwóch komputerów do układu, gdzie stają się połączonymi kafelkami](/media/setup.en.webp)

RoamKey nie potrzebuje klucza licencyjnego ani konta, więc nie ma nic więcej do skonfigurowania. Aby porównać z innymi programami, zobacz [przegląd programów typu software KVM](/compare/software-kvm-overview/).

[^features]: Strona Synergy, funkcje według produktu i poziomu, <https://symless.com/synergy/features>.
[^purchase]: Strona Synergy, strona zakupu, <https://symless.com/synergy/purchase>.
[^sdownload]: Strona Synergy, strona pobierania, <https://symless.com/synergy/download>.
[^sdeskflow]: Strona Synergy, strona o Synergy i Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Strona Synergy, strona „O nas”, <https://symless.com/synergy/about>.
[^shome]: Strona Synergy, strona główna, <https://symless.com/synergy>.
[^forks]: Wiki Deskflow, „Project Forks”, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
