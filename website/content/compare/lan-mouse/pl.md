---
title: Porównanie RoamKey i Lan Mouse
description: RoamKey to zmodyfikowana wersja Mousehop, który jest forkiem Lan Mouse. Co mają wspólnego oba programy, czym się różnią i który pasuje do jakiego biurka.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey i Lan Mouse mają wspólne korzenie: RoamKey to zmodyfikowana wersja Mousehop, który sam jest forkiem lan-mouse[^roamkey]. RoamKey nie jest powiązany z żadnym z tych projektów ani przez nie wspierany i nie może się z nimi łączyć. Główna różnica to to, co dodano na wierzchu. RoamKey sam znajduje komputery, układa dowolną ich liczbę na planszy oraz synchronizuje tekst ze schowka i pliki; Lan Mouse ma pakiety w kilku dystrybucjach Linuksa i nie obsługuje jeszcze schowka[^lmreadme]. Lan Mouse jest dla osób, które chcą oryginalnego projektu, przede wszystkim na Linuksie. RoamKey jest dla mieszanych biurek z Makami i komputerami z Windows, na których trzeba też kopiować i wklejać.

## Co mają wspólnego

Oba są wolnym oprogramowaniem na licencji GPL w wersji 3[^lmlicense]. Oba szyfrują dane z klawiatury i myszy przez DTLS, a README Lan Mouse zawiera tę samą uwagę co przewodnik RoamKey: obecnie nie ma zabezpieczeń przed atakami z kanałów bocznych opartymi na pomiarze czasu[^lmreadme]. Oba wymieniają te same środowiska graficzne Linuksa, a w obu komputer z Linuksem w X11 może być tylko po stronie odbierającej[^lmreadme]. Oba mają interfejs wiersza poleceń i tryb działania w tle[^lmreadme].

![RoamKey: Wskaźnik przechodzi z komputera Mac na komputer z Windows, tam wpisywany jest tekst na tej samej klawiaturze, a potem wskaźnik wraca](/media/mac-windows.webp)

## Obok siebie

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. | Za darmo i z otwartym kodem. Plik licencji to GNU GPL w wersji 3[^lmlicense], a `Cargo.toml` podaje `GPL-3.0-or-later`[^lmcargo]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł: GNOME 45 lub nowszy, KDE Plasma 6.1 lub nowsza i większość kompozytorów opartych na wlroots. W X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. | GNOME >= 45; KDE Plasma >= 6.1; most wlroots-based compositors, including Sway (>= 1.8), Hyprland and Wayfire; Windows; macOS. X11 ma tylko emulację wejścia, więc może być tylko po stronie odbierającej. README mówi, że aplikacja na macOS nie jest poświadczona (notarized) przez Apple. Wymienia też aplikację typu proof-of-concept na Androida i iOS innego autora, której można używać jako pilota[^lmreadme]. Najniższe wersje Windows i macOS: Niezweryfikowane. |
| Konto lub specjalny sprzęt | Bez konta. Komputer główny to komputer z podłączoną klawiaturą i myszą. | Czy potrzebne jest konto: Niezweryfikowane. Połączenie ustanawia się, autoryzując odcisk certyfikatu drugiego komputera przyciskiem **Authorize** w interfejsie[^lmreadme]. |
| Schowek i pliki | Zwykły tekst do 100 MiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowe, wymaga dalszych testów; na Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Schowek nie jest jeszcze obsługiwany: „Clipboard support” to otwarta pozycja planu rozwoju w README[^lmreadme]. Przesyłanie plików: Niezweryfikowane; README o tym nie wspomina. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. | Cały ruch sieciowy jest szyfrowany, za pomocą implementacji DTLS z WebRTC.rs[^lmreadme]. |
| Konfiguracja | Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą. Pozostałe są znajdowane same; przeciągnij każdy z nich do układu, na dowolną stronę, w dowolnej liczbie. Dodanie komputera po adresie IP to rozwiązanie awaryjne. | W interfejsie kliknij **Add** i wpisz nazwę w sieci drugiego komputera; komputer odbierający autoryzuje odcisk. Plik konfiguracji, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, ma położenia: lewo, prawo, góra i dół. Jest interfejs wiersza poleceń i tryb w tle, `lan-mouse daemon`. Port UDP 4242 lub wybrany przez Ciebie musi być otwarty w zaporze[^lmreadme]. Automatyczne wykrywanie: Niezweryfikowane. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym publicznym wydaniem była wersja 0.19.0 z 2026-12-22. | Najnowszym wydaniem jest v0.12.0, opublikowane 2026-12-24[^lmlatest]; poprzednie wydanie stabilne, v0.11.0, pochodzi z 2026-06-12[^lmreleases]. Repozytorium nie jest zarchiwizowane, a ostatnia zmiana w nim pochodzi z 2026-12-24[^lmrepo]. |

## Kiedy lepszy jest Lan Mouse

- **Chcesz pakiet dla Linuksa.** Lan Mouse jest w oficjalnym repozytorium Arch, w nixpkgs i w repozytorium Terra dla Fedory, a w Windows można go zainstalować przez winget[^lmreadme]. Pliki v0.12.0 zawierają pakiety `.deb` i AppImage[^lmlatest]. RoamKey nie ma jeszcze pakietu dla Linuksa i buduje się go ze źródeł.
- **Linux to Twój główny system.** Lan Mouse obejmuje wiele środowisk graficznych Linuksa, w szczególności kompozytory oparte na wlroots, takie jak Sway i Hyprland, a jego README opisuje usługę systemd[^lmreadme]. RoamKey wymienia te same środowiska, ale jego nowsze elementy mają tam ograniczenia: kopiowanie plików nie jest jeszcze obsługiwane na Linuksie, a ani długie teksty, ani układanie kilku komputerów nie zostały na nim przetestowane.
- **Chcesz oryginalnego projektu.** Lan Mouse to miejsce, w którym ten kod się zaczął, a jego najnowsze wydanie, v0.12.0, zostało opublikowane w dniu naszego sprawdzenia[^lmlatest]. RoamKey istnieje dzięki tej pracy.
- **Nie potrzebujesz wspólnego schowka.** Jeśli chcesz tylko przesuwać wskaźnik i pisać, Lan Mouse to robi, szyfrując cały ruch[^lmreadme].

## Kiedy lepszy jest RoamKey

- **Chcesz kopiować i wklejać między komputerami.** RoamKey synchronizuje tekst ze schowka, do 100 MiB na jedno skopiowanie, i kopiuje pliki i foldery między macOS a Windows. W Lan Mouse obsługa schowka to nadal otwarta pozycja planu rozwoju[^lmreadme].
- **Nie chcesz wpisywać nazw komputerów.** W RoamKey komputer główny sam znajduje pozostałe komputery w sieci lokalnej, a nowy komputer nic nie dostaje, dopóki nie przeciągniesz go do układu.
- **Chcesz dowolnie rozmieścić komputery.** RoamKey ma planszę, na której przeciągasz kafelki na dowolną stronę, a wskaźnik może przejść przez kilka komputerów po kolei. Plik konfiguracji Lan Mouse ma cztery położenia: lewo, prawo, góra i dół[^lmreadme].
- **Używasz Maca.** Aplikacja RoamKey dla macOS jest podpisana certyfikatem Developer ID i poświadczona (notarized) przez Apple. README Lan Mouse mówi, że jego aplikacja na macOS nie jest poświadczona[^lmreadme].
- **Chcesz interfejs w swoim języku.** RoamKey jest dostępny w 18 językach i przełącza je bez ponownego uruchamiania.

![RoamKey: Tekst skopiowany na Macu zostaje wklejony do okna na komputerze z Windows](/media/clipboard.en.webp)

## Jak przejść na RoamKey

RoamKey nie może się łączyć z lan-mouse, więc wszystkie komputery zmieniają się jednocześnie[^roamkey].

1. Zainstaluj RoamKey na wszystkich komputerach: [strona pobierania](/download/) ma instalatory, a [Budowanie ze źródeł](/docs/building-from-source/) opisuje Linuksa.
2. Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą, a potem przeciągnij każdy z pozostałych do układu; zobacz [Pierwsze kroki](/docs/getting-started/).

![RoamKey: Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

RoamKey używa własnego portu, domyślnie 4252: UDP dla danych wejściowych i ten sam numer przez TCP dla plików i długich tekstów. Sprawdź regułę zapory, jeśli utworzyłeś ją ręcznie. [RoamKey na Linuksie](/guides/roamkey-on-linux/) opisuje Linuksa dokładniej, a [przegląd](/compare/software-kvm-overview/) zawiera pozostałe programy.

[^roamkey]: README RoamKey dla wersji 0.19.2, sekcja „Credits and license”, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>.
[^lmreadme]: Repozytorium Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repozytorium Lan Mouse, plik licencji, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repozytorium Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Interfejs GitHub, najnowsze wydanie Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Interfejs GitHub, wydania Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmrepo]: Interfejs GitHub, repozytorium Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.
