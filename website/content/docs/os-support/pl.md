---
title: "RoamKey na macOS, Windows i Linuksie: co gdzie działa"
description: Jakie systemy i pulpity Linuksa obsługuje RoamKey, co potrafi każdy z nich, znane problemy i mechanizm, którego RoamKey używa na każdym pulpicie.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o obsługiwanych systemach obok logo RoamKey na ciemnym tle
product: 0.19.5
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey działa na macOS, Windows i Linuksie. macOS i Windows mają instalatory; Linuksa buduje się ze źródeł. Na Linuksie komputer może być komputerem głównym na obsługiwanych pulpitach Wayland, ale w X11 może być tylko sterowany. Kopiowanie plików działa na macOS i Windows, a na Linuksie nie jest jeszcze obsługiwane. Nie ma wersji na telefony ani tablety.

## Co gdzie działa

| Funkcja | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Sterowanie innymi komputerami | Tak | Tak | Wayland; nie X11 |
| Bycie sterowanym | Tak | Tak | Wayland i X11 |
| Tekst ze schowka | Tak | Tak | Tak |
| Kopiowanie i przeciąganie plików | Tak | Nowe, wymaga testów | Jeszcze nie |
| Układanie kilku komputerów | Tak | Tak | Jeszcze nie przetestowano |

Synchronizacja schowka obejmuje zwykły tekst do 100 MiB na jedno skopiowanie oraz pliki. Obrazy i tekst sformatowany nie są synchronizowane.

![Jedna klawiatura i mysz, podłączone do komputera z Windows pośrodku, sterują też laptopem Mac i komputerem z Linuksem; układ kilku komputerów, w tym z Linuksem, nie był jeszcze testowany](/media/three-systems.webp)

## Obsługiwane systemy i pulpity

- **macOS**: instalator wymaga Apple silicon i macOS 15 lub nowszego. Na Macu z procesorem Intel zbuduj RoamKey ze źródeł.
- **Windows**: instalator wymaga 64-bitowego Windows 10 lub nowszego.
- **Linux**: GNOME 45 lub nowszy, KDE Plasma 6.1 lub nowsza i większość kompozytorów opartych na wlroots, w tym Sway 1.8 lub nowszy, Hyprland i Wayfire. Pakietu dla Linuksa jeszcze nie ma; zobacz [Zbuduj RoamKey ze źródeł](/docs/building-from-source/).

Instalację opisano w [Instalacja RoamKey](/docs/installation/).

## Znane problemy

- **X11** ma obecnie tylko emulację wprowadzania. Komputer w X11 można używać tylko po stronie odbierającej: można nim sterować, ale on nie może sterować innymi komputerami.
- **Sway i inne kompozytory oparte na wlroots.** Kompozytory bez libei po stronie odbierającej nie obsługują obecnie zdarzeń klawiszy modyfikujących po stronie klienta. Klawisze Ctrl, Shift, Alt i Super nie działają wtedy, gdy komputer wysyłający nie używa mechanizmu `layer-shell`.
- **Wayfire.** Użyj niedawnej wersji [Wayfire](https://github.com/WayfireWM/wayfire) (musi być nowsza niż 23 października) i dodaj `shortcuts-inhibit` do listy wtyczek w konfiguracji Wayfire. W przeciwnym razie przechwytywanie wprowadzania nie działa.
- **Windows.** Wskaźnik myszy jest niewidoczny przy wysyłaniu wprowadzania do systemu Windows, jeśli do tego komputera nie jest podłączona prawdziwa mysz.
- **Układanie komputerów.** Płótno, przechodzenie przez kilka komputerów i kafelki z tapetą nie zostały jeszcze przetestowane na Linuksie i mogą tam nie działać tak, jak opisano. Pozostałe ograniczenia układu opisano w [Ułóż swoje komputery](/docs/arranging-computers/#limits).
- **Długie teksty.** Kopiowanie tekstu dłuższego niż kilka kilobajtów jest nowe. Jak dotąd przetestowano je tylko na macOS, jeszcze nie w Windows ani na Linuksie, a na Linuksie ma kilka własnych ograniczeń; zobacz [Długie teksty](/docs/clipboard-sync/#long-text).
- **Pliki.** Ograniczenia kopiowania i przeciągania plików opisano w [Kopiowanie i przeciąganie plików](/docs/copying-files/).

## Telefony i tablety

RoamKey to oprogramowanie na komputery stacjonarne dla macOS, Windows i Linuksa. Nie ma wersji na telefony ani tablety.

## Mechanizmy przechwytywania i emulacji

Aby wysyłać zdarzenia, komputer potrzebuje mechanizmu przechwytywania wprowadzania. Aby je odbierać, potrzebuje mechanizmu emulacji wprowadzania i mechanizmu przechwytywania wprowadzania. RoamKey wybiera odpowiedni mechanizm automatycznie, na podstawie aktywnego środowiska graficznego lub kompozytora.

### Emulacja wprowadzania

| Pulpit | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Tak | | | | | |
| Wayland (KDE) | | Tak | Tak | | | |
| Wayland (GNOME) | | Tak | Tak | | | |
| Windows | | | | Tak | | |
| macOS | | | | | Tak | |
| X11 | | | | | | Tak |

- `wlroots` używa protokołów [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) i [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). Ma je większość kompozytorów opartych na wlroots.
- `libei` używa [libei](https://gitlab.freedesktop.org/libinput/libei). Jest dostępny w GNOME 45 lub nowszym i KDE Plasma 6.1 lub nowszej.
- `xdp` używa [portalu zdalnego pulpitu freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Jest dostępny w GNOME i Plasma.
- `x11`, `windows` i `macos` to mechanizmy dla sesji X11, Windows i macOS.

### Przechwytywanie wprowadzania

| Pulpit | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Tak | | | | |
| Wayland (KDE) | Tak | Tak | | | |
| Wayland (GNOME) | | Tak | | | |
| Windows | | | Tak | | |
| macOS | | | | Tak | |
| X11 | | | | | Jeszcze nie |

- `layer-shell` tworzy okno o szerokości jednego piksela na krawędziach wyświetlaczy, aby przechwycić kursor, używając [protokołu layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` używa [libei](https://gitlab.freedesktop.org/libinput/libei). Jest dostępny w GNOME 45 lub nowszym i KDE Plasma 6.1 lub nowszej.
- `windows` i `macos` to mechanizmy przechwytywania wprowadzania w Windows i macOS.
- Przechwytywanie `x11` nie jest jeszcze dostępne; trwają nad nim prace.
- W Hyprland RoamKey automatycznie woli przechwytywanie `layer-shell`, ponieważ podłączanie i odłączanie monitorów w tym środowisku może zakłócać przechwytywanie przez portal. Jawny wybór mechanizmu nadal ma pierwszeństwo.
- Komputery z bieżącą wersją wymieniają pełny układ monitorów. Wejście na ekran, powrót z niego i ustawienie kursora odpowiadają wtedy rzeczywistym zewnętrznym krawędziom, także gdy monitory są przesunięte schodkowo lub leżą na ujemnych współrzędnych. Starsze komputery nadal używają prostokąta wokół wszystkich wyświetlaczy.
- W `layer-shell`, gdy RoamKey zwraca wskaźnik na ten komputer jako lokalne rozwiązanie awaryjne, ustawia kursor na krawędzi bieżącego wyświetlacza po zwolnieniu blokady wskaźnika, jeśli kompozytor obsługuje wirtualne wprowadzanie wskaźnika. Inne kompozytory używają podpowiedzi położenia z blokady wskaźnika.
