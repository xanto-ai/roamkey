---
title: Uruchom RoamKey z wiersza poleceń lub jako usługę w tle
description: Polecenia roamkey dla okna, interfejsu wiersza poleceń i trybu demona, porty zapory, usługa systemd oraz miejsce zapisu dzienników.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o wierszu poleceń obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Uruchomienie `roamkey` otwiera okno. `roamkey cli` daje dostęp do poleceń interfejsu wiersza poleceń, a `roamkey daemon` utrzymuje RoamKey w tle bez okna, na przykład jako usługę systemd. RoamKey zawsze zapisuje dziennik do pliku, więc zapis jest dostępny także wtedy, gdy program uruchomiono bez terminala.

## Otwórz okno

Domyślnie po uruchomieniu `roamkey` otwiera się interfejs GTK. Dalsze kroki opisuje strona [Jak skonfigurować RoamKey](/docs/getting-started/): otwórz RoamKey na każdym komputerze, naciśnij **Ustaw jako komputer główny** na tym z klawiaturą i myszą, a każdy komputer, który rozpoznajesz, przeciągnij z sekcji **Komputery czekające na dodanie** do układu.

Jeśli wykrywanie nie znajdzie komputera, dodaj go po adresie IP w **Ustawieniach**; zobacz [Dodaj komputer](/docs/adding-a-computer/#add-a-computer-by-ip-address). Autoryzowane odciski można trzymać w pliku konfiguracji; zobacz [Plik konfiguracji](/docs/configuration/).

Aby uruchomić bez okna głównego, wpisz `roamkey --hidden`; zobacz [Uruchamianie przy logowaniu](/docs/installation/#launch-at-login).

## Interfejs wiersza poleceń

Podaj `cli` jako argument, aby przejść do interfejsu wiersza poleceń. Aby wyświetlić dostępne polecenia:

```sh
roamkey cli help
```

![Trzy polecenia wpisane w terminalu: roamkey cli help, roamkey firewall i roamkey daemon](/media/terminal-commands.webp)

Aby dowiedzieć się, jak użyć konkretnego polecenia:

```sh
roamkey cli <cmd> help
```

Nie ma odpowiednika dodawania ani odrzucania nowego komputera w wierszu poleceń; robi się to w oknie komputera głównego.

Znane ograniczenie: w Windows polecenie wysłane przez `roamkey cli` może zginąć.

## Tryb demona

RoamKey można uruchomić w trybie demona, aby działał w tle, na przykład w usłudze systemd. Użyj podpolecenia `daemon`:

```sh
roamkey daemon
```

## W Windows

`roamkey.exe` jest aplikacją z interfejsem graficznym, więc wypisuje tekst w terminalu tylko wtedy, gdy podasz mu coś do zrobienia: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Samo `roamkey.exe` wpisane w wierszu poleceń milczy i działa odłączone, więc zamknięcie tego terminala nie zamyka aplikacji. Ustaw `ROAMKEY_LOG_LEVEL` (na przykład na `debug`), aby uruchomienie z interfejsem i tak zapisywało dziennik w terminalu.

Jak w każdym programie graficznym w Windows, wiersz poleceń wraca od razu i nie czeka na zakończenie polecenia.

Gdy działa samo `roamkey daemon`, powiadomienia Windows nie są pokazywane, ponieważ są to dymki w zasobniku aplikacji RoamKey.

## Zapora i porty

Jeśli komputer nadal się nie pojawia, upewnij się, że port UDP `4252` (lub wybrany przez Ciebie) jest otwarty w zaporze. Kopiowanie plików i długich tekstów między komputerami wymaga też otwarcia tego samego numeru portu dla TCP. Automatyczne wykrywanie dodatkowo wymaga, aby multicast (mDNS) przechodził w sieci lokalnej.

W Windows RoamKey sam dodaje regułę zapory; zobacz [Zainstaluj RoamKey](/docs/installation/#windows). Na Linuksie uruchom `sudo roamkey firewall`. Przy ufw lub firewalld polecenie samo dodaje regułę; przy nftables lub iptables tylko wypisuje potrzebne polecenie, które uruchamiasz samodzielnie. Otwiera tylko UDP. Dla długich tekstów zezwól też samodzielnie na ten sam numer portu przez TCP.

## Usługa systemd

Aby uruchamiać RoamKey automatycznie z sesją graficzną, użyj [pliku usługi systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.2/service/roamkey.service) ze źródeł. Skopiuj plik do `~/.config/systemd/user/` i włącz usługę:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Upewnij się, że `ExecStart=/usr/bin/roamkey daemon` w pliku wskazuje rzeczywisty plik wykonywalny `roamkey`. Zmień to, jeśli nie leży w `/usr/bin`, na przykład gdy zainstalowałeś go ręcznie.

Wybranie **Zakończ RoamKey** z zasobnika na Linuksie zatrzymuje działającą usługę użytkownika bez jej wyłączania. Włączona usługa uruchomi się więc ponownie automatycznie z następną sesją graficzną.

## Dzienniki

RoamKey zawsze zapisuje dziennik do pliku, a także na stderr. Dzięki temu jest zapis do sprawdzenia, nawet gdy aplikację uruchomiono z Docka, Findera, elementu logowania lub menu Start, gdzie stderr jest odrzucany.

| System | Katalog |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (domyślnie `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Usługa w tle zapisuje `roamkey.log`, a okno zapisuje `roamkey-gui.log`. Każdy plik jest rotowany przy 20 MiB i zachowuje trzy starsze generacje (`roamkey.log.1` jest najnowszą), więc dzienniki nigdy nie zajmują łącznie więcej niż około 160 MiB. Awarie trafiają do `panic.log` w tym samym katalogu; w Windows jest to `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Zmieniają to dwie zmienne środowiskowe:

- `ROAMKEY_LOG_LEVEL` ustawia filtr w składni `env_logger`. Domyślnie jest to `info`, a dla kodu obsługującego przejście przez krawędź i przekazanie roli dodatkowo `debug` (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` wyłącza plik i zapisuje dziennik tylko na stderr.
