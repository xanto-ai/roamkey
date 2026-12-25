---
title: Ułóż komputery tak, jak stoją na biurku
description: Przeciągaj kafelki na planszy komputera głównego, aby ustalić, która krawędź ekranu prowadzi do którego komputera. Jak ruszają się kafelki, jak wskaźnik przechodzi i jakie są ograniczenia.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o układaniu komputerów obok logo RoamKey na ciemnym tle
product: 0.19.0
order: 4
guide: [arranging-computers]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Na komputerze głównym okno główne pokazuje planszę z jednym kafelkiem na każdy komputer. Przeciągaj kafelki, aż odpowiadają temu, gdzie komputery stoją na biurku. Dwa kafelki, które mają wspólną krawędź, sąsiadują ze sobą: przesuń wskaźnik przez tę krawędź, a przejdzie na drugi komputer. Układ jest zapisywany automatycznie.

![Przeciąganie kafelka komputera na inną stronę planszy; przerywany obrys pokazuje, gdzie wyląduje](/media/arrange.en.webp)

## Kafelki

Kafelek samego komputera głównego jest oznaczony jako **Komputer główny**. Każdy kafelek pokazuje nazwę komputera na tle jego własnej tapety pulpitu, domyślnie ostrej. Gdy najedziesz wskaźnikiem na kafelek, tapeta zmienia się w matowe szkło w ciągu około 0,2 sekundy; gdy odsuniesz wskaźnik, znów robi się ostra. Kafelek tego komputera na pierwszym ekranie i w oknie sterowanego komputera zachowuje się tak samo. Kafelek, który nie jest połączony, jest wyszarzony i ma napis „Offline”.

## Gdzie ląduje nowy komputer

Kafelki leżą na siatce jednakowych komórek, po jednej na komputer. Nie ma limitu liczby komputerów, które można ułożyć.

Komputer, któremu zezwolisz, zajmuje wolną komórkę najbliższą komputerowi głównemu, która przylega do komputera już obecnego na planszy. Komputery dopuszczane jedno po drugim lądują więc w kolejności, w jakiej naciskasz **Zezwól**. Pierwsze cztery lądują po prawej, potem po lewej, poniżej, a następnie powyżej komputera głównego. Kolejne wypełniają narożniki i następny pierścień na zewnątrz.

![Układ rośnie od trzech komputerów w rzędzie do pięciu, a potem do dziewięciu wokół komputera głównego, a wskaźnik odwiedza je, przechodząc przez wspólne krawędzie](/media/grid-nine.webp)

## Przesuń kafelek

- Przeciągnij kafelek (także kafelek samego komputera głównego) i puść. Przerywany obrys pokazuje, gdzie wyląduje. Upuść go na innym kafelku, a oba zamienią się miejscami. Upuść go na pustym miejscu, a wyląduje w najbliższym miejscu przylegającym do innego komputera.
- Możesz też zaznaczyć kafelek i nacisnąć klawisz strzałki albo otworzyć menu na kafelku i wybrać **Przesuń w lewo**, **Przesuń w prawo**, **Przesuń w górę** lub **Przesuń w dół**. Kafelek przesuwa się o jedną komórkę albo zamienia się z komputerem w tej komórce. Jeśli tej komórki nie można użyć, kafelek trafia na najbliższe użyteczne miejsce w tym kierunku. Gdy takiego nie ma, zobaczysz „Po tej stronie nie ma miejsca”.
- Komputery zawsze pozostają jednym połączonym blokiem. Gdy ruch zostawiłby komputer samotnie, zostaje on przyciągnięty z powrotem do pozostałych. Przerywany obrys pokazuje ostateczne miejsce.
- Nowy układ obowiązuje wskaźnik od razu i jest zapisywany automatycznie. Pozostaje taki sam po ponownym uruchomieniu oraz gdy komputer przejdzie w tryb offline i wróci.

## Przesuwanie wskaźnika między komputerami

Przesuń wskaźnik przez krawędź, którą dwa kafelki mają wspólną, a przejdzie na sąsiada, na odpowiedniej wysokości lub szerokości. Rogi nie łączą, a krawędź bez sąsiada zatrzymuje wskaźnik wewnątrz ekranu.

Wskaźnik może przejść przez kilka komputerów po kolei (komputer główny, potem B, potem C) i wrócić tą samą drogą. Zawsze pozostaje klawiaturą i myszą komputera głównego. Komputer z kilkoma monitorami liczy się jako jeden kafelek; wskaźnik przechodzi na zewnętrznej krawędzi całego jego pulpitu.

Tekst ze schowka jest udostępniany także komputerom, które nie sąsiadują z komputerem głównym, według zwykłych przełączników. Kopiowanie i przeciąganie plików działa między Makami i komputerami z Windows; zobacz [Kopiowanie i przeciąganie plików](/docs/copying-files/).

Jeśli komputer na drodze jest offline, wskaźnik przeskakuje go po linii prostej na następny komputer online. Komputera, do którego można dojść tylko okrężną drogą przez komputer offline, na razie nie da się osiągnąć. Jego kafelek pokazuje napis „Teraz nieosiągalny: komputer na drodze do niego jest offline”.

![Jeden komputer jest offline, a kafelek za nim informuje, że teraz jest nieosiągalny](/media/window-unreachable.en.webp)

## Menu na kafelku

- **Identyfikuj** sprawia, że komputer przez kilka sekund pokazuje swoją nazwę na własnym ekranie. Opcja jest dostępna tylko dla komputerów z wersją, która ma tę funkcję.
- **Szczegóły…** otwiera **Ustawienia** z rozwiniętym wierszem tego komputera.
- **Usuń** prosi o potwierdzenie, a potem zdejmuje komputer z planszy i cofa Twoje **Zezwól**. Komputer wraca na swój ekran początkowy, a pozostałe zamykają lukę. Nie wraca sam: po następnym użyciu **Wyszukaj** pojawia się znów w sekcji **Znaleziono nowe komputery** i trzeba ponownie nacisnąć **Zezwól**. Jest wtedy ułożony od nowa, a nie w dawnej komórce. Komputera głównego nie można usunąć, podobnie jak komputera dodanego po adresie IP (ten usuń w **Ustawieniach**).

![Otwarte menu kafelka z czterema przesunięciami oraz pozycjami „Identyfikuj”, „Szczegóły” i „Usuń”](/media/window-menu.en.webp)

**Dopasuj do okna**, przycisk na planszy, skaluje planszę od nowa. Przy wielu kafelkach możesz powiększać i przewijać.

Opcja **Położenie** połączenia (w **Ustawieniach** i w wierszu poleceń) nadal działa. Oznacza teraz „komórkę tuż obok komputera głównego po tej stronie”. Jeśli jest tam już jakiś komputer, oba zamieniają się miejscami.

## Tapeta na kafelkach

Kafelek może pokazywać dwie rzeczy i docierają one różnymi drogami.

- **Ostra tapeta.** Każdy komputer tworzy pomniejszoną wersję swojej tapety, o dłuższym boku mającym najwyżej 640 pikseli. Komputer główny pobiera ją przez szyfrowane połączenie i tylko od komputera, z którym w tej chwili jest połączony. Nigdy nie trafia do ogłoszenia w sieci lokalnej i nigdy nie jest oferowana komputerowi, który nadal czeka na Twoje **Zezwól**, ani żadnemu innemu komputerowi. Jest trzymana tylko w pamięci, nie na dysku i nie w dzienniku. Sam plik tapety nigdy nie opuszcza komputera. Komputer główny pobiera ją, gdy komputer się łączy i gdy zmienią się jego kolory, a następnie pyta ponownie co 30 sekund; bez otwartego okna niczego nie pobiera. Oba komputery potrzebują tej wersji: przy starszej kafelek zachowuje bloki kolorów.
- **Bloki kolorów.** Każdy komputer wylicza też 40 bloków kolorów (8 w poziomie, 5 w pionie; każdy to średni kolor jego fragmentu tapety) i umieszcza je w swoim ogłoszeniu w sieci lokalnej. Publiczne jest tylko te 40 kolorów. Z 40 bloków nie da się odczytać ani tekstu, ani twarzy, ale każde inne urządzenie w tej samej sieci może je zobaczyć.

Zanim dotrze ostra wersja, kafelek pokazuje rozmytą wersję złożoną z 40 bloków kolorów. Gdy tapeta nie jest dostępna w ogóle, kafelek dostaje własny kolor, który nigdy się nie zmienia dla danego komputera.

Gdy tapeta ma wersję jasną i ciemną, kafelek pokazuje tę, która jest na pulpicie tego komputera: wersję ustaloną w ustawieniach systemu albo, jeśli jej nie ma, tę odpowiadającą jasnemu lub ciemnemu trybowi. Zmiana tapety lub trybu jasnego i ciemnego dociera do komputera głównego w około 20 sekund, a w przypadku ostrej wersji do około 50 sekund, jeśli ogłoszenie zostanie utracone.

Tapety nie da się odczytać, gdy jest jednolitym kolorem, tapetą wideo lub plikiem w jednym z kilku formatów. Nie jest też odczytywana, gdy plik leży w miejscu, które spowodowałoby, że macOS poprosi o uprawnienie: na dyskach zewnętrznych lub sieciowych, w folderach Biurko, Dokumenty lub Pobrane oraz w iCloud. RoamKey nie czyta stamtąd, aby nie pojawiało się pytanie o uprawnienie. Kafelek pokazuje własny kolor, dopóki nie przeniesiesz pliku gdzie indziej.

W interfejsie nie ma na to przełącznika. Zmienna środowiskowa `ROAMKEY_NO_WALLPAPER`, przeznaczona do testów, sprawia, że komputer zachowuje się tak, jakby nie miał czytelnej tapety: nie wysyła żadnej z dwóch form.

## Ograniczenia

- Przeciąganie plików z jednego sterowanego komputera na inny sterowany komputer nie jest obsługiwane; użyj zamiast tego kopiowania i wklejania. Przeciąganie plików z komputera głównego przez jeden komputer na dalszy nie zostało zweryfikowane.
- Gdy przycisk myszy jest wciśnięty, na przykład podczas zaznaczania tekstu lub przeciągania okna, wskaźnik nie przechodzi z jednego sterowanego komputera na następny. Zostaje wewnątrz krawędzi ekranu pierwszego. Puść przycisk i przesuń ponownie. Wyjątkiem jest przeciąganie plików rozpoczęte na komputerze głównym.
- Komputer z wersją sprzed planszy układu działa jak dawniej. Można do niego wejść tylko wtedy, gdy stoi tuż obok komputera głównego, i nie można przez niego przejść do innego komputera. Nie ma opcji **Identyfikuj** i nie może przejąć roli komputera głównego ani jej oddać.
- Układanie kilku komputerów nie zostało jeszcze przetestowane na Linuksie. Plansza, przechodzenie przez kilka komputerów i kafelki z tapetą mogą tam nie działać tak, jak opisano.
- Tabelę `[arrangement]` w pliku konfiguracji edytuj ręcznie tylko wtedy, gdy RoamKey nie działa. Zmiana wprowadzona w trakcie jego pracy nie działa i zostaje nadpisana przy następnym zapisie układu przez RoamKey. Zobacz [Plik konfiguracji](/docs/configuration/).
