---
title: Jak używać jednej klawiatury i myszy z trzema lub więcej komputerami
description: Jak ułożyć w RoamKey trzy lub więcej komputerów w rzędzie albo na siatce, co się dzieje przy krawędzi bez sąsiada i jak później zmienić komputer główny.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t006
product: 0.19.2
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Wybierz jeden komputer jako główny i przeciągnij każdy z pozostałych do układu. Każdy komputer staje się kafelkiem na siatce, a Ty ustawiasz kafelki tak, aby odpowiadały Twojemu biurku. Wskaźnik przechodzi wszędzie tam, gdzie dwa kafelki mają wspólną krawędź, i może przejść przez kilka komputerów po kolei. Nie ma limitu liczby.

## Dodaj komputery

1. Otwórz RoamKey na każdym komputerze.
2. Na komputerze z klawiaturą i myszą kliknij **Ustaw jako komputer główny**.
3. Pozostałe pojawiają się jako karty w sekcji **Komputery czekające na dodanie**. Przeciągnij każdy, który rozpoznajesz, do układu i puść tam, gdzie stoi na Twoim biurku. Linia przerywana pokazuje, gdzie wyląduje; może to być też miejsce między dwoma komputerami.

Jeśli wybierzesz **Dodaj** w menu karty, komputer dostaje wolną komórkę najbliższą komputerowi głównemu. Pierwszy dodany w ten sposób ląduje po prawej stronie komputera głównego, drugi po lewej, trzeci poniżej, a czwarty powyżej. Kolejne wypełniają rogi, potem następny pierścień. Układ możesz zmienić w każdej chwili.

![Układ rośnie od trzech komputerów w rzędzie do pięciu, a potem do dziewięciu wokół komputera głównego, a wskaźnik odwiedza je, przechodząc przez wspólne krawędzie](/media/grid-nine.webp)

## Jak działa siatka

- Płótno to siatka jednakowych komórek, a każdy komputer zajmuje jedną komórkę.
- Komputer z kilkoma monitorami to jeden kafelek. Wskaźnik przechodzi na zewnętrznej krawędzi całego jego pulpitu.
- Dwa kafelki, które mają wspólną krawędź, sąsiadują ze sobą. Wskaźnik przechodzi przez tę krawędź na odpowiedniej wysokości lub szerokości.
- Rogi nie łączą. Wskaźnik dociera do kafelka leżącego po przekątnej od innego tylko przez kafelki mające wspólną krawędź.
- Komputery zawsze pozostają w jednym spójnym bloku. Jeśli przesunięcie zostawiłoby komputer samotnie, zostaje on przyciągnięty z powrotem do pozostałych.

## Rząd

Trzy ekrany obok siebie to prosty przykład: komputer główny pośrodku, jeden komputer po lewej, jeden po prawej.

Komputer główny nie musi być pośrodku. Gdy komputer główny jest po lewej, potem komputer B, a potem komputer C, dotrzesz do C przez B: przesuń wskaźnik za prawą krawędź komputera głównego, a potem za prawą krawędź B. Wraca tą samą drogą. Gdziekolwiek jest wskaźnik, nadal jest to klawiatura i mysz komputera głównego.

![Przeciąganie kafelka komputera na inną stronę planszy; linia przerywana pokazuje, gdzie wyląduje](/media/arrange.en.webp)

## Siatka

Komputery mogą być też powyżej i poniżej. Laptop stojący pod monitorem dostaje komórkę poniżej kafelka tego komputera.

![Dziewięć komputerów w siatce na planszy: komputer główny pośrodku i osiem połączonych komputerów wokół niego](/media/window-nine.en.webp)

## Przesuń kafelek

- Przeciągnij kafelek i puść. Linia przerywana pokazuje, gdzie wyląduje. Działa to także dla kafelka komputera głównego.
- Upuść kafelek na środek innego kafelka, a oba zamienią się miejscami.
- Upuść kafelek między dwa inne, blisko ich wspólnej krawędzi, a wejdzie między nie. Kafelki po jednej stronie robią mu miejsce.
- Albo zaznacz kafelek i naciśnij klawisz strzałki, albo otwórz menu na kafelku i wybierz **Przesuń w lewo**, **Przesuń w prawo**, **Przesuń w górę** lub **Przesuń w dół**. Gdy w tym kierunku nie ma wolnego miejsca, RoamKey mówi „Po tej stronie nie ma miejsca”.
- Przy wielu kafelkach **Dopasuj do okna** zmienia skalę płótna.

![Kafelek jest przeciągany między dwa komputery, a kafelki po jednej stronie robią mu miejsce](/media/window-insert.en.webp)

Nowy układ działa od razu i jest zapisywany. Zostaje po restarcie i po tym, jak komputer przeszedł w tryb offline i wrócił.

Każdy kafelek pokazuje tapetę swojego komputera. Jeśli nadal nie wiesz, który jest który, **Identyfikuj** w menu kafelka sprawia, że ten komputer na kilka sekund pokazuje swoją nazwę na własnym ekranie.

## Krawędzie bez sąsiada

Krawędź, przy której nie ma żadnego kafelka, zachowuje się jak krawędź zwykłego ekranu: wskaźnik się tam zatrzymuje.

Gdy komputer pośrodku jest offline, wskaźnik przechodzi nad nim po prostej do następnego komputera, który jest online. Komputer, do którego można dotrzeć tylko, obchodząc komputer offline, jest na razie nieosiągalny. Jego kafelek to pokazuje.

![Jeden komputer jest offline, a kafelek za nim informuje, że teraz jest nieosiągalny](/media/window-unreachable.en.webp)

## Schowek i pliki przy kilku komputerach

Tekst ze schowka jest współdzielony z każdym połączonym komputerem, także z tymi, które nie stoją obok komputera głównego. Między dwoma sterowanymi komputerami przechodzi przez komputer główny.

Pliki można kopiować i wklejać między Makami i komputerami z Windows w ten sam sposób. Przeciąganie plików ma ograniczenia:

- Przeciąganie plików z jednego sterowanego komputera na inny sterowany komputer nie jest obsługiwane. Skopiuj je i wklej.
- Przeciąganie plików z komputera głównego przez jeden komputer na dalszy nie zostało zweryfikowane.

## Inne ograniczenia, o których warto wiedzieć

- Gdy przycisk myszy jest przytrzymany, wskaźnik nie przechodzi z jednego sterowanego komputera na następny. Puść przycisk i przesuń ponownie. Wyjątkiem jest przeciąganie plików rozpoczęte na komputerze głównym.
- Układanie kilku komputerów nie zostało jeszcze przetestowane na Linuksie.

## Zmień komputer główny

Aby pracować z klawiatury i myszy innego komputera, kliknij **Ustaw ten komputer jako główny** w jego oknie RoamKey.

- Układ zostaje. Wszystkie komputery zachowują swoje położenie względem siebie.
- Pozostałe komputery same podążają za nowym komputerem głównym i nie musisz ich ponownie dodawać. Komputer z włączonym **Pytaj przed dołączeniem do komputera głównego** najpierw pyta, a komputer, na którym naciśnięto **Rozłącz**, nie podąża.
- Jeśli stary komputer główny jest offline, przycisk jest wyłączony. Kliknij **Rozłącz**, a potem **Ustaw jako komputer główny**. To nowy start i pozostałe komputery trzeba ponownie dodać.

Szczegóły i komunikaty, które możesz zobaczyć, są w [Zmiana komputera głównego](/docs/changing-the-host/).
