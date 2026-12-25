---
title: Porównanie RoamKey i Logitech Flow
description: Logitech Flow działa z kompatybilnymi z Flow myszami Logitech w Windows i macOS. Jak wypada na tle RoamKey, który współdzieli klawiaturę i mysz jednego komputera.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow to funkcja aplikacji Logi Options+. Przenosi mysz Logitech obsługiwaną przez Flow, a razem z nią klawiaturę Logitech obsługiwaną przez Flow, między komputerami z Windows lub macOS[^flow]. RoamKey to darmowy program, który współdzieli klawiaturę i mysz podłączone do jednego komputera, komputera głównego, a do tego działa na Linuksie. Logitech Flow jest dla osób, które mają już zgodne urządzenia Logitech i dwa lub trzy komputery[^lplus]. RoamKey jest dla osób bez urządzeń obsługiwanych przez Flow, z komputerem z Linuksem lub z większą liczbą komputerów.

![RoamKey: Zwykła mysz, mysz pionowa i gładzik używane na zmianę, a przy każdym z nich wskaźnik przechodzi na drugi komputer](/media/any-mouse.webp)

## Obok siebie

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. | Cena: Niezweryfikowane. Strona produktu oferuje pobranie i nie podaje ceny. Potrzebna jest mysz Logitech zgodna z Flow[^flow]. Warunki licencji: Niezweryfikowane. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł, dla pulpitów z Waylandem; w X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. | Strona Flow wymienia Windows 10 i nowszy oraz macOS 14 i nowszy[^flow]. Logi Options+ nie ma wersji dla Linuksa: „There is currently no native Linux build.”[^lplus] |
| Konto lub specjalny sprzęt | Bez konta. RoamKey współdzieli klawiaturę i mysz podłączone do komputera głównego. Bez limitu liczby komputerów. | Mysz Logitech obsługiwana przez Flow, sparowana z każdym komputerem na osobnym kanale; aby klawiatura podążała za nią, klawiatura Logitech obsługiwana przez Flow; Logi Options+ na każdym komputerze, wszystkie w tej samej sieci[^flow]. Do trzech komputerów[^lplus]: dwa lub trzy, zależnie od tego, ile urządzeń Easy-Switch obsługuje mysz[^lold], a strona produktu mówi o dwóch[^flow]. Zalecane jest logowanie się kontem Logi ID, aby tworzyć kopię ustawień, a instalator offline nie zawiera Flow, które Logitech zalicza do funkcji zależnych od chmury[^lplus]. Czy Flow wymaga zalogowania: Niezweryfikowane. |
| Schowek i pliki | Zwykły tekst do 100 MiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowe, wymaga dalszych testów; na Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | Tekst, obrazy i pliki można przesyłać między komputerami przez kopiowanie i wklejanie[^flow]. Przeciąganie plików z jednego komputera na drugi nie jest obsługiwane, według artykułu o wcześniejszym oprogramowaniu Logitech Options, ostatnio edytowanego w październiku 2022[^lold]. Czy to nadal obowiązuje w Logi Options+: Niezweryfikowane. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. | Artykuł o wcześniejszym oprogramowaniu Logitech Options mówi, że komputery tworzą bezpieczną sieć równorzędną na porcie TCP 59866 i że cały przesyłany nią ruch jest szyfrowany[^lold]. Czy to stwierdzenie obejmuje też Logi Options+: Niezweryfikowane. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe są znajdowane same; przeciągnij każdy z nich do układu, w miejsce, w którym stoi na Twoim biurku. | Według artykułu o wcześniejszym oprogramowaniu Logitech Options: komputery sparowane z tą samą myszą są znajdowane automatycznie, usługa chmurowa Logitech pomaga wykrywać komputery za routerem lub zaporą, pierwsze połączenie wymaga dostępu do internetu, a komputery ustawia się na miejscu przeciąganiem w interfejsie[^lold]. Artykuł o Logi Options+ wymaga dokładnie tej samej podsieci Wi-Fi lub przewodowej i mówi, że Flow wstrzymuje się, gdy komputer śpi lub pokazuje ekran blokady[^lplus]. |
| Utrzymanie | Wersja 0.19.2, wydana 2026-12-25. Pierwszym publicznym wydaniem była wersja 0.19.0 z 2026-12-22. | Artykuł pomocy o Logi Options+ był ostatnio edytowany 2026-11-26[^lplusapi]. Aktualna wersja i data wydania Logi Options+: Niezweryfikowane. |

## Kiedy lepszy jest Logitech Flow

- **Masz już urządzenia Logitech zgodne z Flow.** Z myszą obsługiwaną przez Flow, taką jak myszy MX prezentowane na stronie produktu, Logitech Flow konfiguruje się w trzech krokach: zainstaluj Logi Options+ na każdym komputerze, sparuj z nimi mysz i połącz je z tą samą siecią[^flow].
- **Kopiujesz obrazy między komputerami.** Logitech Flow przesyła tekst, obrazy i pliki przez kopiowanie i wklejanie[^flow]. RoamKey synchronizuje zwykły tekst i pliki, ale nie obrazy.
- **Twoje komputery pracują tylko pod Windows i macOS i jest ich dwa lub trzy.** Logitech opisuje Flow jako sterowanie do trzech komputerów z Windows i macOS w tej samej sieci lokalnej[^lplus].
- **Twój Mac działa na macOS 14.** Strona Logitech Flow wymienia macOS 14 i nowszy[^flow]. Instalator RoamKey wymaga macOS 15 lub nowszego na Apple silicon.

## Kiedy lepszy jest RoamKey

- **Nie masz urządzeń obsługiwanych przez Flow.** RoamKey współdzieli klawiaturę i mysz podłączone do komputera głównego, które pozostają podłączone do tego jednego komputera.
- **Na biurku jest komputer z Linuksem.** RoamKey buduje się na Linuksie ze źródeł i obsługuje pulpity z Waylandem. Logi Options+ nie ma wersji dla Linuksa[^lplus].
- **Masz więcej niż trzy komputery.** RoamKey nie ogranicza liczby komputerów. Układasz je na planszy, z dowolnej strony, a wskaźnik może przejść przez kilka po kolei.
- **Chcesz, żeby wszystko zostało w sieci lokalnej.** RoamKey nie ma konta i działa tylko w sieci lokalnej, bez serwera pośrodku.
- **Chcesz czytać kod źródłowy.** RoamKey to wolne oprogramowanie na licencji GPL-3.0-or-later, a jego kod jest publiczny.

RoamKey ma własne ograniczenia: obrazy i tekst sformatowany nie są synchronizowane, a kopiowanie plików do i z Windows jest nowością.

## Jak przejść na RoamKey

W RoamKey klawiatura i mysz pozostają podłączone do jednego komputera, komputera głównego, a RoamKey przenosi ich dane do pozostałych przez sieć lokalną.

1. Zainstaluj RoamKey na każdym komputerze ze [strony pobierania](/download/).
2. Zostaw klawiaturę i mysz podłączone do komputera, przy którym siedzisz najczęściej. Kliknij tam **Ustaw jako komputer główny**.
3. Przeciągnij każdy z pozostałych komputerów do układu, w miejsce, w którym stoi na Twoim biurku.

![Okno RoamKey, zanim cokolwiek zostanie połączone: nazwa i adres komputera oraz przycisk „Ustaw jako komputer główny”](/media/window-home.en.webp)

[Pierwsze kroki](/docs/getting-started/) opisują każdy krok, a [Zmiana komputera głównego](/docs/changing-the-host/) pokazuje, jak inny komputer przejmuje tę rolę. Pozostałe programy są w [przeglądzie](/compare/software-kvm-overview/).

[^flow]: Logitech, strona produktu Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, artykuł o Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, artykuł „Logitech Flow” o wcześniejszym oprogramowaniu Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; data jego ostatniej edycji jest w interfejsie centrum pomocy, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, ten sam artykuł o Logi Options+ przez interfejs centrum pomocy, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
