---
title: "RoamKey i Deskflow: porównanie"
description: RoamKey i Deskflow są darmowe i mają otwarty kod. Porównanie systemów, schowka, szyfrowania, konfiguracji i utrzymania, ze źródłami dla Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey i Deskflow to darmowe programy z otwartym kodem, które współdzielą jedną klawiaturę i mysz, a Deskflow, podobnie jak RoamKey, domyślnie szyfruje połączenie[^dreadme]. Główna różnica to zasięg kontra konfiguracja. Deskflow wymienia więcej systemów, w tym FreeBSD i Maki z procesorami Intel, i deklaruje zgodność sieciową z Input Leap, Barrier i Synergy 1[^dreadme]. RoamKey sam znajduje pozostałe komputery i ma podpisane instalatory dla macOS i Windows. Deskflow jest dla osób, które potrzebują tych systemów lub tej zgodności. RoamKey jest dla osób z Makami, komputerami z Windows i pulpitami Linuksa z Waylandem, które nie chcą wpisywać adresów.

![RoamKey: Wskaźnik przechodzi z komputera Mac na komputer z Windows, tam wpisywany jest tekst na tej samej klawiaturze, a potem wskaźnik wraca](/media/mac-windows.webp)

## Zestawienie

| | RoamKey | Deskflow |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. Bez płatnego planu. | Za darmo i z otwartym kodem, na licencji GPL-2.0 z wyjątkiem dla OpenSSL[^dreadme]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł: GNOME 45 lub nowszy, KDE Plasma 6.1 lub nowsza i większość kompozytorów opartych na wlroots. W X11 komputer z Linuksem można sterować, ale nie może on sterować innych komputerów. | Windows 10 v1809 lub nowszy. macOS 13 lub nowszy dla kompilacji projektu na Apple silicon; macOS 12 lub nowszy dla Maków z procesorami Intel lub kompilacji lokalnych. Linux wymaga libei 1.3+ i libportal 0.8+ dla serwera i klienta oraz Qt 6.7+ dla interfejsu; dla systemów, które tego nie spełniają, README zaleca Flatpak. FreeBSD jest oficjalnie obsługiwany. Wayland jest obsługiwany, z uwagą „Some features may be unavailable or broken on Wayland”[^dreadme]. |
| Konto lub specjalny sprzęt | Bez konta. Komputerem głównym jest komputer z podłączoną klawiaturą i myszą. | Niezweryfikowane. Strony, które przeczytaliśmy, nie wspominają ani o koncie, ani o specjalnym sprzęcie. |
| Schowek i pliki | Zwykły tekst, do 100 MiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowość, wymaga dalszych testów; w Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Udostępnianie schowka jest obsługiwane[^dreadme]. Jedno ustawienie ogranicza rozmiar schowka w megabajtach, a inne wyłącza udostępnianie schowka[^dconfig]. Uwagi do wersji v1.27.0 wymieniają obsługę schowka w Waylandzie[^d127]. Które formaty, na przykład tekst i obrazy: Niezweryfikowane. Kopiowanie lub przeciąganie plików: Niezweryfikowane. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. Każdy komputer ma własny certyfikat. | Szyfrowanie TLS jest domyślnie włączone[^dreadme]. Ustawienie `tlsEnabled` ma wartość domyślną `true`[^dconfig]. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe zostaną znalezione same; przeciągnij każdy z nich do układu. Instalatory są podpisane, a aplikacja na macOS jest poświadczona (notarized) przez Apple. | Interfejs i plik konfiguracji w zwykłym tekście; klient dostaje adres IP lub nazwę serwera[^dconfig]. Brak automatycznego wykrywania, a projekt nie zamierza go tworzyć, według strony wiki oznaczonej jako aktualna na październik 2024[^forks]. Może działać z wiersza poleceń bez interfejsu[^dwiki]. README podaje, że macOS zgłasza niepodpisane aplikacje jako uszkodzone, ponieważ projekt nie używa certyfikatu Apple do notaryzacji, oraz że Windows wymaga osobno zainstalowanego pakietu Microsoft Visual C++ Redistributable[^dreadme]. Układanie komputerów przez przeciąganie: Niezweryfikowane. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym wydaniem publicznym była wersja 0.19.0 z 2026-12-22. RoamKey nie aktualizuje się sam. | Najnowsze wydanie v1.27.0, opublikowane 2026-10-01[^dlatest]. Ciągła wersja wstępna „Continuous v1.27.0.38” ma datę 2026-12-23[^dreleases]. Repozytorium nie jest zarchiwizowane, a ostatni push pochodzi z 2026-12-23[^drepo]. |

## Kiedy lepszy jest Deskflow

- **Potrzebujesz systemu, którego RoamKey nie obejmuje.** Deskflow wymienia Windows, macOS, Linuksa i systemy pochodne od BSD, oficjalnie obsługuje FreeBSD i obsługuje Maki z procesorami Intel od macOS 12[^dreadme]. RoamKey ma instalatory tylko dla Maków z Apple silicon i 64-bitowego Windows.
- **Niektóre z Twoich komputerów już używają pokrewnego programu.** Deskflow od v1.17.0.96 jest zgodny sieciowo z Input Leap, Barrier i Synergy 1; Synergy 3 nie jest jeszcze zgodny[^dreadme]. W przypadku RoamKey na każdym komputerze musi działać RoamKey.
- **Nie chcesz budować ze źródeł w Linuksie.** Dla systemów z Linuksem, które nie spełniają wymagań co do bibliotek, README Deskflow zaleca Flatpak[^dreadme]. RoamKey nie ma jeszcze pakietu dla Linuksa.
- **Chcesz sam ustawić limit schowka.** Deskflow ma ustawienie limitu rozmiaru schowka, liczonego w megabajtach[^dconfig]. W RoamKey limit dla tekstu jest stały i wynosi 100 MiB na jedno skopiowanie, a dłuższy tekst nie jest wysyłany.
- **Cenisz długą historię.** Deskflow powstał pierwotnie jako Synergy w 2001 roku, stworzony przez Chrisa Schoenemana[^dreadme]. Jest oficjalnym projektem nadrzędnym (upstream) Synergy, które go wspiera, wnosząc kod i pomoc finansową[^drel].

## Kiedy lepszy jest RoamKey

- **Nie chcesz wpisywać adresów.** W RoamKey komputer główny sam znajduje pozostałe komputery w sieci lokalnej, a nowy komputer nic nie dostaje, dopóki nie przeciągniesz go do układu. Według swojej wiki Deskflow nie ma automatycznego wykrywania[^forks].
- **Chcesz instalatorów, które otwierają się bez dodatkowych kroków.** Aplikacja RoamKey na macOS jest podpisana certyfikatem Developer ID i poświadczona (notarized) przez Apple, a instalator dla Windows jest podpisany i nie wymaga uprawnień administratora. W przypadku Deskflow zobacz uwagi o notaryzacji i o Visual C++ Redistributable w jego README[^dreadme].
- **Twoje pulpity Linuksa używają Waylanda.** RoamKey może sterować i być sterowany w Waylandzie w GNOME 45 lub nowszym, KDE Plasma 6.1 lub nowszej i większości kompozytorów opartych na wlroots, a tekst ze schowka tam działa. README Deskflow podaje, że Wayland jest obsługiwany i że niektóre funkcje mogą być w Waylandzie niedostępne lub zepsute[^dreadme]. RoamKey ma w Linuksie własne ograniczenia: jeszcze nie kopiuje plików, a ani długie teksty, ani układanie kilku komputerów nie zostały tam przetestowane.

![RoamKey: Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

## Jak przejść na RoamKey

Deskflow konfiguruje się przez serwer i klientów, a każdy klient dostaje adres serwera[^dconfig]. W RoamKey nie ma adresów do wpisania: wybierasz komputer główny, czyli ten z klawiaturą i myszą, a on znajduje pozostałe.

1. Zainstaluj RoamKey na każdym komputerze, ze [strony pobierania](/download/) lub, w Linuksie, przez [budowanie ze źródeł](/docs/building-from-source/).
2. Postępuj według [Pierwszych kroków](/docs/getting-started/): **Ustaw jako komputer główny**, a potem przeciągnij pozostałe do układu.

Jeśli komputer nie zostanie znaleziony, RoamKey może też dodać go po adresie IP; zobacz [Dodawanie komputera](/docs/adding-a-computer/). Pozostałe programy opisano w [przeglądzie](/compare/software-kvm-overview/).

[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, release notes of v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Deskflow wiki, home page, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Deskflow wiki, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub interface, latest release of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub interface, releases of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub interface, Deskflow repository, <https://api.github.com/repos/deskflow/deskflow>.
