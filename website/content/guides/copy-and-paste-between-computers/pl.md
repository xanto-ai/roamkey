---
title: Jak kopiować i wklejać między dwoma komputerami w RoamKey
description: Co robi synchronizacja schowka w RoamKey, jakie ma ograniczenia (zwykły tekst do 100 MiB, pliki na macOS i Windows) i jak ją wyłączyć dla jednego komputera.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Skopiuj tekst na jednym komputerze, przesuń wskaźnik na drugi i wklej: RoamKey przesyła tekst razem z Tobą. Obsługuje zwykły tekst do 100 MiB na jedno skopiowanie, a na macOS i Windows także pliki i foldery. Udostępnianie jest włączone dla nowych połączeń, a każdy kierunek ma osobny przełącznik dla każdego komputera, więc można je wyłączyć.

## Kopiowanie tekstu

1. Zaznacz tekst na jednym komputerze i skopiuj go jak zwykle.
2. Przesuń wskaźnik na drugi komputer.
3. Wklej jak zwykle.

![Tekst skopiowany na Macu zostaje wklejony w oknie na komputerze z Windows](/media/clipboard.en.webp)

Działa w obu kierunkach i między różnymi systemami. Działa też z komputerem, który nie stoi obok komputera głównego. Między dwoma sterowanymi komputerami tekst przechodzi przez komputer główny.

Udostępnianie zaczyna się, gdy komputer się połączy. Nie trzeba wcześniej przesuwać na niego wskaźnika. Jeden szczegół: tekst skopiowany, zanim dodano komputer, nie jest wysyłany później. Skopiuj go ponownie.

## Kopiowanie plików na macOS i Windows

1. Skopiuj pliki lub foldery w Finderze albo w Eksploratorze plików.
2. Przesuń wskaźnik na drugi komputer.
3. Naciśnij Command+V na macOS albo Ctrl+V w Windows.

Kopiowanie tylko ogłasza listę plików. Same pliki są wysyłane, w postaci zaszyfrowanej, przy wklejaniu. Oznacza to, że komputer, z którego skopiowano, musi w tym momencie nadal być połączony i nadal mieć te pliki.

![Dwa pliki skopiowane na jednym Macu pojawiają się po wklejeniu w folderze na innym Macu](/media/files.en.webp)

- Na Macu wklej raz w oknie Findera lub na biurku i zajmij się czymś innym. Pliki pojawią się w tym folderze, gdy będą kompletne. Za pierwszym razem macOS pyta, czy RoamKey może sterować Finderem.
- W każdej innej aplikacji na Macu RoamKey nie wkleja sam, jeśli pobieranie trwa dłużej niż 15 sekund. Informuje, gdy pliki są gotowe, a Ty ponownie naciskasz Command+V.
- Na Macu małe okno w prawym górnym rogu pokazuje, co przychodzi, i ma przycisk anulowania. W Windows pobieranie powyżej 50 MB pokazuje komunikat na początku.
- W ten sposób obsługiwany jest tylko zwykły skrót wklejania. Wklejanie z menu działa jak zwykle.

![Małe okno w rogu ekranu Maca: jedno przesyłanie w toku z paskiem postępu i jedno zakończone](/media/window-transfer.en.webp)

Kopiowanie plików do Windows i z niego jest nowe i wymaga dalszych testów. Linux nie obsługuje jeszcze kopiowania plików. Szczegóły są w [Kopiowanie plików](/docs/copying-files/).

## Ograniczenia

- **Tylko zwykły tekst.** Formatowanie nie jest zachowywane. Obrazy nie są synchronizowane, tekst sformatowany też nie.
- **Do 100 MiB na jedno skopiowanie.** Limit liczy bajty w UTF-8, a nie znaki: angielska litera zajmuje jeden bajt, a większość znaków chińskich trzy. Dłuższy tekst nie jest wysyłany, a powiadomienie o tym informuje. Zostaje w schowku komputera, na którym go skopiowano.
- **Długie teksty wymagają trochę więcej.** Kopiowanie tekstu dłuższego niż kilka kilobajtów jest nowe i zostało przetestowane tylko na macOS, jeszcze nie w Windows ani na Linuksie. Oba komputery potrzebują wersji z obsługą długich tekstów, a port TCP RoamKey musi być otwarty. Na Linuksie jest kilka własnych ograniczeń. Zobacz [Długie teksty](/docs/clipboard-sync/#long-text).
- **Drugi komputer musi być połączony.** Kopia zrobiona na sterowanym komputerze, gdy komputer główny nie jest połączony, nie jest zachowywana na później.
- **Bardzo szybkie kopiowania.** RoamKey sprawdza schowek w krótkich odstępach. Dwa skopiowania wykonane niemal w tej samej chwili mogą dotrzeć jako jedno.

## Wyłączanie dla jednego komputera

Każde połączenie ma cztery przełączniki. Tekst i pliki są oddzielone, tak samo jak dwa kierunki.

| Przełącznik w Ustawieniach | Na co pozwala |
| --- | --- |
| **Udostępniaj schowek tamtemu komputerowi** | Tekst skopiowany na tym komputerze trafia na tamten komputer |
| **Przyjmuj schowek z tamtego komputera** | Tekst skopiowany na tamtym komputerze trafia do schowka tego komputera |
| **Wysyłaj pliki** | Pliki skopiowane lub przeciągnięte na tym komputerze mogą trafić na tamten komputer |
| **Odbieraj pliki** | Pliki skopiowane lub przeciągnięte na tamtym komputerze mogą dotrzeć na ten komputer |

Aby zmienić je na komputerze głównym:

1. W oknie komputera głównego otwórz menu na kafelku komputera i wybierz **Szczegóły…**. Otworzą się Ustawienia z rozwiniętym wierszem tego komputera.
2. Wyłącz przełączniki, których nie chcesz.

![Cztery przełączniki udostępniania połączenia w oknie Ustawień: dwa dla schowka i dwa dla plików, wszystkie włączone](/media/window-sharing.en.webp)

Zmiana działa od razu i jest zachowywana po restarcie. Dla każdego kierunku sprawdzane są oba komputery, więc kierunek jest zamknięty, gdy tylko jeden z nich ma go wyłączony. Na sterowanym komputerze przełączniki dla komputera głównego są w **Ustawieniach**, w sekcji Połączenia przychodzące.

Wyłączenie przełączników tekstu zostawia kopiowanie plików włączone, i odwrotnie. Dla komputera, który nie może przyjmować plików, na przykład komputera z Linuksem, **Wysyłaj pliki** i **Odbieraj pliki** są wyszarzone.

## Trzymaj hasła z dala od schowka

Niektóre skopiowane dane nie powinny nigdy opuszczać komputera.

- W **Ustawieniach**, w sekcji Prywatność schowka, wybierz **Zarządzaj** i wskaż aplikacje, których kopiowane dane nigdy nie są udostępniane, na przykład menedżer haseł. RoamKey sprawdza, która aplikacja jest na pierwszym planie w chwili kopiowania.
- Na macOS dane skopiowane z aplikacji, która oznacza je jako ukryte, są pomijane automatycznie. Większość menedżerów haseł tak oznacza swoje kopie.

![Okno „Prywatność schowka” z dwiema wykluczonymi aplikacjami i listą wyboru do dodania kolejnej](/media/window-clipboard-privacy.en.webp)

Lista jest zapisywana osobno dla każdego komputera, więc ustaw ją na każdym komputerze, na którym kopiujesz hasła.

## Gdzie czytać dalej

- [Synchronizacja schowka](/docs/clipboard-sync/) opisuje każdy przełącznik i odpowiadające mu klucze w pliku konfiguracji.
- [Kopiowanie plików](/docs/copying-files/) omawia przeciąganie plików przez krawędź ekranu i ograniczenia w Windows.
- [Szyfrowanie](/docs/encryption/) wyjaśnia, jak chronione jest połączenie między komputerami.
