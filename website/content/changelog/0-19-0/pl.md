---
title: RoamKey 0.19.0
description: Pierwsze publiczne wydanie RoamKey. Kafelki pokazują prawdziwą tapetę każdego komputera, jest nowa ikona, a instalatory zawierają licencje. Ze znanymi ograniczeniami.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Napis RoamKey 0.19.0 obok logo RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 został wydany 2026-12-22. To pierwsze publiczne wydanie RoamKey: jedna klawiatura i mysz dla każdego komputera na Twoim biurku. Poniższa lista mówi, co zmieniło się od wersji 0.18.1.

![Okno komputera głównego z komputerem Mac pośrodku i czterema połączonymi komputerami wokół: dwoma z systemem Windows, jednym z systemem Linux i jeszcze jednym komputerem Mac](/media/window-cross.en.webp)

## Nowości

- **Prawdziwe tapety na kafelkach.** Kafelek pokazuje teraz prawdziwą tapetę swojego komputera, domyślnie ostrą. Gdy wskaźnik jest na kafelku, tapeta zmienia się w matowe szkło. To samo robią pierwszy ekran i okno sterowanego komputera. Dopóki tapeta nie dotrze albo gdy nie da się jej uzyskać, kafelek zachowuje bloki koloru lub gradient.
- **Jak tapeta jest przesyłana.** Komputer główny pobiera zmniejszoną kopię tapety, najwyżej 640 pikseli na dłuższym boku, z każdego połączonego komputera przez zaszyfrowane połączenie. Kopia pozostaje w pamięci i nie jest częścią ogłoszenia w sieci lokalnej. Oba komputery potrzebują tej wersji.
- **Jasny i ciemny.** Tapeta, która ma wersję jasną i ciemną, jest pokazywana w tej, której używa pulpit, i podąża za przełączeniem między trybem jasnym a ciemnym.
- **Nowa ikona** aplikacji, zasobnika i paska menu: nasadka klawisza podzielona między dwa komputery, ze wskaźnikiem przechodzącym przez szew.
- **Licencje w instalatorach.** Instalatory zawierają licencję RoamKey i licencje bibliotek, które zawierają.

## Naprawiono

- Zdarzenie wysłane do okna, które jest większe niż bufor gniazda, nie jest już ucinane.
- Okno, które przestaje czytać, jest rozłączane zamiast wstrzymywać pozostałe.

## Znane ograniczenia

- Tekst dłuższy niż około 4 KB nie jest kopiowany na drugi komputer.
- Kopiowanie plików do i z Windows jest nowe i wymaga dalszych testów.
- W Windows polecenie wysłane przez `roamkey cli` może zginąć.

## Aktualizacja

RoamKey nie aktualizuje się jeszcze sam. Zakończ RoamKey, zainstaluj tę wersję na starej i zrób to samo na pozostałych komputerach. Ustawienia i połączenia zostają zachowane.

## Pobieranie

Instalatory są na [stronie pobierania](/download/).

| System | Wymaga |
| --- | --- |
| macOS | Apple silicon, macOS 15 lub nowszy |
| Windows | 64-bitowy Windows 10 lub nowszy, bez praw administratora |
| Linux i Maki z procesorem Intel | Budowanie ze źródeł; zobacz [Budowanie ze źródeł](/docs/building-from-source/) |

Oba instalatory są podpisane, a ten dla macOS jest poświadczony (notarized) przez Apple. Ich sumy kontrolne SHA-256 są w pliku `SHA256SUMS.txt` wydania. Są zbudowane ze źródła tej wersji, które jest na licencji GPL-3.0-or-later. RoamKey to zmodyfikowana wersja programu [Mousehop](https://github.com/jondkinney/mousehop).
