---
title: Dodaj komputer przyciskiem Zezwól, Wyszukaj lub adresem IP
description: Jak nowy komputer trafia na komputer główny. Co robią Zezwól i Ignoruj, kiedy nacisnąć Wyszukaj i jak dodać komputer po adresie IP, gdy nie można go znaleźć.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o dodawaniu komputera obok logo RoamKey na ciemnym tle
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Nowy komputer pojawia się na komputerze głównym w sekcji **Znaleziono nowe komputery**. Kliknij **Zezwól**, aby go połączyć, albo **Ignoruj**, aby go pominąć. Jeśli komputera brakuje, naciśnij **Wyszukaj**, aby poszukać ponownie. Gdy wykrywanie go nie znajdzie, dodaj go po adresie IP w **Ustawieniach**.

![Kliknięcie „Ustaw jako komputer główny”, a potem „Zezwól” przy dwóch znalezionych komputerach, które następnie pojawiają się jako połączone kafelki](/media/setup.en.webp)

## Zezwól na nowy komputer lub go zignoruj

Komputer, któremu nigdy nie zezwolono na tym komputerze głównym i który ogłasza „należę do Ciebie”, nie jest połączony. Znajdziesz go w sekcji **Znaleziono nowe komputery** w oknie komputera głównego. Sekcja wyjaśnia: „Gdy zezwolisz, nowy komputer będzie odbierać działania Twojej klawiatury i myszy oraz współdzielić z tym komputerem schowek i pliki. Zezwalaj tylko komputerom, które rozpoznajesz”. Każdy wiersz pokazuje nazwę i adres komputera oraz dwa przyciski.

- **Zezwól** od razu łączy się z komputerem, umieszcza go na planszy i zapamiętuje go. Zapisem jest samo połączenie w konfiguracji komputera głównego. Gdy ten komputer się zrestartuje lub zmieni adres albo gdy przestaniesz być komputerem głównym i znów nim zostaniesz, połączy się ponownie bez pytania. Schowek i pliki są udostępniane według zwykłych przełączników od chwili połączenia (zobacz [Domyślne ustawienia udostępniania](/docs/configuration/#sharing-defaults)); nie musisz wcześniej przesuwać na niego wskaźnika. To, co skopiowałeś przed naciśnięciem **Zezwól**, nie zostanie wysłane później; skopiuj to ponownie. Gdzie ląduje kafelek, opisuje strona [Ułóż swoje komputery](/docs/arranging-computers/).
- **Ignoruj** nie łączy i usuwa pytanie. Zignorowany komputer milczy, nawet jeśli przejdzie w tryb offline i wróci albo zmieni adres, dopóki nie naciśniesz **Wyszukaj** lub nie ustawisz tego komputera ponownie jako głównego. Wybór jest zapisany w konfiguracji, więc obowiązuje także po ponownym uruchomieniu RoamKey.

Kilka komputerów może czekać jednocześnie i o każdym decydujesz osobno. Nie ma odpowiednika **Zezwól** i **Ignoruj** w wierszu poleceń.

![Okno komputera głównego z jednym połączonym komputerem i dwoma nowymi na liście poniżej, każdy z przyciskami „Ignoruj” i „Zezwól”](/media/window-allow.en.webp)

## Zanim klikniesz Zezwól

Dopóki nie naciśniesz **Zezwól**, komputer główny nie łączy się z tym komputerem i nie daje mu miejsca na planszy. Nie wysyła mu danych z klawiatury i myszy, tekstu ze schowka ani powiadomień o plikach, a każdą zmianę schowka, którą ten komputer spróbuje wprowadzić, ignoruje.

Pytanie zostaje, dopóki nie podejmiesz decyzji; nie wygasa samo. Znika, gdy komputer opuści sieć (około dziesięciu sekund po ustaniu jego ogłoszeń), i wraca, jeśli komputer nadal czeka. Okno komputera głównego, które nie jest widoczne, nie wyskakuje i nie wysyła powiadomienia; pytanie czeka tam, gdy otworzysz okno. Przestanie być komputerem głównym czyści wszystkie pytania. Komputery, które zignorowałeś, pozostają zignorowane do następnego użycia **Wyszukaj**.

Na komputerze, któremu masz zezwolić, a który już dołączył do tego komputera głównego, okno pokazuje „Oczekiwanie na połączenie z komputerem głównym”. Pod spodem jest wiersz z nazwą komputera głównego między cudzysłowami: „Jeśli na komputerze «…» pojawi się pytanie, kliknij tam «Zezwól»”. Ten sam tekst widać także wtedy, gdy komputer główny jeszcze się nie połączył, więc nie zawsze oznacza on, że pytanie czeka.

![Okno komputera, który dołączył do komputera głównego i czeka, aż tam zostanie kliknięte „Zezwól”](/media/window-member-waiting.en.webp)

## Komputery, o które się nie pyta

O zgodę nie pyta się komputerów, z którymi ten komputer główny połączył się w wersji sprzed pojawienia się **Zezwól**, ani komputerów dodanych po adresie IP. Zobacz [Jak RoamKey szyfruje połączenie](/docs/encryption/#known-risks).

**Zezwól** chroni przed komputerami, którym komputer główny nigdy nie zaufał. Nie cofa zaufania, którego ten komputer udzielił wcześniej. Komputer, do którego ten komputer kiedyś dołączył jako do swojego głównego, zostaje na liście autoryzowanych komputerów tego komputera (**Ustawienia**, Połączenia przychodzące), dopóki się od niego nie rozłączysz lub nie dołączysz do innego komputera głównego. Ustawienie tego komputera jako głównego go nie usuwa, więc tamten dawny komputer główny nadal może się połączyć bez **Zezwól**. Usuń go z tej listy, jeśli nie ma już mieć takiej możliwości.

## Cofnij zezwolenie

Wybierz **Usuń** na kafelku komputera albo usuń komputer w **Ustawieniach** w sekcji Połączenia wychodzące. RoamKey zapyta ponownie po następnym użyciu **Wyszukaj** lub gdy ten komputer znów zostanie komputerem głównym.

## Szukaj ponownie przyciskiem Wyszukaj

**Wyszukaj** szuka ponownie i pokazuje „Szukanie komputerów w pobliżu…”. Wyszukiwanie kończy się po 15 sekundach albo wcześniej, gdy znaleziono nowe komputery i przez 4 sekundy nie pojawiło się nic nowego. Potem podaje jeden z tych wyników:

- „Znaleziono N komputerów” albo „Brak nowych komputerów w pobliżu”. Drugi komunikat nie jest pokazywany, dopóki komputery czekają na Twoje **Zezwól**, więc nigdy nie stoi obok ich pytań.
- „Znaleziono N nowych komputerów, które czekają na Twoje zezwolenie”, gdy nowe komputery czekają na Twoje **Zezwól**, albo „Znaleziono N nowych komputerów, z czego M czeka na Twoje zezwolenie”, gdy czeka tylko część z nich. Gdy wszystkim zezwolisz lub je zignorujesz, wiersz zmienia się na „Znaleziono N komputerów”.

Komputery, które już są w oknie, zachowują swoje położenie i połączenie. Komputer, który usunąłeś z planszy lub w **Ustawieniach**, nie jest tworzony ponownie sam. Wraca przy następnym naciśnięciu **Wyszukaj** lub gdy ustawisz komputer jako główny i trzeba mu znów zezwolić. Naciśnięcie **Wyszukaj** przywraca też pytania o komputery, które zignorowałeś.

Jeśli naciśniesz przycisk i w ciągu pięciu sekund nic się nie stanie, przyciski znów stają się aktywne, aby można było powtórzyć wybór.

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
