---
title: Dlaczego skopiowany tekst nie dotarł na drugi komputer?
description: "Gdy skopiowany tekst nie dociera na drugi komputer: krótki test, a potem przyczyny po kolei, od przełączników i wykluczonych aplikacji po długie teksty i port TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Zwykle z jednego z tych powodów: komputery nie były połączone w chwili kopiowania, na jednym z nich wyłączony jest przełącznik schowka, aplikacja jest na liście wykluczeń albo tekst jest długi i wymaga trochę więcej. Najpierw skopiuj jeszcze raz jeden krótki wiersz. To, czy dotrze, podpowie, gdzie szukać.

## Zacznij od jednego krótkiego wiersza

Otwórz prosty edytor tekstu, skopiuj kilka słów, przesuń wskaźnik na drugi komputer i tam wklej.

![Wiersz tekstu skopiowany na Macu zostaje wklejony do wiadomości na komputerze z Windows](/media/clipboard.en.webp)

| Co się dzieje | Gdzie szukać |
| --- | --- |
| Krótki wiersz dociera, a Twój tekst po ponownym skopiowaniu też | Za pierwszym razem skopiowano za wcześnie. Zobacz „Skopiowano za wcześnie” |
| Krótki wiersz dociera, a długi tekst nie | Zobacz „Tekst jest długi” |
| Krótki wiersz dociera, a tekst skopiowany z jednej konkretnej aplikacji nie | Zobacz „Aplikacja jest wykluczona” i „To nie był zwykły tekst” |
| Tekst dociera tylko w jednym kierunku | Zobacz „Przełącznik jest wyłączony” |
| Nic nie dociera w żadnym kierunku | Zobacz „Komputery nie są połączone”, a potem „Przełącznik jest wyłączony” |

## Komputery nie są połączone

Tekst przechodzi tylko między połączonymi komputerami. Spójrz na okno komputera głównego: na kafelku drugiego komputera musi być napis „Połączono”. Jeśli jest tam „Łączenie…”, „Rozłączono” albo „Offline”, najpierw rozwiąż ten problem; [Komputery się nie znajdują lub nie łączą](/guides/computers-cannot-connect/) prowadzi przez kolejne kroki.

![Okno komputera głównego z czterema komputerami wokół niego: jeden jest połączony, jeden się łączy, jeden jest rozłączony, a jeden jest offline](/media/window-offline.en.webp)

Komputer, który nadal czeka jako karta w sekcji **Komputery czekające na dodanie**, też nie dostaje tekstu, a komputer główny ignoruje to, co się na nim kopiuje. Przeciągnij kartę do układu.

Gdy kopiujesz między dwoma sterowanymi komputerami, tekst przechodzi przez komputer główny. Oba muszą być z nim połączone.

## Skopiowano za wcześnie

RoamKey nie wysyła później tego, co go ominęło. W tych przypadkach tekst trzeba skopiować ponownie:

- Skopiowano go, zanim dodano drugi komputer.
- Skopiowano go, gdy drugi komputer był uśpiony, offline lub rozłączony. Taka kopia nie jest zachowywana na później, w żadnym kierunku.
- Skopiowano dwie rzeczy niemal w tej samej chwili. RoamKey sprawdza schowek w odstępach czasu i dwa bardzo szybkie skopiowania mogą się policzyć jako jedno.

**Skopiuj w międzyczasie coś innego.** RoamKey nie wysyła tego samego krótkiego tekstu dwa razy z rzędu, nawet jeśli pierwsza kopia nigdy nie dotarła. Najpierw skopiuj dowolne inne słowo, odczekaj sekundę, a potem skopiuj swój tekst ponownie. Dotyczy to każdego „skopiuj ponownie” na tej stronie.

Jest jeden szczególny przypadek. Jeśli komputer główny połączył się z jakimś komputerem sam, w starej wersji, która nie pytała jeszcze o nowe komputery, ten komputer nie dostaje tekstu, dopóki raz nie przesuniesz na niego wskaźnika.

## Przełącznik jest wyłączony

Każdy kierunek ma własny przełącznik i oba komputery muszą go dopuszczać. Jeden wyłączony przełącznik, po dowolnej stronie, zatrzymuje ten kierunek, a drugi działa dalej.

![Dwa komputery z przełącznikiem dla każdego kierunku schowka: gdy jeden zostaje wyłączony, kopia zatrzymuje się na szlabanie, a drugi kierunek pozostaje otwarty](/media/clipboard-direction.webp)

Oto przełączniki w sytuacji, gdy jeden komputer jest komputerem głównym i steruje drugim:

| Kierunek | Na komputerze głównym | Na sterowanym komputerze |
| --- | --- | --- |
| Z komputera głównego na sterowany komputer | **Udostępniaj schowek tamtemu komputerowi** | **Przyjmuj schowek z tamtego komputera** |
| Ze sterowanego komputera na komputer główny | **Przyjmuj schowek z tamtego komputera** | **Odsyłaj schowek do tamtego komputera** |

1. Na komputerze głównym otwórz menu na kafelku komputera i wybierz **Szczegóły…**. Otworzą się Ustawienia z rozwiniętym wierszem tego komputera.
2. Na sterowanym komputerze otwórz **Ustawienia** i w sekcji Połączenia przychodzące rozwiń wiersz komputera głównego.
3. Włącz to, czego brakuje. Działa to od razu. Potem skopiuj inne słowo, a po nim ponownie swój tekst.

W nowych połączeniach wszystkie te przełączniki są włączone. Mimo to z trzech powodów mogą być wyłączone: ktoś je wyłączył, połączenie pochodzi z wersji wcześniejszej niż 0.18.0 albo wpis w `config.toml` napisano ręcznie. W takim wpisie brakujący klucz schowka oznacza „wyłączone”. Klucze wymienia sekcja [Domyślne ustawienia udostępniania](/docs/configuration/#sharing-defaults).

Przełączniki **Wysyłaj pliki** i **Odbieraj pliki** nie mają wpływu na tekst.

## Aplikacja jest wykluczona

RoamKey może zatrzymywać to, co kopiujesz w wybranych aplikacjach, na komputerze, na którym kopiujesz. Sprawdza, która aplikacja jest na pierwszym planie w chwili kopiowania.

1. Na komputerze, na którym skopiowano tekst, otwórz **Ustawienia**.
2. W sekcji Prywatność schowka wybierz **Zarządzaj**.
3. Jeśli aplikacja jest na liście, a nie powinna, usuń ją. Potem skopiuj inne słowo, a po nim ponownie swój tekst. Lista dotyczy tylko tego komputera; drugi ma własną.

Na Macu jest jeszcze drugi powód. Wiele menedżerów haseł oznacza swoje kopie jako ukryte, a takich RoamKey nigdy nie wysyła, nawet gdy aplikacji nie ma na liście. To działanie zamierzone i nie ma tu czego naprawiać. Oznaczenie to [konwencja przyjęta wśród aplikacji na Maca](https://nspasteboard.org/).

## Tekst jest długi

Tekst dłuższy niż kilka kilobajtów idzie inną drogą: drugi komputer pobiera go przez szyfrowane połączenie TCP, którego używają też pliki. Krótki tekst niczego takiego nie potrzebuje, dlatego krótki wiersz może dotrzeć, a długi dokument nie. Sprawdź trzy rzeczy.

- **Wersja.** Oba komputery potrzebują RoamKey 0.19.2 lub nowszego. Wcześniej długi tekst przepadał bez żadnego komunikatu.
- **Port TCP.** TCP używa tego samego numeru co port UDP dla klawiatury i myszy, czyli 4252, chyba że go zmieniono. Jeśli w zaporze otwarty jest tylko UDP, wskaźnik i krótki tekst działają, a długi tekst nie. Port musi być otwarty na sterowanym komputerze, i to dla obu kierunków. W Windows reguła dodawana przez RoamKey obejmuje także TCP. Na Linuksie `sudo roamkey firewall` otwiera tylko UDP, więc zezwól na port TCP samodzielnie. Zobacz [Zapora i porty](/docs/command-line/#firewall-and-ports).
- **Rozmiar.** Jedna kopia może zawierać do 100 MiB tekstu. Dłuższy tekst nie jest wysyłany. Zapisz go jako plik; między Makami a komputerami z Windows możesz zamiast tego [skopiować plik](/docs/copying-files/).

Powiadomienia pomagają rozróżnić te przypadki. Żadne z nich nie wspomina o porcie TCP, a jeśli starą wersję ma komputer, na którym skopiowano tekst, nie pojawia się nic.

| Powiadomienie | Gdzie się pojawia | Co zrobić |
| --- | --- | --- |
| „Ten tekst jest za długi, aby skopiować go na pozostałe komputery” | Tam, gdzie skopiowano | Zapisz tekst jako plik |
| „potrzebuje nowszej wersji RoamKey, aby odbierać długie teksty” | Tam, gdzie skopiowano | Zaktualizuj RoamKey na wskazanym komputerze |
| „nie dotarł. Skopiuj go ponownie.” | Tam, gdzie chcesz wkleić | Skopiuj ponownie; jeśli powiadomienie wróci, sprawdź port TCP |
| „Odbieranie długiego tekstu z komputera” | Tam, gdzie chcesz wkleić | Poczekaj. Potem pojawi się „Długi tekst dotarł. Możesz go teraz wkleić.” albo komunikat, że nie dotarł |

Między dwoma sterowanymi komputerami wszystkie powiadomienia oprócz pierwszego mogą się pojawić zamiast tego na komputerze głównym. W Windows i na Linuksie te powiadomienia pojawiają się tylko wtedy, gdy działa proces okna RoamKey, a nie gdy działa sama usługa w tle.

Obsługa długich tekstów jest nowa i jak dotąd przetestowano ją tylko na macOS, jeszcze nie na prawdziwym komputerze z Windows ani z Linuksem. Linux ma kilka własnych ograniczeń: tam również ten sam długi tekst nie jest wysyłany dwa razy z rzędu, a w X11 niektóre programy mogą nie być w stanie wkleić bardzo długiego tekstu. Zobacz [Długie teksty](/docs/clipboard-sync/#long-text).

## To nie był zwykły tekst

RoamKey synchronizuje zwykły tekst, a między Makami i komputerami z Windows także pliki. Obrazy, zrzuty ekranu i formatowanie nie są synchronizowane. Aby przesłać obraz między Makami a komputerami z Windows, najpierw go zapisz, a potem skopiuj zapisany plik w Finderze albo w Eksploratorze plików.

## Jeśli tekst nadal nie dociera

Zapisz, jakich systemów używasz, jaka wersja jest na każdym z nich, który kierunek nie działa i czy krótki wiersz dociera. RoamKey prowadzi dziennik na każdym komputerze; [Wiersz poleceń](/docs/command-line/) mówi, gdzie go szukać. Z tymi informacjami [otwórz zgłoszenie na GitHubie](https://github.com/xanto-ai/roamkey/issues). Nie dołączaj skopiowanego tekstu, jeśli jest prywatny.
