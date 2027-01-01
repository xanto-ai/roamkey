---
title: Czym jest programowy KVM i czym różni się od przełącznika KVM?
description: Programowy KVM współdzieli jedną klawiaturę i mysz między komputerami przez sieć lokalną. Czym różni się od sprzętowego przełącznika KVM i czego nie potrafi.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Programowy KVM to program, dzięki któremu jedna klawiatura i mysz działają na kilku komputerach przez sieć lokalną. Każdy komputer zachowuje własny ekran, a wskaźnik przechodzi z jednego na następny przy krawędzi ekranu. Sprzętowy przełącznik KVM to pudełko z kablami, które przełącza razem klawiaturę, mysz i monitor.

## Co znaczą te litery

KVM to skrót od angielskich słów keyboard, video i mouse, czyli klawiatura, obraz i mysz. Sprzętowy przełącznik KVM to zwykle pudełko na biurku. Podłącza się do niego jedną klawiaturę, jedną mysz i jeden monitor, a kable prowadzą z pudełka do każdego komputera. Przycisk na pudełku albo kombinacja klawiszy wybiera komputer, z którym te trzy urządzenia są w danej chwili połączone. Komputery nie wiedzą o sobie nawzajem i zwykle nie trzeba na nich instalować żadnego programu.

![Przy przełączniku KVM naciśnięcie przycisku przenosi inny komputer na wspólny ekran; przy programowym KVM oba komputery zachowują własne ekrany, a wskaźnik przechodzi przez krawędź między nimi](/media/switch-box.webp)

Programowy KVM pożycza tę nazwę, ale obsługuje tylko dwie z trzech liter. Współdzieli klawiaturę i mysz. Nie przenosi sygnału obrazu.

## Jak działa programowy KVM

RoamKey jest programowym KVM, więc posłuży tu za przykład.

1. RoamKey jest zainstalowany i otwarty na każdym komputerze.
2. Jeden komputer jest komputerem głównym: ten, do którego podłączono klawiaturę i mysz.
3. Komputer główny odczytuje, co piszesz i jak poruszasz myszą. Gdy wskaźnik jest na innym komputerze, komputer główny wysyła te dane do tamtego komputera przez sieć lokalną, a RoamKey tam je odtwarza.
4. Komputerowi głównemu mówisz, jak komputery stoją na Twoim biurku, układając kafelki w jego oknie. Tam, gdzie dwa kafelki mają wspólną krawędź, wskaźnik przechodzi z jednego ekranu na drugi.

![Wskaźnik opuszcza środkowego Maca, wchodzi na komputer z Windows po prawej, gdzie wpisywany jest tekst, a potem przechodzi aż na MacBooka po lewej, wszystko jedną klawiaturą i myszą](/media/hero.en.webp)

Nic nie jest przełączane. Wszystkie ekrany pozostają włączone, a klawiatura idzie za wskaźnikiem. Kroki opisują [Pierwsze kroki](/docs/getting-started/).

## Różnice obok siebie

| | Sprzętowy przełącznik KVM | Programowy KVM, taki jak RoamKey |
| --- | --- | --- |
| Czego potrzeba | Pudełka i kompletu kabli dla każdego komputera | Programu na każdym komputerze i jednej sieci lokalnej |
| Ekrany | Zwykle jeden monitor pokazuje w danej chwili jeden komputer | Każdy komputer ma własny ekran i wszystkie są widoczne naraz |
| Zmiana komputera | Naciśnięcie przycisku lub kombinacji klawiszy | Przesunięcie wskaźnika za krawędź ekranu |
| Tekst i pliki | Zwykle nie są przekazywane między komputerami | Tekst ze schowka jest współdzielony; pliki można kopiować między macOS i Windows |
| Zanim system się uruchomi | Zwykle działa, bo komputer widzi zwykłą klawiaturę | Nie działa, bo program jeszcze nie jest uruchomiony |
| Sieć | Zwykle niepotrzebna | Wszystkie komputery muszą być w tej samej sieci lokalnej |

## Czego programowy KVM nie potrafi

- **Nie przełącza obrazu.** Każdy komputer potrzebuje własnego ekranu. Jeśli chcesz jednego monitora dla dwóch komputerów, tę część musi załatwić sprzętowy przełącznik albo przycisk wyboru wejścia w monitorze.
- **Każdy komputer musi działać.** RoamKey uruchamia się, gdy logujesz się na komputerze. Gdy komputer się uruchamia, w konfiguracji firmware albo zanim ktokolwiek zaloguje się po restarcie, RoamKey tam nie działa. Na te chwile potrzebna jest klawiatura podłączona do tego komputera.
- **Potrzebuje sieci.** Komputery muszą być w tej samej sieci lokalnej. RoamKey nie działa przez internet i nie ma serwera pośrodku. To, jak szybko czuć wskaźnik, zależy od Twojej sieci.
- **Zależy od komputera głównego.** Jeśli komputer główny zostanie zamknięty lub uśpiony, pozostałe komputery pokazują **Komputer główny jest offline** i same wracają do pracy, gdy on wróci. Własna klawiatura i mysz każdego komputera nadal działają na tym komputerze.
- **Obsługuje niektóre systemy, nie wszystkie.** RoamKey działa na macOS, Windows i Linuksie, z ograniczeniami na Linuksie. Tabela jest w [Obsługa systemów](/docs/os-support/). Sprzętowy przełącznik zwykle nie zależy od tego, jaki system działa na komputerze.

## Co dodaje programowy KVM

Ponieważ komputery rozmawiają ze sobą, programowy KVM może robić rzeczy, których pudełko z kablami zwykle nie potrafi.

- Tekst skopiowany na jednym komputerze można wkleić na innym. W RoamKey to zwykły tekst, do 100 MiB na jedno skopiowanie. Zobacz [Synchronizacja schowka](/docs/clipboard-sync/).
- Pliki i foldery można skopiować na jednym komputerze i wkleić na innym. W RoamKey działa to na macOS i Windows; Linux jeszcze tego nie obsługuje. Zobacz [Kopiowanie plików](/docs/copying-files/).
- Układ podąża za Twoim biurkiem: dowolna liczba komputerów, z każdej strony. Zobacz [Układanie komputerów](/docs/arranging-computers/).
- RoamKey jest darmowy i ma otwarty kod, a połączenie między komputerami jest szyfrowane.

## Który pasuje

Wybierz sprzętowy przełącznik KVM, gdy komputery współdzielą jeden monitor, gdy potrzebujesz klawiatury, zanim system się uruchomi, albo gdy komputery mogą nie być w tej samej sieci lub nie mogą mieć dodatkowych programów.

Wybierz programowy KVM, gdy każdy komputer ma własny ekran, na przykład komputer stacjonarny obok laptopa, a chcesz jednej klawiatury i myszy, wspólnego schowka i braku dodatkowych kabli.

## Następne kroki

- [Pobierz RoamKey](/download/) i skorzystaj z [Pierwsze kroki](/docs/getting-started/).
- Dla Maca i komputera z Windows zobacz [poradnik krok po kroku](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Programowych KVM jest kilka. [Przegląd](/compare/software-kvm-overview/) zestawia je obok siebie, ze źródłem każdego faktu.
