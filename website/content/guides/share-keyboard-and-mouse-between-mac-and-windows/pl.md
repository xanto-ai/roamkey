---
title: Jak współdzielić jedną klawiaturę i mysz między Makiem a komputerem z Windows
description: Krok po kroku, od pobrania do pierwszego przejścia. Zainstaluj RoamKey na Macu i komputerze z Windows, wybierz komputer główny, kliknij Zezwól i przejdź na drugi komputer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t003
product: 0.19.0
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Zainstaluj RoamKey na obu komputerach i otwórz go na obu. Na tym, do którego podłączono klawiaturę i mysz, kliknij **Ustaw jako komputer główny**. Gdy drugi komputer się pojawi, kliknij **Zezwól**. Potem przesuń wskaźnik za krawędź ekranu: kontynuuje on na drugim komputerze, a klawiatura idzie za nim. RoamKey jest darmowy.

![Wskaźnik przechodzi z komputera Mac na komputer z Windows, tam wpisywany jest tekst na tej samej klawiaturze, a potem wskaźnik wraca](/media/mac-windows.webp)

## Czego potrzebujesz

- Maca z Apple silicon i macOS 15 lub nowszym. Na Macu z procesorem Intel RoamKey trzeba zbudować ze źródeł; zobacz [Budowanie ze źródeł](/docs/building-from-source/).
- Komputera z 64-bitowym Windows 10 lub nowszym.
- Obu komputerów w tej samej sieci lokalnej, kablem lub przez Wi-Fi. Używaj sieci, której ufasz.
- Ekranu dla każdego komputera. RoamKey współdzieli klawiaturę i mysz, nie obraz.
- Tej samej wersji RoamKey na obu.

## Krok 1: Zainstaluj RoamKey na Macu

1. Pobierz plik `.dmg` ze [strony pobierania](/download/).
2. Otwórz go i przeciągnij RoamKey do Programów.
3. Uruchom RoamKey. Aplikacja jest podpisana certyfikatem Developer ID i notaryzowana przez Apple.
4. Okno **Konfiguracja RoamKey** wymienia dwa uprawnienia, Dostępność i Monitorowanie wprowadzania, każde z przyciskiem **Otwórz ustawienia**. Zezwól na nie w Ustawieniach systemowych. RoamKey uruchamia się ponownie sam, gdy zostaną przyznane. Samo uprawnienie Dostępność wystarcza, aby RoamKey działał.

![Okno konfiguracji na komputerze Mac z dwoma uprawnieniami, o które prosi RoamKey, „Dostępność” i „Monitorowanie wprowadzania”, oba jeszcze niedozwolone](/media/window-permissions.en.webp)

RoamKey działa na pasku menu i nie ma ikony w Docku. Użyj pozycji na pasku menu, aby otworzyć jego okno.

## Krok 2: Zainstaluj RoamKey na komputerze z Windows

1. Pobierz plik `-setup.exe` ze [strony pobierania](/download/) i uruchom go. Instaluje się dla bieżącego użytkownika i nie wymaga uprawnień administratora.
2. Uruchom RoamKey z ostatniej strony instalatora lub z menu Start.
3. Przy pierwszym uruchomieniu RoamKey raz prosi o potwierdzenie administratora, aby dodać regułę do Zapory Windows. Potwierdź je. Bez tej reguły oba komputery mogą się nie widzieć.

Zamknięcie okna nie kończy RoamKey. Program zostaje w obszarze powiadomień. Windows 11 umieszcza nowe ikony w obszarze rozwijanym za małą strzałką; ikonę RoamKey możesz przeciągnąć na pasek zadań.

## Krok 3: Wybierz komputer główny

Oba komputery pokazują teraz to samo małe okno: nazwę komputera, jego adres w sieci lokalnej i przycisk **Ustaw jako komputer główny**.

Komputer główny to komputer z klawiaturą i myszą. Może nim być zarówno Mac, jak i komputer z Windows. Kliknij **Ustaw jako komputer główny** na tym, który ma nim być. Jego okno się powiększa i zaczyna szukać komputerów w pobliżu.

## Krok 4: Zezwól drugiemu komputerowi

Drugi komputer pojawia się w oknie komputera głównego w sekcji **Znaleziono nowe komputery**. Nie wpisujesz żadnego adresu. Kliknij **Zezwól**. Komputer główny łączy się z nim i umieszcza jego kafelek na planszy obok kafelka komputera głównego. Od tej pory łączy się sam i nie jesteś już pytany.

![Kliknięcie „Ustaw jako komputer główny”, a potem „Zezwól” przy dwóch znalezionych komputerach, które następnie pojawiają się jako połączone kafelki](/media/setup.en.webp)

Zezwalaj tylko komputerom, które rozpoznajesz. Komputer, któremu zezwolisz, dostaje dane z Twojej klawiatury i myszy oraz współdzieli z komputerem głównym schowek i pliki.

## Krok 5: Ustaw kafelek po właściwej stronie

Pierwszy komputer, któremu zezwolisz, ląduje po prawej stronie komputera głównego. Jeśli drugi komputer stoi na Twoim biurku po lewej, przeciągnij jego kafelek na lewo od kafelka komputera głównego i puść. Linia przerywana pokazuje, gdzie wyląduje. Zmiana działa od razu i jest zapisywana.

![Przeciąganie kafelka komputera na inną stronę planszy; przerywany obrys pokazuje, gdzie wyląduje](/media/arrange.en.webp)

## Krok 6: Przejdź na drugi komputer

Przesuń wskaźnik za krawędź ekranu, przy której kafelki się stykają. Kontynuuje on na drugim komputerze, a to, co teraz piszesz, trafia tam. Przesuń go z powrotem za tę samą krawędź, aby wrócić.

Jeśli wskaźnik kiedykolwiek zostanie na drugim komputerze, naciśnij skrót zwalniania. Domyślnie to Ctrl + Shift + Alt + Super i przywraca on klawiaturę i mysz na komputer główny.

## Mac i Windows: co warto wiedzieć

- **Command i Control.** Jeśli komputerem głównym jest Mac, możesz włączyć **Używaj Command jako Control** dla komputera z Windows. Command+C, V, A i Z docierają wtedy do Windows jako Ctrl+C, V, A i Z. Klawisz Control nadal działa jako Control. Przełącznik znajdziesz, otwierając menu na kafelku komputera z Windows i wybierając **Szczegóły…**. Domyślnie jest wyłączony.
- **Niewidoczny wskaźnik w Windows.** Jeśli do komputera z Windows nie jest podłączona prawdziwa mysz, wskaźnik jest tam niewidoczny, gdy steruje nim inny komputer. To znany problem.
- **Kopiowanie i wklejanie.** Tekst skopiowany na jednym komputerze można wkleić na drugim, do 4 KiB na jedno skopiowanie. Zobacz [Kopiowanie i wklejanie między komputerami](/guides/copy-and-paste-between-computers/).
- **Pliki.** Skopiuj pliki w Finderze i wklej je w Eksploratorze plików przez Ctrl+V albo odwrotnie przez Command+V. Kopiowanie plików do Windows i z niego jest nowe i wymaga dalszych testów. Zobacz [Kopiowanie plików](/docs/copying-files/).

## Jeśli drugi komputer się nie pojawia

Kliknij **Wyszukaj** na komputerze głównym. Jeśli nic nie zostanie znalezione, przejdź przez [Komputery się nie znajdują lub nie łączą](/guides/computers-cannot-connect/).

## Więcej niż dwa komputery

Te same kroki działają dla trzeciego i czwartego komputera. Zobacz [Trzy lub więcej komputerów](/guides/three-or-more-computers/).
