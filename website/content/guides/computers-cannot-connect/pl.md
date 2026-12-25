---
title: "Komputery się nie znajdują lub nie łączą: co sprawdzić"
description: "Co sprawdzić po kolei, gdy RoamKey nie znajduje komputera albo nie może się z nim połączyć: kartę na komputerze głównym, sieć, zaporę, adres IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego poradnika obok logo RoamKey
topic: t002
product: 0.19.2
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Sprawdź po kolei: RoamKey jest otwarty na każdym komputerze i dokładnie jeden z nich jest komputerem głównym; nowy komputer przeciągnięto do układu; wszystkie komputery są w tej samej sieci lokalnej; zapora przepuszcza RoamKey na porcie 4252. Jeśli sieć uniemożliwia urządzeniom widzenie się nawzajem, dodaj komputer po jego adresie IP.

![Cztery rzeczy do sprawdzenia po kolei: RoamKey jest otwarty, komputer został dodany, oba są w tej samej sieci, a zapora przepuszcza RoamKey](/media/check-connection.webp)

## Przeczytaj, co mówi okno

Tekst w oknie RoamKey zwykle wskazuje, którego kroku brakuje.

| Co widzisz | Co to znaczy |
| --- | --- |
| „Oczekiwanie na komputer główny…” | Żaden komputer główny nie połączył się jeszcze z tym komputerem. Często żaden komputer nie jest komputerem głównym albo ten komputer go nie widzi. Kroki 1 i 3. |
| „Nie znaleziono innych komputerów”, na komputerze głównym | Wykrywanie niczego nie znalazło. Kroki 1 i 3. |
| „Czeka na dodanie”, na komputerze głównym | Komputer został znaleziony. Krok 2. |
| „Oczekiwanie na połączenie z komputerem głównym” | Często na komputerze głównym czeka karta. Krok 2. |
| Szary kafelek z napisem „Offline” | Komputer jest znany, ale teraz jest nieosiągalny. Kroki 3 i 4. |
| „Komputer główny jest offline” | Komputer główny został zamknięty, uśpiony albo opuścił sieć. Zobacz ostatnią sekcję. |

## Krok 1: RoamKey jest otwarty, a jeden komputer jest komputerem głównym

1. Otwórz RoamKey na każdym komputerze. Zamknięcie jego okna nie kończy programu: w macOS zostaje on na pasku menu, a w Windows w obszarze powiadomień.
2. Na komputerze, do którego podłączono klawiaturę i mysz, kliknij **Ustaw jako komputer główny**.
3. Upewnij się, że żaden inny komputer nie jest komputerem głównym, bo komputer główny nigdy nie dołącza do innego komputera głównego. Na komputerze, który został komputerem głównym przez pomyłkę, kliknij **Przestań używać jako komputera głównego**.
4. Na komputerze głównym kliknij **Wyszukaj**. Wyszukiwanie kończy się najpóźniej po 15 sekundach i podaje, co znalazło.
5. Używaj tej samej wersji RoamKey na wszystkich komputerach.

![Okno RoamKey, zanim cokolwiek zostanie połączone: nazwa i adres komputera oraz przycisk „Ustaw jako komputer główny”](/media/window-home.en.webp)

## Krok 2: Dodaj komputer na komputerze głównym

Komputer główny nie łączy się z nowym komputerem sam. Komputer czeka jako karta w sekcji **Komputery czekające na dodanie**. Przeciągnij kartę do układu powyżej. Dopóki tego nie zrobisz, komputer nie jest połączony.

![Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

- Karta nie wysyła powiadomienia. Jeśli okno komputera głównego jest zamknięte, otwórz je i sprawdź.
- Jeśli zamknięto kartę (**Nie dodawaj**) albo wybrano **Usuń** na kafelku, komputer nie wraca sam. Kliknij **Wyszukaj**; karta pojawi się znowu i będzie można przeciągnąć ją do układu.

Pytać może też druga strona. Komputer, który należy już do innego komputera głównego albo ma włączone **Pytaj przed dołączeniem do komputera głównego**, pokazuje pytanie z przyciskami **Dołącz** i **Nie dołączaj**. Odpowiedz na nie na tym komputerze; do tego czasu nie ma on karty na komputerze głównym. Komputer, na którym naciśnięto **Rozłącz**, czeka, aż klikniesz „Połącz ponownie z komputerem” i nazwę komputera głównego na jego ekranie początkowym. Zasady opisuje [Kto może sterować komputerem](/docs/who-may-control/).

## Krok 3: Wszystkie komputery są w tej samej sieci

Automatyczne wykrywanie działa w obrębie jednej sieci lokalnej.

- Upewnij się, że wszystkie komputery są w tej samej sieci.
- Niektóre sieci uniemożliwiają urządzeniom widzenie się nawzajem, na przykład część sieci Wi-Fi dla gości. Wykrywanie tam nie zadziała. Przejdź do kroku 5.
- Wykrywanie używa mDNS, czyli odmiany multicastu. W **Ustawieniach**, w sekcji Wykrywanie w sieci, opcja **Wykrywanie przez mDNS** musi być włączona na każdym komputerze. Jeśli coś w sieci blokuje multicast, przejdź do kroku 5.

![Okno komputera głównego, gdy wyszukiwanie nie znalazło żadnego innego komputera, z rzeczami do sprawdzenia i odnośnikiem do dodania komputera przez adres IP](/media/window-not-found.en.webp)

## Krok 4: Zapora przepuszcza RoamKey

RoamKey używa portu UDP 4252 dla klawiatury i myszy, chyba że w Ustawieniach wybrano inny port. Kopiowanie plików i długich tekstów używa tego samego numeru portu przez TCP.

- **Windows.** Gdy RoamKey się uruchamia, a Zapora Windows nie ma jeszcze dla niego reguły, RoamKey raz prosi o potwierdzenie administratora i dodaje regułę. Jeśli je odrzucono, nie pyta ponownie. Otwórz wiersz poleceń jako administrator i uruchom `roamkey firewall`.
- **Linux.** Uruchom `sudo roamkey firewall`. Przy ufw lub firewalld polecenie samo dodaje regułę; przy nftables lub iptables tylko wypisuje potrzebne polecenie, które uruchamiasz samodzielnie. Otwiera tylko UDP. Dla długich tekstów zezwól też samodzielnie na ten sam numer portu przez TCP.
- **Każda inna zapora.** Upewnij się, że port UDP 4252 albo wybrany przez Ciebie port jest w niej otwarty, a dla kopiowania plików i długich tekstów także ten sam numer portu przez TCP.

## Krok 5: Dodaj komputer po adresie IP

Gdy wykrywanie nie może znaleźć komputera, możesz go wskazać samodzielnie. Każdy komputer pokazuje w pierwszym oknie RoamKey swoją nazwę i adres w sieci lokalnej.

1. Na komputerze głównym otwórz **Ustawienia**. W sekcji Połączenia wychodzące kliknij **Dodaj**. Podaj nazwę w sieci lub adres IP drugiego komputera, na przykład `192.168.1.20` albo `office-pc.local`, oraz port i stronę, gdy zostaniesz o to zapytany.
2. Na drugim komputerze otwórz **Ustawienia**. W sekcji Połączenia przychodzące kliknij **Autoryzuj**. Wpisz odcisk certyfikatu komputera głównego, który pokazuje on w Ustawieniach w sekcji Ogólne.

Komputer dodany w ten sposób pojawia się w oknie komputera głównego jak pozostałe. Różnią się dwie rzeczy: łączy się on bez czekania jako karta, a komputer główny nie sprawdza, który komputer odpowiada pod tym adresem. Używaj tego tylko w sieci, której ufasz. Więcej szczegółów w [Dodawanie komputera](/docs/adding-a-computer/).

## Po uśpieniu, restarcie lub zmianie sieci

- Komputer, który dodano, łączy się ponownie sam po restarcie lub wybudzeniu. RoamKey uruchamia się w tle po zalogowaniu, chyba że wyłączono **Uruchamiaj przy logowaniu**.
- Gdy komputer główny zasypia lub zostaje zamknięty, pozostałe komputery pokazują „Komputer główny jest offline” i same wracają do pracy, gdy on wróci.
- Komputer, który przeszedł do innej sieci, łączy się ponownie sam, gdy wróci do tej samej sieci lokalnej co komputer główny. W wersji 0.19.0 trzeba było czasem w tym celu ponownie uruchomić RoamKey; od tego czasu zostało to naprawione. Jeśli nadal się to zdarza, zakończ RoamKey na tym komputerze i otwórz go ponownie.

## Gdy połączenie zrywa się podczas pisania

Krótka przerwa nie gubi ani nie podwaja klawiszy: RoamKey powtarza każde naciśnięcie klawisza i każde kliknięcie, dopóki drugi komputer go nie potwierdzi. Jeśli połączenia nie ma dłużej niż 5 sekund, klawiatura i mysz wracają na komputer główny, a powiadomienie mówi, ile naciśnięć klawiszy nie dotarło. Sprawdź, co jest na drugim komputerze, i wpisz ponownie to, czego brakuje. Oba komputery potrzebują wersji z tą funkcją; zobacz [Pisanie przy słabym połączeniu](/docs/arranging-computers/#typing-over-a-poor-connection).

## Jeśli nadal nie działa

RoamKey zapisuje dziennik na każdym komputerze; [Wiersz poleceń](/docs/command-line/) mówi, gdzie go szukać. [Otwórz zgłoszenie na GitHubie](https://github.com/xanto-ai/roamkey/issues) i napisz, jakich systemów używasz oraz co pokazuje każde okno.
