---
title: "RoamKey: jedna klawiatura i mysz dla wszystkich Twoich komputerów"
description: Co robi RoamKey, skąd się wywodzi, co zawiera dzisiaj i czego jeszcze w nim nie ma. Pierwsze publiczne wydanie, 0.19.0, ukazało się w grudniu 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego wpisu obok logo RoamKey
topic: t007
related: [changelog/0-19-2, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 został wydany 2026-12-22. To pierwsze publiczne wydanie. Ten wpis mówi, czym jest RoamKey, skąd się wywodzi, co zawiera i czego jeszcze brakuje. Listy są na bieżąco aktualizowane: opisują RoamKey takim, jaki jest dzisiaj, a nie tylko pierwsze wydanie.

## Czym jest RoamKey

RoamKey to programowy KVM. Współdzieli jedną klawiaturę i mysz między komputerami na Twoim biurku przez sieć lokalną. Przesuwasz wskaźnik za krawędź jednego ekranu i wskaźnik przechodzi na kolejny komputer. Klawiatura idzie za nim, a także tekst ze schowka i pliki.

Jest dla osób, które pracują przy jednym biurku z dwoma lub więcej komputerami, na przykład z Makiem i komputerem z Windows. Jeśli ten termin jest dla Ciebie nowy, przeczytaj [Czym jest programowy KVM?](/guides/what-is-a-software-kvm/).

![Wskaźnik opuszcza środkowego Maca, wchodzi na komputer z Windows po prawej, gdzie wpisywany jest tekst, a potem przechodzi aż na MacBooka po lewej, wszystko jedną klawiaturą i myszą](/media/hero.en.webp)

## Za darmo i w całości

RoamKey to wolne oprogramowanie na licencji GNU General Public License w wersji 3 lub nowszej (GPL-3.0-or-later). Jest jedna edycja. Nie ma płatnego poziomu, limitu liczby komputerów, konta ani klucza licencyjnego. Szyfrowanie, synchronizacja schowka i kopiowanie plików są jego częścią.

## Skąd się wywodzi

RoamKey to zmodyfikowana wersja programu [Mousehop](https://github.com/jondkinney/mousehop) autorstwa Jona Kinneya i współtwórców, który jest forkiem [lan-mouse](https://github.com/feschber/lan-mouse) autorstwa Ferdinanda Schobera i współtwórców. RoamKey istnieje dzięki ich pracy. Jest modyfikowany od grudnia 2026, a historia commitów zachowuje każdy oryginalny commit i autora. RoamKey nie jest powiązany z żadnym z tych projektów ani przez nie wspierany i nie może się z nimi łączyć.

Jeśli wcześniej używałeś Mousehop, RoamKey przy pierwszym uruchomieniu kopiuje jego ustawienia i certyfikat, dzięki czemu Twoje połączenia nadal działają.

## Co zawiera RoamKey

- **Konfiguracja bez adresów.** Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą. Znajduje on pozostałe w sieci lokalnej, a Ty przeciągasz do układu każdy, który rozpoznajesz. Zobacz [Pierwsze kroki](/docs/getting-started/).
- **Układ jak Twoje biurko.** Każdy komputer to kafelek na kanwie. Przeciągaj kafelki na dowolną stronę albo między dwa inne; wskaźnik może przejść przez kilka komputerów po kolei. Każdy kafelek pokazuje prawdziwą tapetę swojego komputera.
- **Komputer główny, który można zmienić.** Kliknij **Ustaw ten komputer jako główny** na innym komputerze, a przejmie on rolę z tym samym układem.
- **Tekst w schowku.** Skopiuj na jednym komputerze i wklej na innym, jako zwykły tekst do 100 MiB na jedno skopiowanie. Kopiowanie długich tekstów jest nowe i jak dotąd zostało przetestowane tylko na macOS.
- **Pliki na macOS i Windows.** Skopiuj pliki lub foldery, przejdź na drugi komputer i wklej. Są wysyłane w chwili wklejenia. Mac odbiera je w tle, a małe okno pokazuje postęp.
- **Szyfrowanie.** Dane z klawiatury i myszy płyną przez DTLS, a pliki przez TLS. Zobacz [Szyfrowanie domyślnie](/blog/encryption-by-default/).
- **18 języków.** Cały interfejs. Zobacz [RoamKey w 18 językach](/blog/eighteen-languages/).
- **Podpisane instalatory.** Dla macOS na Apple silicon, macOS 15 lub nowszy, oraz dla 64-bitowego Windows 10 lub nowszego. Aplikacja na macOS jest poświadczona (notarized) przez Apple. Na Linuksie RoamKey buduje się ze źródeł.

![Kliknięcie „Ustaw jako komputer główny”, a potem przeciągnięcie kart dwóch komputerów do układu, gdzie stają się połączonymi kafelkami](/media/setup.en.webp)

Co zmieniło się od pierwszego wydania, opisują strony [historii zmian](/changelog/).

## Czego jeszcze nie ma

- **Pakietów dla Linuksa.** Nie ma pakietu dla Linuksa ani instalatora dla Maców z procesorem Intel. Oba buduje się ze źródeł.
- **Plików na Linuksie.** Kopiowanie i przeciąganie plików nie jest jeszcze obsługiwane na Linuksie, a kopiowanie plików do i z Windows jest nowe i wymaga dalszych testów.
- **Komputera głównego z Linuksem w X11.** W X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. Układanie kilku komputerów nie zostało przetestowane na Linuksie.
- **Czegoś więcej niż zwykły tekst w schowku.** Obrazy i tekst sformatowany nie są synchronizowane.
- **Automatycznych aktualizacji.** RoamKey nie aktualizuje się sam. Nowe wersje instaluje się ręcznie.
- **Telefonów i tabletów.** Nie ma wersji na telefony ani tablety.
- **Użycia poza siecią lokalną.** RoamKey działa tylko w sieci lokalnej.

Jeden znany problem: w Windows polecenie wysłane przez `roamkey cli` może zginąć.

## Wypróbuj

[Pobierz RoamKey](/download/), zainstaluj go na dwóch komputerach i przesuń wskaźnik za krawędź. Używaj go tylko w sieci, której ufasz, i dodawaj tylko komputery, które rozpoznajesz. Jeśli coś nie działa, [otwórz zgłoszenie na GitHubie](https://github.com/xanto-ai/roamkey/issues). Zgłoszenia z pulpitów Windows i Linuksa pomagają teraz najbardziej.
