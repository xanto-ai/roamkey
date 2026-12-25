---
title: Instalacja RoamKey na macOS, Windows i Linuksie oraz aktualizacja
description: Zainstaluj RoamKey instalatorem dla macOS lub Windows albo na Linuksie, ustaw uprawnienia i zaporę, uruchamianie przy logowaniu oraz aktualizację ze starszych wersji.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o instalacji i aktualizacji obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Pobierz instalator dla macOS lub Windows ze [strony pobierania](/download/) i uruchom go. Na Linuksie nie ma jeszcze pakietu, więc RoamKey buduje się ze źródeł. RoamKey nie aktualizuje się sam: aby zaktualizować, zakończ go i zainstaluj nową wersję na starej, na każdym komputerze. Ustawienia, połączenia i autoryzacje zostają zachowane.

## macOS

1. Pobierz plik `.dmg`. Wymaga Apple silicon i macOS 15 lub nowszego. Na Macu z procesorem Intel [zbuduj ze źródeł](/docs/building-from-source/).
2. Otwórz plik `.dmg` i przeciągnij `RoamKey.app` do `Applications`.
3. Uruchom aplikację. Wersje wydaniowe są podpisane certyfikatem Developer ID i notaryzowane przez Apple, więc macOS otwiera aplikację bez ostrzeżenia, które pokazuje dla aplikacji od niezidentyfikowanych deweloperów.
4. Przyznaj uprawnienia systemowe, których potrzebuje RoamKey. Gdy „Dostępność” nie jest jeszcze dozwolona, otwiera się okno **Konfiguracja RoamKey**. Wymienia ono „Dostępność” i „Monitorowanie wprowadzania” z ich aktualnym stanem oraz przyciskiem **Otwórz ustawienia** przy każdej pozycji, który przenosi do odpowiedniego panelu Ustawień systemowych. Okno odświeża się samo, a gdy wszystko jest dozwolone, RoamKey sam się uruchamia ponownie.

![Okno konfiguracji na komputerze Mac z dwoma uprawnieniami, o które prosi RoamKey, „Dostępność” i „Monitorowanie wprowadzania”, oba jeszcze niedozwolone](/media/window-permissions.en.webp)

O uprawnieniach:

- Jeśli „Dostępność” jest włączona, ale „Monitorowanie wprowadzania” po około dziesięciu sekundach nadal pokazuje „Niedozwolone”, okno oferuje przycisk **Uruchom ponownie RoamKey**. Samo „Dostępność” wystarcza, aby RoamKey działał.
- Zamknięcie okna wcześniej nie szkodzi. Następne uruchomienie sprawdza ponownie i pokazuje okno znowu, dopóki brakuje „Dostępności”.
- Gdy po raz pierwszy wklejasz w Finderze pliki skopiowane na innym komputerze, macOS pyta też, czy RoamKey może sterować Finderem; zobacz [Kopiowanie i przeciąganie plików](/docs/copying-files/#copy-and-paste).
- Wersja deweloperska, która nie działa z pakietu `.app`, prosi o zakończenie i ponowne otwarcie zamiast uruchomić się ponownie sama.

Zainstalowana aplikacja działa jako aplikacja paska menu i nie pokazuje ikony w Docku. Użyj pozycji na pasku menu, aby otworzyć okno RoamKey lub zakończyć RoamKey.

### Wygaszacz ekranu i zablokowany Mac

Gdy ten Mac steruje innym komputerem, RoamKey nie pozwala macOS uruchomić wygaszacza ekranu po bezczynności ani wyłączyć wyświetlacza. Kończy się to, gdy tylko kursor wróci na ten Mac.

Jeśli Mac mimo to się zablokuje po tym, jak sterowany komputer zaśnie lub się rozłączy, RoamKey zwalnia przechwytywanie i pokazuje na tym komputerze potwierdzony stan odzyskiwania. Użyj klawiatury fizycznie podłączonej do Maca: Shift jest nieszkodliwym klawiszem budzenia. Potem poczekaj na stan i wpisz hasło do Maca tylko wtedy, gdy komputer nadal pokazuje **Mac jest zablokowany**. W oknie nie ma pola na hasło, a RoamKey nigdy nie odczytuje ani nie przesyła hasła. Jeśli stan zmieni się na **Stan Maca jest nieznany**, przełącz monitor na Maca albo użyj Touch ID, Apple Watch lub swojego sprzętowego przełącznika wejścia.

## Windows

1. Pobierz plik `-setup.exe` i uruchom go. Wymaga 64-bitowego Windows 10 lub nowszego, instaluje się dla bieżącego użytkownika w `%LOCALAPPDATA%\Programs\RoamKey` i nie wymaga uprawnień administratora.
2. Uruchom RoamKey z ostatniej strony instalatora albo z menu Start.

Uruchomienie nowszego instalatora zastępuje zainstalowaną wersję i najpierw zamyka RoamKey. Odinstalowanie zachowuje Twoje ustawienia.

**Obszar powiadomień.** Zamknięcie okna RoamKey nie kończy RoamKey. Okno chowa się do obszaru powiadomień („zasobnika systemowego”), a udostępnianie wprowadzania trwa dalej.

- Kliknij ikonę w zasobniku lewym przyciskiem, aby pokazać lub ukryć okno RoamKey.
- Kliknij ją prawym przyciskiem, aby zobaczyć **Otwórz RoamKey** i **Zakończ RoamKey**. Zakończenie z tego menu jest jedyną rzeczą, która zatrzymuje udostępnianie wprowadzania.
- Windows 11 domyślnie umieszcza nowe ikony zasobnika w wysuwanym panelu (strzałka `^`). Przeciągnij ikonę RoamKey z panelu na pasek zadań, aby była stale widoczna, albo znajdź ją w Ustawienia → Personalizacja → Pasek zadań → Inne ikony w zasobniku systemowym.

**Zapora systemu Windows.** Gdy RoamKey się uruchamia, a zapora nie ma jeszcze reguły dla tego programu, prosi raz o potwierdzenie administratora i dodaje regułę przychodzącą, która zezwala `roamkey.exe` na TCP i UDP. Jeśli odmówisz, RoamKey nie pyta ponownie. Uruchom `roamkey firewall` z wiersza polecenia z podwyższonymi uprawnieniami, aby dodać regułę później; `roamkey firewall --remove` ją usuwa, a `--dry-run` wypisuje polecenia.

**Uruchamianie z Windows.** RoamKey rejestruje się, aby uruchamiać się po zalogowaniu; nie trzeba nic ustawiać ręcznie. Zobacz [Uruchamianie przy logowaniu](#launch-at-login).

## Linux

RoamKey nie jest jeszcze spakowany w repozytoriach dystrybucji (Arch, Fedora, nixpkgs). Zbuduj go ze źródeł albo użyj Nix flake, opisanego w [README flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). Kroki opisano w [Zbuduj RoamKey ze źródeł](/docs/building-from-source/).

Po zbudowaniu poniższe opcjonalne polecenia instalują program, ikonę aplikacji, wpis pulpitu i regułę dla firewalld. Reguła obejmuje tylko UDP; dla długich tekstów zezwól też samodzielnie na ten sam numer portu przez TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Uruchamianie przy logowaniu

RoamKey uruchamia się w tle po zalogowaniu, więc komputer, który jest tylko sterowany, jest gotowy po restarcie bez otwierania aplikacji. Startuje z `--hidden`: bez głównego okna, tylko z ikoną na pasku menu lub w zasobniku. Na macOS okno **Konfiguracja RoamKey** nadal się pojawia, jeśli brakuje uprawnienia systemowego.

Jest to włączone domyślnie. Wyłączysz to opcją **Uruchamiaj przy logowaniu** w sekcji Ogólne okna ustawień albo przez `launch_at_login = false` w `config.toml`. Przy każdym uruchomieniu usługa w tle porównuje element logowania z ustawieniem i bieżącą ścieżką programu i poprawia element, jeśli aplikację przeniesiono.

![Grupa „Ogólne” w oknie Ustawień: język, nazwa w sieci i port, odcisk certyfikatu oraz „Uruchamiaj przy logowaniu”](/media/window-general.en.webp)

| System | Gdzie jest element logowania |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, który otwiera pakiet `.app` poleceniem `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Wartość `RoamKey` w `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, uruchamiająca `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (domyślnie `~/.config/autostart/`), uruchamiający `roamkey --hidden` |

Ograniczenia:

- Wersja Flatpak nie rejestruje się do uruchamiania przy logowaniu, ponieważ piaskownica ukrywa przed pulpitem jej katalog konfiguracji i ścieżkę programu. Jeśli tego chcesz, użyj ustawień autostartu swojego środowiska graficznego.
- Jeśli ustawisz ręcznie `launch_at_login` na `false` w `config.toml`, element logowania zostanie usunięty dopiero przy następnym uruchomieniu RoamKey. Przełącznik w oknie ustawień działa od razu.
- W Windows, gdy ścieżka programu zawiera znaki spoza ASCII (na przykład chińską nazwę użytkownika), RoamKey nie potrafi wiarygodnie odczytać danych wyjściowych `reg` i `netsh`. Wtedy przepisuje element logowania przy każdym uruchomieniu, a jednorazowe pytanie zapory może pojawić się ponownie, mimo że reguła istnieje. Wszystko nadal działa.
- Kompilacja uruchamiana z repozytorium źródeł (ścieżka programu poniżej katalogu `target` albo, na macOS, gdziekolwiek poza pakietem `.app`) nigdy nie jest rejestrowana.

`--hidden` działa przy każdym uruchomieniu (`roamkey --hidden`), a zmienna środowiskowa `ROAMKEY_HIDDEN` daje ten sam efekt. W Windows, jeśli nie można utworzyć ikony w zasobniku, główne okno i tak jest pokazywane, aby aplikacja pozostała dostępna. Usługa w tle ignoruje tę flagę.

## Aktualizacja do nowej wersji

RoamKey nie aktualizuje się sam. Zakończ go, zainstaluj nową wersję na starej i zrób to samo na pozostałych komputerach. Używaj tej samej wersji na wszystkich komputerach.

### Z wersji z połączeniami ustawionymi ręcznie

Połączenia i autoryzacje, które już masz, nadal działają i nic nie trzeba ustawiać od nowa. RoamKey wybiera ekran na podstawie tego, co zawiera konfiguracja:

- Komputer z połączeniami wychodzącymi otwiera się jako **komputer główny**, nawet jeśli ma też autoryzowane komputery przychodzące.
- Komputer tylko z autoryzacjami przychodzącymi otwiera się jako **sterowany**.
- Komputer bez jednego i drugiego otwiera się na ekranie początkowym.

Autoryzowany komputer liczy się jako komputer główny, do którego ten komputer już należy: łączy się ponownie bez pytania, a każdy inny komputer główny musi najpierw zapytać Ciebie. Gdy taki komputer główny się pojawi, połączy i ogłosi jako komputer główny, RoamKey zapisuje go jako komputer główny tego komputera.

Komputer główny aktywnie utrzymuje teraz połączenie z każdym włączonym połączeniem, także tymi dodanymi ręcznie. Wcześniej połączenie nawiązywano, gdy wskaźnik po raz pierwszy przeszedł na tamtą stronę. Dzięki temu każdy kafelek pokazuje dokładny stan połączony lub offline. Komputer, który nie jest komputerem głównym, zachowuje się jak dotąd.

Powrót do starszej wersji jest możliwy. Starsza wersja ignoruje nowe klucze konfiguracji i czyta plik jak zwykle, ale gdy tylko zapisze konfigurację, je usuwa. Jeśli potem zaktualizujesz ponownie, rola jest ustalana na nowo z zawartości, a zapisane odciski przy połączeniach są poznawane od nowa. Klucze opisano w [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Z wersji bez planszy układu

Nic nie trzeba ustawiać od nowa. Gdy komputer główny uruchamia się po raz pierwszy, RoamKey buduje układ z tego, co jest: komputer główny stoi pośrodku, a każde połączenie trafia do komórki po stronie, którą miało (`position`). Jeśli dwa połączenia miały tę samą stronę, drugie jest umieszczane automatycznie. Układ jest zapisywany od razu.

Istniejące połączenia liczą się jako dodane, więc łączą się bez przeciągania do układu. O komputery, które odrzucono, ale nie dodano, pytamy ponownie raz, ponieważ ten wybór był wcześniej pamiętany tylko podczas działania RoamKey.

RoamKey nadal zapisuje `position` jako stronę obok komputera głównego i zostawia ją bez zmian dla komputera, który nie sąsiaduje z komputerem głównym. Wersja bez planszy nadal więc znajduje komputery, które dotykają komputera głównego, po stronach, na których były. Powrót do takiej wersji ma następujące skutki:

- Komputerów, które nie dotykają komputera głównego, nie można tam ustawić. Każdy pokazuje się po stronie, po której ostatnio dotykał komputera głównego, być może na wierzchu innego komputera, a tylko jeden z dwóch komputerów po tej samej stronie jest włączony.
- Tabela `[arrangement]` i pozostałe nowe klucze są ignorowane i giną, gdy tylko starsza wersja zapisze konfigurację. Gdy zaktualizujesz ponownie, układ jest budowany od nowa z `position`, jak wyżej, więc komputery, które były dalej, trzeba przesunąć ponownie.
- Jeśli wrócisz do wersji, która pytała o nowe komputery przyciskami **Zezwól** i **Ignoruj**, ale nie miała planszy, po restarcie zapyta ona ponownie o komputery, które odrzucono. Komputery, które przyszły wraz ze zmianą komputera głównego i jeszcze się nie połączyły, pokazują tam „Czeka na Twoje zezwolenie”.

## Aktualizacja z Mousehop

RoamKey i Mousehop używają innych identyfikatorów protokołu i nie mogą się ze sobą łączyć. Zastąp Mousehop programem RoamKey na wszystkich swoich komputerach naraz.

RoamKey trzyma ustawienia w `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` w Windows). Mousehop, poprzednie wydanie, używał katalogu `mousehop`. Przy uruchomieniu RoamKey importuje ustawienia Mousehop, jeśli spełnione są dwa warunki:

- RoamKey nie ma jeszcze własnej konfiguracji: nie ma `roamkey.pem`, a `config.toml` nie istnieje lub jest pusty.
- Katalog Mousehop istnieje.

RoamKey kopiuje wtedy `config.toml` z Mousehop i jego certyfikat, zmieniając nazwę na `roamkey.pem`. Katalog Mousehop pozostaje nietknięty. Jeśli kopiowanie się nie powiedzie, częściowe pliki są usuwane, a import jest ponawiany przy następnym uruchomieniu. Nic nie jest importowane, gdy podasz `--config` albo gdy RoamKey ma już certyfikat lub niepusty `config.toml`.

Ponieważ certyfikat jest przeniesiony, odcisk pozostaje taki sam, a połączenia i autoryzacje zachowują dotychczasowe ustawienia. Zobacz [Domyślne ustawienia udostępniania](/docs/configuration/#sharing-defaults).
