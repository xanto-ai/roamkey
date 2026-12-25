---
title: "Dodaj komputer: przeciągnij go, użyj Wyszukaj lub adresu IP"
description: Jak na komputerze głównym przeciągnąć nowy komputer do układu albo go pominąć, kiedy nacisnąć Wyszukaj i jak dodać komputer po adresie IP, gdy nie można go znaleźć.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o dodawaniu komputera obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Nowy komputer pojawia się na komputerze głównym jako karta w sekcji **Komputery czekające na dodanie**. Przeciągnij kartę do układu, aby go połączyć, albo zamknij ją (**Nie dodawaj**), aby go pominąć. Jeśli komputera brakuje, naciśnij **Wyszukaj**, aby poszukać ponownie. Gdy wykrywanie go nie znajdzie, dodaj go po adresie IP w **Ustawieniach**.

![Kliknięcie „Ustaw jako komputer główny”, a potem przeciągnięcie kart dwóch komputerów do układu, gdzie stają się połączonymi kafelkami](/media/setup.en.webp)

## Przeciągnij nowy komputer do układu

Komputer, którego nigdy nie dodano na tym komputerze głównym i który ogłasza „należę do Ciebie”, nie jest połączony. Jest pokazywany jako karta w sekcji **Komputery czekające na dodanie** w oknie komputera głównego, pod planszą. Karta wygląda jak kafelek: ma tapetę komputera, rozmytą, dopóki go nie dodasz, jego nazwę, system i adres oraz stan „Czeka na dodanie”. Dopóki nie przeciągniesz pierwszego komputera, krótka animacja pokazuje, jak to zrobić.

![Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

Przeciągnij kartę do układu i puść. Przerywany obrys pokazuje, gdzie komputer wyląduje; może to być też miejsce między dwoma komputerami. Jeśli upuścisz go na komputerze, który już tam jest, trafi na najbliższe wolne miejsce i nie przesunie niczego innego. Jeśli puścisz poza układem albo naciśniesz Esc, nic nie zostanie dodane, a karta zostanie.

![Karta jest przeciągana na wolne miejsce na planszy; przerywany obrys pokazuje, gdzie komputer wyląduje](/media/window-drag-card.en.webp)

Komputer główny od razu łączy się z tym komputerem, umieszcza go tam, gdzie puścisz, i zapamiętuje go. Zapisem jest samo połączenie w konfiguracji komputera głównego. Gdy ten komputer się zrestartuje lub zmieni adres albo gdy przestaniesz być komputerem głównym i znów nim zostaniesz, połączy się ponownie bez pytania. Schowek i pliki są udostępniane według zwykłych przełączników od chwili połączenia (zobacz [Domyślne ustawienia udostępniania](/docs/configuration/#sharing-defaults)); nie musisz wcześniej przesuwać na niego wskaźnika. To, co skopiowano przed dodaniem, nie zostanie wysłane później; skopiuj to ponownie.

Dodanie komputera oznacza, że odbiera on działania Twojej klawiatury i myszy oraz współdzieli z tym komputerem schowek i pliki. Dodawaj tylko komputery, które rozpoznajesz.

## Dodaj z menu albo pomiń

Menu karty otwiera się prawym przyciskiem myszy albo klawiszem Enter, gdy karta jest zaznaczona z klawiatury.

- **Dodaj** robi to samo bez przeciągania. Komputer trafia w miejsce wybrane automatycznie, opisane na stronie [Ułóż swoje komputery](/docs/arranging-computers/#where-a-new-computer-lands).
- **Nie dodawaj** nie łączy i usuwa kartę. To samo robi przycisk zamykania, który pojawia się w rogu karty, gdy jest na niej wskaźnik. Odrzucony komputer milczy, nawet jeśli przejdzie w tryb offline i wróci albo zmieni adres, dopóki nie naciśniesz **Wyszukaj** lub nie ustawisz tego komputera ponownie jako głównego. Wybór jest zapisany w konfiguracji, więc obowiązuje także po ponownym uruchomieniu RoamKey.

![Otwarte menu karty z pozycjami „Dodaj” i „Nie dodawaj”](/media/window-card-menu.en.webp)

Kilka komputerów może czekać jednocześnie i każdy dodajesz lub odrzucasz osobno. Nie ma odpowiednika dodawania ani odrzucania w wierszu poleceń.

## Zanim go dodasz

Dopóki go nie dodasz, komputer główny nie łączy się z tym komputerem i nie daje mu miejsca na planszy. Nie wysyła mu danych z klawiatury i myszy, tekstu ze schowka ani powiadomień o plikach, a każdą zmianę schowka, którą ten komputer spróbuje wprowadzić, ignoruje.

Karta zostaje, dopóki nie podejmiesz decyzji; nie wygasa sama. Znika, gdy komputer opuści sieć (około dziesięciu sekund po ustaniu jego ogłoszeń), i wraca, jeśli komputer nadal czeka. Okno komputera głównego, które nie jest widoczne, nie wyskakuje i nie wysyła powiadomienia; karta czeka tam, gdy otworzysz okno. Przestanie być komputerem głównym czyści wszystkie karty. Odrzucone komputery pozostają odrzucone do następnego użycia **Wyszukaj**.

Na komputerze czekającym na dodanie, który już dołączył do tego komputera głównego, okno pokazuje „Oczekiwanie na połączenie z komputerem głównym”. Pod spodem jest wiersz z nazwą komputera głównego między cudzysłowami: „Na komputerze «…» przeciągnij ten komputer do układu”. Ten sam tekst widać także wtedy, gdy komputer główny jeszcze się nie połączył, więc nie zawsze oznacza on, że karta czeka.

![Okno komputera, który dołączył do komputera głównego i czeka, aż zostanie tam przeciągnięty do układu](/media/window-member-waiting.en.webp)

Komputer, który nie zgodził się jeszcze na dołączenie do tego komputera głównego, bo jego własne pytanie o dołączenie nadal jest otwarte, nie jest pokazywany w oknie komputera głównego. Jego karta pojawia się, gdy się zgodzi.

## Komputery, o które się nie pyta

Komputery, z którymi ten komputer główny połączył się w wersji, która nie pytała jeszcze o nowe komputery, oraz komputery dodane po adresie IP łączą się bez takiej karty. Zobacz [Jak RoamKey szyfruje połączenie](/docs/encryption/#known-risks).

To, że komputer trzeba najpierw dodać, chroni przed komputerami, którym komputer główny nigdy nie zaufał. Nie cofa zaufania, którego ten komputer udzielił wcześniej. Komputer, do którego ten komputer kiedyś dołączył jako do swojego głównego, zostaje na liście autoryzowanych komputerów tego komputera (**Ustawienia**, Połączenia przychodzące), dopóki się od niego nie rozłączysz lub nie dołączysz do innego komputera głównego. Ustawienie tego komputera jako głównego go nie usuwa, więc tamten dawny komputer główny nadal może się połączyć bez ponownego dodawania. Usuń go z tej listy, jeśli nie ma już mieć takiej możliwości.

## Cofnij dodanie komputera

Wybierz **Usuń** na kafelku komputera albo usuń komputer w **Ustawieniach** w sekcji Połączenia wychodzące. RoamKey zapyta ponownie po następnym użyciu **Wyszukaj** lub gdy ten komputer znów zostanie komputerem głównym.

## Szukaj ponownie przyciskiem Wyszukaj

**Wyszukaj** szuka ponownie i pokazuje „Szukanie komputerów w pobliżu…”. Wyszukiwanie kończy się po 15 sekundach albo wcześniej, gdy znaleziono nowe komputery i przez 4 sekundy nie pojawiło się nic nowego. Potem podaje jeden z tych wyników:

- „Znaleziono N komputerów” albo „Brak nowych komputerów w pobliżu”. Drugi komunikat nie jest pokazywany, dopóki jakieś komputery czekają na dodanie, więc nigdy nie stoi obok ich kart.
- „Znaleziono N nowych komputerów; przeciągnij je do układu, aby je dodać”, gdy wszystkie nowe komputery czekają na dodanie, albo „Znaleziono N nowych komputerów, z czego M czeka na dodanie”, gdy czeka tylko część z nich. Gdy wszystkie dodasz lub odrzucisz, wiersz zmienia się na „Znaleziono N komputerów”.

Komputery, które już są w oknie, zachowują swoje położenie i połączenie. Komputer, który usunąłeś z planszy lub w **Ustawieniach**, nie jest tworzony ponownie sam. Wraca przy następnym naciśnięciu **Wyszukaj** lub gdy ustawisz komputer jako główny i trzeba go znów dodać. Naciśnięcie **Wyszukaj** przywraca też karty odrzuconych komputerów.

Karta zostaje wyszarzona zaraz po upuszczeniu. Jeśli komputer nie został dodany, karty można znów użyć po pięciu sekundach.

## Jeśli nie znaleziono żadnego komputera

RoamKey pokazuje „Nie znaleziono innych komputerów” i trzy rzeczy do sprawdzenia:

- Sprawdź, czy są w tej samej sieci co ten komputer.
- Sprawdź, czy jest na nich otwarta aplikacja RoamKey.
- Możesz też dodać komputer, podając jego adres IP.

![Okno komputera głównego, gdy wyszukiwanie nie znalazło żadnego innego komputera, z rzeczami do sprawdzenia i odnośnikiem do dodania komputera przez adres IP](/media/window-not-found.en.webp)

Sprawdź też, czy na każdym komputerze w **Ustawieniach** (Wykrywanie w sieci) włączone jest **Wykrywanie przez mDNS** i czy nic nie blokuje multicastu w sieci lokalnej. Zapora każdego komputera też musi przepuszczać RoamKey; zobacz [Zapora i porty](/docs/command-line/#firewall-and-ports).

## Dodaj komputer po adresie IP

To rozwiązanie awaryjne, gdy wykrywanie nie może znaleźć komputera. Jest to ręczna procedura z wcześniejszych wersji.

1. Na komputerze głównym otwórz **Ustawienia** i w sekcji Połączenia wychodzące naciśnij **Dodaj**. Wpisz nazwę w sieci lub adres IP drugiego komputera (oraz port i stronę, gdy zostaniesz o nie zapytany).
2. Na drugim komputerze otwórz **Ustawienia** i w sekcji Połączenia przychodzące naciśnij **Autoryzuj**. Wpisz odcisk certyfikatu komputera głównego, który widać w sekcji Ogólne na komputerze głównym.

Połączenie dodane w ten sposób nie ma zapisanego odcisku, więc komputer główny nie sprawdza, który komputer odpowiada; działa tak jak w wcześniejszych wersjach. Komputer pojawia się w oknie komputera głównego jak każdy inny.
