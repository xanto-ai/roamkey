---
title: "RoamKey na Linuksie: Wayland, X11 i budowanie ze źródeł"
description: Co RoamKey robi na Linuksie w Waylandzie i w X11, co tam jeszcze nie działa i jak zbudować go ze źródeł, skoro nie ma pakietu.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey działa na Linuksie, ale pakietu jeszcze nie ma, więc buduje się go ze źródeł. W Waylandzie komputer z Linuksem może sterować innymi komputerami i być sterowany. W X11 może być tylko sterowany. Tekst ze schowka działa. Kopiowanie plików nie jest jeszcze obsługiwane na Linuksie, a układanie kilku komputerów nie zostało tam przetestowane.

## Co działa na Linuksie

| Funkcja | Na Linuksie |
| --- | --- |
| Sterowanie innymi komputerami | W Waylandzie; nie w X11 |
| Bycie sterowanym | W Waylandzie i w X11 |
| Tekst ze schowka | Tak |
| Kopiowanie i przeciąganie plików | Jeszcze nie |
| Układanie kilku komputerów | Jeszcze nie przetestowano |
| Instalator lub pakiet | Brak; budowanie ze źródeł |

Taką samą tabelę dla wszystkich trzech systemów zawiera [Obsługa systemów](/docs/os-support/).

![Jedna klawiatura i mysz, podłączone do komputera z Windows pośrodku, sterują też laptopem Mac i komputerem z Linuksem; układ kilku komputerów, w tym z Linuksem, nie był jeszcze testowany](/media/three-systems.webp)

## W Waylandzie

Obsługiwane są te środowiska:

- GNOME 45 lub nowszy
- KDE Plasma 6.1 lub nowsza
- Większość kompozytorów opartych na wlroots, w tym Sway 1.8 lub nowszy, Hyprland i Wayfire

RoamKey sam wybiera sposób odczytu i odtwarzania danych wejściowych, zależnie od środowiska. W GNOME i KDE Plasma używa libei, a do odtwarzania może też użyć portalu `RemoteDesktop` środowiska. W kompozytorach wlroots używa protokołu layer-shell do odczytu, a protokołów wirtualnego wskaźnika i wirtualnej klawiatury wlroots do odtwarzania.

Trzy znane problemy:

- **Klawisze modyfikujące w kompozytorach wlroots.** Kompozytor wlroots bez obsługi libei, gdy jest sterowanym komputerem, obsługuje klawisze modyfikujące Ctrl, Shift, Alt i Super tylko wtedy, gdy komputer wysyłający dane używa metody layer-shell. Przy innym nadawcy te klawisze nie działają.
- **Wayfire.** Użyj niedawnej wersji i dodaj `shortcuts-inhibit` do listy wtyczek w konfiguracji Wayfire. Bez tego RoamKey nie może odczytywać danych wejściowych.
- **Układanie kilku komputerów.** Płótno, przechodzenie przez kilka komputerów po kolei i kafelki z tapetą nie zostały przetestowane na Linuksie. Mogą tam nie działać tak, jak opisano.

## W X11

W X11 RoamKey może odtwarzać dane wejściowe, ale nie może ich odczytywać. W praktyce komputer z X11 może być sterowany przez komputer główny z macOS, Windows lub Linuksem w Waylandzie, a jego własna klawiatura i mysz nie mogą przechodzić na inne komputery. Odczyt danych wejściowych w X11 jest w planach i nie został jeszcze zrobiony.

## Zbuduj ze źródeł

RoamKey nie ma jeszcze pakietów w repozytoriach Arch, Fedory ani nixpkgs. Potrzebujesz Rusta oraz pakietów programistycznych GTK 4 i libadwaita. Potem jedno polecenie buduje i instaluje program:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Program trafia do `~/.cargo/bin`. Nazwy pakietów dla Debiana i Ubuntu, Arch, Fedory i Nix są w [Budowanie ze źródeł](/docs/building-from-source/).

## Po zbudowaniu

- **Uruchom.** Wykonaj `roamkey`. Otworzy się okno, a kroki są takie same jak w innych systemach: zobacz [Pierwsze kroki](/docs/getting-started/).
- **Zapora.** RoamKey używa portu UDP 4252, chyba że wybrano inny, a dla długich tekstów tego samego numeru portu przez TCP. Uruchom `sudo roamkey firewall`. Przy ufw lub firewalld polecenie samo dodaje regułę; przy nftables lub iptables tylko wypisuje potrzebne polecenie, które uruchamiasz samodzielnie. Otwiera tylko UDP. Dla długich tekstów zezwól też samodzielnie na ten sam numer portu przez TCP.
- **Uruchamianie przy logowaniu.** RoamKey rejestruje się, by uruchamiać się po zalogowaniu, za pomocą pliku w `~/.config/autostart/`. Kopia uruchamiana z katalogu `target` w pobranych źródłach nigdy nie jest rejestrowana.
- **Bez okna.** `roamkey daemon` uruchamia RoamKey w tle, na przykład jako usługę użytkownika systemd. Zobacz [Wiersz poleceń](/docs/command-line/).
- **Ustawienia i dzienniki.** Plik konfiguracji to `~/.config/roamkey/config.toml`, a dziennik jest w `~/.local/state/roamkey/`. Zobacz [Konfiguracja](/docs/configuration/).

## Co jeszcze nie działa

- **Pliki.** Komputer z Linuksem nie bierze udziału w kopiowaniu ani przeciąganiu plików. Klawiatura, mysz i tekst ze schowka działają jak zwykle. W ustawieniach pozostałych komputerów **Wysyłaj pliki** i **Odbieraj pliki** nie mogą być używane dla komputera z Linuksem: są wyszarzone.
- **Długie teksty, jeszcze nieprzetestowane.** Kopiowanie tekstu dłuższego niż kilka kilobajtów jest nowe i nie zostało jeszcze przetestowane na Linuksie. Ma też kilka ograniczeń, które dotyczą tylko Linuksa. Wymienia je [Synchronizacja schowka](/docs/clipboard-sync/#long-text).
- **Bycie komputerem głównym w X11.** Zobacz wyżej.
- **Pakiet.** Pakietu dla Linuksa jeszcze nie ma, a RoamKey nie aktualizuje się sam. Aby zaktualizować, zakończ RoamKey, zbuduj nową wersję i zainstaluj ją na starej. Używaj tej samej wersji na wszystkich komputerach.
- **Niektóre teksty w Twoim języku.** Plik pulpitu (desktop entry) istnieje tylko po angielsku, niemiecku i w chińskim uproszczonym.

Kilka części RoamKey nie zostało jeszcze przetestowanych na Linuksie. Jeśli coś nie działa w Twoim środowisku, [otwórz zgłoszenie na GitHubie](https://github.com/xanto-ai/roamkey/issues) i podaj swoją dystrybucję, środowisko oraz to, czy sesja jest w Waylandzie, czy w X11. Zgłoszenia z pulpitów Linuksa pomagają teraz najbardziej.
