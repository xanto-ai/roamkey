---
title: RoamKey 0.19.2
description: Przeciągnij nowy komputer na miejsce, kopiuj teksty do 100 MiB, odbieraj pliki na Macu w tle i pisz przy słabym połączeniu bez gubienia klawiszy.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Napis RoamKey 0.19.2 obok logo RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 został wydany 2026-12-25. Poprawia cztery rzeczy: dodawanie komputera, kopiowanie długich tekstów, odbieranie plików na Macu i pisanie przy słabym połączeniu. Poprzednią publiczną wersją była 0.19.0.

[Dziennik zmian w kodzie źródłowym](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) wymienia też wersję pomiędzy nimi, z dwiema poprawkami dla komputerów, które przechodzą do innej sieci. Nigdy nie została wydana osobno. Jej poprawki trafiają do tego wydania, a wszystko poniżej jest nowe od wersji 0.19.0.

## Przeciągnij nowy komputer na miejsce

Przeciągnij kartę nowego komputera z sekcji **Komputery czekające na dodanie** do układu i puść. Komputer łączy się i ląduje tam, gdzie puścisz, także między dwoma innymi. Zastępuje to przyciski **Zezwól** i **Ignoruj**.

![Karta jest przeciągana na wolne miejsce na planszy; przerywany obrys pokazuje, gdzie komputer wyląduje](/media/window-drag-card.en.webp)

Aby pominąć komputer, zamknij jego kartę (**Nie dodawaj**). Aby dodać go bez przeciągania, wybierz **Dodaj** w menu karty. Więcej jest na stronie [Dodawanie komputera](/docs/adding-a-computer/).

## Kopiuj teksty do 100 MiB

Na inny komputer można teraz skopiować tekst do 100 MiB. W wersji 0.19.0 tekst dłuższy niż około 4 KB ginął bez żadnego komunikatu. Długi tekst jest przesyłany tym samym szyfrowanym połączeniem co pliki.

- Powiadomienie informuje, gdy tekst jest za długi, gdy drugi komputer ma zbyt starą wersję i gdy tekst nie dotarł. Podczas powolnego przesyłania jedno powiadomienie mówi, że tekst jest odbierany, a następne, że można go już wkleić.
- Oba komputery potrzebują wersji 0.19.2. Komputer ze starszą wersją nadal dostaje krótkie teksty.
- Kopiowanie długich tekstów przetestowano jak dotąd tylko na macOS, jeszcze nie w Windows ani na Linuksie.

Warunki i ograniczenia są na stronie [Jak działa synchronizacja schowka](/docs/clipboard-sync/#long-text).

## Pliki docierają na Maca w tle

Upuść pliki w oknie Findera lub na biurku Maca albo naciśnij tam raz ⌘V i zajmij się czymś innym. Pliki pojawiają się w tym folderze, gdy są kompletne. Gdy pierwszy raz wklejasz w ten sposób, macOS pyta, czy RoamKey może sterować Finderem.

![Pliki są upuszczane w folderze, praca toczy się dalej gdzie indziej, a pliki pojawiają się w folderze, gdy są kompletne](/media/files-background.webp)

Małe okno w rogu ekranu pokazuje, co przychodzi, z którego komputera i ile już dotarło, z przyciskiem anulowania. Potem mówi, gdzie trafiły pliki albo dlaczego nie dotarły. Należy ono do samego RoamKey, więc nie zależy od ustawień powiadomień Maca. Więcej jest na stronie [Kopiowanie i przeciąganie plików](/docs/copying-files/#the-transfer-window-on-a-mac).

![Małe okno w rogu ekranu Maca: jedno przesyłanie w toku z paskiem postępu i jedno zakończone](/media/window-transfer.en.webp)

## Pisanie przy słabym połączeniu

Gdy sterujesz innym komputerem, każde naciśnięcie klawisza i każde kliknięcie jest powtarzane, dopóki ten komputer go nie potwierdzi. Krótka przerwa w sieci nie gubi więc już ani nie podwaja klawiszy: to, co wpisano, zostaje wykonane po kolei.

- Jeśli połączenia nie ma dłużej niż 5 sekund, mysz i klawiatura wracają na komputer główny. Powiadomienie mówi, ile naciśnięć klawiszy nie dotarło i na który komputer. Nie są one później wpisywane same.
- Skrót, który zabiera mysz z powrotem, działa zawsze, także gdy połączenia nie ma.
- Oba komputery potrzebują wersji 0.19.2. Przy starszej wersji po którejkolwiek stronie klawisze działają tak jak wcześniej.
- Przetestowano to między Makami, ale jeszcze nie na prawdziwym komputerze z Windows lub Linuksem.

Szczegóły są w sekcji [Pisanie przy słabym połączeniu](/docs/arranging-computers/#typing-over-a-poor-connection).

## Inne zmiany i poprawki

- **Zmiana sieci.** Komputery łączą się ponownie same po przejściu do innej sieci lub powrocie z niej. W wersji 0.19.0 trzeba było czasem w tym celu ponownie uruchomić RoamKey.
- **Połączenia sprzed automatycznego wyszukiwania.** Odnajdują swój komputer, gdy jego nazwa w sieci zmienia się wraz ze zmianą sieci, i nie mylą go już z innym komputerem o tej samej nazwie.
- **Wstawianie komputera między dwa inne.** Kafelek upuszczony między dwoma innymi wchodzi teraz między nie za jednym przeciągnięciem. Gdy upuścisz go na środku kafelka, oba nadal zamieniają się miejscami.
- **Wskaźnik na sterowanym Macu.** Nie utyka już tam, gdy puszczenie prawego, środkowego lub bocznego przycisku myszy zginęło po drodze.
- **Pliki upuszczone w oknie Findera.** W nowszych wersjach macOS ginęły, gdy podczas przesyłania dotknięto myszy lub klawiatury. To się już nie zdarza.
- **Pliki upuszczone w innej aplikacji na Macu.** Jeśli kliknięcie, naciśnięcie klawisza lub przewinięcie anuluje przekazanie, pliki są teraz przechowywane przez dzień, zamiast zostać usunięte.
- **Dyski exFAT.** Na Macu można teraz umieszczać pliki w folderze na dysku exFAT.
- **Komputery, które nie zgodziły się jeszcze na dołączenie.** Nie są już pokazywane w oknie komputera głównego. Ich karta pojawia się, gdy się zgodzą.

## Znane ograniczenia

- Kopiowanie plików do i z Windows jest nadal nowe. Nie przetestowano go jeszcze od początku do końca na prawdziwym pulpicie Windows.
- W Windows polecenie wysłane przez `roamkey cli` może zginąć.

## Aktualizacja

Zaktualizuj wszystkie komputery razem. Kopiowanie długich tekstów i powtarzanie zgubionych naciśnięć klawiszy działają tylko wtedy, gdy oba komputery mają wersję 0.19.2.

RoamKey nie sprawdza, czy są nowe wersje, i nie aktualizuje się sam. Pobierz instalator ze [strony pobierania](/download/), zakończ RoamKey, zainstaluj tę wersję na starej i zrób to samo na pozostałych komputerach. Ustawienia i połączenia zostają zachowane. Na Linuksie i Makach z procesorem Intel zbuduj RoamKey ze źródeł; zobacz [Budowanie ze źródeł](/docs/building-from-source/).
