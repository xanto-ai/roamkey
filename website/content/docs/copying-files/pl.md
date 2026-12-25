---
title: Kopiowanie i przeciąganie plików między Makami a komputerami z Windows
description: Skopiuj pliki na jednym komputerze i wklej je na drugim albo przeciągnij przez krawędź ekranu. Jak działa przesyłanie, gdzie trafiają pliki i jakie są ograniczenia.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tej strony o kopiowaniu plików obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Skopiuj pliki lub foldery w Finderze na macOS albo w Eksploratorze plików w Windows, przejdź na inny komputer i wklej. Pliki są wysyłane dopiero przy wklejaniu. Możesz je też przeciągnąć przez krawędź ekranu. Działa to między Makami i komputerami z Windows. W Windows jest to nowa funkcja i wymaga dalszych testów, a Linux jeszcze jej nie obsługuje.

![Dwa pliki skopiowane na jednym Macu pojawiają się po wklejeniu w folderze na innym Macu](/media/files.en.webp)

## Kopiowanie i wklejanie

Pliki i foldery, jeden lub wiele, o dowolnym rozmiarze, można wkleić na innym komputerze. Kopiowanie tylko ogłasza listę plików. Bajty są przesyłane, gdy na komputerze docelowym naciśniesz **⌘V** (macOS) lub **Ctrl+V** (Windows).

Na macOS naciśnij raz ⌘V w oknie Findera lub na biurku i zajmij się czymś innym. RoamKey pyta Findera, który folder jest w tej chwili otwarty, pobiera w tle i umieszcza tam pliki, bez względu na to, jak długo to trwa. Za pierwszym razem macOS pyta, czy RoamKey może sterować Finderem. Jeśli na to nie zezwolisz, wklejanie w Finderze działa tak jak w innych aplikacjach, co opisano niżej, z tą różnicą, że za tym pierwszym razem naciskasz ⌘V jeszcze raz. Możesz to później zmienić w Ustawienia systemowe → Prywatność i ochrona → Automatyzacja. Okno Findera, które nie pokazuje prawdziwego folderu, na przykład Ostatnie, wyniki wyszukiwania lub tag, nie może przyjąć plików bezpośrednio: tam wklejanie też działa tak jak w innych aplikacjach.

W każdej innej aplikacji na macOS:

1. RoamKey wstrzymuje ⌘V i pobiera pliki do `~/Library/Caches/RoamKey/received/`.
2. Umieszcza je w schowku jako zwykłe adresy URL plików, a potem przekazuje ⌘V do aplikacji.
3. Jeśli pobieranie trwa dłużej niż 15 sekund, RoamKey nie wkleja automatycznie, bo możesz już wtedy robić coś innego. Informuje, gdy pliki są gotowe; naciśnij ⌘V jeszcze raz, aby wkleić.

W Windows działa to tak samo z Ctrl+V. Pliki są pobierane do `%LOCALAPPDATA%\RoamKey\Cache\received\`, umieszczane w schowku jako lista plików, a potem Ctrl+V jest przekazywane do programu.

W Windows pobieranie powyżej 50 MB pokazuje komunikat na początku, podobnie jak błąd. Na macOS jedno i drugie pokazuje małe okno, opisane w następnej sekcji. Błędy są też zapisywane w dzienniku.

## Okno przesyłania na Macu

Przesyłanie, które trwa dłużej niż sekundę, pojawia się w małym oknie w prawym górnym rogu ekranu Maca, który odbiera pliki: co przychodzi, z którego komputera, ile już dotarło, oraz przycisk anulowania. Kilka przesyłań może działać jednocześnie, każde we własnym wierszu; pokazywanych jest do pięciu wierszy, najpierw te w toku. Okno mówi, gdzie trafiły pliki, i znika po kilku sekundach; błąd zostaje, dopóki go nie zamkniesz. Należy ono do samego RoamKey, więc nie zależy od ustawień powiadomień Maca.

![Małe okno w rogu ekranu Maca: jedno przesyłanie w toku z paskiem postępu i jedno zakończone](/media/window-transfer.en.webp)

W folderze nigdy nie ma połowy pliku. Pliki są najpierw zbierane we własnej pamięci podręcznej RoamKey i dopiero potem przenoszone do folderu, więc anulowane lub przerwane przesyłanie niczego tam nie zostawia. Jeśli folder zostanie w międzyczasie usunięty lub przemianowany albo jego dysk będzie pełny lub odłączony, pliki są przechowywane przez dzień w `~/Library/Caches/RoamKey/drops/`, a okno o tym informuje. W przypadku folderu na innym dysku dysk startowy też potrzebuje wystarczająco dużo wolnego miejsca, a na końcu pliki są jeszcze raz kopiowane.

## Przełączniki dla plików

Kopiowaniem plików i przeciąganiem ich przez krawędź ekranu rządzą dwa przełączniki dla każdej pary komputerów: **Wysyłaj pliki** (`file_send`) i **Odbieraj pliki** (`file_receive`). Są niezależne od przełączników dla tekstu ze schowka; zobacz [Jeden przełącznik na każdy kierunek](/docs/clipboard-sync/#one-switch-for-each-direction).

![Cztery przełączniki udostępniania połączenia w oknie Ustawień: dwa dla schowka i dwa dla plików, wszystkie włączone](/media/window-sharing.en.webp)

Pliki idą tą samą drogą co tekst. Dotyczy to też komputera głównego, który przekazuje dane między dwoma sterowanymi komputerami.

## Jak działa przesyłanie

- **Skrót.** Wstrzymywane jest tylko zwykłe ⌘V (macOS) lub Ctrl+V (Windows). ⌘⇧V, Ctrl+Shift+V i Edycja → Wklej w menu działają jak zwykle.
- **Transport.** Pliki idą przez TLS po TCP, na tym samym numerze portu co ruch wejściowy UDP (domyślnie `4252`). Komputer, który nawiązuje połączenie wejściowe, otwiera też połączenie TCP, więc nie jest potrzebne dodatkowe parowanie. Połączenie jest uwierzytelniane tymi samymi certyfikatami; certyfikat serwera musi zgadzać się z tym, który widziano w działającej sesji wejściowej.
- **Przekazywanie.** Komputer pośrodku przesyła pliki strumieniowo i nie zapisuje ich na swoim dysku.
- **Rozmiar.** Pliki są przesyłane strumieniowo we fragmentach, więc ich rozmiar nie wpływa na zużycie pamięci. Przesyłanie działa we własnych wątkach, dzięki czemu podczas dużego kopiowania sterowanie pozostaje płynne.
- **Odebrane pliki.** Dwa ostatnie pobrania zostają w pamięci podręcznej do restartu, więc ponowne wklejenie tych samych plików działa bez kolejnego pobierania. Wklejanie w Finderze na macOS nie zostawia niczego w pamięci podręcznej i następnym razem pobiera pliki ponownie.
- **Dostępność.** Komputer źródłowy musi być nadal połączony i nadal mieć skopiowane pliki w chwili wklejania.

## Które komputery mogą brać udział

macOS i Windows obsługują przesyłanie plików, w każdej kombinacji. Drugi komputer ogłasza to przy łączeniu. Linux nie bierze udziału w ofertach plików ani w przeciąganiu, podobnie jak komputer z Windows z wersją sprzed tej funkcji. Klawiatura, mysz i schowek tekstowy działają z nimi jak zwykle.

Dla takiego komputera okno ustawień wyszarza **Wysyłaj pliki** i **Odbieraj pliki** i pokazuje „Tamten komputer nie obsługuje jeszcze przesyłania plików” albo „Ten komputer nie obsługuje jeszcze przesyłania plików”, gdy to ten komputer jest tym, który nie może. Wartości przełączników się nie zmieniają.

Jeśli przeciągniesz pliki w stronę komputera, który nie może ich przyjąć, dostaniesz powiadomienie (powiadomienie macOS albo dymek w zasobniku w Windows). Jeśli drugi komputer ogłasza skopiowanie plików komputerowi, który nie może ich przyjąć, w oknie ustawień pojawia się informacja.

## Przeciąganie plików przez krawędź ekranu

Kopiowanie i przeciąganie plików w Windows to nowa funkcja. Samo przesyłanie przetestowano między Makiem a komputerem z Windows, ale kopiowania, przeciągania i wklejania nie przetestowano jeszcze od początku do końca na prawdziwym pulpicie Windows. Spodziewaj się niedoróbek i [zgłoś, co znajdziesz](https://github.com/xanto-ai/roamkey/issues).

W Windows zaznacz pliki lub foldery w Eksploratorze plików albo na pulpicie, przytrzymaj lewy przycisk i przejdź przez skonfigurowaną krawędź ekranu. Mała ikona z nazwą i liczbą plików podąża za wskaźnikiem na drugim komputerze. Puść nad oknem Eksploratora plików lub nad pulpitem, a pliki zostaną tam skopiowane. Naciśnij Esc przed puszczeniem, aby anulować. Pliki źródłowe zostają tam, gdzie były, a schowek nie jest ruszany.

Na Macu przeciąganie działa tak samo. Puść nad oknem Findera, ikoną folderu lub biurkiem i zajmij się czymś innym. Klikanie, pisanie, przewijanie, przełączanie aplikacji ani zamknięcie okna nie mają znaczenia: pliki pojawiają się tam, gdy są kompletne. Do nazwy, która już istnieje, dodawany jest numer. W oknie Findera, które nie pokazuje prawdziwego folderu, na przykład Ostatnie, wyniki wyszukiwania lub tag, nie można upuszczać: pliki zostają wtedy przez dzień w folderze odebranych plików (`~/Library/Caches/RoamKey/drops/`).

![Pliki są upuszczane w folderze, praca toczy się dalej gdzie indziej, a pliki pojawiają się w folderze, gdy są kompletne](/media/files-background.webp)

Przeciąganie działa w obu kierunkach, między Windows a macOS i między dwoma komputerami z Windows.

![Między dwoma komputerami Mac: plik jest przeciągany z folderu przez krawędź ekranu i upuszczany w folderze na drugim komputerze; oryginał zostaje tam, gdzie był](/media/drag-file.webp)

## Upuszczanie w oknie programu

Upuszczanie w oknie programu, na przykład w polu przesyłania w przeglądarce albo w oknie czatu, jest **eksperymentalne**, na macOS i w Windows. Program potrzebuje kompletnych plików, więc RoamKey przekazuje je dopiero wtedy, gdy wszystkie dotrą. Nowe kliknięcie, naciśnięcie klawisza lub przewinięcie przed tą chwilą anuluje przekazanie. W Windows anuluje je także inne okno na wierzchu albo wskaźnik, który oddalił się o więcej niż kilka pikseli, więc zostaw okno i wskaźnik tam, gdzie puścisz. Na macOS wskaźnik można odsunąć po puszczeniu, ale miejsce upuszczenia musi pozostać widoczne: jeśli w chwili dotarcia plików zasłania je inne okno, przekazanie też zostaje anulowane.

Po anulowanym przekazaniu pliki są przechowywane przez dzień. Na macOS są w `~/Library/Caches/RoamKey/drops/`, a okno przesyłania proponuje pokazanie ich w Finderze. W Windows są w `%LOCALAPPDATA%\RoamKey\Cache\drops\` i są pokazywane w Eksploratorze plików. W Windows to samo dzieje się, gdy puścisz nad paskiem zadań albo innym miejscem, które nie przyjmuje plików. Do programów uruchomionych jako administrator również nie można upuszczać plików.

## Nazwy plików i dowiązania w Windows

- **Nazwy plików.** Nazwy niedozwolone w Windows są zmieniane przy odbiorze: zabronione znaki zamieniają się w `_`, nazwy zarezerwowane, takie jak `CON`, dostają `_`, końcowe spacje i kropki są usuwane, a zbyt długie nazwy są skracane. Nazwa, która już istnieje, dostaje numer (`report (1).txt`). Powiadomienie wymienia, co zmieniono. Jeśli ostateczna ścieżka byłaby dłuższa niż 259 znaków, przesyłanie kończy się błędem i jest o tym informacja.
- **Dowiązania symboliczne** i punkty połączeń nie są przesyłane. Przeciągnięty folder, który zawiera dowiązanie, nie jest przesyłany wcale, a powiadomienie podaje powód. Przy wklejaniu dowiązania są pomijane, a reszta dociera z powiadomieniem.

## Ograniczenia w Windows

- **Powiadomienia wymagają okna lub ikony w zasobniku.** Powiadomienia w Windows to dymki w zasobniku pokazywane przez aplikację RoamKey. Gdy działa tylko usługa w tle (`roamkey daemon`), nie są pokazywane; dziennik zapisuje tylko, że powiadomienia nie pokazano, bez jego tekstu.
- **Kontrolowany dostęp do folderów.** Jeśli *Kontrolowany dostęp do folderów* w Zabezpieczeniach Windows jest włączony (domyślnie jest wyłączony), Windows może zablokować RoamKey zapis na Pulpicie lub w Dokumentach i pokazać własne pytanie. Nie zostało to przetestowane.
- **Karty Eksploratora plików i miejsca specjalne.** Upuszczanie w oknie Eksploratora plików z kartami (Windows 11) działa tylko wtedy, gdy RoamKey potrafi rozpoznać, która karta jest pod wskaźnikiem. Jeśli nie potrafi albo okno pokazuje Stronę główną, Ten komputer, bibliotekę, Kosz, wyniki wyszukiwania lub wnętrze archiwum zip, pliki trafiają do folderu odbioru (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) i są pokazywane w Eksploratorze plików. Puść nad ikoną podfolderu, a pliki trafią do folderu pokazywanego w oknie, nie do podfolderu. Ikony upuszczone na pulpicie są rozmieszczane przez Windows, nie w miejscu wskaźnika.
- **Duże upuszczenia** pokazują powiadomienie o odbieraniu po dotarciu 50 MB, bez łącznego rozmiaru.

## Ograniczenia we wszystkich systemach

- **Nie obok komputera głównego.** Przeciąganie plików ze sterowanego komputera, który nie sąsiaduje z komputerem głównym, w jego stronę nie jest obsługiwane, bo wskaźnik musiałby przejść przez inny sterowany komputer. Użyj kopiowania i wklejania. Dwa kolejne ograniczenia przeciągania opisano w [Ułóż swoje komputery](/docs/arranging-computers/#limits).
- **Wolne pierwsze dane.** Przesyłanie, w którym przez 30 sekund nic nie dociera, jest traktowane jak utrata połączenia; dotyczy to także połączeń między Makami. Pierwsze dane przesyłania mogą przyjść dopiero po 2 minutach, aby system miał czas zapytać o dostęp. Pliki, które istnieją tylko w chmurze (OneDrive, iCloud) i system pobiera je dłużej, mogą zostać zgłoszone jako utrata połączenia.
- **Tekst.** Ograniczenia tekstu w schowku opisano w [Jak działa synchronizacja schowka](/docs/clipboard-sync/#limits).
