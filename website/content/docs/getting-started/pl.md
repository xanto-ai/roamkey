---
title: Jak skonfigurować RoamKey na dwóch lub więcej komputerach
description: Otwórz RoamKey na każdym komputerze, ustaw jeden jako główny, zezwól pozostałym i przejdź przez krawędź ekranu. Razem z trzema rolami, jakie może mieć komputer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o pierwszej konfiguracji obok logo RoamKey na ciemnym tle
product: 0.19.0
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Otwórz RoamKey na każdym komputerze. Na komputerze, który ma klawiaturę i mysz, kliknij **Ustaw jako komputer główny**. Pozostałe komputery pojawią się same, a Ty klikasz **Zezwól** przy każdym, który rozpoznajesz. Potem przesuń wskaźnik za krawędź ekranu, aby sterować następnym komputerem. Nie wpisujesz żadnego adresu.

## Zanim zaczniesz

Zainstaluj RoamKey na każdym komputerze; zobacz [Instalacja RoamKey](/docs/installation/). Komputery muszą być w tej samej sieci lokalnej. Używaj RoamKey tylko w sieci, której ufasz; powody opisano w [Jak RoamKey szyfruje połączenie](/docs/encryption/).

![Okno RoamKey, zanim cokolwiek zostanie połączone: nazwa i adres komputera oraz przycisk „Ustaw jako komputer główny”](/media/window-home.en.webp)

## Ustaw komputer główny i połącz pozostałe komputery

1. Otwórz RoamKey na każdym komputerze. Każdy pokazuje to samo małe okno: nazwę komputera, jego adres w sieci lokalnej, przycisk **Ustaw jako komputer główny** i podpowiedź „Komputer główny to ten, do którego podłączono klawiaturę i mysz”. Wiersz stanu mówi „Oczekiwanie na komputer główny…”.
2. Na komputerze z podłączoną klawiaturą i myszą kliknij **Ustaw jako komputer główny**. Okno się powiększa i zaczyna „Szukanie komputerów w pobliżu…”.
3. Pozostałe komputery pojawiają się w tym oknie jeden po drugim, w sekcji **Znaleziono nowe komputery**. Każdy ma przyciski **Zezwól** i **Ignoruj**, a jego stan brzmi „Czeka na Twoje zezwolenie”. Komputer, który nigdy nie dołączył do komputera głównego, nie ma nic do potwierdzenia po swojej stronie, ale komputer główny jeszcze się z nim nie łączy.
4. Kliknij **Zezwól** przy każdym komputerze, który rozpoznajesz. Komputer główny łączy się z nim, umieszcza jego kafelek na planszy obok komputerów, które już tam są, i go zapamiętuje. Od tej pory łączy się sam i nie jesteś już pytany. **Ignoruj** zostawia komputer niepołączony i usuwa pytanie.
5. Przeciągnij kafelki tak, aby odpowiadały temu, jak komputery stoją na Twoim biurku.
6. Przesuń wskaźnik za krawędź ekranu, przy której kafelek komputera dotyka kafelka tego komputera. Klawiatura i mysz sterują teraz tamtym komputerem. Możesz iść dalej: kafelek za nim osiągniesz, przechodząc z kolei przez krawędź tamtego komputera.

![Kliknięcie „Ustaw jako komputer główny”, a potem „Zezwól” przy dwóch znalezionych komputerach, które następnie pojawiają się jako połączone kafelki](/media/setup.en.webp)

Kroki 3 i 4 opisano szczegółowo w [Dodaj komputer](/docs/adding-a-computer/), krok 5 w [Ułóż swoje komputery](/docs/arranging-computers/). Komputer, który już należy do innego komputera głównego albo który najpierw pyta, zachowuje się inaczej; zobacz [Kto może sterować komputerem](/docs/who-may-control/).

## Po pierwszej konfiguracji

Zamknięcie okna niczego nie rozłącza: RoamKey nadal działa na pasku menu lub w zasobniku.

Komputer, który otworzy RoamKey później, gdy okno komputera głównego jest widoczne, pojawia się sam i czeka na Twoje **Zezwól**. Naciśnij **Wyszukaj**, jeśli któryś umknął.

Jeśli automatyczne wykrywanie nie może znaleźć komputera, na przykład w sieci Wi-Fi dla gości, która uniemożliwia urządzeniom widzenie się nawzajem, dodaj go ręcznie. Zobacz [Dodaj komputer przez adres IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Trzy role

Każdy komputer jest w dokładnie jednym z trzech stanów.

| Rola | Co widzisz | Co to znaczy |
| --- | --- | --- |
| Gotowość | Ekran początkowy z przyciskiem **Ustaw jako komputer główny** | Nic nie jest udostępniane. Komputer może zostać znaleziony przez komputer główny. |
| Komputer główny | Większe okno z płótnem układu (jeden kafelek na komputer), pod nim sekcja **Znaleziono nowe komputery** dla komputerów czekających na Twoje **Zezwól**, a także **Wyszukaj** i **Przestań używać jako komputera głównego** | Klawiatura i mysz są podłączone tutaj. Tylko klawiatura i mysz komputera głównego mogą przejść na inne komputery. Komputer główny utrzymuje otwarte połączenie z każdym włączonym komputerem, więc każdy kafelek pokazuje, czy jest połączony. Komputer, któremu jeszcze nie zezwolono, nie jest połączony. |
| Sterowany | „Połączono z komputerem głównym”, nazwa komputera głównego, **Ustaw ten komputer jako główny** i **Rozłącz** | Komputer główny steruje tym komputerem; klawiatura, mysz, schowek i pliki są współdzielone. Klawiatura i mysz tego komputera sterują tylko nim. |

![Okno sterowanego komputera: połączonego ze swoim komputerem głównym, z przyciskami „Rozłącz” i „Ustaw ten komputer jako główny”](/media/window-member.en.webp)

Aby przenieść rolę komputera głównego na sterowany komputer, zobacz [Ustaw inny komputer jako główny](/docs/changing-the-host/).

## Przestań używać jako komputera głównego

**Przestań używać jako komputera głównego** zwraca komputer główny na ekran początkowy, a sterowane przez niego komputery wracają do gotowości. Połączenia utworzone przez komputer główny zostają w jego ustawieniach, wyłączone, tak samo jak układ. Pozycje nadal tam są przy następnym ustawieniu tego komputera jako głównego.

Połączenia skonfigurowane ręcznie we wcześniejszej wersji działają w obu kierunkach jak dotąd; zobacz [Aktualizacja](/docs/installation/#upgrade-to-a-new-version).
