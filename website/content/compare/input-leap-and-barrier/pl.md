---
title: "RoamKey w porównaniu z Input Leap i Barrier"
description: Input Leap jest zarchiwizowany, a Barrier nie jest już rozwijany. Co obejmują oba programy, ze źródłem każdej informacji, i czym RoamKey różni się od nich.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier i Input Leap to darmowe programy z otwartym kodem z jednej rodziny: Barrier powstał jako fork kodu Synergy 1.9[^breadme], a Input Leap jest forkiem Barriera, stworzonym przez osoby, które rozwijały Barriera[^ilreadme]. Główna różnica w porównaniu z RoamKey to dziś utrzymanie. Repozytorium Input Leap zostało zarchiwizowane 26 lipca 2026 i jest tylko do odczytu[^ilreadme], a uwagi do wersji Barrier v2.4.0 podają, że Barrier nie jest już rozwijany[^b240]. Oba pozostają opcją dla osób, które już ich używają, albo dla systemów, których nowsze programy nie obejmują. RoamKey jest dla osób, które konfigurują coś nowego na aktualnych Makach, komputerach z Windows i pulpitach Linuksa z Waylandem.

![RoamKey: Trzy komputery z trzema klawiaturami i trzema myszami; dwa zestawy znikają z biurka, a jeden wystarcza dla wszystkich trzech komputerów](/media/one-desk.webp)

## Zestawienie

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. | Za darmo i z otwartym kodem. Plik licencji to GNU GPL w wersji 2 z wyjątkiem dopuszczającym OpenSSL[^illicense]. | Za darmo i z otwartym kodem. Plik licencji to GNU GPL w wersji 2 z wyjątkiem dla OpenSSL[^blicense]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł, dla pulpitów z Waylandem; w X11 komputer z Linuksem można sterować, ale nie może on sterować innych komputerów. | Windows 10 i 11; macOS 10.12 i nowszy; Linux; FreeBSD; OpenBSD. Bez 32-bitowego Windows[^ilreadme]. Obsługa Waylanda pojawiła się w v3.0.0, z uwagą, że XWayland nie będzie działać poprawnie[^il300]. | Windows 7, 8, 8.1, 10 i 11; macOS, gdzie interfejs wymaga 10.12 Sierra lub nowszego; Linux; FreeBSD; OpenBSD. Bez 32-bitowego Windows. Wayland nie jest obsługiwany: „As of late 2021, there is no expected completion date for Wayland support”[^breadme]. |
| Konto lub specjalny sprzęt | Bez konta. Komputerem głównym jest komputer z podłączoną klawiaturą i myszą. | Niezweryfikowane. Strony, które przeczytaliśmy, nie wspominają o żadnym z nich. | Niezweryfikowane. Strony, które przeczytaliśmy, nie wspominają o żadnym z nich. |
| Schowek i pliki | Zwykły tekst, do 100 MiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowość, wymaga dalszych testów; w Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Udostępnianie schowka jest obsługiwane, ale obecnie nie w Linuksie z Waylandem. Przeciąganie i upuszczanie nie działa w Linuksie[^ilreadme]. Wersja v3.0.0 dodała limit rozmiaru schowka i, w X11, konwersję przy kopiowaniu i wklejaniu obrazów png, tiff, jpg i webp[^il300]. | Udostępnianie schowka jest obsługiwane. Przeciąganie i upuszczanie nie działa w Linuksie[^breadme]. Wersja v2.4.0 dodała `--drop-target`, co „improves drag and drop support on Windows when Barrier is being run as a portable app”[^b240]. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. | Niezweryfikowane. README i uwagi do wersji, które przeczytaliśmy, nie mówią, czy szyfrowanie jest domyślnie włączone. | Od v2.4.0 szyfrowanie jest domyślne w wierszu poleceń: `--enable-crypto` stało się domyślne, a `--disable-crypto` je wyłącza. Połączenia SSL są potwierdzane odciskami SHA256. Weryfikacja tożsamości klientów jest domyślnie wyłączona[^b240]. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe zostaną znalezione same; przeciągnij każdy z nich do układu, w miejsce, w którym stoi na Twoim biurku. | Na serwerze przeciągnij nowy ekran na siatkę; nazwy ekranów muszą się dokładnie zgadzać, także wielkością liter. Na kliencie wpisz adres IP serwera albo użyj Bonjour lub automatycznej konfiguracji, gdy program o to zapyta. `--config` wczytuje plik konfiguracji[^ilreadme]. | Te same kroki: ekrany przeciągane na siatkę na serwerze, adres IP serwera lub automatyczna konfiguracja Bonjour na kliencie oraz `--config` dla pliku konfiguracji[^breadme]. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym wydaniem publicznym była wersja 0.19.0 z 2026-12-22. | Strona repozytorium podaje: „This repository was archived by the owner on Jul 26, 2026. It is now read-only.”[^ilreadme] Najnowsze wydanie v3.0.3, opublikowane 2025-06-13[^illatest]. Ostatni commit na domyślnej gałęzi: 2025-11-27[^ilcommits]. | Uwagi do v2.4.0 podają: „Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.”[^b240] Najnowsze wydanie v2.4.0, opublikowane 2021-11-01[^blatest]. Ostatni commit na domyślnej gałęzi: 2022-02-04[^bcommits]. Samo repozytorium nie jest zarchiwizowane[^brepo]. |

## Kiedy lepszy jest Input Leap lub Barrier

- **Już Ci działają.** Jeśli Twoja konfiguracja działa dziś, nic nie zmusza do zmiany. Zanim zaczniesz polegać na którymś z nich przez kolejne lata, przeczytaj informację o archiwizacji Input Leap[^ilreadme] i uwagę o utrzymaniu Barriera[^b240], zacytowane w tabeli.
- **Masz starszy system.** Barrier wymienia Windows 7, 8 i 8.1[^breadme], a Input Leap wymienia macOS 10.12 i nowszy[^ilreadme]. Instalatory RoamKey wymagają 64-bitowego Windows 10 lub nowszego albo macOS 15 lub nowszego na Apple silicon.
- **Używasz FreeBSD lub OpenBSD.** Oba programy je wymieniają[^ilreadme][^breadme]. RoamKey obejmuje macOS, Windows i Linuksa.
- **Chcesz pakiet z własnej dystrybucji.** README Barriera wskazuje listę pakietów w wielu dystrybucjach[^breadme]. RoamKey nie ma jeszcze pakietu dla Linuksa i buduje się go ze źródeł.
- **Kopiujesz obrazy w X11.** Input Leap v3.0.0 dodał konwersję obrazów png, tiff, jpg i webp w schowku w X11[^il300]. RoamKey synchronizuje zwykły tekst i pliki, a nie obrazy.

## Kiedy lepszy jest RoamKey

- **Chcesz programu z aktualnym wydaniem.** RoamKey 0.19.2 wydano 2026-12-25. Stan Input Leap i Barriera opisuje wiersz o utrzymaniu powyżej[^ilreadme][^b240].
- **Twój pulpit Linuksa używa Waylanda.** RoamKey może sterować i być sterowany w Waylandzie w GNOME 45 lub nowszym, KDE Plasma 6.1 lub nowszej i większości kompozytorów opartych na wlroots, a tekst ze schowka działa w Linuksie. Barrier nie obsługuje Waylanda[^breadme], a Input Leap obecnie nie udostępnia schowka w Linuksie z Waylandem[^ilreadme].
- **Nie chcesz wpisywać nazw ekranów i adresów.** W RoamKey komputer główny sam znajduje pozostałe komputery w sieci lokalnej. Nowy komputer nic nie dostaje, dopóki nie przeciągniesz go do układu.
- **Kopiujesz pliki między Makiem a komputerem z Windows.** RoamKey kopiuje pliki i foldery między macOS a Windows; w Windows to nowość i wymaga dalszych testów. Zobacz [Kopiowanie plików](/docs/copying-files/).
- **Chcesz szyfrowania bez przełącznika.** RoamKey zawsze szyfruje dane z klawiatury i myszy przez DTLS, a pliki przez TLS. [Szyfrowanie](/docs/encryption/) opisuje, przed czym to chroni.

## Jak przejść na RoamKey

Jeśli chcesz zostać blisko tego, co masz, spójrz najpierw na Deskflow: jego README podaje, że Deskflow od v1.17.0.96 jest zgodny sieciowo z Input Leap i Barrier[^dreadme]. Zobacz [RoamKey i Deskflow: porównanie](/compare/deskflow/).

W przypadku RoamKey na każdym komputerze musi działać RoamKey, więc wszystkie komputery zmieniają się razem:

1. Zainstaluj RoamKey na każdym komputerze ze [strony pobierania](/download/).
2. Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą, a potem przeciągnij każdy z pozostałych do układu. [Pierwsze kroki](/docs/getting-started/) zawierają szczegóły.

Nazwy ekranów nie są potrzebne: każdy komputer pojawia się pod własną nazwą. Wszystkie programy opisano w [przeglądzie](/compare/software-kvm-overview/).

![RoamKey: Trzy komputery obok siebie na planszy, każdy z własną nazwą, a komputer główny pośrodku](/media/window-three.en.webp)

[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, release notes of v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub interface, latest release of Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub interface, commits of Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub interface, latest release of Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub interface, commits of Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub interface, Barrier repository, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
