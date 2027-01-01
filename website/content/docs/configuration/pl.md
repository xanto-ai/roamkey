---
title: "Plik konfiguracji RoamKey: config.toml objaśniony"
description: Gdzie jest config.toml, przykład do skopiowania, cztery przełączniki udostępniania, Command jako Control, przechodzenie z klawiszem modyfikującym i adresy połączeń.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o pliku konfiguracji obok logo RoamKey na ciemnym tle
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey czyta plik `$XDG_CONFIG_HOME/roamkey/config.toml` przy uruchomieniu i wczytuje wymienione tam komputery. `$XDG_CONFIG_HOME` domyślnie wskazuje `~/.config/`; w Windows ustawienia są w `%LOCALAPPDATA%\RoamKey\`. Aby utworzyć plik, skopiuj poniższy przykład. Opcje połączenia można też ustawić w oknie ustawień.

## Przykładowa konfiguracja

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` może mieć wartość `left`, `right`, `top` lub `bottom`.

![W config.toml position określa, po której stronie komputera głównego jest dany komputer: z left zamiast right jego kafelek jest po drugiej stronie](/media/config-file.webp)

Symbole klawiszy w `release_bind` nazywają się tak jak w [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). Te nazwy mogą się zmienić.

## Klucze, które RoamKey zapisuje sam

Układ stworzony na planszy jest zapisywany w tabeli `[arrangement]` z jednym `[[arrangement.cell]]` na komputer (`fp`, `x`, `y`, `name`, `os`). Komputer główny jest na `x = 0, y = 0`. RoamKey przepisuje tabelę za każdym razem, gdy układ się zmienia, a każdy komputer ma własną jej wersję, którą komputer główny odświeża. Nie edytuj jej, gdy RoamKey działa: taka zmiana nie obowiązuje i zostaje nadpisana.

RoamKey zapisuje też kilka kluczy sam, gdy korzystasz z funkcji komputera głównego i dołączania:

- na najwyższym poziomie: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` oraz tabela `[arrangement]`;
- w połączeniach, które sam utworzył: `fingerprint`, `managed`, `entered` i `cell`.

Zwykle nie zapisujesz ich ręcznie. Opisuje je [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## Domyślne ustawienia udostępniania

Każde połączenie ma cztery przełączniki udostępniania. Tekst ze schowka i pliki są oddzielne: każdy kierunek ma własny przełącznik, dla każdego komputera.

| Klucz | Gdzie | Znaczenie |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | tekst, który tu kopiujesz, trafia do tego komputera |
| `clipboard_receive` | `[[clients]]` | tekst skopiowany na tym komputerze jest tu wstawiany |
| `file_send` | `[[clients]]` | pliki, które tu kopiujesz lub przeciągasz, mogą trafić do tego komputera |
| `file_receive` | `[[clients]]` | pliki skopiowane lub przeciągnięte na tym komputerze mogą tu dotrzeć |

Te same cztery klucze istnieją przy każdym wpisie `[authorized_fingerprints."<fingerprint>"]`. Tam `*_send` oznacza „do tego komputera przez jego połączenie przychodzące”, a `*_receive` „z tego komputera”. Jak oba końce współpracują, opisuje strona [Jak działa synchronizacja schowka](/docs/clipboard-sync/).

- **Nowe połączenia.** Dodane przez Ciebie połączenie i komputer, który autoryzujesz, zaczynają z wszystkimi czterema przełącznikami włączonymi. Okno ustawień pokazuje je jako **Udostępniaj schowek tamtemu komputerowi**, **Przyjmuj schowek z tamtego komputera**, **Wysyłaj pliki** i **Odbieraj pliki**. Autoryzowanie komputera, który jest już autoryzowany, aktualizuje tylko jego nazwę; jego przełączniki zachowują wartości.
- **Istniejące wpisy.** Wpis zachowuje wartości, które ma w `config.toml`.
- **Pliki pisane ręcznie.** Brakujący klucz schowka oznacza „wyłączone”. Brakujący klucz plików podąża za kluczem schowka tego samego wpisu: `file_send` za `clipboard_send`, a `file_receive` za `clipboard_receive`. Przy pierwszym zapisie pliku RoamKey zapisuje oba klucze plików jawnie, jako true lub false, więc od tej pory klucze plików są niezależne. Krótka forma `"<fingerprint>" = "name"` w `authorized_fingerprints` ma wszystkie przełączniki wyłączone.

Wyłączenie przełącznika działa od razu i jest zachowywane po ponownym uruchomieniu.

![Cztery przełączniki udostępniania połączenia w oknie Ustawień: dwa dla schowka i dwa dla plików, wszystkie włączone](/media/window-sharing.en.webp)

## Command jako Control na Macu

Na Macu każdy klient wychodzący ma opcjonalny przełącznik **Używaj Command jako Control**. Domyślnie jest wyłączony. Przydaje się, gdy tamten komputer działa pod Windows lub Linuksem: Command+C, V, A i Z docierają tam jako Ctrl+C, V, A i Z.

To jednokierunkowy alias, a nie zamiana. Fizyczny klawisz Control nadal działa jako Control, a Command przestaje dla tego klienta działać jako klawisz Super lub Windows tamtego komputera. W pliku ustaw `command_as_ctrl = true` we wpisie `[[clients]]`. Klucz jest ignorowany, gdy komputer wysyłający nie działa pod macOS.

## Wymagaj klawisza modyfikującego do przejścia

Każdy klient wychodzący ma opcjonalny przełącznik **Przechodzenie tylko z klawiszem modyfikującym**. Gdy jest włączony, przesunięcie do krawędzi tego klienta nic nie robi, jeśli wybrany klawisz modyfikujący nie jest przytrzymany. Przy przytrzymanym klawiszu przejście działa dokładnie jak przejście automatyczne. Działa zarówno lewy, jak i prawy klawisz.

W oknie ustawień wybierz Control, Alt / Option, Shift lub Super / Command / Windows. W pliku ustawienia we wpisie `[[clients]]` to `require_crossing_modifier = true` oraz `crossing_modifier = "control"`, `"alt"`, `"shift"` lub `"super"`. Domyślnie jest wyłączone, więc istniejący klienci zachowują automatyczne przechodzenie.

W backendach, które zgłaszają, które klawisze modyfikujące są przytrzymane na krawędzi, RoamKey sprawdza to, zanim zablokuje lub ukryje wskaźnik. Zablokowane przejście zatrzymuje się wtedy na krawędzi lokalnego ekranu bez krótkiego przechwycenia i zwolnienia. To sprawdzenie jest całkowicie pomijane, gdy przełącznik jest wyłączony.

## Komputery z więcej niż jednym adresem

Komputer z więcej niż jednym adresem, na przykład laptop jednocześnie podłączony kablem i przez Wi-Fi, ogłasza przez mDNS adres każdego interfejsu. RoamKey wykrywa wszystkie bez żadnego ustawienia. Ściganie ich i używanie tego, który połączy się pierwszy, może trafić na wolną ścieżkę Wi-Fi, więc możesz wybrać.

Lista rozwijana **Adres połączenia** w oknie ustawień pokazuje każdego kandydata z jego adresem IP, rodzajem interfejsu (Sieć przewodowa lub Wi-Fi) i opóźnieniem. Rodzaj interfejsu ogłasza tamten komputer; opóźnienie pochodzi z lekkiego sondowania w tle. Lista oferuje:

- **Automatycznie**: ściga wszystkich kandydatów, z preferencją dla głównego interfejsu ogłoszonego przez mDNS. Nigdy nie przełącza się sam.
- **Najszybszy** (domyślnie): preferuje osiągalnego kandydata o najmniejszym opóźnieniu i na nim zostaje. Przełącza się tylko wtedy, gdy aktywna ścieżka padnie albo inna jest znacznie szybsza przez dłuższy czas. Przełączenie oznacza ponowne połączenie, a ponowne połączenie odrzuca wskaźnik z powrotem na ten komputer. RoamKey wstrzymuje się więc na godzinę od ostatniego wejścia wskaźnika na ten komputer (chyba że połączenie i tak zostanie zastąpione) i przełącza się najwyżej raz na pięć minut dla jednego komputera. Ten tryb działa w każdej sieci bez konfiguracji.
- **Konkretny adres**: przypina połączenie do tego adresu IP tylko w bieżącej sieci. Przypięcie zostaje (nie ma cichego przełączania awaryjnego). Jest powiązane z odciskiem sieci (adresem MAC bramy domyślnej), więc przypięcie ustawione w domu nie psuje połączenia w innej sieci. Tam RoamKey wraca do bazowego `mode`.

`mode` jest zapisany we wpisie `[[clients]]`. Przypięcia dla poszczególnych sieci są zapisane w tabeli `network_locks`, kluczowanej odciskiem sieci, wyłącznie z numerycznymi adresami IP. Wykryte adresy, opóźnienia i etykiety interfejsów to stan bieżący i nie są zapisywane.
